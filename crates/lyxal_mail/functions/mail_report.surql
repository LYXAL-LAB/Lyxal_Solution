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
-- reçu, et pour chaque ligne par fn::mail_report_row_check), fn::validation_object_execute
-- (consultation, purge). Rien n'est jamais déduit d'un rapport (aucune action automatique).
-- Sous-lot 7b (§7.2, §7.3) : comptes des rapports à émettre, tenus en mémoire de chaque nœud et
-- ajoutés une fois par minute par fn::mail_report_tally_flush (lot de 500 au plus, identifiant de
-- lot inscrit dans la même transaction : un lot rejoué n'est pas compté deux fois) ; comptes et
-- lots retirés par la purge.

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
-- fn::mail_report_row_check (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_report_row_check($kind: string, $row: any) -> object {
    IF $kind = "dmarc" {
        RETURN fn::validation_fields_execute($row, {
            source_ip: { checks: [|$v: any| fn::validation_ip($v, NONE)] },
            count: { checks: [|$v: any| fn::validation_integer($v, 0, 2147483647)], required: true },
            disposition: { checks: [|$v: any| fn::validation_enum($v, ["none", "pass", "quarantine", "reject", "unspecified"], true)], required: true },
            dkim: { checks: [|$v: any| fn::validation_enum($v, ["pass", "fail", "unspecified"], true)], required: true },
            spf: { checks: [|$v: any| fn::validation_enum($v, ["pass", "fail", "unspecified"], true)], required: true },
            header_from: { checks: [|$v: any| fn::validation_optional_string($v, 1, 255)] },
            envelope_from: { checks: [|$v: any| fn::validation_optional_string($v, 1, 255)] },
            auth: { checks: [|$v: any| fn::validation_fields_execute($v, {
                dkim: { checks: [
                    |$w: any| fn::validation_array_length($w, 0, 5),
                    |$w: any| array::map($w, |$x: any| fn::validation_fields_execute($x, {
                        domain: { checks: [|$y: any| fn::validation_optional_string($y, 1, 255)] },
                        selector: { checks: [|$y: any| fn::validation_optional_string($y, 1, 255)] },
                        result: { checks: [|$y: any| fn::validation_enum($y, ["none", "pass", "fail", "policy", "neutral", "temperror", "permerror"], true)], required: true }
                    }, "reject"))
                ], required: true },
                spf: { checks: [
                    |$w: any| fn::validation_array_length($w, 0, 1),
                    |$w: any| array::map($w, |$x: any| fn::validation_fields_execute($x, {
                        domain: { checks: [|$y: any| fn::validation_optional_string($y, 1, 255)] },
                        scope: { checks: [|$y: any| fn::validation_enum($y, ["helo", "mfrom", "unspecified"], true)], required: true },
                        result: { checks: [|$y: any| fn::validation_enum($y, ["none", "neutral", "pass", "fail", "softfail", "temperror", "permerror"], true)], required: true }
                    }, "reject"))
                ], required: true }
            }, "reject")], required: true }
        }, "reject");
    };
    RETURN fn::validation_fields_execute($row, {
        policy_type: { checks: [|$v: any| fn::validation_enum($v, ["tlsa", "sts", "no-policy-found", "other"], true)], required: true },
        policy_domain: { checks: [|$v: any| fn::validation_optional_string($v, 1, 255)] },
        mx_host: { checks: [|$v: any| fn::validation_array_of_strings($v, true, 1, 255), |$v: any| fn::validation_array_length($v, 0, 32)], default: [] },
        success: { checks: [|$v: any| fn::validation_integer($v, 0, 2147483647)], required: true },
        failure: { checks: [|$v: any| fn::validation_integer($v, 0, 2147483647)], required: true },
        details: { checks: [
            |$v: any| fn::validation_array_length($v, 0, 1000),
            |$v: any| array::map($v, |$x: any| fn::validation_fields_execute($x, {
                result_type: { checks: [|$y: any| fn::validation_enum($y, ["starttls-not-supported", "certificate-host-mismatch", "certificate-expired", "certificate-not-trusted", "validation-failure", "tlsa-invalid", "dnssec-invalid", "dane-required", "sts-policy-fetch-error", "sts-policy-invalid", "sts-webpki-invalid", "other"], true)], required: true },
                sending_ip: { checks: [|$y: any| fn::validation_ip($y, NONE)] },
                receiving_mx: { checks: [|$y: any| fn::validation_optional_string($y, 1, 255)] },
                receiving_ip: { checks: [|$y: any| fn::validation_ip($y, NONE)] },
                count: { checks: [|$y: any| fn::validation_integer($y, 0, 2147483647)], required: true }
            }, "reject"))
        ], default: [] }
    }, "reject");
} COMMENT "Interne : rapport de lyxal_core sur une ligne de rapport ($kind : dmarc ou tls) : DMARC { source_ip (adresse IP), count, disposition (none, pass, quarantine, reject, unspecified), dkim et spf (pass, fail, unspecified), header_from, envelope_from (255 caractères), auth : { dkim : 5 au plus × { domain, selector, result }, spf : 1 au plus × { domain, scope, result } } (domaines et sélecteur facultatifs) } ; TLS { policy_type (tlsa, sts, no-policy-found, other), policy_domain, mx_host (32 au plus), success, failure, details : 1 000 au plus × { result_type, sending_ip, receiving_mx, receiving_ip, count } } ; clés inconnues refusées";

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
    LET $report = fn::validation_fields_execute($params, {
        report: { checks: [|$v: any| fn::validation_record($v, "mail_report")], required: true },
        offset: { checks: [|$v: any| fn::validation_integer($v, 0, 99999)], required: true },
        rows: { checks: [|$v: any| fn::validation_array_objects($v, false), |$v: any| fn::validation_array_length($v, 1, 500)], required: true },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field });
    };
    LET $p = $report.value;
    IF !fn::mail_can({ action: "worker" }) { RETURN fn::error_result("MAIL_PERMISSION_DENIED", $p.language, {}); };
    LET $open = (SELECT id, tenant, domain, kind, day, state, rows, rows_expected FROM ONLY $p.report);
    IF $open == NONE OR $open.state != "open" { RETURN fn::error_result("MAIL_REPORT_NOT_FOUND", $p.language, { report: <string> $p.report }); };
    LET $count = array::len($p.rows);
    IF $p.offset + $count > $open.rows_expected OR $p.offset > $open.rows { RETURN fn::error_result("MAIL_REPORT_INVALID", $p.language, { reason: "rows" }); };
    -- Chaque ligne contrôlée par lyxal_core ; la première refusée est rendue avec son rang
    LET $checked = array::map($p.rows, |$row| fn::mail_report_row_check($open.kind, $row));
    LET $bad = array::find_index($checked, |$c| !$c.valid);
    IF $bad IS NOT NONE { RETURN fn::error_result("MAIL_INVALID_PARAMETERS", $p.language, { fields: { rows: [{ rank: $p.offset + $bad, fields: $checked[$bad].by_field }] } }); };
    LET $base = <string> record::id($open.id);
    LET $docs = array::map(array::range(0, $count), |$i| {
        LET $row = $checked[$i].value;
        LET $common = {
            id: type::record("mail_report_row", string::concat($base, "_", <string> (1000000 + $p.offset + $i))),
            report: $open.id, tenant: $open.tenant, domain: $open.domain, kind: $open.kind, day: $open.day, rank: $p.offset + $i
        };
        RETURN IF $open.kind = "dmarc" {
            object::extend($common, {
                messages: $row.count, failures: IF $row.dkim != "pass" AND $row.spf != "pass" { $row.count } ELSE { 0 },
                source_ip: $row.source_ip, disposition: $row.disposition, dkim: $row.dkim, spf: $row.spf,
                header_from: $row.header_from, envelope_from: $row.envelope_from, auth: $row.auth
            })
        } ELSE {
            object::extend($common, {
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
    LET $updated = (UPDATE ONLY $open.id SET rows = math::max([rows, $p.offset + $count]));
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
    -- Comptes des rapports à émettre (sous-lot 7b) : 7 jours après leur jour ; lots : 2 jours
    LET $tallies = (SELECT VALUE id FROM mail_report_tally WHERE day < time::floor(time::now(), 1d) - 7d LIMIT $p.limit);
    LET $tallies_removed = IF array::len($tallies) = 0 { [] } ELSE { (DELETE $tallies RETURN BEFORE) };
    IF array::len($tallies) > 0 AND array::len($tallies_removed) = 0 { RETURN fn::error_result("MAIL_WRITE_FORBIDDEN", $p.language, { table: "mail_report_tally" }); };
    LET $batches = (SELECT VALUE id FROM mail_report_batch WHERE at < time::now() - 2d ORDER BY at LIMIT $p.limit);
    LET $batches_removed = IF array::len($batches) = 0 { [] } ELSE { (DELETE $batches RETURN BEFORE) };
    IF array::len($batches) > 0 AND array::len($batches_removed) = 0 { RETURN fn::error_result("MAIL_WRITE_FORBIDDEN", $p.language, { table: "mail_report_batch" }); };
    IF array::len($targets) = 0 {
        RETURN fn::result_ok({ reports: 0, rows: 0, open_abandoned: 0, tallies: array::len($tallies_removed), batches: array::len($batches_removed) });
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
        tallies: array::len($tallies_removed), batches: array::len($batches_removed)
    });
} COMMENT "Maintenance ({ limit : 1 000 }) : retire les rapports reçus clos au-delà de la conservation (report_retention_days de l'installation, 180 jours par défaut) et ceux restés ouverts plus d'une heure (lecture interrompue sans reprise), 100 au plus de chaque, avec leurs lignes (limit lignes au plus par appel ; un rapport n'est retiré qu'une fois vide) ; les comptes des rapports à émettre plus de 7 jours après leur jour et les lots de comptes de plus de 2 jours (sous-lot 7b, limit au plus de chaque) ; { reports, rows, open_abandoned, tallies, batches }. Droit : session système, compte de service";

-- ----------------------------------------------------------------------------
-- fn::mail_report_tally_flush
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_report_tally_flush($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        batch: { checks: [|$v: any| fn::validation_hexadecimal($v, 32, 32, false)], required: true },
        kind: { checks: [|$v: any| fn::validation_enum($v, ["tls"], true)], required: true },
        items: { checks: [
            |$v: any| fn::validation_array_length($v, 1, 500),
            |$v: any| array::map($v, |$x: any| fn::validation_fields_execute($x, {
                day: { checks: [|$w: any| fn::validation_datetime($w, NONE, NONE)], required: true },
                domain: { checks: [|$w: any| fn::validation_domain($w, true)], required: true },
                key: { checks: [|$w: any| fn::validation_fields_execute($w, {
                    policy_type: { checks: [|$k: any| fn::validation_enum($k, ["sts", "no-policy-found"], true)], required: true },
                    policy_id: { checks: [|$k: any| fn::validation_alphanumeric($k, false), |$k: any| fn::validation_required_string($k, 1, 32)] },
                    result: { checks: [|$k: any| fn::validation_enum($k, ["success", "starttls-not-supported", "certificate-host-mismatch", "certificate-expired", "certificate-not-trusted", "validation-failure", "sts-policy-fetch-error", "sts-policy-invalid", "sts-webpki-invalid"], true)], required: true },
                    receiving_mx: { checks: [|$k: any| fn::validation_dns_name($k, true, false, NONE)] },
                    receiving_ip: { checks: [|$k: any| fn::validation_ip($k, NONE)] },
                    sending_ip: { checks: [|$k: any| fn::validation_ip($k, NONE)] }
                }, "reject")], required: true },
                count: { checks: [|$w: any| fn::validation_integer($w, 1, 1000000000)], required: true },
                policy: { checks: [|$w: any| fn::validation_array_length($w, 0, 40), |$w: any| fn::validation_array_of_strings($w, true, 1, 260)] }
            }, "reject"))
        ], required: true },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field });
    };
    LET $p = $report.value;
    IF !fn::mail_can({ action: "worker" }) { RETURN fn::error_result("MAIL_PERMISSION_DENIED", $p.language, {}); };
    -- Lot déjà ajouté (réponse perdue, nouvel essai du nœud) : rien n'est compté deux fois
    LET $batch = type::record("mail_report_batch", $p.batch);
    IF record::exists($batch) { RETURN fn::result_ok({ applied: 0, duplicate: true }); };
    LET $noted = (CREATE ONLY $batch CONTENT { kind: $p.kind, items: array::len($p.items) });
    IF $noted == NONE { RETURN fn::error_result("MAIL_WRITE_FORBIDDEN", $p.language, { table: "mail_report_batch" }); };
    -- Un compte par (sorte, jour, domaine, clé) : identifiant lisible, ajout ou création
    LET $written = array::map($p.items, |$item| {
        LET $day = time::floor($item.day, 1d);
        LET $domain = fn::sanitize_lowercase($item.domain);
        LET $id = type::record("mail_report_tally", string::concat($p.kind, "_", time::format($day, "%Y%m%d"), "_",
            fn::security_hash_string(<string> { domain: $domain, key: $item.key }, "blake3")));
        RETURN IF record::exists($id) {
            (UPDATE ONLY $id SET count += $item.count, policy = $item.policy ?? policy)
        } ELSE {
            (CREATE ONLY $id CONTENT { kind: $p.kind, day: $day, domain: $domain, key: $item.key, count: $item.count, policy: $item.policy })
        };
    });
    IF array::any($written, |$w| $w == NONE) { RETURN fn::error_result("MAIL_WRITE_FORBIDDEN", $p.language, { table: "mail_report_tally" }); };
    RETURN fn::result_ok({ applied: array::len($written), duplicate: false });
} COMMENT "Ajoute un lot de comptes d'un nœud aux rapports à émettre ({ batch : identifiant du lot, 32 caractères hexadécimaux tirés par le nœud ; kind : tls (sous-lot 7b) ; items : 1 à 500 × { day (jour UTC), domain (domaine destinataire extérieur), key : { policy_type (sts, no-policy-found), policy_id, result (success ou type d'échec de la RFC 8460), receiving_mx, receiving_ip, sending_ip }, count (1 à 10^9), policy (lignes de la politique, 40 au plus) } }) dans une seule transaction avec l'inscription du lot : un lot déjà ajouté rend { applied : 0, duplicate : vrai } sans rien compter. Rend { applied, duplicate }. Droit : session système, compte de service";
