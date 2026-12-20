-- lyxal-test: assertions
-- Comptes et envoi des rapports émis (sous-lots 7b et 7c, plan du lot 7, §7.1 à §7.4) : lot de
-- comptes TLS ou DMARC d'un nœud ajouté en une transaction avec son identifiant, lot rejoué sans
-- double compte, comptes d'un même jour, domaine et clé additionnés, clés différentes séparées,
-- dernière politique gardée (TLS sur le compte, DMARC sur le travail d'envoi), travaux d'envoi
-- ouverts par les lots, dus une heure après la fin du jour, comptes lus par pages, essais clos ou
-- repris, entrées refusées par lyxal_core, droits (compte de service seulement), écritures
-- directes refusées, purge des comptes, des lots et des travaux.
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
    RETURN $flushed.data == { applied: 3, duplicate: false, jobs: 2 }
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
    RETURN $again.data == { applied: 0, duplicate: true, jobs: 0 }
        AND (SELECT VALUE count FROM mail_report_tally WHERE key.result = "success" AND domain = "exemple.test") == [5];
};

-- test: lot suivant : comptes de la même clé additionnés, autre clé séparée
-- en tant que: worker
{
    LET $next = fn::mail_report_tally_flush({ batch: "fedcba9876543210fedcba9876543210", kind: "tls",
        items: [fn::essai_succes(3), object::extend(fn::essai_echec(1), { key: object::extend(fn::essai_echec(1).key, { receiving_ip: "192.0.2.26" }) })] });
    RETURN $next.data == { applied: 2, duplicate: false, jobs: 1 }
        AND (SELECT VALUE count FROM mail_report_tally WHERE key.result = "success" AND domain = "exemple.test") == [8]
        AND array::len(SELECT * FROM mail_report_tally WHERE key.result = "certificate-expired") == 2;
};

-- test: ligne d'une politique au motif mx de 253 caractères (plus longue ligne acceptée par la lecture) gardée
-- en tant que: worker
{
    LET $line = "mx: " + string::repeat("a", 253);
    LET $long = fn::mail_report_tally_flush({ batch: "00000000000000000000000000000001", kind: "tls",
        items: [object::extend(fn::essai_succes(1), { domain: "long.test", policy: ["version: STSv1", "mode: enforce", $line, "max_age: 31557600"] })] });
    RETURN $long.data == { applied: 1, duplicate: false, jobs: 1 }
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

-- test: travaux d'envoi ouverts par les lots : un par sorte, jour et domaine, échus une heure après la fin du jour, sans politique pour TLS
-- en tant que: worker
{
    LET $jobs = (SELECT * FROM mail_report_job ORDER BY domain);
    RETURN array::len($jobs) == 3 AND $jobs.domain == ["autre.test", "exemple.test", "long.test"]
        AND $jobs.all(|$j| $j.kind == "tls" AND $j.state == "pending" AND $j.attempts == 0 AND $j.policy IS NONE AND $j.next_at == fn::essai_day() + 1d + 1h)
        AND record::exists(type::record("mail_report_job", "tls_" + time::format(fn::essai_day(), "%Y%m%d") + "_exemple.test"));
};

-- test: comptes DMARC (sous-lot 7c) : clé de la réception (commentaire de dérogation ARC compris, sous-lot 7d), politique notée sur le travail (la dernière vue), rien sur le compte
-- en tant que: worker
{
    LET $key = { source_ip: "192.0.2.7", header_from: "expediteur.test", envelope_from: "expediteur.test", disposition: "none", dkim: "pass", spf: "fail",
        auth: { dkim: [{ domain: "expediteur.test", selector: "s1", result: "pass" }], spf: { domain: "expediteur.test", scope: "mfrom", result: "softfail" } },
        reason: "arc=pass as[1].d=liste.test as[1].s=arc" };
    LET $policy = { p: "quarantine", sp: "none", pct: 100, adkim: "r", aspf: "s", rua: ["mailto:dmarc@expediteur.test"] };
    LET $first = fn::mail_report_tally_flush({ batch: "d0000000000000000000000000000001", kind: "dmarc",
        items: [{ day: fn::essai_day(), domain: "Expediteur.test", key: $key, count: 2, policy: $policy },
            { day: fn::essai_day(), domain: "expediteur.test", key: object::extend($key, { source_ip: "2001:db8::7", disposition: "reject", dkim: "fail", auth: { dkim: [] } }), count: 1, policy: $policy }] });
    LET $second = fn::mail_report_tally_flush({ batch: "d0000000000000000000000000000002", kind: "dmarc",
        items: [{ day: fn::essai_day(), domain: "expediteur.test", key: $key, count: 3, policy: object::extend($policy, { p: "reject" }) }] });
    LET $job = (SELECT * FROM ONLY type::record("mail_report_job", "dmarc_" + time::format(fn::essai_day(), "%Y%m%d") + "_expediteur.test"));
    LET $rows = (SELECT key, count, policy FROM mail_report_tally WHERE kind = "dmarc" ORDER BY count DESC);
    RETURN $first.data == { applied: 2, duplicate: false, jobs: 1 } AND $second.data == { applied: 1, duplicate: false, jobs: 1 }
        AND array::len($rows) == 2 AND $rows[0].count == 5 AND $rows[0].key.auth.spf.result == "softfail" AND $rows[1].key.disposition == "reject"
        AND $rows[0].key.reason == "arc=pass as[1].d=liste.test as[1].s=arc"
        AND $rows.all(|$r| $r.policy IS NONE)
        AND $job.kind == "dmarc" AND $job.policy.p == "reject" AND $job.policy.rua == ["mailto:dmarc@expediteur.test"] AND $job.state == "pending";
};

-- test: comptes DMARC refusés par lyxal_core : adresse IP, disposition, résultat DKIM, plus de 5 signatures, raison de dérogation vide ou trop longue (sous-lot 7d), politique absente ou rua vide
-- en tant que: worker
{
    LET $item = { day: fn::essai_day(), domain: "expediteur.test", count: 1,
        key: { source_ip: "192.0.2.7", header_from: "expediteur.test", disposition: "none", dkim: "pass", spf: "pass", auth: {} },
        policy: { p: "none", pct: 100, adkim: "r", aspf: "r", rua: ["mailto:dmarc@expediteur.test"] } };
    LET $six = array::map(array::range(0, 6), |$i| { domain: "a.test", result: "pass" });
    RETURN fn::essai_flush("d0000000000000000000000000000003", "dmarc", [$item]).ok
        AND fn::essai_flush("d0000000000000000000000000000004", "dmarc", [object::extend($item, { key: object::extend($item.key, { source_ip: "x" }) })]).error.code == "MAIL_INVALID_PARAMETERS"
        AND fn::essai_flush("d0000000000000000000000000000004", "dmarc", [object::extend($item, { key: object::extend($item.key, { disposition: "pass" }) })]).error.code == "MAIL_INVALID_PARAMETERS"
        AND fn::essai_flush("d0000000000000000000000000000004", "dmarc", [object::extend($item, { key: object::extend($item.key, { auth: { dkim: [{ domain: "a.test", result: "bon" }] } }) })]).error.code == "MAIL_INVALID_PARAMETERS"
        AND fn::essai_flush("d0000000000000000000000000000004", "dmarc", [object::extend($item, { key: object::extend($item.key, { auth: { dkim: $six } }) })]).error.code == "MAIL_INVALID_PARAMETERS"
        AND fn::essai_flush("d0000000000000000000000000000004", "dmarc", [object::extend($item, { key: object::extend($item.key, { reason: "" }) })]).error.code == "MAIL_INVALID_PARAMETERS"
        AND fn::essai_flush("d0000000000000000000000000000004", "dmarc", [object::extend($item, { key: object::extend($item.key, { reason: string::repeat("a", 513) }) })]).error.code == "MAIL_INVALID_PARAMETERS"
        AND fn::essai_flush("d0000000000000000000000000000004", "dmarc", [object::extend($item, { policy: NONE })]).error.code == "MAIL_INVALID_PARAMETERS"
        AND fn::essai_flush("d0000000000000000000000000000004", "dmarc", [object::extend($item, { policy: object::extend($item.policy, { rua: [] }) })]).error.code == "MAIL_INVALID_PARAMETERS"
        AND !record::exists(mail_report_batch:⟨d0000000000000000000000000000004⟩);
};

-- test: aucun travail dû avant la fin du jour et l'heure qui suit
-- en tant que: worker
RETURN fn::mail_report_due({}).data == { jobs: [] };

-- préparation: jour d'hier clos, ses travaux échus
{
    UPDATE mail_report_job SET next_at = time::now() - 1m WHERE kind = "dmarc" OR domain = "exemple.test";
};

-- test: travaux dus : clé, sorte, domaine, jour, politique (la dernière vue) et essais ; bornes de limit
-- en tant que: worker
{
    LET $due = fn::mail_report_due({ limit: 10 }).data.jobs;
    LET $dmarc = $due.find(|$j| $j.kind == "dmarc");
    RETURN array::len($due) == 2 AND $dmarc.job == "dmarc_" + time::format(fn::essai_day(), "%Y%m%d") + "_expediteur.test"
        AND $dmarc.domain == "expediteur.test" AND $dmarc.day == fn::essai_day() AND $dmarc.policy.p == "none" AND $dmarc.attempts == 0
        AND $due.find(|$j| $j.kind == "tls").policy IS NONE
        AND array::len(fn::mail_report_due({ limit: 1 }).data.jobs) == 1
        AND fn::mail_report_due({ limit: 0 }).error.code == "MAIL_INVALID_PARAMETERS"
        AND fn::mail_report_due({ autre: 1 }).error.code == "MAIL_INVALID_PARAMETERS";
};

-- test: comptes d'un travail lus par pages dans l'ordre des identifiants ; travail inconnu
-- en tant que: worker
{
    LET $job = "tls_" + time::format(fn::essai_day(), "%Y%m%d") + "_exemple.test";
    LET $first = fn::mail_report_rows_read({ job: $job, limit: 2 }).data;
    LET $second = fn::mail_report_rows_read({ job: $job, after: $first.next, limit: 2 }).data;
    LET $all = fn::mail_report_rows_read({ job: $job }).data;
    RETURN array::len($first.rows) == 2 AND $first.next IS NOT NONE AND array::len($second.rows) == 1 AND $second.next IS NONE
        AND array::len($all.rows) == 3 AND $all.next IS NONE AND math::sum($all.rows.count) == 11
        AND $all.rows.all(|$r| $r.key.policy_type == "sts")
        AND fn::mail_report_rows_read({ job: "tls_20000101_inconnu.test" }).error.code == "MAIL_REPORT_NOT_FOUND"
        AND fn::mail_report_rows_read({ job: "TLS_x" }).error.code == "MAIL_INVALID_PARAMETERS"
        AND fn::mail_report_rows_read({ job: $job, limit: 1001 }).error.code == "MAIL_INVALID_PARAMETERS";
};

-- test: essai en échec repris une heure plus tard, abandonné au troisième ; rapport envoyé clos ; travail clos refusé
-- en tant que: worker
{
    LET $tls = "tls_" + time::format(fn::essai_day(), "%Y%m%d") + "_exemple.test";
    LET $dmarc = "dmarc_" + time::format(fn::essai_day(), "%Y%m%d") + "_expediteur.test";
    LET $one = fn::mail_report_sent({ job: $tls, outcome: "failed" }).data;
    LET $later = (SELECT VALUE next_at FROM ONLY type::record("mail_report_job", $tls)) > time::now() + 50m;
    LET $two = fn::mail_report_sent({ job: $tls, outcome: "failed" }).data;
    LET $three = fn::mail_report_sent({ job: $tls, outcome: "failed" }).data;
    LET $sent = fn::mail_report_sent({ job: $dmarc, outcome: "sent", destinations: 1, submissions: ["mail_submission:s0123"] }).data;
    LET $row = (SELECT * FROM ONLY type::record("mail_report_job", $dmarc));
    RETURN $one == { job: $tls, state: "pending", attempts: 1 } AND $later AND $two.state == "pending" AND $three == { job: $tls, state: "failed", attempts: 3 }
        AND $sent == { job: $dmarc, state: "sent", attempts: 1 } AND $row.destinations == 1 AND $row.submissions == [mail_submission:s0123] AND $row.finished_at IS NOT NONE
        AND fn::mail_report_sent({ job: $dmarc, outcome: "sent" }).error.code == "MAIL_REPORT_NOT_FOUND"
        AND fn::mail_report_sent({ job: "tls_20000101_inconnu.test", outcome: "skipped" }).error.code == "MAIL_REPORT_NOT_FOUND"
        AND fn::mail_report_sent({ job: $tls, outcome: "perdu" }).error.code == "MAIL_INVALID_PARAMETERS"
        AND fn::mail_report_sent({ job: $tls, outcome: "sent", destinations: 3 }).error.code == "MAIL_INVALID_PARAMETERS"
        AND fn::mail_report_due({}).data == { jobs: [] };
};

-- test: un membre ne lit ni ne clôt les travaux d'envoi ; écriture directe refusée
-- en tant que: admin
RETURN fn::mail_report_due({}).error.code == "MAIL_PERMISSION_DENIED"
    AND fn::mail_report_rows_read({ job: "tls_20000101_x.test" }).error.code == "MAIL_PERMISSION_DENIED"
    AND fn::mail_report_sent({ job: "tls_20000101_x.test", outcome: "sent" }).error.code == "MAIL_PERMISSION_DENIED"
    AND array::len(SELECT * FROM mail_report_job) == 0
    AND array::len(CREATE mail_report_job:x CONTENT { kind: "tls", day: fn::essai_day(), domain: "x.test", next_at: time::now() }) == 0;

-- préparation: comptes de plus de 30 jours, travail clos depuis 8 jours, travail clos depuis 31 jours, lot de plus de 2 jours
{
    CREATE mail_report_tally:ancien CONTENT { kind: "tls", day: fn::essai_day() - 31d, domain: "exemple.test", key: { policy_type: "sts", result: "success" }, count: 1 };
    CREATE mail_report_batch:⟨44444444444444444444444444444444⟩ CONTENT { kind: "tls", items: 1, at: time::now() - 3d };
    UPDATE type::record("mail_report_job", "dmarc_" + time::format(fn::essai_day(), "%Y%m%d") + "_expediteur.test") SET finished_at = time::now() - 8d;
    CREATE mail_report_job:vieux CONTENT { kind: "tls", day: fn::essai_day() - 40d, domain: "vieux.test", next_at: time::now() - 39d, state: "skipped", attempts: 1, finished_at: time::now() - 31d, tallies_purged: true };
};

-- test: purge : comptes d'un travail clos depuis 7 jours, comptes de plus de 30 jours, lots de plus de 2 jours, travaux clos depuis 30 jours ; les autres gardés
-- en tant que: worker
{
    LET $purged = fn::mail_report_purge({}).data;
    LET $dmarc = type::record("mail_report_job", "dmarc_" + time::format(fn::essai_day(), "%Y%m%d") + "_expediteur.test");
    RETURN $purged == { reports: 0, rows: 0, open_abandoned: 0, tallies: 4, batches: 1, jobs: 1 }
        AND !record::exists(mail_report_tally:ancien) AND !record::exists(mail_report_batch:⟨44444444444444444444444444444444⟩) AND !record::exists(mail_report_job:vieux)
        AND array::len(SELECT * FROM mail_report_tally WHERE kind = "dmarc") == 0 AND array::len(SELECT * FROM mail_report_tally) == 5
        AND (SELECT VALUE tallies_purged FROM ONLY $dmarc) == true AND array::len(SELECT * FROM mail_report_job) == 4;
};

-- test: fonctions internes : clé d'un travail, contrôle d'un compte par lyxal_core, purge rejouée sans rien retirer
-- en tant que: worker
{
    LET $check = fn::mail_report_tally_item_check("tls", fn::essai_succes(2));
    LET $bad = fn::mail_report_tally_item_check("tls", object::extend(fn::essai_succes(2), { count: 0 }));
    RETURN fn::mail_report_job_key("dmarc", d"2026-12-05T13:45:00Z", "exemple.test") == "dmarc_20261205_exemple.test"
        AND $check.valid == true AND $check.value.count == 2
        AND $bad.valid == false AND $bad.by_field == { count: ["CORE_VALIDATION_TOO_SMALL"] }
        AND fn::mail_report_emitted_purge(100) == { tallies: 0, batches: 0, jobs: 0, forbidden: NONE }
        AND array::len(SELECT * FROM mail_report_tally) == 5 AND array::len(SELECT * FROM mail_report_job) == 4;
};

-- test: contrôle d'un compte par les primitives de lyxal_core : champ en erreur nommé sous son chemin, champs facultatifs absents, valeurs normalisées
-- en tant que: worker
{
    LET $tls = fn::essai_echec(1);
    LET $dmarc = { day: fn::essai_day(), domain: "expediteur.test", count: 1,
        key: { source_ip: "192.0.2.7", header_from: "expediteur.test", envelope_from: NONE, disposition: "none", dkim: "pass", spf: "pass", auth: { spf: NONE }, reason: NONE },
        policy: { p: "none", sp: NONE, pct: 100, adkim: "r", aspf: "r", rua: ["mailto:dmarc@expediteur.test"] } };
    LET $bare = fn::mail_report_tally_item_check("dmarc", $dmarc);
    LET $refused = fn::essai_flush("e0000000000000000000000000000001", "tls", [fn::essai_succes(1), object::extend($tls, { key: object::extend($tls.key, { receiving_ip: "x" }) })]);
    RETURN fn::mail_report_tally_item_check("tls", object::extend($tls, { key: object::extend($tls.key, { policy_id: "ab-c", receiving_mx: "*.exemple.test" }) })).by_field
            == { "key.policy_id": ["CORE_VALIDATION_FORMAT"], "key.receiving_mx": ["CORE_VALIDATION_NOT_ALLOWED"] }
        AND fn::mail_report_tally_item_check("tls", object::extend($tls, { key: object::extend($tls.key, { policy_id: string::repeat("a", 33) }) })).by_field == { "key.policy_id": ["CORE_VALIDATION_TOO_LONG"] }
        AND fn::mail_report_tally_item_check("tls", object::extend($tls, { policy: NULL, key: object::extend($tls.key, { sending_ip: NONE }) })).by_field == { policy: ["CORE_VALIDATION_NULL"] }
        AND fn::mail_report_tally_item_check("tls", object::extend($tls, { domain: "Exemple.TEST", key: object::extend($tls.key, { receiving_mx: "MX.Exemple.test." }) })).value.{ domain, mx: key.receiving_mx }
            == { domain: "exemple.test", mx: "mx.exemple.test" }
        AND $bare.valid AND $bare.value.key == { source_ip: "192.0.2.7", header_from: "expediteur.test", disposition: "none", dkim: "pass", spf: "pass", auth: { dkim: [] } }
        AND $bare.value.policy == { p: "none", pct: 100, adkim: "r", aspf: "r", rua: ["mailto:dmarc@expediteur.test"] }
        AND fn::mail_report_tally_item_check("dmarc", object::extend($dmarc, { key: object::extend($dmarc.key, { auth: { dkim: [{ domain: "a.test", selector: "", result: "pass" }], spf: { domain: "a.test", scope: "x", result: "pass" } } }) })).by_field
            == { "key.auth.dkim[0].selector": ["CORE_VALIDATION_BLANK"], "key.auth.spf.scope": ["CORE_VALIDATION_NOT_ALLOWED"] }
        AND fn::mail_report_tally_item_check("dmarc", object::extend($dmarc, { policy: object::extend($dmarc.policy, { rua: [""], pct: 101 }) })).by_field
            == { "policy.rua": ["CORE_VALIDATION_BLANK"], "policy.pct": ["CORE_VALIDATION_TOO_LARGE"] }
        AND $refused.error.details.fields == { "items[1].key.receiving_ip": ["CORE_VALIDATION_FORMAT"] }
        AND !record::exists(mail_report_batch:⟨e0000000000000000000000000000001⟩);
};

-- test: purge interne sous un membre : rien de visible, rien retiré
-- en tant que: admin
RETURN fn::mail_report_emitted_purge(100) == { tallies: 0, batches: 0, jobs: 0, forbidden: NONE };

-- test: comptes DANE (sous-lot 7e) : type tlsa, résultats tlsa-invalid et dnssec-invalid ; type inconnu refusé
-- en tant que: worker
{
    LET $line = "3 1 1 " + string::repeat("ab", 32);
    LET $flushed = fn::mail_report_tally_flush({ batch: "22222222222222222222222222222222", kind: "tls", items: [
        { day: fn::essai_day(), domain: "dane.test", key: { policy_type: "tlsa", policy_id: "0123456789abcdef0123456789abcdef", result: "success", receiving_mx: "mx.dane.test", receiving_ip: "192.0.2.30" }, count: 3, policy: [$line] },
        { day: fn::essai_day(), domain: "dane.test", key: { policy_type: "tlsa", policy_id: "0123456789abcdef0123456789abcdef", result: "tlsa-invalid", receiving_mx: "mx.dane.test", receiving_ip: "192.0.2.30" }, count: 1 },
        { day: fn::essai_day(), domain: "dane.test", key: { policy_type: "tlsa", result: "dnssec-invalid", receiving_mx: "mx2.dane.test" }, count: 2 }
    ] });
    LET $rows = (SELECT key, count, policy FROM mail_report_tally WHERE domain = "dane.test" ORDER BY count DESC);
    RETURN $flushed.data.applied == 3
        AND $rows.map(|$r| $r.key.result) == ["success", "dnssec-invalid", "tlsa-invalid"]
        AND $rows[0].policy == [$line] AND $rows[1].key.policy_id IS NONE
        AND fn::essai_flush("33333333333333333333333333333333", "tls", [{ day: fn::essai_day(), domain: "dane.test", key: { policy_type: "dane", result: "success" }, count: 1 }]).error.code == "MAIL_INVALID_PARAMETERS";
};
