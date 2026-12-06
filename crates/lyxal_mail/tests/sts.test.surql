-- lyxal-test: assertions
-- MTA-STS (sous-lot 7b, RFC 8461) : cache partagé des politiques des domaines destinataires
-- (rangement, lecture des politiques valides, échec de lecture noté sans perte de la politique,
-- échec sans politique en cache, politique remplacée, expiration, relecture due, retrait sept jours
-- après l'expiration), contrôles des entrées par lyxal_core, politique de nos domaines servie par
-- l'hôte (mode none, testing, enforce, domaine désactivé, nom étranger), droits (compte de service
-- seulement), écritures directes refusées.
--
-- identité admin: { "id": "auth_session:admin", "pv": 1, "permissions": ["mail.domain.manage", "mail.mailbox.access", "auth.member.read", "auth.organization.settings.manage"] }
-- identité worker: { "id": "auth_session:worker", "pv": 1, "permissions": ["mail.worker"] }

-- préparation: organisation alpha, identités et sessions, domaine vérifié, table de passage
{
    CREATE auth_organization:alpha CONTENT { slug: "alpha", name: "Alpha BTP" };
    CREATE auth_identity:admin CONTENT { schema: auth_identity_schema:default_v1, traits: { email: "admin@lyxal.test" } };
    RELATE auth_identity:admin->auth_member_of->auth_organization:alpha;
    CREATE auth_session:admin CONTENT { identity: auth_identity:admin, organization: auth_organization:alpha, idle_expires_at: time::now() + 1h, expires_at: time::now() + 1d };
    CREATE auth_identity:worker CONTENT { schema: auth_identity_schema:default_v1, traits: { email: "worker@lyxal.test" } };
    CREATE auth_session:worker CONTENT { identity: auth_identity:worker, idle_expires_at: time::now() + 1h, expires_at: time::now() + 1d };
    CREATE auth_organization_domain:alpha CONTENT { organization: auth_organization:alpha, domain: "alpha.test", state: "verified", challenge_hash: "af1349b9f5f9a1a6a0404dea36dcc9499bcb25c9adc112b7cc9a93cae41f3262" };
    DEFINE TABLE OVERWRITE passe SCHEMALESS PERMISSIONS FULL;
};

-- préparation: domaine alpha.test
{
    LET $domain = fn::mail_domain_create({ auth_domain: "auth_organization_domain:alpha" }).data.id;
    CREATE passe:ids CONTENT { domain: <string> $domain };
    DEFINE FUNCTION OVERWRITE fn::essai_id($name: string) -> any { RETURN (SELECT * FROM ONLY passe:ids)[$name]; };
};

-- test: un domaine naît en mode none (rien n'est publié) ; l'administrateur choisit testing puis enforce ; bornes de max_age
-- en tant que: admin
{
    LET $created = fn::mail_domain_get({ domain: fn::essai_id("domain") }).data;
    LET $testing = fn::mail_domain_update({ domain: fn::essai_id("domain"), mta_sts: { mode: "testing" } }).data;
    LET $enforce = fn::mail_domain_update({ domain: fn::essai_id("domain"), mta_sts: { mode: "enforce", max_age: 1209600 } }).data;
    LET $kept = fn::mail_domain_update({ domain: fn::essai_id("domain"), backscatter_protection: true }).data;
    RETURN $created.mta_sts == { mode: "none", max_age: 604800 }
        AND $testing.mta_sts == { mode: "testing", max_age: 604800 }
        AND $enforce.mta_sts == { mode: "enforce", max_age: 1209600 } AND $kept.mta_sts == $enforce.mta_sts
        AND fn::mail_domain_update({ domain: fn::essai_id("domain"), mta_sts: { mode: "enforce", max_age: 60 } }).error.code == "MAIL_INVALID_PARAMETERS"
        AND fn::mail_domain_update({ domain: fn::essai_id("domain"), mta_sts: { mode: "strict" } }).error.code == "MAIL_INVALID_PARAMETERS"
        AND fn::mail_domain_update({ domain: fn::essai_id("domain"), mta_sts: { mode: "none", autre: 1 } }).error.code == "MAIL_INVALID_PARAMETERS";
};

-- test: politique servie : texte canonique (version, mode, un mx par MX publié, max_age), en minuscules ; nom étranger, MX absents refusés
-- en tant que: worker
{
    LET $served = fn::mail_sts_policy_serve({ host: "MTA-STS.Alpha.test", mx: ["MX1.lyxal.test", "mx2.lyxal.test"] });
    RETURN $served.ok AND $served.data == {
            body: "version: STSv1\r\nmode: enforce\r\nmx: mx1.lyxal.test\r\nmx: mx2.lyxal.test\r\nmax_age: 1209600\r\n",
            max_age: 1209600
        }
        AND fn::mail_sts_policy_serve({ host: "alpha.test", mx: ["mx.lyxal.test"] }).error.code == "MAIL_STS_NOT_PUBLISHED"
        AND fn::mail_sts_policy_serve({ host: "mta-sts.inconnu.test", mx: ["mx.lyxal.test"] }).error.code == "MAIL_STS_NOT_PUBLISHED"
        AND fn::mail_sts_policy_serve({ host: "mta-sts.alpha.test", mx: [] }).error.code == "MAIL_INVALID_PARAMETERS"
        AND fn::mail_sts_policy_serve({ host: "mta-sts.alpha.test" }).error.code == "MAIL_INVALID_PARAMETERS";
};

-- préparation: l'administrateur repasse alpha.test en none
-- en tant que: admin
fn::mail_domain_update({ domain: fn::essai_id("domain"), mta_sts: { mode: "none" } });

-- test: mode none : rien n'est servi ; domaine désactivé : rien n'est servi
-- en tant que: worker
{
    LET $none = fn::mail_sts_policy_serve({ host: "mta-sts.alpha.test", mx: ["mx.lyxal.test"] });
    RETURN $none.error.code == "MAIL_STS_NOT_PUBLISHED" AND $none.error.details == {};
};

-- préparation: alpha.test en testing puis désactivé
-- en tant que: admin
{
    fn::mail_domain_update({ domain: fn::essai_id("domain"), mta_sts: { mode: "testing" } });
    fn::mail_domain_update({ domain: fn::essai_id("domain"), state: "disabled" });
};

-- test: domaine désactivé : rien n'est servi
-- en tant que: worker
RETURN fn::mail_sts_policy_serve({ host: "mta-sts.alpha.test", mx: ["mx.lyxal.test"] }).error.code == "MAIL_STS_NOT_PUBLISHED";

-- test: cache vide : aucune politique ; échec de lecture sans politique en cache : rien n'est écrit
-- en tant que: worker
{
    LET $empty = fn::mail_sts_policy_get({ domains: ["exemple.test"] });
    LET $failed = fn::mail_sts_policy_store({ domain: "exemple.test", error: "sts-policy-fetch-error" });
    RETURN $empty.data == { policies: [] } AND $failed.data == { stored: false, changed: false }
        AND array::len(SELECT * FROM mail_sts_policy) == 0;
};

-- test: politique rangée puis lue (domaine en minuscules), même politique : inchangée ; autre id : changée
-- en tant que: worker
{
    LET $stored = fn::mail_sts_policy_store({ domain: "Exemple.test", txt_id: "20260101T00", mode: "enforce", mx: ["MX.exemple.test", "*.backup.exemple.test"], max_age: 86400 });
    LET $same = fn::mail_sts_policy_store({ domain: "exemple.test", txt_id: "20260101T00", mode: "enforce", mx: ["mx.exemple.test", "*.backup.exemple.test"], max_age: 86400 });
    LET $read = fn::mail_sts_policy_get({ domains: ["EXEMPLE.test", "autre.test"] }).data.policies;
    RETURN $stored.data == { stored: true, changed: true } AND $same.data == { stored: true, changed: false }
        AND array::len($read) == 1 AND $read[0].domain == "exemple.test" AND $read[0].txt_id == "20260101T00" AND $read[0].mode == "enforce"
        AND $read[0].mx == ["mx.exemple.test", "*.backup.exemple.test"] AND $read[0].max_age == 86400
        AND $read[0].expires_at > time::now() + 23h AND $read[0].expires_at <= time::now() + 1d
        AND fn::mail_sts_policy_store({ domain: "exemple.test", txt_id: "20260202T00", mode: "enforce", mx: ["mx.exemple.test", "*.backup.exemple.test"], max_age: 86400 }).data.changed;
};

-- test: échec de lecture avec une politique en cache : noté, compté, la politique reste appliquée ; lecture réussie suivante : échec effacé
-- en tant que: worker
{
    LET $failed = fn::mail_sts_policy_store({ domain: "exemple.test", error: "sts-policy-invalid" });
    fn::mail_sts_policy_store({ domain: "exemple.test", error: "sts-policy-fetch-error" });
    LET $row = (SELECT * FROM ONLY mail_sts_policy:⟨exemple.test⟩);
    LET $read = fn::mail_sts_policy_get({ domains: ["exemple.test"] }).data.policies;
    LET $again = fn::mail_sts_policy_store({ domain: "exemple.test", txt_id: "20260202T00", mode: "testing", mx: ["mx.exemple.test"], max_age: 86400 });
    RETURN $failed.data == { stored: false, changed: false } AND $row.failures == 2 AND $row.last_error.kind == "sts-policy-fetch-error"
        AND array::len($read) == 1 AND $read[0].txt_id == "20260202T00"
        AND $again.data == { stored: true, changed: true } AND (SELECT VALUE failures FROM ONLY mail_sts_policy:⟨exemple.test⟩) == 0
        AND (SELECT VALUE last_error FROM ONLY mail_sts_policy:⟨exemple.test⟩) IS NONE;
};

-- test: entrées refusées par lyxal_core et par les bornes de la politique
-- en tant que: worker
RETURN fn::mail_sts_policy_store({ domain: "exemple.test", txt_id: "id-avec-tiret", mode: "enforce", mx: ["mx.exemple.test"], max_age: 1 }).error.code == "MAIL_INVALID_PARAMETERS"
    AND fn::mail_sts_policy_store({ domain: "exemple.test", txt_id: "a", mode: "strict", mx: ["mx.exemple.test"], max_age: 1 }).error.code == "MAIL_INVALID_PARAMETERS"
    AND fn::mail_sts_policy_store({ domain: "exemple.test", txt_id: "a", mode: "enforce", mx: ["mx.exemple.test"], max_age: 31557601 }).error.code == "MAIL_INVALID_PARAMETERS"
    AND fn::mail_sts_policy_store({ domain: "exemple.test", txt_id: "a", mode: "enforce", mx: ["*.*.exemple.test"], max_age: 1 }).error.code == "MAIL_INVALID_PARAMETERS"
    AND fn::mail_sts_policy_store({ domain: "pas un domaine", txt_id: "a", mode: "enforce", mx: ["mx.exemple.test"], max_age: 1 }).error.code == "MAIL_INVALID_PARAMETERS"
    AND fn::mail_sts_policy_store({ domain: "exemple.test", error: "inconnu" }).error.code == "MAIL_INVALID_PARAMETERS"
    AND fn::mail_sts_policy_store({ domain: "exemple.test", txt_id: "a", mode: "enforce", mx: [], max_age: 1 }).error.details == { reason: "mx" }
    AND fn::mail_sts_policy_store({ domain: "exemple.test", txt_id: "a", mode: "enforce" }).error.details == { reason: "incomplete" }
    AND fn::mail_sts_policy_store({ domain: "exemple.test", txt_id: "a", error: "sts-policy-invalid" }).error.code == "MAIL_STS_POLICY_INVALID"
    AND fn::mail_sts_policy_get({ domains: [] }).error.code == "MAIL_INVALID_PARAMETERS"
    AND fn::mail_sts_policy_get({ domains: ["x y"] }).error.code == "MAIL_INVALID_PARAMETERS"
    AND fn::mail_sts_due({ limit: 0 }).error.code == "MAIL_INVALID_PARAMETERS";

-- préparation: politiques qui expirent bientôt, expirée récemment, expirée depuis plus de 7 jours, lointaine
{
    FOR $p IN [["bientot.test", time::now() + 2h], ["lointaine.test", time::now() + 30d], ["recente.test", time::now() - 1d], ["vieille.test", time::now() - 8d]] {
        CREATE type::record("mail_sts_policy", $p[0]) CONTENT { txt_id: "a", mode: "enforce", mx: ["mx.exemple.test"], max_age: 86400,
            fetched_at: time::now() - 1d, expires_at: $p[1] };
    };
};

-- test: tâche mail.sts_refresh : relire celles qui expirent dans les 24 heures, retirer celles expirées depuis plus de 7 jours ; une politique expirée n'est plus lue
-- en tant que: worker
{
    LET $due = fn::mail_sts_due({});
    LET $again = fn::mail_sts_due({ limit: 10 });
    RETURN $due.data == { refresh: ["bientot.test", "exemple.test"], expired: 1 } AND $again.data == { refresh: ["bientot.test", "exemple.test"], expired: 0 }
        AND !record::exists(mail_sts_policy:⟨vieille.test⟩) AND record::exists(mail_sts_policy:⟨recente.test⟩)
        AND fn::mail_sts_policy_get({ domains: ["recente.test", "lointaine.test"] }).data.policies.domain == ["lointaine.test"];
};

-- test: l'administrateur n'accède pas au cache des politiques
-- en tant que: admin
RETURN fn::mail_sts_policy_get({ domains: ["exemple.test"] }).error.code == "MAIL_PERMISSION_DENIED"
    AND fn::mail_sts_policy_store({ domain: "exemple.test", error: "sts-policy-fetch-error" }).error.code == "MAIL_PERMISSION_DENIED"
    AND fn::mail_sts_due({}).error.code == "MAIL_PERMISSION_DENIED"
    AND fn::mail_sts_policy_serve({ host: "mta-sts.alpha.test", mx: ["mx.lyxal.test"] }).error.code == "MAIL_PERMISSION_DENIED"
    AND array::len(SELECT * FROM mail_sts_policy) == 0;

-- test: écriture directe : un membre n'écrit pas dans le cache des politiques (écriture filtrée par les permissions)
-- en tant que: admin
RETURN array::len(CREATE mail_sts_policy:⟨force.test⟩ CONTENT { txt_id: "a", mode: "none", mx: [], max_age: 1, fetched_at: time::now(), expires_at: time::now() + 1d }) == 0
    AND (DELETE mail_sts_policy:⟨lointaine.test⟩ RETURN BEFORE) == [];

-- test: fonctions internes : texte canonique de la politique
RETURN fn::mail_sts_policy_text("enforce", 86400, ["MX.Lyxal.test"]) == "version: STSv1\r\nmode: enforce\r\nmx: mx.lyxal.test\r\nmax_age: 86400\r\n";

-- test: fonctions internes : couverture de mta-sts.<domaine> par un certificat (nom exact ou joker), aucune sans écoute [mta_sts]
RETURN fn::mail__dns_sts_covered("alpha.test", { mta_sts: { host: "mta.lyxal.test", certificates: ["mta-sts.alpha.test"] } })
    AND fn::mail__dns_sts_covered("alpha.test", { mta_sts: { host: "mta.lyxal.test", certificates: ["*.alpha.test"] } })
    AND !fn::mail__dns_sts_covered("beta.test", { mta_sts: { host: "mta.lyxal.test", certificates: ["mta-sts.alpha.test", "*.sous.beta.test"] } })
    AND !fn::mail__dns_sts_covered("alpha.test", {});
