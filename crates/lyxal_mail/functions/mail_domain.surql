-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- FONCTIONS : réglages et domaines de courrier
-- MODULE    : lyxal_mail
-- ============================================================================

-- ----------------------------------------------------------------------------
-- fn::mail_settings_get
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_settings_get($params: object) {
    LET $report = fn::validation_object_execute($params, {
        fields: {
            tenant: { pipeline: [{ rule: "record", options: { expected_table: "auth_organization" } }] },
            language: { pipeline: [{ rule: "language_code", options: { allow_alpha3: false } }], default: "fr" }
        },
        unknown_keys: "reject"
    }, 20);
    IF !$report.valid {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field });
    };
    LET $p = $report.value;
    IF !fn::mail_can({ action: "settings", tenant: $p.tenant }) { RETURN fn::error_result("MAIL_PERMISSION_DENIED", $p.language, {}); };
    LET $scope = IF $p.tenant IS NONE { "installation" } ELSE { <string> record::id($p.tenant) };
    RETURN fn::result_ok({
        own: (SELECT * FROM ONLY mail_settings WHERE scope_key = $scope LIMIT 1),
        effective: fn::mail_settings_effective({ tenant: $p.tenant })
    });
} COMMENT "Réglages d'une portée ({ tenant }, absent : installation) : { own, effective } (organisation, sinon installation, sinon valeurs par défaut). Droit : gestion, ou lecture des limites par un membre qui a une boîte";

-- ----------------------------------------------------------------------------
-- fn::mail_settings_set
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_settings_set($params: object) {
    LET $report = fn::validation_object_execute($params, {
        fields: {
            tenant: { pipeline: [{ rule: "record", options: { expected_table: "auth_organization" } }] },
            max_message_bytes: { pipeline: [{ rule: "integer", options: { min_value: 1024, max_value: 5368709120 } }] },
            default_quota_bytes: { pipeline: [{ rule: "integer", options: { min_value: 0 } }] },
            tombstone_retention_days: { pipeline: [{ rule: "integer", options: { min_value: 7, max_value: 365 } }] },
            max_mailboxes_per_account: { pipeline: [{ rule: "integer", options: { min_value: 6, max_value: 10000 } }] },
            max_addresses_per_account: { pipeline: [{ rule: "integer", options: { min_value: 1, max_value: 1000 } }] },
            max_keywords_per_message: { pipeline: [{ rule: "integer", options: { min_value: 1, max_value: 1000 } }] },
            max_keywords_per_mailbox: { pipeline: [{ rule: "integer", options: { min_value: 50, max_value: 10000 } }] },
            postmaster: { pipeline: [{ rule: "email", options: { max_length: 254 } }, { rule: "ascii", options: { trim_value: true, allow_blank: false } }] },
            send_recipients_per_message: { pipeline: [{ rule: "integer", options: { min_value: 1, max_value: 1000 } }] },
            send_messages_per_day: { pipeline: [{ rule: "integer", options: { min_value: 1, max_value: 1000000 } }] },
            send_recipients_per_day: { pipeline: [{ rule: "integer", options: { min_value: 1, max_value: 10000000 } }] },
            module_messages_per_hour: { pipeline: [{ rule: "integer", options: { min_value: 1, max_value: 10000000 } }] },
            forward_messages_per_day: { pipeline: [{ rule: "integer", options: { min_value: 0, max_value: 10000000 } }] },
            retry_intervals: { pipeline: [{ rule: "array_length", options: { min_length: 1, max_length: 16 } }, { rule: "each", options: { pipeline: [{ rule: "integer", options: { min_value: 1, max_value: 1440 } }] } }] },
            retry_jitter_percent: { pipeline: [{ rule: "integer", options: { min_value: 0, max_value: 50 } }] },
            delay_notice_hours: { pipeline: [{ rule: "integer", options: { min_value: 1, max_value: 72 } }] },
            expire_hours: { pipeline: [{ rule: "integer", options: { min_value: 1, max_value: 720 } }] },
            sieve_max_scripts: { pipeline: [{ rule: "integer", options: { min_value: 1, max_value: 256 } }] },
            sieve_max_script_bytes: { pipeline: [{ rule: "integer", options: { min_value: 1024, max_value: 1048576 } }] },
            sieve_max_total_bytes: { pipeline: [{ rule: "integer", options: { min_value: 65536, max_value: 16777216 } }] },
            sieve_max_redirects: { pipeline: [{ rule: "integer", options: { min_value: 0, max_value: 10 } }] },
            sieve_redirect_external: { pipeline: [{ rule: "boolean" }] },
            sieve_vacation_min_seconds: { pipeline: [{ rule: "integer", options: { min_value: 3600, max_value: 2592000 } }] },
            sieve_duplicate_max_seconds: { pipeline: [{ rule: "integer", options: { min_value: 3600, max_value: 2592000 } }] },
            report_retention_days: { pipeline: [{ rule: "integer", options: { min_value: 30, max_value: 400 } }] },
            reports_per_domain_per_day: { pipeline: [{ rule: "integer", options: { min_value: 1, max_value: 100000 } }] },
            report_messages_per_day: { pipeline: [{ rule: "integer", options: { min_value: 1, max_value: 1000000 } }] },
            send_undo_seconds: { pipeline: [{ rule: "integer", options: { min_value: 0, max_value: 120 } }] },
            arc_trusted_sealers: { pipeline: [{ rule: "array_length", options: { min_length: 0, max_length: 50 } }, { rule: "each", options: { pipeline: [{ rule: "domain", options: { allow_subdomains: true } }] } }] },
            spam_dnsbl: { pipeline: [{ rule: "array_length", options: { min_length: 0, max_length: 32 } }, { rule: "each", options: { pipeline: [{ rule: "dns_name", options: { allow_underscore: false, allow_wildcard: false } }] } }] },
            spam_dnsbl_key: { pipeline: [{ rule: "required_string", options: { min_length: 1, max_length: 256 } }, { rule: "regex", options: { pattern: "^[A-Za-z0-9][A-Za-z0-9._/-]*$" } }] },
            spam_model_bits: { pipeline: [{ rule: "integer", options: { min_value: 16, max_value: 22 } }] },
            spam_min_samples: { pipeline: [{ rule: "integer", options: { min_value: 1, max_value: 100000 } }] },
            spam_sample_retention_days: { pipeline: [{ rule: "integer", options: { min_value: 30, max_value: 400 } }] },
            spam_quarantine_retention_days: { pipeline: [{ rule: "integer", options: { min_value: 1, max_value: 90 } }] },
            spam_enabled: { pipeline: [{ rule: "boolean" }] },
            spam_junk_score: { pipeline: [{ rule: "number", options: { min_value: 0, max_value: 100 } }] },
            spam_quarantine_score: { pipeline: [{ rule: "number", options: { min_value: 0, max_value: 100 } }] },
            spam_reject_score: { pipeline: [{ rule: "number", options: { min_value: 0, max_value: 100 } }] },
            spam_scores: { pipeline: [] },
            spam_learning: { pipeline: [{ rule: "boolean" }] },
            spam_learn_replies: { pipeline: [{ rule: "boolean" }] },
            spam_traps: { pipeline: [{ rule: "boolean" }] },
            clear: { pipeline: [{ rule: "array_of_strings", options: { allow_empty: true } }, { rule: "each", options: { pipeline: [{ rule: "enum", options: { allowed: ["max_message_bytes", "default_quota_bytes", "tombstone_retention_days", "max_mailboxes_per_account", "max_addresses_per_account", "max_keywords_per_message", "max_keywords_per_mailbox", "postmaster", "send_recipients_per_message", "send_messages_per_day", "send_recipients_per_day", "module_messages_per_hour", "forward_messages_per_day", "retry_intervals", "retry_jitter_percent", "delay_notice_hours", "expire_hours", "sieve_max_scripts", "sieve_max_script_bytes", "sieve_max_total_bytes", "sieve_max_redirects", "sieve_redirect_external", "sieve_vacation_min_seconds", "sieve_duplicate_max_seconds", "report_retention_days", "reports_per_domain_per_day", "report_messages_per_day", "send_undo_seconds", "arc_trusted_sealers", "spam_dnsbl", "spam_dnsbl_key", "spam_model_bits", "spam_min_samples", "spam_sample_retention_days", "spam_quarantine_retention_days", "spam_enabled", "spam_junk_score", "spam_quarantine_score", "spam_reject_score", "spam_scores", "spam_learning", "spam_learn_replies", "spam_traps"], case_sensitive: true } }] } }], default: [] },
            language: { pipeline: [{ rule: "language_code", options: { allow_alpha3: false } }], default: "fr" }
        },
        unknown_keys: "reject"
    }, 40);
    -- Le destinataire postmaster sans domaine et les réglages de la file sont de l'installation seulement
    LET $installation_only = ["postmaster", "retry_intervals", "retry_jitter_percent", "delay_notice_hours", "expire_hours", "report_retention_days", "report_messages_per_day", "arc_trusted_sealers",
        "spam_dnsbl", "spam_dnsbl_key", "spam_model_bits", "spam_min_samples", "spam_sample_retention_days", "spam_quarantine_retention_days"];
    LET $misplaced = IF $report.valid AND $report.value.tenant IS NOT NONE { array::filter($installation_only, |$f| $report.value[$f] IS NOT NONE) } ELSE { [] };
    -- Surcharges des scores (lot 11) : noms de règles et scores contrôlés par les primitives du Core
    LET $scores = IF $report.valid AND $report.value.spam_scores IS NOT NONE { fn::mail_spam_scores_check($report.value.spam_scores) } ELSE { { valid: true } };
    IF !$report.valid OR array::len($misplaced) > 0 OR !$scores.valid {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: IF !$report.valid { $report.by_field } ELSE IF !$scores.valid { { spam_scores: [$scores.code] } } ELSE { object::from_entries(array::map($misplaced, |$f| [$f, ["installation_only"]])) } });
    };
    LET $p = fn::sanitize_object_execute($report.value, { fields: { postmaster: { pipeline: [{ rule: "trim" }, { rule: "lowercase" }] }, arc_trusted_sealers: { pipeline: [{ rule: "each", options: { pipeline: [{ rule: "domain" }] } }, { rule: "array_unique" }] }, spam_dnsbl: { pipeline: [{ rule: "each", options: { pipeline: [{ rule: "domain" }] } }, { rule: "array_unique" }] } }, unknown_keys: "keep" }, 20);
    IF !fn::mail_can({ action: "manage", tenant: $p.tenant }) { RETURN fn::error_result("MAIL_PERMISSION_DENIED", $p.language, {}); };
    LET $scope = IF $p.tenant IS NONE { "installation" } ELSE { <string> record::id($p.tenant) };
    LET $fields = ["max_message_bytes", "default_quota_bytes", "tombstone_retention_days", "max_mailboxes_per_account", "max_addresses_per_account", "max_keywords_per_message", "max_keywords_per_mailbox", "postmaster",
        "send_recipients_per_message", "send_messages_per_day", "send_recipients_per_day", "module_messages_per_hour", "forward_messages_per_day",
        "retry_intervals", "retry_jitter_percent", "delay_notice_hours", "expire_hours",
        "sieve_max_scripts", "sieve_max_script_bytes", "sieve_max_total_bytes", "sieve_max_redirects", "sieve_redirect_external", "sieve_vacation_min_seconds", "sieve_duplicate_max_seconds",
        "report_retention_days", "reports_per_domain_per_day", "report_messages_per_day", "send_undo_seconds", "arc_trusted_sealers",
        "spam_dnsbl", "spam_dnsbl_key", "spam_model_bits", "spam_min_samples", "spam_sample_retention_days", "spam_quarantine_retention_days",
        "spam_enabled", "spam_junk_score", "spam_quarantine_score", "spam_reject_score", "spam_scores", "spam_learning", "spam_learn_replies", "spam_traps"];
    -- Scores rangés en nombres flottants (seuils et surcharges)
    LET $typed = object::extend($p, object::from_entries(array::filter([
        ["spam_junk_score", IF $p.spam_junk_score IS NONE { NONE } ELSE { <float> $p.spam_junk_score }],
        ["spam_quarantine_score", IF $p.spam_quarantine_score IS NONE { NONE } ELSE { <float> $p.spam_quarantine_score }],
        ["spam_reject_score", IF $p.spam_reject_score IS NONE { NONE } ELSE { <float> $p.spam_reject_score }],
        ["spam_scores", IF $p.spam_scores IS NONE { NONE } ELSE { object::from_entries(array::map(object::entries($p.spam_scores), |$e| [$e[0], <float> $e[1]])) }]
    ], |$e| $e[1] IS NOT NONE)));
    -- Champ fourni : remplacé ; champ dans clear : effacé ; sinon conservé
    LET $changes = object::from_entries(array::filter(
        array::map($fields, |$f| [$f, IF $f IN $p.clear { NONE } ELSE { $typed[$f] }]),
        |$e| $e[1] IS NOT NONE OR $e[0] IN $p.clear
    ));
    LET $existing = (SELECT VALUE id FROM ONLY mail_settings WHERE scope_key = $scope LIMIT 1);
    LET $saved = IF $existing IS NONE {
        (CREATE ONLY type::record("mail_settings", $scope) CONTENT object::extend($changes, { tenant: $p.tenant }))
    } ELSE {
        (UPDATE ONLY $existing MERGE $changes)
    };
    IF $saved == NONE { RETURN fn::error_result("MAIL_WRITE_FORBIDDEN", $p.language, { table: "mail_settings" }); };
    RETURN fn::result_ok($saved);
} COMMENT "Enregistre les réglages d'une portée ({ tenant, max_message_bytes, default_quota_bytes, tombstone_retention_days, max_mailboxes_per_account, max_addresses_per_account, max_keywords_per_message, max_keywords_per_mailbox (plafonné par celui de l'installation), postmaster (installation seulement : adresse inscrite qui reçoit le destinataire postmaster écrit sans domaine, rangée en minuscules), limites d'envoi (send_recipients_per_message, send_messages_per_day, send_recipients_per_day, module_messages_per_hour, forward_messages_per_day : celles d'une organisation sont plafonnées par celles de l'installation), file d'envoi (installation seulement : retry_intervals, retry_jitter_percent, delay_notice_hours, expire_hours), filtres Sieve (lot 10 : sieve_max_scripts, sieve_max_script_bytes, sieve_max_total_bytes, sieve_max_redirects, sieve_duplicate_max_seconds plafonnés par l'installation ; sieve_redirect_external, redirection vers l'extérieur, fermée par défaut ; sieve_vacation_min_seconds, plancher de l'installation), rapports reçus (sous-lot 7a : report_retention_days, installation seulement, 30 à 400 jours ; reports_per_domain_per_day, plafonné par l'installation), rapports émis (sous-lot 7c : report_messages_per_day, installation seulement, 1 à 1 000 000 messages par jour UTC), délai d'annulation d'un envoi JMAP (send_undo_seconds, 0 à 120, sous-lot 12f), scelleurs ARC de confiance (sous-lot 7d : arc_trusted_sealers, installation seulement, 0 à 50 domaines rangés en minuscules sans doublon ; vide par défaut : aucune dérogation DMARC), anti-spam (lot 11 : spam_dnsbl, zones DNS activées par l'exploitant, 0 à 32 noms DNS en minuscules sans doublon ; spam_dnsbl_key, chemin lyxal_secrets de la clé DQS ; spam_model_bits 16 à 22 ; spam_min_samples ; spam_sample_retention_days 30 à 400 ; spam_quarantine_retention_days 1 à 90 : installation seulement ; spam_enabled, spam_junk_score, spam_quarantine_score, spam_reject_score (0 à 100, rangés en flottants), spam_scores (surcharges des scores : 256 noms de règles ^[A-Z0-9_]{1,64}$ au plus, scores de −100 à 100), spam_learning, spam_learn_replies, spam_traps), clear }) : un champ fourni est remplacé, un champ nommé dans clear est effacé, les autres sont conservés. Droit : gestion (mail.domain.manage ; mail.installation.manage sans tenant)";

-- ----------------------------------------------------------------------------
-- fn::mail_domain_create
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_domain_create($params: object) {
    LET $report = fn::validation_object_execute($params, {
        fields: {
            auth_domain: { pipeline: [{ rule: "record", options: { expected_table: "auth_organization_domain" } }], required: true },
            subaddress_separator: { pipeline: [{ rule: "enum", options: { allowed: ["+", "none"], case_sensitive: true } }], default: "+" },
            dmarc_report_local: { pipeline: [{ rule: "required_string", options: { min_length: 1, max_length: 64 } }], default: "dmarc-reports" },
            tls_report_local: { pipeline: [{ rule: "required_string", options: { min_length: 1, max_length: 64 } }], default: "tls-reports" },
            mta_sts: { pipeline: [{ rule: "is_object" }, { rule: "object", options: { schema: {
                fields: {
                    mode: { pipeline: [{ rule: "enum", options: { allowed: ["none", "testing", "enforce"], case_sensitive: true } }], required: true },
                    max_age: { pipeline: [{ rule: "integer", options: { min_value: 86400, max_value: 31557600 } }], default: 604800 }
                },
                unknown_keys: "reject"
            } } }] },
            language: { pipeline: [{ rule: "language_code", options: { allow_alpha3: false } }], default: "fr" }
        },
        unknown_keys: "reject"
    }, 20);
    IF !$report.valid {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field });
    };
    LET $p = $report.value;
    -- Domaine de lyxal_auth lu par son contrat public, sous les droits de l'appelant : lisible par
    -- l'administrateur de son organisation, sinon introuvable
    LET $found = fn::auth_organization_domain_get({ domain: <string> $p.auth_domain, language: $p.language });
    IF !$found.ok { RETURN fn::error_result("MAIL_DOMAIN_NOT_FOUND", $p.language, { auth_domain: <string> $p.auth_domain }); };
    LET $source = $found.data;
    IF !fn::mail_can({ action: "manage", tenant: $source.organization }) { RETURN fn::error_result("MAIL_PERMISSION_DENIED", $p.language, {}); };
    IF $source.state != "verified" { RETURN fn::error_result("MAIL_DOMAIN_NOT_VERIFIED", $p.language, { auth_domain: <string> $source.id }); };
    -- Décision M10 : forme ASCII seulement (aucune conversion IDNA dans lyxal_core)
    IF !fn::validation_ascii($source.domain, false, false).valid OR !fn::validation_domain($source.domain, true).valid {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", $p.language, { fields: { auth_domain: ["ascii_domain_required"] } });
    };
    IF array::len(SELECT VALUE id FROM mail_domain WHERE name = $source.domain LIMIT 1) > 0 {
        RETURN fn::error_result("MAIL_DOMAIN_EXISTS", $p.language, { auth_domain: <string> $source.id });
    };
    -- Adresses de rapport (sous-lot 7a, §6.1) : parties locales ASCII en minuscules, distinctes
    LET $locals = array::map([$p.dmarc_report_local, $p.tls_report_local], |$l| fn::mail_address_normalize($l, $source.domain));
    IF !array::all($locals, |$l| $l.valid) {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", $p.language, { fields: { report_local: ["format"] } });
    };
    LET $refusal = fn::mail_report_refusal(NONE, $locals.local_part, []);
    IF $refusal IS NOT NONE { RETURN fn::error_result($refusal, $p.language, {}); };
    LET $created = (CREATE ONLY mail_domain CONTENT {
        tenant: $source.organization, auth_domain: $source.id, name: $source.domain,
        subaddress_separator: IF $p.subaddress_separator = "none" { NONE } ELSE { $p.subaddress_separator },
        dmarc_report_local: $locals[0].local_part, tls_report_local: $locals[1].local_part,
        mta_sts: $p.mta_sts ?? { mode: "none", max_age: 604800 }
    });
    IF $created == NONE { RETURN fn::error_result("MAIL_WRITE_FORBIDDEN", $p.language, { table: "mail_domain" }); };
    RETURN fn::result_ok($created);
} COMMENT "Déclare un domaine de courrier ({ auth_domain, subaddress_separator (+ par défaut, ou none), dmarc_report_local (dmarc-reports par défaut) et tls_report_local (tls-reports par défaut) : parties locales distinctes qui reçoivent les rapports DMARC et TLS, sous-lot 7a ; préfixe rp= réservé, MAIL_ADDRESS_RESERVED ; égales, MAIL_REPORT_ADDRESS_CONFLICT ; mta_sts { mode (none, testing, enforce), max_age (86 400 à 31 557 600 s, 604 800 par défaut) } : politique MTA-STS servie et publiée, sous-lot 7b, none par défaut }) sur un domaine vérifié de l'organisation dans lyxal_auth (décision M9), sous le même nom, en forme ASCII (décision M10) ; MAIL_DOMAIN_NOT_VERIFIED, MAIL_DOMAIN_EXISTS ; publie mail.domain.created. Droit : gestion";

-- ----------------------------------------------------------------------------
-- fn::mail_domain_get
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_domain_get($params: object) {
    LET $report = fn::validation_object_execute($params, {
        fields: {
            domain: { pipeline: [{ rule: "record", options: { expected_table: "mail_domain" } }], required: true },
            language: { pipeline: [{ rule: "language_code", options: { allow_alpha3: false } }], default: "fr" }
        },
        unknown_keys: "reject"
    }, 20);
    IF !$report.valid {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field });
    };
    LET $p = $report.value;
    LET $domain = (SELECT * FROM ONLY $p.domain);
    IF $domain == NONE { RETURN fn::error_result("MAIL_DOMAIN_NOT_FOUND", $p.language, { domain: <string> $p.domain }); };
    IF !fn::mail_can({ action: "manage", tenant: $domain.tenant }) { RETURN fn::error_result("MAIL_PERMISSION_DENIED", $p.language, {}); };
    RETURN fn::result_ok(object::extend($domain, { addresses: $domain.address_count }));
} COMMENT "Domaine de courrier ({ domain }) et son nombre d'adresses (addresses, compteur tenu). Droit : gestion";

-- ----------------------------------------------------------------------------
-- fn::mail_domain_list
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_domain_list($params: object) {
    LET $report = fn::validation_object_execute($params, {
        fields: {
            tenant: { pipeline: [{ rule: "record", options: { expected_table: "auth_organization" } }] },
            after: { pipeline: [{ rule: "required_string", options: { min_length: 1, max_length: 253 } }] },
            limit: { pipeline: [{ rule: "integer", options: { min_value: 1, max_value: 200 } }], default: 50 },
            language: { pipeline: [{ rule: "language_code", options: { allow_alpha3: false } }], default: "fr" }
        },
        unknown_keys: "reject"
    }, 20);
    IF !$report.valid {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field });
    };
    LET $p = $report.value;
    LET $context = fn::auth_context({});
    LET $tenant = $p.tenant ?? (IF $context.ok { $context.data.organization } ELSE { NONE });
    IF $tenant IS NONE OR !fn::mail_can({ action: "manage", tenant: $tenant }) { RETURN fn::error_result("MAIL_PERMISSION_DENIED", $p.language, {}); };
    LET $rows = (SELECT * FROM mail_domain WHERE tenant = $tenant AND ($p.after IS NONE OR name > $p.after) ORDER BY name LIMIT $p.limit + 1);
    LET $items = array::slice($rows, 0, $p.limit);
    RETURN fn::result_ok({ items: $items, next: IF array::len($rows) > $p.limit { array::last($items).name } ELSE { NONE } });
} COMMENT "Domaines de courrier d'une organisation ({ tenant (absent : organisation de la session), after (curseur : nom), limit (50, 200 au plus) }), triés par nom (unique) ; { items, next } (next : curseur de la page suivante, NONE à la fin). Droit : gestion";

-- ----------------------------------------------------------------------------
-- fn::mail_domain_update
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_domain_update($params: object) {
    LET $report = fn::validation_object_execute($params, {
        fields: {
            domain: { pipeline: [{ rule: "record", options: { expected_table: "mail_domain" } }], required: true },
            state: { pipeline: [{ rule: "enum", options: { allowed: ["active", "disabled"], case_sensitive: true } }] },
            subaddress_separator: { pipeline: [{ rule: "enum", options: { allowed: ["+", "none"], case_sensitive: true } }] },
            catch_all: { pipeline: [{ rule: "record", options: { expected_table: "mail_account" } }] },
            postmaster: { pipeline: [{ rule: "record", options: { expected_table: "mail_account" } }] },
            module_senders: { pipeline: [{ rule: "array_of_strings", options: { allow_empty: true } }, { rule: "array_length", options: { max_length: 20 } }, { rule: "each", options: { pipeline: [{ rule: "required_string", options: { min_length: 1, max_length: 64 } }] } }] },
            backscatter_protection: { pipeline: [{ rule: "boolean" }] },
            dmarc_report_local: { pipeline: [{ rule: "required_string", options: { min_length: 1, max_length: 64 } }] },
            tls_report_local: { pipeline: [{ rule: "required_string", options: { min_length: 1, max_length: 64 } }] },
            mta_sts: { pipeline: [{ rule: "is_object" }, { rule: "object", options: { schema: {
                fields: {
                    mode: { pipeline: [{ rule: "enum", options: { allowed: ["none", "testing", "enforce"], case_sensitive: true } }], required: true },
                    max_age: { pipeline: [{ rule: "integer", options: { min_value: 86400, max_value: 31557600 } }], default: 604800 }
                },
                unknown_keys: "reject"
            } } }] },
            clear: { pipeline: [{ rule: "array_of_strings", options: { allow_empty: true } }, { rule: "each", options: { pipeline: [{ rule: "enum", options: { allowed: ["catch_all", "postmaster"], case_sensitive: true } }] } }], default: [] },
            language: { pipeline: [{ rule: "language_code", options: { allow_alpha3: false } }], default: "fr" }
        },
        unknown_keys: "reject"
    }, 20);
    IF !$report.valid {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field });
    };
    LET $p = $report.value;
    LET $domain = (SELECT id, tenant, name, subaddress_separator, module_senders, dmarc_report_local, tls_report_local FROM ONLY $p.domain);
    IF $domain == NONE { RETURN fn::error_result("MAIL_DOMAIN_NOT_FOUND", $p.language, { domain: <string> $p.domain }); };
    IF !fn::mail_can({ action: "manage", tenant: $domain.tenant }) { RETURN fn::error_result("MAIL_PERMISSION_DENIED", $p.language, {}); };
    -- Expéditeurs des modules (lot 6, §12.3) : parties locales ASCII en minuscules, distinctes,
    -- hors du préfixe réservé rp= et d'aucune adresse inscrite du domaine
    LET $senders = IF $p.module_senders IS NONE { NONE } ELSE { array::map($p.module_senders, |$l| fn::mail_address_normalize($l, $domain.name)) };
    IF $senders IS NOT NONE AND (!array::all($senders, |$s| $s.valid) OR array::len(array::distinct($senders.local_part)) != array::len($senders)) {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", $p.language, { fields: { module_senders: ["format"] } });
    };
    IF $senders IS NOT NONE AND array::any($senders, |$s| string::starts_with($s.local_part, "rp=")) { RETURN fn::error_result("MAIL_ADDRESS_RESERVED", $p.language, {}); };
    IF $senders IS NOT NONE AND array::len($senders) > 0 AND array::len(SELECT VALUE id FROM mail_address WHERE domain = $domain.id AND local_part IN $senders.local_part LIMIT 1) > 0 {
        RETURN fn::error_result("MAIL_MODULE_SENDER_CONFLICT", $p.language, {});
    };
    -- Adresses de rapport (sous-lot 7a, §6.1) : parties locales ASCII en minuscules, distinctes,
    -- hors du préfixe rp=, d'aucune adresse inscrite et d'aucun expéditeur des modules du domaine
    LET $report_locals = array::map([$p.dmarc_report_local ?? $domain.dmarc_report_local, $p.tls_report_local ?? $domain.tls_report_local], |$l| fn::mail_address_normalize($l, $domain.name));
    IF !array::all($report_locals, |$l| $l.valid) {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", $p.language, { fields: { report_local: ["format"] } });
    };
    LET $report_refusal = fn::mail_report_refusal($domain.id, $report_locals.local_part, IF $senders IS NONE { $domain.module_senders } ELSE { $senders.local_part });
    IF $report_refusal IS NOT NONE { RETURN fn::error_result($report_refusal, $p.language, {}); };
    -- Attrape-tout et postmaster : comptes actifs de l'organisation du domaine
    LET $receivers = array::filter([$p.catch_all, $p.postmaster], |$a| $a IS NOT NONE);
    LET $known = (SELECT id, state FROM $receivers WHERE tenant = $domain.tenant);
    LET $missing = array::complement($receivers, $known.id);
    IF array::len($missing) > 0 { RETURN fn::error_result("MAIL_ACCOUNT_NOT_FOUND", $p.language, { account: <string> $missing[0] }); };
    LET $inactive = array::find($known, |$a| $a.state != "active");
    IF $inactive IS NOT NONE { RETURN fn::error_result(IF $inactive.state = "deleting" { "MAIL_ACCOUNT_DELETING" } ELSE { "MAIL_ACCOUNT_DISABLED" }, $p.language, { account: <string> $inactive.id }); };
    LET $updated = (UPDATE ONLY $domain.id SET
        state = $p.state ?? state,
        subaddress_separator = IF $p.subaddress_separator IS NONE { subaddress_separator } ELSE IF $p.subaddress_separator = "none" { NONE } ELSE { $p.subaddress_separator },
        catch_all = IF "catch_all" IN $p.clear { NONE } ELSE { $p.catch_all ?? catch_all },
        postmaster = IF "postmaster" IN $p.clear { NONE } ELSE { $p.postmaster ?? postmaster },
        module_senders = IF $senders IS NONE { module_senders } ELSE { $senders.local_part },
        backscatter_protection = $p.backscatter_protection ?? backscatter_protection,
        dmarc_report_local = $report_locals[0].local_part,
        tls_report_local = $report_locals[1].local_part,
        mta_sts = $p.mta_sts ?? mta_sts);
    IF $updated == NONE { RETURN fn::error_result("MAIL_WRITE_FORBIDDEN", $p.language, { table: "mail_domain" }); };
    RETURN fn::result_ok($updated);
} COMMENT "Modifie un domaine de courrier ({ domain, state (active, disabled : aucune adresse du domaine n'est résolue), subaddress_separator (+ ou none), catch_all (compte attrape-tout : reçoit les adresses inconnues du domaine), postmaster (compte qui reçoit postmaster@<domaine> sans adresse inscrite), module_senders (0 à 20 parties locales sous lesquelles les modules envoient : jamais une adresse inscrite, MAIL_MODULE_SENDER_CONFLICT ; préfixe rp= réservé, MAIL_ADDRESS_RESERVED), backscatter_protection (refus des avis à expéditeur vide adressés à une adresse ordinaire, vrai par défaut), dmarc_report_local et tls_report_local (parties locales des adresses de rapport, sous-lot 7a : distinctes, ni adresse inscrite ni expéditeur des modules, MAIL_REPORT_ADDRESS_CONFLICT ; préfixe rp= réservé, MAIL_ADDRESS_RESERVED), mta_sts { mode (none, testing, enforce), max_age (86 400 à 31 557 600 s, 604 800 par défaut) } (politique MTA-STS servie par lyxal-groupware et publiée dans le DNS, sous-lot 7b ; jamais changée automatiquement), clear (champs à effacer : catch_all, postmaster) }) ; un champ absent est conservé ; attrape-tout et postmaster : comptes actifs de l'organisation du domaine (MAIL_ACCOUNT_NOT_FOUND, MAIL_ACCOUNT_DISABLED, MAIL_ACCOUNT_DELETING). Droit : gestion";

-- ----------------------------------------------------------------------------
-- fn::mail_domain_delete
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_domain_delete($params: object) {
    LET $report = fn::validation_object_execute($params, {
        fields: {
            domain: { pipeline: [{ rule: "record", options: { expected_table: "mail_domain" } }], required: true },
            language: { pipeline: [{ rule: "language_code", options: { allow_alpha3: false } }], default: "fr" }
        },
        unknown_keys: "reject"
    }, 20);
    IF !$report.valid {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field });
    };
    LET $p = $report.value;
    LET $domain = (SELECT id, tenant, address_count FROM ONLY $p.domain);
    IF $domain == NONE { RETURN fn::error_result("MAIL_DOMAIN_NOT_FOUND", $p.language, { domain: <string> $p.domain }); };
    IF !fn::mail_can({ action: "manage", tenant: $domain.tenant }) { RETURN fn::error_result("MAIL_PERMISSION_DENIED", $p.language, {}); };
    IF $domain.address_count > 0 { RETURN fn::error_result("MAIL_DOMAIN_NOT_EMPTY", $p.language, { addresses: $domain.address_count }); };
    LET $deleted = (DELETE ONLY $domain.id RETURN BEFORE);
    IF $deleted == NONE { RETURN fn::error_result("MAIL_WRITE_FORBIDDEN", $p.language, { table: "mail_domain" }); };
    RETURN fn::result_ok({ deleted: true });
} COMMENT "Supprime un domaine de courrier ({ domain }) qui ne porte plus aucune adresse ni alias (MAIL_DOMAIN_NOT_EMPTY) ; publie mail.domain.deleted ; le domaine reste vérifié dans lyxal_auth. Droit : gestion";
