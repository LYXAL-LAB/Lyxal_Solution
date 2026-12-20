-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- FONCTIONS : rapports DMARC et TLS reçus (inscription, consultation, purge)
-- MODULE    : lyxal_mail
-- ============================================================================
-- Sous-lot 7a (plan du lot 7, §6, §11.2). Un rapport reçu sur l'adresse de rapport d'un domaine
-- (fn::mail_recipient_resolve : kind report) est lu en Rust (lyxal_mail_proto::report, dans des
-- bornes) puis inscrit par la session système de l'hôte ou le compte de service :
-- fn::mail_report_open (idempotence, limite quotidienne du domaine), fn::mail_report_rows par lots
-- de 500 lignes au plus, fn::mail_report_close (sommes recalculées depuis les lignes, événement
-- mail.report.received). Une lecture interrompue laisse un rapport ouvert : rouvert au nouvel essai
-- (lignes réécrites sur les mêmes identifiants), sinon retiré par la purge après une heure.
-- Consultation : droit mail.report.read de l'organisation du domaine (question Q15). Contrôle des
-- paramètres par lyxal_core : fn::validation_fields_execute (fonctions appelées à chaque rapport
-- reçu), primitives appelées directement et fn::validation_checks_report pour les lots de lignes
-- (fn::mail_report_rows, fn::mail_report_row_check : éléments d'un lot du worker, décision du CTO
-- du 2026-12-07), fn::validation_object_execute (consultation, purge). Rien n'est jamais déduit
-- d'un rapport (aucune action automatique).
-- Rapports émis (sous-lots 7b, 7c) : comptes, travaux d'envoi et purge dans
-- functions/mail_report_send.surql ; la purge ci-dessous les appelle.

-- ----------------------------------------------------------------------------
-- fn::mail_report_key (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_report_key($domain: record<mail_domain>, $kind: string, $org_name: string, $report_id: string) -> string {
    RETURN fn::security_hash_string(<string> [<string> $domain, $kind, fn::sanitize_lowercase($org_name), $report_id], "blake3");
} COMMENT "Interne : clé d'idempotence d'un rapport reçu (BLAKE3 hexadécimal du domaine, de la sorte, du nom de l'émetteur en minuscules et de son identifiant de rapport)";

-- ----------------------------------------------------------------------------
-- fn::mail_report_limits (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_report_limits($tenant: option<record<auth_organization>>) -> object {
    LET $settings = fn::mail_settings_effective({ tenant: $tenant });
    RETURN { retention_days: $settings.report_retention_days, per_domain_per_day: $settings.reports_per_domain_per_day };
} COMMENT "Interne : bornes effectives des rapports reçus d'une organisation (NONE : installation) : { retention_days (installation, 180 par défaut), per_domain_per_day (organisation plafonnée par l'installation, 500 par défaut) }";

-- ----------------------------------------------------------------------------
-- fn::mail_report_refusal (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_report_refusal($domain: option<record<mail_domain>>, $locals: array<string>, $module_senders: array<string>) -> option<string> {
    IF array::any($locals, |$l| string::starts_with($l, "rp=")) { RETURN "MAIL_ADDRESS_RESERVED"; };
    IF array::len(array::distinct($locals)) != array::len($locals) OR array::any($locals, |$l| $l IN $module_senders) { RETURN "MAIL_REPORT_ADDRESS_CONFLICT"; };
    RETURN IF $domain IS NOT NONE AND array::len(SELECT VALUE id FROM mail_address WHERE domain = $domain AND local_part IN $locals LIMIT 1) > 0 { "MAIL_REPORT_ADDRESS_CONFLICT" } ELSE { NONE };
} COMMENT "Interne : refus des parties locales des adresses de rapport d'un domaine ($domain : NONE pour un domaine pas encore créé ; $locals : rapports DMARC et TLS ; $module_senders : expéditeurs des modules du domaine) : MAIL_ADDRESS_RESERVED (préfixe rp=), MAIL_REPORT_ADDRESS_CONFLICT (deux fois la même, expéditeur des modules, adresse ou alias inscrit) ; NONE sinon";

-- ----------------------------------------------------------------------------
-- fn::mail_report_auth_check, fn::mail_report_detail_check (internes)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_report_auth_check($method: string, $result: any) -> object {
    LET $checks = IF $method = "dkim" {
        {
            domain: fn::validation_optional_string($result.domain, 1, 255),
            selector: fn::validation_optional_string($result.selector, 1, 255),
            result: fn::validation_enum($result.result, ["none", "pass", "fail", "policy", "neutral", "temperror", "permerror"], true)
        }
    } ELSE {
        {
            domain: fn::validation_optional_string($result.domain, 1, 255),
            scope: fn::validation_enum($result.scope, ["helo", "mfrom", "unspecified"], true),
            result: fn::validation_enum($result.result, ["none", "neutral", "pass", "fail", "softfail", "temperror", "permerror"], true)
        }
    };
    RETURN fn::validation_checks_report($result, $checks);
} COMMENT "Interne : contrôle par les primitives de lyxal_core d'un résultat d'authentification d'une ligne de rapport DMARC reçu ($method : dkim { domain, selector, result } ou spf { domain, scope, result } ; domaine et sélecteur facultatifs, 255 caractères) ; clés inconnues refusées ; rapport de fn::validation_checks_report";

DEFINE FUNCTION OVERWRITE fn::mail_report_detail_check($detail: any) -> object {
    LET $missing = IF type::is_object($detail) { array::filter(["sending_ip", "receiving_ip"], |$f| $detail[$f] IS NONE) } ELSE { [] };
    LET $checks = {
        result_type: fn::validation_enum($detail.result_type, ["starttls-not-supported", "certificate-host-mismatch", "certificate-expired", "certificate-not-trusted", "validation-failure", "tlsa-invalid", "dnssec-invalid", "dane-required", "sts-policy-fetch-error", "sts-policy-invalid", "sts-webpki-invalid", "other"], true),
        receiving_mx: fn::validation_optional_string($detail.receiving_mx, 1, 255),
        count: fn::validation_integer($detail.count, 0, 2147483647)
    };
    LET $sending = IF "sending_ip" IN $missing { {} } ELSE { { sending_ip: fn::validation_ip($detail.sending_ip, NONE) } };
    LET $receiving = IF "receiving_ip" IN $missing { {} } ELSE { { receiving_ip: fn::validation_ip($detail.receiving_ip, NONE) } };
    LET $detail_value = IF array::is_empty($missing) { $detail } ELSE { object::remove($detail, $missing) };
    LET $all = object::extend(object::extend($checks, $sending), $receiving);
    RETURN fn::validation_checks_report($detail_value, $all);
} COMMENT "Interne : contrôle par les primitives de lyxal_core d'un détail d'échec d'une ligne de rapport TLS reçu ({ result_type, sending_ip, receiving_mx, receiving_ip, count } ; adresses facultatives) ; clés inconnues refusées ; rapport de fn::validation_checks_report";

-- ----------------------------------------------------------------------------
-- fn::mail_report_row_check (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_report_row_check($kind: string, $row: any) -> object {
    -- Élément d'un lot du worker : primitives du Core appelées directement, un appel par champ,
    -- rapport par fn::validation_checks_report (décision du CTO du 2026-12-07). Un champ facultatif
    -- absent (NONE : option vide rendue par Rust) est retiré de l'objet contrôlé ; un champ à valeur
    -- par défaut est contrôlé sur elle ; un contrôle enchaîné ne porte que sur la valeur admise par
    -- le précédent. Résultats rangés dans des variables avant le rapport : un appel de fonction
    -- écrit dans les arguments d'un autre coûte deux fois plus (mesuré, base 3.3.4)
    IF $kind = "dmarc" {
        LET $missing = IF type::is_object($row) AND $row.source_ip IS NONE { ["source_ip"] } ELSE { [] };
        LET $results = $row.auth;
        LET $dkim = fn::validation_array_length($results.dkim, 0, 5);
        LET $spf = fn::validation_array_length($results.spf, 0, 1);
        LET $methods = { dkim: IF $dkim.valid { array::map($dkim.value, |$x: any| fn::mail_report_auth_check("dkim", $x)) } ELSE { $dkim },
            spf: IF $spf.valid { array::map($spf.value, |$x: any| fn::mail_report_auth_check("spf", $x)) } ELSE { $spf } };
        LET $checks = {
            count: fn::validation_integer($row.count, 0, 2147483647),
            disposition: fn::validation_enum($row.disposition, ["none", "pass", "quarantine", "reject", "unspecified"], true),
            dkim: fn::validation_enum($row.dkim, ["pass", "fail", "unspecified"], true),
            spf: fn::validation_enum($row.spf, ["pass", "fail", "unspecified"], true),
            header_from: fn::validation_optional_string($row.header_from, 1, 255),
            envelope_from: fn::validation_optional_string($row.envelope_from, 1, 255),
            auth: fn::validation_checks_report($results, $methods)
        };
        LET $row_value = IF array::is_empty($missing) { $row } ELSE { object::remove($row, $missing) };
        LET $all = IF array::is_empty($missing) { object::extend($checks, { source_ip: fn::validation_ip($row.source_ip, NONE) }) } ELSE { $checks };
        RETURN fn::validation_checks_report($row_value, $all);
    };
    LET $mx_host = fn::validation_array_of_strings(IF $row.mx_host IS NONE { [] } ELSE { $row.mx_host }, true, 1, 255);
    LET $details = fn::validation_array_length(IF $row.details IS NONE { [] } ELSE { $row.details }, 0, 1000);
    LET $checks = {
        policy_type: fn::validation_enum($row.policy_type, ["tlsa", "sts", "no-policy-found", "other"], true),
        policy_domain: fn::validation_optional_string($row.policy_domain, 1, 255),
        mx_host: IF $mx_host.valid { fn::validation_array_length($mx_host.value, 0, 32) } ELSE { $mx_host },
        success: fn::validation_integer($row.success, 0, 2147483647),
        failure: fn::validation_integer($row.failure, 0, 2147483647),
        details: IF $details.valid { array::map($details.value, |$x: any| fn::mail_report_detail_check($x)) } ELSE { $details }
    };
    RETURN fn::validation_checks_report($row, $checks);
} COMMENT "Interne : contrôle d'une ligne de rapport par appels directs des primitives de lyxal_core et fn::validation_checks_report (élément d'un lot du worker, décision du CTO du 2026-12-07) ($kind : dmarc ou tls) : DMARC { source_ip (adresse IP), count, disposition (none, pass, quarantine, reject, unspecified), dkim et spf (pass, fail, unspecified), header_from, envelope_from (255 caractères), auth : { dkim : 5 au plus × { domain, selector, result }, spf : 1 au plus × { domain, scope, result } } (domaines et sélecteur facultatifs) } ; TLS { policy_type (tlsa, sts, no-policy-found, other), policy_domain, mx_host (32 au plus, [] par défaut), success, failure, details : 1 000 au plus × { result_type, sending_ip, receiving_mx, receiving_ip, count } ([] par défaut) } ; clés inconnues refusées. Rapport { valid, value, errors, warnings, by_field } de lyxal_core";

-- ----------------------------------------------------------------------------
-- fn::mail_report_open
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_report_open($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        domain: { checks: [|$v: any| fn::validation_record($v, "mail_domain")], required: true },
        kind: { checks: [|$v: any| fn::validation_enum($v, ["dmarc", "tls"], true)], required: true },
        reporter: { checks: [|$v: any| fn::validation_fields_execute($v, {
            org_name: { checks: [|$w: any| fn::validation_required_string($w, 1, 256)], required: true },
            contact: { checks: [|$w: any| fn::validation_optional_string($w, 1, 254)] },
            report_id: { checks: [|$w: any| fn::validation_required_string($w, 1, 256)], required: true }
        }, "reject")], required: true },
        period: { checks: [|$v: any| fn::validation_fields_execute($v, {
            begin: { checks: [|$w: any| fn::validation_datetime($w, NONE, NONE)], required: true },
            end: { checks: [|$w: any| fn::validation_datetime($w, NONE, NONE)], required: true }
        }, "reject")], required: true },
        policy: { checks: [|$v: any| fn::validation_fields_execute($v, {
            p: { checks: [|$w: any| fn::validation_enum($w, ["none", "quarantine", "reject"], true)] },
            sp: { checks: [|$w: any| fn::validation_enum($w, ["none", "quarantine", "reject"], true)] },
            pct: { checks: [|$w: any| fn::validation_integer($w, 0, 100)] },
            adkim: { checks: [|$w: any| fn::validation_enum($w, ["r", "s"], true)] },
            aspf: { checks: [|$w: any| fn::validation_enum($w, ["r", "s"], true)] }
        }, "reject")] },
        authenticated: { checks: [|$v: any| fn::validation_boolean($v)], required: true },
        rows_expected: { checks: [|$v: any| fn::validation_integer($v, 0, 100000)], required: true },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field });
    };
    LET $p = $report.value;
    IF !fn::mail_can({ action: "worker" }) { RETURN fn::error_result("MAIL_PERMISSION_DENIED", $p.language, {}); };
    LET $domain = (SELECT id, tenant, state FROM ONLY $p.domain);
    IF $domain == NONE { RETURN fn::error_result("MAIL_DOMAIN_NOT_FOUND", $p.language, { domain: <string> $p.domain }); };
    -- Période cohérente : fin après le début, d'une heure à sept jours (plan §6.2)
    IF $p.period.end <= $p.period.begin OR $p.period.end - $p.period.begin < 1h OR $p.period.end - $p.period.begin > 7d {
        RETURN fn::error_result("MAIL_REPORT_INVALID", $p.language, { reason: "period" });
    };
    IF $p.kind = "tls" AND $p.policy IS NOT NONE { RETURN fn::error_result("MAIL_REPORT_INVALID", $p.language, { reason: "policy" }); };
    -- Idempotence : rapport déjà clos, rien n'est écrit ; encore ouvert (lecture interrompue),
    -- repris (ses lignes sont réécrites sur les mêmes identifiants)
    LET $key = fn::mail_report_key($domain.id, $p.kind, $p.reporter.org_name, $p.reporter.report_id);
    LET $known = (SELECT id, state FROM ONLY mail_report WHERE report_key = $key LIMIT 1);
    IF $known IS NOT NONE { RETURN fn::result_ok({ report: $known.id, state: IF $known.state = "closed" { "duplicate" } ELSE { "open" } }); };
    -- Rapports du domaine reçus depuis le début du jour UTC, au plus la limite de l'organisation
    LET $today = (SELECT count() AS n FROM mail_report WHERE domain = $domain.id AND received_at >= time::floor(time::now(), 1d) GROUP ALL)[0].n ?? 0;
    IF $today >= fn::mail_report_limits($domain.tenant).per_domain_per_day { RETURN fn::result_ok({ report: NONE, state: "limited" }); };
    LET $created = (CREATE ONLY type::record("mail_report", string::concat("r", string::replace(<string> rand::uuid::v7(), "-", ""))) CONTENT {
        tenant: $domain.tenant, domain: $domain.id, kind: $p.kind, report_key: $key,
        reporter: { org_name: $p.reporter.org_name, contact: $p.reporter.contact, report_id: $p.reporter.report_id },
        period: { begin: $p.period.begin, end: $p.period.end }, policy: $p.policy,
        authenticated: $p.authenticated, rows_expected: $p.rows_expected
    });
    IF $created == NONE { RETURN fn::error_result("MAIL_WRITE_FORBIDDEN", $p.language, { table: "mail_report" }); };
    RETURN fn::result_ok({ report: $created.id, state: "open" });
} COMMENT "Ouvre un rapport reçu ({ domain, kind (dmarc, tls), reporter : { org_name (256), contact (254), report_id (256) }, period : { begin, end } (d'une heure à sept jours, sinon MAIL_REPORT_INVALID), policy (DMARC : { p, sp, pct, adkim, aspf } ; aucune pour TLS), authenticated (message authentifié par DMARC), rows_expected (0 à 100 000) }) : { report, state } ; state open (nouveau, ou repris après une lecture interrompue), duplicate (déjà clos : rien n'est écrit), limited (rapports du domaine pour le jour UTC atteints, reports_per_domain_per_day : report NONE, rien n'est écrit). MAIL_DOMAIN_NOT_FOUND. Droit : session système, compte de service";

-- ----------------------------------------------------------------------------
-- fn::mail_report_rows
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_report_rows($params: object) {
    -- Lot du worker (décision du CTO du 2026-12-07) : primitives du Core appelées directement et
    -- rapport par fn::validation_checks_report, pour les paramètres comme pour chaque ligne
    LET $objects = fn::validation_array_objects($params.rows, false);
    LET $checks = {
        report: fn::validation_record($params.report, "mail_report"),
        offset: fn::validation_integer($params.offset, 0, 99999),
        rows: IF $objects.valid { fn::validation_array_length($objects.value, 1, 500) } ELSE { $objects },
        language: fn::validation_language_code(IF $params.language IS NONE { "fr" } ELSE { $params.language }, false, NONE)
    };
    LET $report = fn::validation_checks_report($params, $checks);
    IF !$report.valid {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field });
    };
    LET $p = $report.value;
    IF !fn::mail_can({ action: "worker" }) { RETURN fn::error_result("MAIL_PERMISSION_DENIED", $p.language, {}); };
    -- Rapport lu une fois pour tout le lot (état, organisation, domaine, sorte, jour)
    LET $open = (SELECT id, tenant, domain, kind, day, state, rows, rows_expected FROM ONLY $p.report);
    IF $open == NONE OR $open.state != "open" { RETURN fn::error_result("MAIL_REPORT_NOT_FOUND", $p.language, { report: <string> $p.report }); };
    LET $count = array::len($p.rows);
    LET $offset = $p.offset;
    IF $offset + $count > $open.rows_expected OR $offset > $open.rows { RETURN fn::error_result("MAIL_REPORT_INVALID", $p.language, { reason: "rows" }); };
    -- Chaque ligne contrôlée par lyxal_core ; la première refusée est rendue avec son rang. Les
    -- fermetures ne lisent que des valeurs simples ou leur élément : lire le lot dans une fermeture
    -- le recopierait à chaque ligne
    LET $kind = $open.kind;
    LET $checked = array::map($p.rows, |$row| fn::mail_report_row_check($kind, $row));
    LET $bad = array::find_index($checked, |$c| !$c.valid);
    IF $bad IS NOT NONE { RETURN fn::error_result("MAIL_INVALID_PARAMETERS", $p.language, { fields: { rows: [{ rank: $offset + $bad, fields: $checked[$bad].by_field }] } }); };
    LET $base = <string> record::id($open.id);
    LET $common = { report: $open.id, tenant: $open.tenant, domain: $open.domain, kind: $kind, day: $open.day };
    LET $docs = array::map($checked, |$c, $i| {
        LET $row = $c.value;
        LET $placed = object::extend($common, {
            id: type::record("mail_report_row", string::concat($base, "_", <string> (1000000 + $offset + $i))), rank: $offset + $i
        });
        RETURN IF $kind = "dmarc" {
            object::extend($placed, {
                messages: $row.count, failures: IF $row.dkim != "pass" AND $row.spf != "pass" { $row.count } ELSE { 0 },
                source_ip: $row.source_ip, disposition: $row.disposition, dkim: $row.dkim, spf: $row.spf,
                header_from: $row.header_from, envelope_from: $row.envelope_from, auth: $row.auth
            })
        } ELSE {
            object::extend($placed, {
                messages: $row.success + $row.failure, failures: $row.failure,
                policy_type: $row.policy_type, policy_domain: $row.policy_domain, mx_host: $row.mx_host,
                success: $row.success, failure: $row.failure, details: $row.details
            })
        };
    });
    -- Lignes déjà écrites par une lecture interrompue : gardées (mêmes identifiants, même contenu)
    INSERT IGNORE INTO mail_report_row $docs;
    LET $written = (SELECT VALUE id FROM $docs.id);
    IF array::len($written) != $count { RETURN fn::error_result("MAIL_WRITE_FORBIDDEN", $p.language, { table: "mail_report_row" }); };
    LET $updated = (UPDATE ONLY $open.id SET rows = math::max([rows, $offset + $count]));
    IF $updated == NONE { RETURN fn::error_result("MAIL_WRITE_FORBIDDEN", $p.language, { table: "mail_report" }); };
    RETURN fn::result_ok({ added: $count });
} COMMENT "Écrit un lot de lignes d'un rapport ouvert ({ report, offset (rang de la première ligne, au plus le nombre déjà écrit), rows : 1 à 500 lignes contrôlées par fn::mail_report_row_check selon la sorte du rapport }) : { added } ; une ligne déjà écrite (lecture reprise) est gardée ; MAIL_REPORT_NOT_FOUND (rapport absent ou clos), MAIL_REPORT_INVALID (au-delà des lignes annoncées, ou trou), MAIL_INVALID_PARAMETERS (première ligne refusée : { rows : [{ rank, fields }] }). Droit : session système, compte de service";

-- ----------------------------------------------------------------------------
-- fn::mail_report_close
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_report_close($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        report: { checks: [|$v: any| fn::validation_record($v, "mail_report")], required: true },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field });
    };
    LET $p = $report.value;
    IF !fn::mail_can({ action: "worker" }) { RETURN fn::error_result("MAIL_PERMISSION_DENIED", $p.language, {}); };
    LET $open = (SELECT id, state, rows_expected FROM ONLY $p.report);
    IF $open == NONE OR $open.state != "open" { RETURN fn::error_result("MAIL_REPORT_NOT_FOUND", $p.language, { report: <string> $p.report }); };
    -- Sommes recalculées depuis les lignes (index report) : toutes les lignes annoncées sont écrites
    LET $sums = (SELECT count() AS rows, math::sum(messages) AS messages, math::sum(failures) AS failures FROM mail_report_row WHERE report = $open.id GROUP ALL)[0]
        ?? { rows: 0, messages: 0, failures: 0 };
    IF $sums.rows != $open.rows_expected { RETURN fn::error_result("MAIL_REPORT_INVALID", $p.language, { reason: "rows" }); };
    LET $closed = (UPDATE ONLY $open.id SET state = "closed", rows = $sums.rows, messages = $sums.messages, failures = $sums.failures, closed_at = time::now());
    IF $closed == NONE { RETURN fn::error_result("MAIL_WRITE_FORBIDDEN", $p.language, { table: "mail_report" }); };
    RETURN fn::result_ok({ report: $closed.id, messages: $closed.messages, failures: $closed.failures });
} COMMENT "Clôt un rapport ouvert ({ report }) quand toutes ses lignes annoncées sont écrites : messages et échecs sommés depuis les lignes ; publie mail.report.received (sans adresse IP, émetteur ni nom de domaine) ; { report, messages, failures } ; MAIL_REPORT_NOT_FOUND (absent ou déjà clos), MAIL_REPORT_INVALID (lignes manquantes). Droit : session système, compte de service";

-- ----------------------------------------------------------------------------
-- fn::mail_report_list
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_report_list($params: object) {
    LET $report = fn::validation_object_execute($params, {
        fields: {
            domain: { pipeline: [{ rule: "record", options: { expected_table: "mail_domain" } }], required: true },
            kind: { pipeline: [{ rule: "enum", options: { allowed: ["dmarc", "tls"], case_sensitive: true } }] },
            from: { pipeline: [{ rule: "datetime" }], required: true },
            to: { pipeline: [{ rule: "datetime" }], required: true },
            after: { pipeline: [{ rule: "record", options: { expected_table: "mail_report" } }] },
            limit: { pipeline: [{ rule: "integer", options: { min_value: 1, max_value: 200 } }], default: 50 },
            language: { pipeline: [{ rule: "language_code", options: { allow_alpha3: false } }], default: "fr" }
        },
        unknown_keys: "reject"
    }, 20);
    IF !$report.valid {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field });
    };
    LET $p = $report.value;
    LET $domain = (SELECT id, tenant FROM ONLY $p.domain);
    IF $domain == NONE { RETURN fn::error_result("MAIL_DOMAIN_NOT_FOUND", $p.language, { domain: <string> $p.domain }); };
    IF !fn::mail_can({ action: "report", tenant: $domain.tenant }) { RETURN fn::error_result("MAIL_PERMISSION_DENIED", $p.language, {}); };
    IF $p.to <= $p.from OR $p.to - $p.from > 400d { RETURN fn::error_result("MAIL_REPORT_RANGE_INVALID", $p.language, {}); };
    -- Rapports clos du domaine dont le jour du début est dans [from, to[, par identifiant (ordre de réception)
    LET $rows = (SELECT id AS report, kind, reporter, period, messages, failures, authenticated, received_at FROM mail_report
        WHERE domain = $domain.id AND day >= time::floor($p.from, 1d) AND day < $p.to AND state = "closed"
            AND ($p.kind IS NONE OR kind = $p.kind) AND ($p.after IS NONE OR id > $p.after)
        ORDER BY report LIMIT $p.limit + 1);
    LET $items = array::slice($rows, 0, $p.limit);
    RETURN fn::result_ok({ items: $items, next: IF array::len($rows) > $p.limit { array::last($items).report } ELSE { NONE } });
} COMMENT "Rapports clos d'un domaine ({ domain, kind (dmarc, tls), from, to (période de 400 jours au plus, sinon MAIL_REPORT_RANGE_INVALID), after (curseur : rapport), limit (50, 200 au plus) }) dont le jour du début est dans la période, par ordre de réception : { items : [{ report, kind, reporter, period, messages, failures, authenticated, received_at }], next }. Droit : mail.report.read de l'organisation du domaine";

-- ----------------------------------------------------------------------------
-- fn::mail_report_get
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_report_get($params: object) {
    LET $report = fn::validation_object_execute($params, {
        fields: {
            report: { pipeline: [{ rule: "record", options: { expected_table: "mail_report" } }], required: true },
            rows_after: { pipeline: [{ rule: "integer", options: { min_value: 0, max_value: 99999 } }] },
            rows_limit: { pipeline: [{ rule: "integer", options: { min_value: 1, max_value: 2000 } }], default: 500 },
            language: { pipeline: [{ rule: "language_code", options: { allow_alpha3: false } }], default: "fr" }
        },
        unknown_keys: "reject"
    }, 20);
    IF !$report.valid {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field });
    };
    LET $p = $report.value;
    -- Lecture filtrée par les permissions de la table : un rapport d'une autre organisation est introuvable
    LET $found = (SELECT id, tenant, domain, kind, state, reporter, period, policy, authenticated, messages, failures, rows, received_at, closed_at FROM ONLY $p.report);
    IF $found == NONE OR $found.state != "closed" { RETURN fn::error_result("MAIL_REPORT_NOT_FOUND", $p.language, { report: <string> $p.report }); };
    IF !fn::mail_can({ action: "report", tenant: $found.tenant }) { RETURN fn::error_result("MAIL_PERMISSION_DENIED", $p.language, {}); };
    LET $cursor = $p.rows_after ?? -1;
    LET $rows = (SELECT * OMIT report, tenant, domain, kind, day FROM mail_report_row WHERE report = $found.id AND rank > $cursor ORDER BY rank LIMIT $p.rows_limit + 1);
    LET $page = array::slice($rows, 0, $p.rows_limit);
    RETURN fn::result_ok({
        report: object::remove($found, ["policy", "state"]), policy: $found.policy, rows: $page,
        next: IF array::len($rows) > $p.rows_limit { array::last($page).rank } ELSE { NONE }
    });
} COMMENT "Rapport clos et ses lignes par rang ({ report, rows_after (curseur : rang), rows_limit (500, 2 000 au plus) }) : { report : { id, tenant, domain, kind, reporter, period, authenticated, messages, failures, rows, received_at, closed_at }, policy, rows : lignes (id, rank, messages, failures ; DMARC : source_ip, disposition, dkim, spf, header_from, envelope_from, auth ; TLS : policy_type, policy_domain, mx_host, success, failure, details), next } ; MAIL_REPORT_NOT_FOUND (absent, ouvert ou d'une autre organisation). Droit : mail.report.read de l'organisation du domaine";

-- ----------------------------------------------------------------------------
-- fn::mail_report_summary
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_report_summary($params: object) {
    LET $report = fn::validation_object_execute($params, {
        fields: {
            domain: { pipeline: [{ rule: "record", options: { expected_table: "mail_domain" } }], required: true },
            from: { pipeline: [{ rule: "datetime" }], required: true },
            to: { pipeline: [{ rule: "datetime" }], required: true },
            language: { pipeline: [{ rule: "language_code", options: { allow_alpha3: false } }], default: "fr" }
        },
        unknown_keys: "reject"
    }, 20);
    IF !$report.valid {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field });
    };
    LET $p = $report.value;
    LET $domain = (SELECT id, tenant FROM ONLY $p.domain);
    IF $domain == NONE { RETURN fn::error_result("MAIL_DOMAIN_NOT_FOUND", $p.language, { domain: <string> $p.domain }); };
    IF !fn::mail_can({ action: "report", tenant: $domain.tenant }) { RETURN fn::error_result("MAIL_PERMISSION_DENIED", $p.language, {}); };
    IF $p.to <= $p.from OR $p.to - $p.from > 90d { RETURN fn::error_result("MAIL_REPORT_RANGE_INVALID", $p.language, {}); };
    LET $from = time::floor($p.from, 1d);
    -- Jours : sommes des rapports clos (index domain, day)
    LET $reports = (SELECT day, kind, messages, failures FROM mail_report WHERE domain = $domain.id AND day >= $from AND day < $p.to AND state = "closed");
    LET $days = array::map(array::sort(array::distinct($reports.day)), |$day| {
        LET $mine = array::filter($reports, |$r| $r.day = $day);
        LET $dmarc = array::filter($mine, |$r| $r.kind = "dmarc");
        LET $tls = array::filter($mine, |$r| $r.kind = "tls");
        RETURN {
            day: $day, messages: math::sum($mine.messages),
            dmarc_pass: math::sum($dmarc.messages) - math::sum($dmarc.failures), dmarc_fail: math::sum($dmarc.failures),
            tls_success: math::sum($tls.messages) - math::sum($tls.failures), tls_failure: math::sum($tls.failures)
        };
    });
    -- Sources en échec DMARC : lignes en échec des rapports clos (index domain, day), regroupées par adresse IP
    LET $failing = (SELECT source_ip, math::sum(failures) AS messages, array::distinct(report) AS reports FROM mail_report_row
        WHERE domain = $domain.id AND day >= $from AND day < $p.to AND kind = "dmarc" AND failures > 0 AND source_ip IS NOT NONE AND report.state = "closed"
        GROUP BY source_ip ORDER BY messages DESC LIMIT 20);
    RETURN fn::result_ok({ days: $days, failing_sources: array::map($failing, |$f| { source_ip: $f.source_ip, messages: $f.messages, reports: array::len($f.reports) }) });
} COMMENT "Résumé des rapports d'un domaine ({ domain, from, to : 90 jours au plus, sinon MAIL_REPORT_RANGE_INVALID }) par jour UTC du début de leur période : { days : [{ day, messages, dmarc_pass, dmarc_fail, tls_success, tls_failure }] (rapports clos), failing_sources : 20 au plus × { source_ip, messages (en échec DMARC), reports (rapports distincts) } (rapports clos), par messages décroissants }. Droit : mail.report.read de l'organisation du domaine";

-- ----------------------------------------------------------------------------
-- fn::mail_report_purge
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_report_purge($params: object) {
    LET $report = fn::validation_object_execute($params, {
        fields: {
            limit: { pipeline: [{ rule: "integer", options: { min_value: 1, max_value: 10000 } }], default: 1000 },
            language: { pipeline: [{ rule: "language_code", options: { allow_alpha3: false } }], default: "fr" }
        },
        unknown_keys: "reject"
    }, 20);
    IF !$report.valid {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field });
    };
    LET $p = $report.value;
    IF !fn::mail_can({ action: "worker" }) { RETURN fn::error_result("MAIL_PERMISSION_DENIED", $p.language, {}); };
    -- Rapports clos échus (conservation de l'installation) et rapports restés ouverts plus d'une
    -- heure (lecture interrompue sans reprise), les plus anciens d'abord (index state, received_at)
    LET $retention = fn::mail_report_limits(NONE).retention_days;
    LET $expired = (SELECT id, state FROM mail_report WHERE state = "closed" AND received_at < time::now() - duration::from_days($retention) ORDER BY received_at LIMIT 100);
    LET $abandoned = (SELECT id, state FROM mail_report WHERE state = "open" AND received_at < time::now() - 1h ORDER BY received_at LIMIT 100);
    LET $targets = array::concat($expired, $abandoned);
    -- Rapports émis (sous-lots 7b, 7c) : comptes, lots et travaux d'envoi
    LET $emitted = fn::mail_report_emitted_purge($p.limit);
    IF $emitted.forbidden IS NOT NONE { RETURN fn::error_result("MAIL_WRITE_FORBIDDEN", $p.language, { table: $emitted.forbidden }); };
    IF array::len($targets) = 0 {
        RETURN fn::result_ok({ reports: 0, rows: 0, open_abandoned: 0, tallies: $emitted.tallies, batches: $emitted.batches, jobs: $emitted.jobs });
    };
    -- Lignes retirées par lots (limit au plus), puis les rapports vidés
    LET $rows = (SELECT VALUE id FROM mail_report_row WHERE report IN $targets.id LIMIT $p.limit);
    LET $rows_removed = IF array::len($rows) = 0 { [] } ELSE { (DELETE $rows RETURN BEFORE) };
    IF array::len($rows) > 0 AND array::len($rows_removed) = 0 { RETURN fn::error_result("MAIL_WRITE_FORBIDDEN", $p.language, { table: "mail_report_row" }); };
    LET $remaining = (SELECT VALUE report FROM mail_report_row WHERE report IN $targets.id);
    LET $empty = array::filter($targets, |$t| $t.id NOT IN $remaining);
    LET $removed = IF array::len($empty) = 0 { [] } ELSE { (DELETE $empty.id RETURN BEFORE) };
    IF array::len($empty) > 0 AND array::len($removed) = 0 { RETURN fn::error_result("MAIL_WRITE_FORBIDDEN", $p.language, { table: "mail_report" }); };
    RETURN fn::result_ok({
        reports: array::len($removed), rows: array::len($rows_removed),
        open_abandoned: array::len(array::filter($removed, |$r| $r.state = "open")),
        tallies: $emitted.tallies, batches: $emitted.batches, jobs: $emitted.jobs
    });
} COMMENT "Maintenance ({ limit : 1 000 }) : retire les rapports reçus clos au-delà de la conservation (report_retention_days de l'installation, 180 jours par défaut) et ceux restés ouverts plus d'une heure (lecture interrompue sans reprise), 100 au plus de chaque, avec leurs lignes (limit lignes au plus par appel ; un rapport n'est retiré qu'une fois vide) ; pour les rapports émis (sous-lots 7b, 7c ; fn::mail_report_emitted_purge), les comptes 7 jours après l'envoi de leur rapport (30 jours après leur jour au plus), les lots de comptes de plus de 2 jours et les travaux d'envoi clos depuis 30 jours (limit au plus de chaque) ; { reports, rows, open_abandoned, tallies, batches, jobs }. Droit : session système, compte de service";
