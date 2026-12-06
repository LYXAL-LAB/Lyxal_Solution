-- lyxal-test: assertions
-- Comptes des rapports à émettre (sous-lot 7b, plan du lot 7, §7.2, §7.3) : lot de comptes TLS
-- d'un nœud ajouté en une transaction avec son identifiant, lot rejoué sans double compte, comptes
-- d'un même jour, domaine et clé additionnés, clés différentes séparées, dernière politique gardée,
-- entrées refusées par lyxal_core, droits (compte de service seulement), écritures directes
-- refusées, purge des comptes et des lots.
--
-- identité admin: { "id": "auth_session:admin", "pv": 1, "permissions": ["mail.domain.manage", "mail.report.read", "auth.member.read"] }
-- identité worker: { "id": "auth_session:worker", "pv": 1, "permissions": ["mail.worker"] }

-- préparation: organisation alpha, identités et sessions, table de passage, aides d'essai
{
    CREATE auth_organization:alpha CONTENT { slug: "alpha", name: "Alpha BTP" };
    CREATE auth_identity:admin CONTENT { schema: auth_identity_schema:default_v1, traits: { email: "admin@lyxal.test" } };
    RELATE auth_identity:admin->auth_member_of->auth_organization:alpha;
    CREATE auth_session:admin CONTENT { identity: auth_identity:admin, organization: auth_organization:alpha, idle_expires_at: time::now() + 1h, expires_at: time::now() + 1d };
    CREATE auth_identity:worker CONTENT { schema: auth_identity_schema:default_v1, traits: { email: "worker@lyxal.test" } };
    CREATE auth_session:worker CONTENT { identity: auth_identity:worker, idle_expires_at: time::now() + 1h, expires_at: time::now() + 1d };
    DEFINE TABLE OVERWRITE passe SCHEMALESS PERMISSIONS FULL;
    CREATE passe:ids CONTENT { day: time::floor(time::now(), 1d) };
    DEFINE FUNCTION OVERWRITE fn::essai_day() -> datetime { RETURN (SELECT VALUE day FROM ONLY passe:ids); };
    DEFINE FUNCTION OVERWRITE fn::essai_flush($batch: any, $kind: any, $items: any) -> object { RETURN fn::mail_report_tally_flush({ batch: $batch, kind: $kind, items: $items }); };
    DEFINE FUNCTION OVERWRITE fn::essai_succes($count: int) -> object {
        RETURN { day: fn::essai_day() + 3h, domain: "Exemple.test", key: { policy_type: "sts", policy_id: "abc123", result: "success" }, count: $count,
            policy: ["version: STSv1", "mode: enforce", "mx: mx.exemple.test", "max_age: 86400"] };
    };
    DEFINE FUNCTION OVERWRITE fn::essai_echec($count: int) -> object {
        RETURN { day: fn::essai_day(), domain: "exemple.test", key: { policy_type: "sts", policy_id: "abc123", result: "certificate-expired",
            receiving_mx: "mx.exemple.test", receiving_ip: "192.0.2.25", sending_ip: "2001:db8::1" }, count: $count };
    };
};

-- test: premier lot : un compte par clé, domaine en minuscules, jour UTC ; identifiant de lot inscrit
-- en tant que: worker
{
    LET $flushed = fn::mail_report_tally_flush({ batch: "0123456789abcdef0123456789abcdef", kind: "tls",
        items: [fn::essai_succes(5), fn::essai_echec(2), { day: fn::essai_day(), domain: "autre.test", key: { policy_type: "no-policy-found", result: "success" }, count: 1 }] });
    LET $rows = (SELECT kind, day, domain, key, count, policy FROM mail_report_tally ORDER BY count DESC);
    RETURN $flushed.data == { applied: 3, duplicate: false }
        AND array::len($rows) == 3 AND $rows[0].count == 5 AND $rows[0].domain == "exemple.test" AND $rows[0].day == fn::essai_day()
        AND $rows[0].policy == ["version: STSv1", "mode: enforce", "mx: mx.exemple.test", "max_age: 86400"]
        AND $rows[1].key.sending_ip == "2001:db8::1" AND $rows[1].policy IS NONE AND $rows.all(|$r| $r.kind == "tls")
        AND record::exists(mail_report_batch:⟨0123456789abcdef0123456789abcdef⟩)
        AND (SELECT VALUE items FROM ONLY mail_report_batch:⟨0123456789abcdef0123456789abcdef⟩) == 3;
};

-- test: lot rejoué (réponse perdue) : rien n'est compté deux fois
-- en tant que: worker
{
    LET $again = fn::mail_report_tally_flush({ batch: "0123456789ABCDEF0123456789ABCDEF", kind: "tls", items: [fn::essai_succes(5)] });
    RETURN $again.data == { applied: 0, duplicate: true }
        AND (SELECT VALUE count FROM mail_report_tally WHERE key.result = "success" AND domain = "exemple.test") == [5];
};

-- test: lot suivant : comptes de la même clé additionnés, autre clé séparée
-- en tant que: worker
{
    LET $next = fn::mail_report_tally_flush({ batch: "fedcba9876543210fedcba9876543210", kind: "tls",
        items: [fn::essai_succes(3), object::extend(fn::essai_echec(1), { key: object::extend(fn::essai_echec(1).key, { receiving_ip: "192.0.2.26" }) })] });
    RETURN $next.data == { applied: 2, duplicate: false }
        AND (SELECT VALUE count FROM mail_report_tally WHERE key.result = "success" AND domain = "exemple.test") == [8]
        AND array::len(SELECT * FROM mail_report_tally WHERE key.result = "certificate-expired") == 2;
};

-- test: ligne d'une politique au motif mx de 253 caractères (plus longue ligne acceptée par la lecture) gardée
-- en tant que: worker
{
    LET $line = "mx: " + string::repeat("a", 253);
    LET $long = fn::mail_report_tally_flush({ batch: "00000000000000000000000000000001", kind: "tls",
        items: [object::extend(fn::essai_succes(1), { domain: "long.test", policy: ["version: STSv1", "mode: enforce", $line, "max_age: 31557600"] })] });
    RETURN $long.data == { applied: 1, duplicate: false }
        AND (SELECT VALUE policy FROM ONLY mail_report_tally WHERE domain = "long.test" LIMIT 1)[2] == $line;
};

-- test: entrées refusées par lyxal_core : identifiant de lot, sorte, type de résultat, adresse IP, compte, lot vide ou trop grand, clé inconnue
-- en tant que: worker
{
    LET $item = fn::essai_succes(1);
    LET $big = array::map(array::range(0, 501), |$i| $item);
    RETURN fn::essai_flush("xyz", "tls", [$item]).error.code == "MAIL_INVALID_PARAMETERS"
        AND fn::essai_flush("0123456789abcdef0123456789abcde", "tls", [$item]).error.code == "MAIL_INVALID_PARAMETERS"
        AND fn::essai_flush("11111111111111111111111111111111", "dmarc", [$item]).error.code == "MAIL_INVALID_PARAMETERS"
        AND fn::essai_flush("11111111111111111111111111111111", "tls", []).error.code == "MAIL_INVALID_PARAMETERS"
        AND fn::essai_flush("11111111111111111111111111111111", "tls", $big).error.code == "MAIL_INVALID_PARAMETERS"
        AND fn::essai_flush("11111111111111111111111111111111", "tls", [object::extend($item, { key: { policy_type: "sts", result: "inconnu" } })]).error.code == "MAIL_INVALID_PARAMETERS"
        AND fn::essai_flush("11111111111111111111111111111111", "tls", [object::extend($item, { key: { policy_type: "sts", result: "success", sending_ip: "pas une ip" } })]).error.code == "MAIL_INVALID_PARAMETERS"
        AND fn::essai_flush("11111111111111111111111111111111", "tls", [object::extend($item, { count: 0 })]).error.code == "MAIL_INVALID_PARAMETERS"
        AND fn::essai_flush("11111111111111111111111111111111", "tls", [object::extend($item, { autre: 1 })]).error.code == "MAIL_INVALID_PARAMETERS"
        AND !record::exists(mail_report_batch:⟨11111111111111111111111111111111⟩);
};

-- test: un membre (même lecteur des rapports reçus) n'ajoute ni ne lit de comptes
-- en tant que: admin
RETURN fn::mail_report_tally_flush({ batch: "22222222222222222222222222222222", kind: "tls", items: [fn::essai_succes(1)] }).error.code == "MAIL_PERMISSION_DENIED"
    AND array::len(SELECT * FROM mail_report_tally) == 0 AND array::len(SELECT * FROM mail_report_batch) == 0
    AND array::len(CREATE mail_report_batch:⟨33333333333333333333333333333333⟩ CONTENT { kind: "tls", items: 0 }) == 0
    AND array::len(CREATE mail_report_tally:x CONTENT { kind: "tls", day: fn::essai_day(), domain: "x.test", key: { policy_type: "sts", result: "success" }, count: 1 }) == 0;

-- préparation: comptes de plus de 7 jours, lot de plus de 2 jours
{
    CREATE mail_report_tally:ancien CONTENT { kind: "tls", day: fn::essai_day() - 8d, domain: "exemple.test", key: { policy_type: "sts", result: "success" }, count: 1 };
    CREATE mail_report_batch:⟨44444444444444444444444444444444⟩ CONTENT { kind: "tls", items: 1, at: time::now() - 3d };
};

-- test: purge : comptes de plus de 7 jours et lots de plus de 2 jours retirés, les autres gardés
-- en tant que: worker
{
    LET $purged = fn::mail_report_purge({}).data;
    RETURN $purged == { reports: 0, rows: 0, open_abandoned: 0, tallies: 1, batches: 1 }
        AND !record::exists(mail_report_tally:ancien) AND !record::exists(mail_report_batch:⟨44444444444444444444444444444444⟩)
        AND array::len(SELECT * FROM mail_report_tally) == 5 AND array::len(SELECT * FROM mail_report_batch) == 3;
};
