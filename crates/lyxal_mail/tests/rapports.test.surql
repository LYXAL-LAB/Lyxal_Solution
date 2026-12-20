-- lyxal-test: assertions
-- Rapports DMARC et TLS reçus (sous-lot 7a) : adresses de rapport des domaines et leur résolution,
-- inscription par le compte de service (ouverture, lignes par lots, clôture), idempotence et reprise
-- d'une lecture interrompue, limite quotidienne du domaine, contrôles des périodes et des lignes,
-- événement mail.report.received sans donnée personnelle, consultation (liste, rapport, résumé)
-- sous mail.report.read, isolation des organisations, écritures directes refusées, purge.
--
-- identité admin: { "id": "auth_session:admin", "pv": 1, "permissions": ["mail.domain.manage", "mail.mailbox.access", "mail.report.read", "auth.member.read", "auth.organization.settings.manage"] }
-- identité lectrice: { "id": "auth_session:lectrice", "pv": 1, "permissions": ["mail.report.read"] }
-- identité jean: { "id": "auth_session:jean", "pv": 1, "permissions": ["mail.mailbox.access"] }
-- identité autre: { "id": "auth_session:autre", "pv": 1, "permissions": ["mail.domain.manage", "mail.mailbox.access", "mail.report.read", "auth.member.read", "auth.organization.settings.manage"] }
-- identité worker: { "id": "auth_session:worker", "pv": 1, "permissions": ["mail.worker"] }

-- préparation: organisations alpha et beta, identités et sessions lyxal_auth, domaines vérifiés, table de passage
{
    CREATE auth_organization:alpha CONTENT { slug: "alpha", name: "Alpha BTP" };
    CREATE auth_organization:beta CONTENT { slug: "beta", name: "Beta Bois" };
    FOR $person IN [["admin", "alpha"], ["lectrice", "alpha"], ["jean", "alpha"], ["autre", "beta"]] {
        LET $identity = type::record("auth_identity", $person[0]);
        LET $organization = type::record("auth_organization", $person[1]);
        CREATE $identity CONTENT { schema: auth_identity_schema:default_v1, traits: { email: string::concat($person[0], "@lyxal.test") } };
        RELATE $identity->auth_member_of->$organization;
        CREATE type::record("auth_session", $person[0]) CONTENT { identity: $identity, organization: $organization, idle_expires_at: time::now() + 1h, expires_at: time::now() + 1d };
    };
    CREATE auth_identity:worker CONTENT { schema: auth_identity_schema:default_v1, traits: { email: "worker@lyxal.test" } };
    CREATE auth_session:worker CONTENT { identity: auth_identity:worker, idle_expires_at: time::now() + 1h, expires_at: time::now() + 1d };
    CREATE auth_organization_domain:alpha CONTENT { organization: auth_organization:alpha, domain: "alpha.test", state: "verified", challenge_hash: "af1349b9f5f9a1a6a0404dea36dcc9499bcb25c9adc112b7cc9a93cae41f3262" };
    CREATE auth_organization_domain:alpha2 CONTENT { organization: auth_organization:alpha, domain: "alpha2.test", state: "verified", challenge_hash: "af1349b9f5f9a1a6a0404dea36dcc9499bcb25c9adc112b7cc9a93cae41f3262" };
    CREATE auth_organization_domain:beta CONTENT { organization: auth_organization:beta, domain: "beta.test", state: "verified", challenge_hash: "af1349b9f5f9a1a6a0404dea36dcc9499bcb25c9adc112b7cc9a93cae41f3262" };
    DEFINE TABLE OVERWRITE passe SCHEMALESS PERMISSIONS FULL;
};

-- préparation: domaines alpha.test et beta.test, compte de jean ; aides d'essai
{
    LET $domain = fn::mail_domain_create({ auth_domain: "auth_organization_domain:alpha" }).data.id;
    LET $domain_beta = fn::mail_domain_create({ auth_domain: "auth_organization_domain:beta" }).data.id;
    LET $jean = fn::mail_account_create({ identity: "auth_identity:jean", domain: <string> $domain, local_part: "jean" }).data.account.id;
    CREATE passe:ids CONTENT { domain: <string> $domain, domain_beta: <string> $domain_beta, jean: <string> $jean, day: time::floor(time::now(), 1d) - 2d };
    DEFINE FUNCTION OVERWRITE fn::essai_id($name: string) -> any { RETURN (SELECT * FROM ONLY passe:ids)[$name]; };
    DEFINE FUNCTION OVERWRITE fn::essai_dmarc($domain: string, $id: string, $rows: int) -> object {
        LET $begin = fn::essai_id("day");
        RETURN {
            domain: $domain, kind: "dmarc", reporter: { org_name: "Exemple.Test", contact: "noreply@exemple.test", report_id: $id },
            period: { begin: $begin, end: $begin + 1d }, policy: { p: "none", sp: "none", pct: 100, adkim: "r", aspf: "r" },
            authenticated: true, rows_expected: $rows
        };
    };
    DEFINE FUNCTION OVERWRITE fn::essai_ligne($ip: string, $count: int, $dkim: string, $spf: string) -> object {
        RETURN {
            source_ip: $ip, count: $count, disposition: "none", dkim: $dkim, spf: $spf, header_from: "alpha.test", envelope_from: "alpha.test",
            auth: { dkim: [{ domain: "alpha.test", selector: "s1", result: $dkim }], spf: [{ domain: "alpha.test", scope: "mfrom", result: $spf }] }
        };
    };
};


-- test: fonctions internes : clé d'idempotence, bornes, refus des parties locales, contrôle des lignes
{
    LET $domain = type::record(fn::essai_id("domain"));
    LET $key = fn::mail_report_key($domain, "dmarc", "Exemple.Test", "r1");
    RETURN string::len($key) == 64 AND $key == fn::mail_report_key($domain, "dmarc", "exemple.test", "r1")
        AND $key != fn::mail_report_key($domain, "tls", "exemple.test", "r1")
        AND fn::mail_report_limits(NONE) == { retention_days: 180, per_domain_per_day: 500 }
        AND fn::mail_report_limits(auth_organization:alpha) == { retention_days: 180, per_domain_per_day: 500 }
        AND fn::mail_report_refusal(NONE, ["rp=x", "tls"], []) == "MAIL_ADDRESS_RESERVED"
        AND fn::mail_report_refusal(NONE, ["a", "a"], []) == "MAIL_REPORT_ADDRESS_CONFLICT"
        AND fn::mail_report_refusal(NONE, ["a", "b"], ["b"]) == "MAIL_REPORT_ADDRESS_CONFLICT"
        AND fn::mail_report_refusal($domain, ["jean", "b"], []) == "MAIL_REPORT_ADDRESS_CONFLICT"
        AND fn::mail_report_refusal($domain, ["dmarc-reports", "tls-reports"], []) IS NONE
        AND fn::mail_report_row_check("dmarc", fn::essai_ligne("192.0.2.1", 3, "pass", "fail")).valid
        AND !fn::mail_report_row_check("dmarc", object::extend(fn::essai_ligne("192.0.2.1", 3, "pass", "fail"), { inconnu: 1 })).valid
        AND !fn::mail_report_row_check("dmarc", fn::essai_ligne("pas-une-ip", 3, "pass", "fail")).valid
        AND fn::mail_report_row_check("tls", { policy_type: "sts", policy_domain: "alpha.test", mx_host: ["mx.alpha.test"], success: 4, failure: 1,
            details: [{ result_type: "certificate-expired", sending_ip: "192.0.2.9", receiving_mx: "mx.alpha.test", count: 1 }] }).valid
        AND !fn::mail_report_row_check("tls", { policy_type: "dane", success: 1, failure: 0 }).valid;
};

-- test: contrôle d'une ligne par les primitives de lyxal_core : champ en erreur nommé, champs facultatifs absents, valeurs par défaut
{
    LET $line = fn::essai_ligne("192.0.2.1", 3, "pass", "fail");
    LET $bare = object::extend(object::remove($line, ["source_ip", "header_from"]), { envelope_from: NONE });
    LET $tls = fn::mail_report_row_check("tls", { policy_type: "sts", success: 1, failure: 0, policy_domain: NONE });
    RETURN fn::mail_report_row_check("dmarc", object::extend($line, { count: -1 })).by_field == { count: ["CORE_VALIDATION_TOO_SMALL"] }
        AND fn::mail_report_row_check("dmarc", object::extend($line, { source_ip: "pas-une-ip", disposition: "peut-être" })).by_field
            == { source_ip: ["CORE_VALIDATION_FORMAT"], disposition: ["CORE_VALIDATION_NOT_ALLOWED"] }
        AND fn::mail_report_row_check("dmarc", object::extend($line, { source_ip: NULL })).by_field == { source_ip: ["CORE_VALIDATION_NULL"] }
        AND fn::mail_report_row_check("dmarc", object::extend($line, { auth: { dkim: [{ domain: "alpha.test", result: "bon" }], spf: [{ scope: "mfrom", result: "pass" }, { scope: "mfrom", result: "pass" }] } })).by_field
            == { "auth.dkim[0].result": ["CORE_VALIDATION_NOT_ALLOWED"], "auth.spf": ["CORE_VALIDATION_TOO_LONG"] }
        AND fn::mail_report_row_check("dmarc", object::extend($line, { auth: { dkim: [] } })).by_field == { "auth.spf": ["CORE_VALIDATION_REQUIRED"] }
        AND fn::mail_report_row_check("dmarc", $bare).value == object::remove($bare, "envelope_from")
        AND fn::mail_report_row_check("tls", { policy_type: "sts", success: 1, failure: 0, details: [{ result_type: "other", sending_ip: "x", count: 1 }] }).by_field
            == { "details[0].sending_ip": ["CORE_VALIDATION_FORMAT"] }
        AND fn::mail_report_row_check("tls", { policy_type: "sts", success: 1, failure: 0, mx_host: array::map(array::range(0, 33), |$i| "mx.alpha.test") }).by_field
            == { mx_host: ["CORE_VALIDATION_TOO_LONG"] }
        AND $tls.valid AND $tls.value == { policy_type: "sts", success: 1, failure: 0, mx_host: [], details: [] }
        AND fn::mail_report_auth_check("dkim", { domain: "alpha.test", selector: "s1", result: "pass" }).valid
        AND fn::mail_report_auth_check("spf", { domain: "alpha.test", scope: "sender", result: "pass" }).by_field == { scope: ["CORE_VALIDATION_NOT_ALLOWED"] }
        AND fn::mail_report_auth_check("spf", { scope: "mfrom", result: "pass", inconnu: 1 }).by_field == { inconnu: ["CORE_VALIDATION_NOT_ALLOWED"] }
        AND fn::mail_report_detail_check({ result_type: "other", receiving_ip: NONE, count: 2 }).value == { result_type: "other", count: 2 }
        AND fn::mail_report_detail_check({ result_type: "other", receiving_ip: "192.0.2.1", count: -2 }).by_field == { count: ["CORE_VALIDATION_TOO_SMALL"] };
};

-- test: les adresses de rapport du domaine sont résolues en rapports, casse ignorée
-- en tant que: worker
{
    LET $dmarc = fn::mail_recipient_resolve({ address: "DMARC-Reports@Alpha.Test" }).data;
    LET $tls = fn::mail_recipient_resolve({ address: "tls-reports@alpha.test" }).data;
    RETURN $dmarc == {
            kind: "report", report_kind: "dmarc", address: "dmarc-reports@alpha.test", domain: "alpha.test", domain_id: type::record(fn::essai_id("domain")),
            tenant: auth_organization:alpha, max_message_bytes: 52428800, accounts: [], forward_to: [], backscatter_protection: true
        }
        AND $tls.report_kind == "tls" AND $tls.address == "tls-reports@alpha.test"
        AND fn::mail_recipient_resolve({ address: "dmarc-reports+x@alpha.test" }).error.code == "MAIL_RECIPIENT_UNKNOWN";
};

-- test: une adresse ne prend pas une partie locale de rapport ; un domaine ne prend pas une adresse inscrite
-- en tant que: admin
{
    LET $domain = fn::essai_id("domain");
    RETURN fn::mail_address_create({ domain: $domain, local_part: "dmarc-reports", kind: "account", account: fn::essai_id("jean") }).error.code == "MAIL_REPORT_ADDRESS_CONFLICT"
        AND fn::mail_address_create({ domain: $domain, local_part: "TLS-Reports", kind: "account", account: fn::essai_id("jean") }).error.code == "MAIL_REPORT_ADDRESS_CONFLICT"
        AND fn::mail_domain_update({ domain: $domain, dmarc_report_local: "jean" }).error.code == "MAIL_REPORT_ADDRESS_CONFLICT"
        AND fn::mail_domain_update({ domain: $domain, tls_report_local: "dmarc-reports" }).error.code == "MAIL_REPORT_ADDRESS_CONFLICT"
        AND fn::mail_domain_update({ domain: $domain, dmarc_report_local: "rp=abc" }).error.code == "MAIL_ADDRESS_RESERVED"
        AND fn::mail_domain_update({ domain: $domain, module_senders: ["tls-reports"] }).error.code == "MAIL_REPORT_ADDRESS_CONFLICT"
        AND fn::mail_domain_create({ auth_domain: "auth_organization_domain:alpha2", dmarc_report_local: "rua", tls_report_local: "RUA" }).error.code == "MAIL_REPORT_ADDRESS_CONFLICT";
};

-- test: parties locales de rapport choisies à la création, modifiées ensuite, rangées en minuscules
-- en tant que: admin
{
    LET $created = fn::mail_domain_create({ auth_domain: "auth_organization_domain:alpha2", dmarc_report_local: "Rua", tls_report_local: "tls-rua" });
    UPDATE passe:ids SET domain2 = <string> $created.data.id;
    LET $updated = fn::mail_domain_update({ domain: <string> $created.data.id, dmarc_report_local: "rapports-dmarc" });
    RETURN $created.ok AND (SELECT dmarc_report_local, tls_report_local FROM ONLY $created.data.id) == { dmarc_report_local: "rapports-dmarc", tls_report_local: "tls-rua" }
        AND $updated.ok
        AND fn::mail_address_create({ domain: <string> $created.data.id, local_part: "rua", kind: "account", account: fn::essai_id("jean") }).ok;
};

-- test: le compte de service ouvre un rapport DMARC, écrit ses lignes, le clôt (échecs : ni DKIM ni SPF)
-- en tant que: worker
{
    LET $opened = fn::mail_report_open(fn::essai_dmarc(fn::essai_id("domain"), "r1", 3));
    LET $first = fn::mail_report_rows({ report: <string> $opened.data.report, offset: 0, rows: [fn::essai_ligne("192.0.2.1", 10, "pass", "pass"), fn::essai_ligne("192.0.2.2", 4, "fail", "fail")] });
    LET $second = fn::mail_report_rows({ report: <string> $opened.data.report, offset: 2, rows: [fn::essai_ligne("192.0.2.2", 2, "fail", "fail")] });
    LET $closed = fn::mail_report_close({ report: <string> $opened.data.report });
    UPDATE passe:ids SET r1 = <string> $opened.data.report;
    RETURN $opened.data.state == "open" AND $first.data == { added: 2 } AND $second.data == { added: 1 }
        AND $closed.data == { report: $opened.data.report, messages: 16, failures: 6 }
        AND (SELECT state, rows, day FROM ONLY $opened.data.report) == { state: "closed", rows: 3, day: fn::essai_id("day") };
};

-- test: événement mail.report.received : identifiants et compteurs seulement
{
    LET $payload = (SELECT VALUE payload FROM ONLY event_outbox WHERE event_type = "mail.report.received" LIMIT 1);
    RETURN object::keys($payload) == ["at", "authenticated", "domain", "failures", "kind", "messages", "report", "tenant"]
        AND $payload.{ domain, report, kind, messages, failures, authenticated, tenant } == {
            domain: fn::essai_id("domain"), report: fn::essai_id("r1"), kind: "dmarc", messages: 16, failures: 6, authenticated: true, tenant: "auth_organization:alpha"
        };
};

-- test: un rapport déjà clos n'est pas réinscrit ; un rapport clos ne reçoit plus de ligne
-- en tant que: worker
{
    LET $again = fn::mail_report_open(object::extend(fn::essai_dmarc(fn::essai_id("domain"), "r1", 3), { reporter: { org_name: "EXEMPLE.test", report_id: "r1" } }));
    RETURN $again.data == { report: type::record(fn::essai_id("r1")), state: "duplicate" }
        AND fn::mail_report_rows({ report: fn::essai_id("r1"), offset: 3, rows: [fn::essai_ligne("192.0.2.3", 1, "pass", "pass")] }).error.code == "MAIL_REPORT_NOT_FOUND"
        AND fn::mail_report_close({ report: fn::essai_id("r1") }).error.code == "MAIL_REPORT_NOT_FOUND";
};

-- test: lecture interrompue : rapport repris ouvert, lignes réécrites gardées ; trous, excès, lignes manquantes et ligne refusée
-- en tant que: worker
{
    LET $opened = fn::mail_report_open(fn::essai_dmarc(fn::essai_id("domain"), "r2", 2));
    fn::mail_report_rows({ report: <string> $opened.data.report, offset: 0, rows: [fn::essai_ligne("198.51.100.7", 5, "fail", "fail")] });
    LET $again = fn::mail_report_open(fn::essai_dmarc(fn::essai_id("domain"), "r2", 2));
    LET $rewritten = fn::mail_report_rows({ report: <string> $opened.data.report, offset: 0, rows: [fn::essai_ligne("198.51.100.7", 5, "fail", "fail")] });
    LET $missing = fn::mail_report_close({ report: <string> $opened.data.report });
    LET $gap = fn::mail_report_rows({ report: <string> $opened.data.report, offset: 2, rows: [fn::essai_ligne("198.51.100.8", 1, "pass", "pass")] });
    LET $excess = fn::mail_report_rows({ report: <string> $opened.data.report, offset: 1, rows: [fn::essai_ligne("198.51.100.8", 1, "pass", "pass"), fn::essai_ligne("198.51.100.9", 1, "pass", "pass")] });
    LET $bad = fn::mail_report_rows({ report: <string> $opened.data.report, offset: 1, rows: [object::extend(fn::essai_ligne("198.51.100.8", 1, "pass", "pass"), { dkim: "peut-être" })] });
    LET $last = fn::mail_report_rows({ report: <string> $opened.data.report, offset: 1, rows: [fn::essai_ligne("198.51.100.8", 1, "pass", "fail")] });
    LET $closed = fn::mail_report_close({ report: <string> $opened.data.report });
    UPDATE passe:ids SET r2 = <string> $opened.data.report;
    RETURN $again.data == { report: $opened.data.report, state: "open" } AND $rewritten.ok
        AND $missing.error.{ code, reason: details.reason } == { code: "MAIL_REPORT_INVALID", reason: "rows" }
        AND $gap.error.code == "MAIL_REPORT_INVALID" AND $excess.error.code == "MAIL_REPORT_INVALID"
        AND $bad.error.code == "MAIL_INVALID_PARAMETERS" AND $bad.error.details.fields.rows == [{ rank: 1, fields: { dkim: ["CORE_VALIDATION_NOT_ALLOWED"] } }]
        AND $last.ok AND $closed.data.{ messages, failures } == { messages: 6, failures: 5 }
        AND array::len(SELECT * FROM mail_report_row WHERE report = $opened.data.report) == 2;
};

-- test: rapport TLS : sessions réussies et en échec, aucune politique DMARC
-- en tant que: worker
{
    LET $begin = fn::essai_id("day");
    LET $params = { domain: fn::essai_id("domain"), kind: "tls", reporter: { org_name: "Exemple", report_id: "t1" }, period: { begin: $begin, end: $begin + 1d }, authenticated: false, rows_expected: 1 };
    LET $refused = fn::mail_report_open(object::extend($params, { policy: { p: "none" } }));
    LET $opened = fn::mail_report_open($params);
    fn::mail_report_rows({ report: <string> $opened.data.report, offset: 0, rows: [{ policy_type: "sts", policy_domain: "alpha.test", mx_host: ["mx.alpha.test"], success: 40, failure: 2,
        details: [{ result_type: "certificate-expired", sending_ip: "203.0.113.5", receiving_mx: "mx.alpha.test", count: 2 }] }] });
    LET $closed = fn::mail_report_close({ report: <string> $opened.data.report });
    UPDATE passe:ids SET t1 = <string> $opened.data.report;
    RETURN $refused.error.{ code, reason: details.reason } == { code: "MAIL_REPORT_INVALID", reason: "policy" }
        AND $closed.data.{ messages, failures } == { messages: 42, failures: 2 };
};

-- test: périodes refusées, domaine absent, paramètres invalides
-- en tant que: worker
{
    LET $base = fn::essai_dmarc(fn::essai_id("domain"), "r9", 0);
    LET $begin = fn::essai_id("day");
    RETURN [{ begin: $begin, end: $begin + 30m }, { begin: $begin, end: $begin + 8d }, { begin: $begin, end: $begin - 1d }].all(|$period|
            fn::mail_report_open(object::extend($base, { period: $period })).error.{ code, reason: details.reason } == { code: "MAIL_REPORT_INVALID", reason: "period" })
        AND fn::mail_report_open(object::extend($base, { domain: "mail_domain:absent" })).error.code == "MAIL_DOMAIN_NOT_FOUND"
        AND fn::mail_report_open(object::extend($base, { kind: "arf" })).error.code == "MAIL_INVALID_PARAMETERS"
        AND fn::mail_report_open(object::extend($base, { rows_expected: 100001 })).error.code == "MAIL_INVALID_PARAMETERS"
        AND fn::mail_report_rows({ report: fn::essai_id("r1"), offset: 0, rows: [] }).error.details.fields == { rows: ["CORE_VALIDATION_TOO_SHORT"] }
        AND fn::mail_report_rows({ report: fn::essai_id("r1"), offset: 0, rows: ["x"] }).error.details.fields.rows IS NOT NONE
        AND fn::mail_report_rows({ report: fn::essai_id("r1"), offset: -1, rows: [{ count: 1 }], autre: 1 }).error.details.fields
            == { offset: ["CORE_VALIDATION_TOO_SMALL"], autre: ["CORE_VALIDATION_NOT_ALLOWED"] }
        AND fn::mail_report_close({ report: "mail_report:absent" }).error.code == "MAIL_REPORT_NOT_FOUND";
};

-- test: limite quotidienne du domaine (réglage de l'organisation) : rien n'est écrit au-delà
{
    fn::mail_settings_set({ tenant: "auth_organization:alpha", reports_per_domain_per_day: 3 });
    LET $limited = fn::mail_report_open(fn::essai_dmarc(fn::essai_id("domain"), "r3", 0));
    LET $other = fn::mail_report_open(fn::essai_dmarc(fn::essai_id("domain2"), "r3", 0));
    UPDATE passe:ids SET r3 = <string> $other.data.report;
    fn::mail_settings_set({ tenant: "auth_organization:alpha", clear: ["reports_per_domain_per_day"] });
    LET $duplicate = fn::mail_report_open(fn::essai_dmarc(fn::essai_id("domain"), "r1", 3));
    RETURN $limited.data == { report: NONE, state: "limited" } AND $other.data.state == "open"
        AND $duplicate.data.state == "duplicate"
        AND array::len(SELECT * FROM event_outbox WHERE event_type = "mail.report.received") == 3
        AND array::len(SELECT * FROM mail_report WHERE domain = type::record(fn::essai_id("domain"))) == 3;
};

-- test: un rapport interrompu (ouvert, lignes en partie écrites) n'est pas compté dans les sources en échec
{
    LET $opened = fn::mail_report_open(fn::essai_dmarc(fn::essai_id("domain"), "r6", 2));
    LET $rows = fn::mail_report_rows({ report: <string> $opened.data.report, offset: 0, rows: [fn::essai_ligne("203.0.113.9", 7, "fail", "fail")] });
    RETURN $opened.data.state == "open" AND $rows.ok;
};

-- test: l'administrateur liste les rapports clos par curseur, lit un rapport et ses lignes, résume les jours
-- en tant que: admin
{
    LET $domain = fn::essai_id("domain");
    LET $from = fn::essai_id("day");
    LET $first = fn::mail_report_list({ domain: $domain, from: $from, to: $from + 1d, limit: 2 }).data;
    LET $rest = fn::mail_report_list({ domain: $domain, from: $from, to: $from + 1d, limit: 2, after: <string> $first.next }).data;
    LET $tls = fn::mail_report_list({ domain: $domain, kind: "tls", from: $from, to: $from + 1d }).data;
    LET $read = fn::mail_report_get({ report: fn::essai_id("r1"), rows_limit: 2 }).data;
    LET $page = fn::mail_report_get({ report: fn::essai_id("r1"), rows_after: $read.next }).data;
    LET $summary = fn::mail_report_summary({ domain: $domain, from: $from - 1d, to: $from + 2d }).data;
    RETURN array::len($first.items) == 2 AND array::len($rest.items) == 1 AND $rest.next IS NONE
        AND array::sort(array::concat($first.items.report, $rest.items.report)) == array::sort([type::record(fn::essai_id("r1")), type::record(fn::essai_id("r2")), type::record(fn::essai_id("t1"))])
        AND $tls.items.report == [type::record(fn::essai_id("t1"))]
        AND $read.report.{ kind, messages, failures, rows } == { kind: "dmarc", messages: 16, failures: 6, rows: 3 }
        AND $read.policy.p == "none" AND $read.rows.rank == [0, 1] AND $read.next == 1 AND $page.rows.rank == [2] AND $page.next IS NONE
        AND $read.rows[0].{ rank, source_ip, messages, failures, auth } == { rank: 0, source_ip: "192.0.2.1", messages: 10, failures: 0, auth: { dkim: [{ domain: "alpha.test", selector: "s1", result: "pass" }], spf: [{ domain: "alpha.test", scope: "mfrom", result: "pass" }] } }
        AND $summary.days == [{ day: $from, messages: 64, dmarc_pass: 11, dmarc_fail: 11, tls_success: 40, tls_failure: 2 }]
        AND $summary.failing_sources == [{ source_ip: "192.0.2.2", messages: 6, reports: 1 }, { source_ip: "198.51.100.7", messages: 5, reports: 1 }]
        AND fn::mail_report_list({ domain: $domain, from: $from, to: $from }).error.code == "MAIL_REPORT_RANGE_INVALID"
        AND fn::mail_report_list({ domain: $domain, from: $from, to: $from + 401d }).error.code == "MAIL_REPORT_RANGE_INVALID"
        AND fn::mail_report_summary({ domain: $domain, from: $from, to: $from + 91d }).error.code == "MAIL_REPORT_RANGE_INVALID"
        AND fn::mail_report_list({ domain: $domain, from: $from }).error.code == "MAIL_INVALID_PARAMETERS";
};

-- test: un rapport encore ouvert n'est pas consultable ; l'administrateur n'inscrit pas de rapport
-- en tant que: admin
{
    LET $open = (SELECT VALUE id FROM ONLY mail_report WHERE state = "open" LIMIT 1);
    RETURN fn::mail_report_get({ report: <string> $open }).error.code == "MAIL_REPORT_NOT_FOUND"
        AND fn::mail_report_open(fn::essai_dmarc(fn::essai_id("domain"), "r4", 0)).error.code == "MAIL_PERMISSION_DENIED"
        AND fn::mail_report_purge({}).error.code == "MAIL_PERMISSION_DENIED"
        AND array::len(CREATE mail_report CONTENT { tenant: auth_organization:alpha, domain: type::record(fn::essai_id("domain")), kind: "tls", report_key: crypto::blake3("x"),
            reporter: { org_name: "x", report_id: "x" }, period: { begin: fn::essai_id("day"), end: fn::essai_id("day") + 1d }, authenticated: false, rows_expected: 0 }) == 0
        AND (DELETE type::record(fn::essai_id("r1")) RETURN BEFORE) == [];
};

-- test: une lectrice (mail.report.read seulement) voit les domaines et les rapports de son organisation, n'inscrit rien
-- en tant que: lectrice
RETURN fn::mail_report_list({ domain: fn::essai_id("domain"), from: fn::essai_id("day"), to: fn::essai_id("day") + 1d }).data.items.len() == 3
    AND fn::mail_report_get({ report: fn::essai_id("t1") }).data.report.kind == "tls"
    AND fn::mail_report_summary({ domain: fn::essai_id("domain"), from: fn::essai_id("day"), to: fn::essai_id("day") + 1d }).ok
    AND (SELECT VALUE name FROM mail_domain ORDER BY name) == ["alpha.test", "alpha2.test"]
    AND fn::mail_domain_update({ domain: fn::essai_id("domain"), dmarc_report_local: "x" }).error.code IN ["MAIL_PERMISSION_DENIED", "MAIL_DOMAIN_NOT_FOUND"]
    AND fn::mail_report_open(fn::essai_dmarc(fn::essai_id("domain"), "r5", 0)).error.code == "MAIL_PERMISSION_DENIED";

-- test: un membre sans mail.report.read ne lit ni rapport ni ligne
-- en tant que: jean
RETURN fn::mail_report_list({ domain: fn::essai_id("domain"), from: fn::essai_id("day"), to: fn::essai_id("day") + 1d }).error.code == "MAIL_DOMAIN_NOT_FOUND"
    AND fn::mail_report_summary({ domain: fn::essai_id("domain"), from: fn::essai_id("day"), to: fn::essai_id("day") + 1d }).error.code == "MAIL_DOMAIN_NOT_FOUND"
    AND fn::mail_report_get({ report: fn::essai_id("r1") }).error.code == "MAIL_REPORT_NOT_FOUND"
    AND array::len(SELECT * FROM mail_report) == 0 AND array::len(SELECT * FROM mail_report_row) == 0;

-- test: une autre organisation ne voit pas les rapports d'alpha
-- en tant que: autre
RETURN fn::mail_report_list({ domain: fn::essai_id("domain"), from: fn::essai_id("day"), to: fn::essai_id("day") + 1d }).error.code IN ["MAIL_DOMAIN_NOT_FOUND", "MAIL_PERMISSION_DENIED"]
    AND fn::mail_report_get({ report: fn::essai_id("r1") }).error.code == "MAIL_REPORT_NOT_FOUND"
    AND array::len(SELECT * FROM mail_report) == 0
    AND fn::mail_report_list({ domain: fn::essai_id("domain_beta"), from: fn::essai_id("day"), to: fn::essai_id("day") + 1d }).data == { items: [], next: NONE };

-- test: écriture directe : un rapport clos n'est jamais modifié
-- attendu-erreur: MAIL_WRITE_FORBIDDEN
UPDATE type::record(fn::essai_id("r1")) SET messages = 0, failures = 0;

-- test: écriture directe : une ligne n'est écrite qu'à un rang annoncé par son rapport
-- attendu-erreur: MAIL_WRITE_FORBIDDEN
CREATE mail_report_row CONTENT { report: type::record(fn::essai_id("r3")), tenant: auth_organization:alpha, domain: type::record(fn::essai_id("domain2")), kind: "dmarc",
    day: fn::essai_id("day"), rank: 0, messages: 1, failures: 0, source_ip: "192.0.2.1", disposition: "none", dkim: "pass", spf: "pass", auth: { dkim: [], spf: [] } };

-- test: écriture directe : un rapport ne s'ouvre pas clos ni compté
-- attendu-erreur: MAIL_WRITE_FORBIDDEN
CREATE mail_report CONTENT { tenant: auth_organization:alpha, domain: type::record(fn::essai_id("domain")), kind: "tls", report_key: crypto::blake3("direct"), state: "closed",
    reporter: { org_name: "x", report_id: "x" }, period: { begin: fn::essai_id("day"), end: fn::essai_id("day") + 1d }, authenticated: false, rows_expected: 0 };

-- test: écriture directe : un rapport ne s'ouvre pas sous une autre organisation que celle du domaine
-- attendu-erreur: MAIL_WRITE_FORBIDDEN
CREATE mail_report CONTENT { tenant: auth_organization:beta, domain: type::record(fn::essai_id("domain")), kind: "tls", report_key: crypto::blake3("direct2"),
    reporter: { org_name: "x", report_id: "x" }, period: { begin: fn::essai_id("day"), end: fn::essai_id("day") + 1d }, authenticated: false, rows_expected: 0 };

-- test: écriture directe : une ligne s'écrit dans un rapport ouvert seulement
-- attendu-erreur: MAIL_WRITE_FORBIDDEN
CREATE mail_report_row CONTENT { report: type::record(fn::essai_id("r1")), tenant: auth_organization:alpha, domain: type::record(fn::essai_id("domain")), kind: "dmarc",
    day: fn::essai_id("day"), rank: 3, messages: 1, failures: 0, source_ip: "192.0.2.1", disposition: "none", dkim: "pass", spf: "pass", auth: { dkim: [], spf: [] } };

-- préparation: rapport clos échu (200 jours) et rapport ouvert abandonné (2 heures), avec leurs lignes
{
    LET $domain = type::record(fn::essai_id("domain"));
    LET $day = fn::essai_id("day");
    FOR $old IN [["vieux", time::now() - 200d], ["abandon", time::now() - 2h]] {
        LET $id = type::record("mail_report", $old[0]);
        CREATE $id CONTENT { tenant: auth_organization:alpha, domain: $domain, kind: "dmarc", report_key: crypto::blake3($old[0]), reporter: { org_name: "x", report_id: $old[0] },
            period: { begin: $day, end: $day + 1d }, authenticated: true, rows_expected: 1, received_at: $old[1] };
        CREATE type::record("mail_report_row", string::concat($old[0], "_1000000")) CONTENT { report: $id, tenant: auth_organization:alpha, domain: $domain, kind: "dmarc",
            day: $day, rank: 0, messages: 1, failures: 1, source_ip: "192.0.2.50", disposition: "none", dkim: "fail", spf: "fail", auth: { dkim: [], spf: [] } };
    };
    UPDATE mail_report:vieux SET state = "closed", rows = 1, messages = 1, failures = 1, closed_at = time::now() - 199d;
};

-- test: purge : rapports échus et abandonnés retirés avec leurs lignes, les autres gardés
-- en tant que: worker
{
    LET $purged = fn::mail_report_purge({}).data;
    LET $again = fn::mail_report_purge({ limit: 10 }).data;
    RETURN $purged == { reports: 2, rows: 2, open_abandoned: 1, tallies: 0, batches: 0, jobs: 0 } AND $again == { reports: 0, rows: 0, open_abandoned: 0, tallies: 0, batches: 0, jobs: 0 }
        AND !record::exists(mail_report:vieux) AND !record::exists(mail_report:abandon)
        AND record::exists(type::record(fn::essai_id("r1"))) AND array::len(SELECT * FROM mail_report_row WHERE report = type::record(fn::essai_id("r1"))) == 3
        AND fn::mail_report_purge({ limit: 0 }).error.code == "MAIL_INVALID_PARAMETERS";
};

-- test: suppression d'un domaine : ses rapports et leurs lignes suivent
{
    LET $domain = type::record(fn::essai_id("domain2"));
    DELETE mail_address WHERE domain = $domain;
    DELETE $domain;
    RETURN array::len(SELECT * FROM mail_report WHERE domain = $domain) == 0 AND array::len(SELECT * FROM mail_report_row WHERE domain = $domain) == 0;
};
