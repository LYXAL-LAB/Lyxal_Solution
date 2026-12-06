-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- FONCTIONS : MTA-STS (RFC 8461) : cache des politiques des destinataires, politique servie
-- MODULE    : lyxal_mail
-- ============================================================================
-- Sous-lot 7b (plan du lot 7, §5, §11.2 ; décisions W6, W7, W16). Côté envoi, le worker d'envoi
-- de chaque nœud lit le TXT _mta-sts du domaine destinataire, puis la politique en cache
-- (fn::mail_sts_policy_get), et ne relit la politique en HTTPS (lyxal_outbound, en Rust) que si
-- l'identifiant id= a changé ou si elle a expiré ; il range le résultat par
-- fn::mail_sts_policy_store (cache partagé par tous les nœuds). La tâche mail.sts_refresh relit
-- les politiques qui expirent dans les 24 heures (fn::mail_sts_due) et retire celles expirées
-- depuis plus de 7 jours. Côté réception, la politique de nos domaines (mail_domain.mta_sts) est
-- servie par l'hôte lyxal-groupware (fn::mail_sts_policy_serve) et publiée dans le DNS
-- (fn::mail__dns_sts_records, appelée par fn::mail__dns_records). Contrôle des paramètres par
-- lyxal_core : fn::validation_fields_execute (fonctions appelées à chaque envoi et par la tâche).
-- Session système et compte de service seulement ; aucun nom de domaine dans un événement.

-- ----------------------------------------------------------------------------
-- fn::mail_sts_policy_text (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_sts_policy_text($mode: string, $max_age: int, $mx: array<string>) -> string {
    LET $lines = array::flatten([
        ["version: STSv1", string::concat("mode: ", $mode)],
        array::map($mx, |$m| string::concat("mx: ", fn::sanitize_lowercase($m))),
        [string::concat("max_age: ", <string> $max_age)]
    ]);
    RETURN string::concat(array::join($lines, "\r\n"), "\r\n");
} COMMENT "Interne : texte canonique d'une politique MTA-STS de nos domaines (lignes version: STSv1, mode, un mx: par MX publié en minuscules, max_age, terminées par CRLF) : servi par fn::mail_sts_policy_serve, et son empreinte BLAKE3 forme l'id= publié";

-- ----------------------------------------------------------------------------
-- fn::mail__dns_sts_covered (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail__dns_sts_covered($name: string, $config: object) -> bool {
    IF $config.mta_sts IS NONE { RETURN false; };
    LET $certificates = $config.mta_sts.certificates;
    RETURN string::concat("mta-sts.", $name) IN $certificates OR string::concat("*.", $name) IN $certificates;
} COMMENT "Interne : le nœud qui déclare a-t-il un certificat pour mta-sts.<domaine> ($config.mta_sts.certificates : noms des certificats de l'hôte, en minuscules ; nom exact ou joker *.<domaine>) ? Faux sans écoute [mta_sts]";

-- ----------------------------------------------------------------------------
-- fn::mail__dns_sts_records (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail__dns_sts_records($domain: object, $config: object) -> array {
    LET $policy = $domain.mta_sts ?? { mode: "none", max_age: 604800 };
    IF $policy.mode = "none" OR !fn::mail__dns_sts_covered($domain.name, $config) { RETURN []; };
    LET $text = fn::mail_sts_policy_text($policy.mode, $policy.max_age, $config.mx_hosts.host);
    LET $id = string::slice(fn::security_hash_string($text, "blake3"), 0, 20);
    RETURN [
        { fqdn: string::concat("_mta-sts.", $domain.name), type: "TXT",
            values: [string::concat("v=STSv1; id=", $id)], ttl: $config.ttl, mode: "exclusive" },
        { fqdn: string::concat("mta-sts.", $domain.name), type: "CNAME",
            values: [fn::sanitize_lowercase($config.mta_sts.host)], ttl: $config.ttl, mode: "exclusive" }
    ];
} COMMENT "Interne : enregistrements MTA-STS d'un domaine ($domain : { name, mta_sts { mode, max_age } }, sous-lot 7b, §5.4), seulement si le mode n'est pas none et que le nœud a un certificat pour mta-sts.<domaine> (fn::mail__dns_sts_covered) : TXT _mta-sts (exclusif, v=STSv1; id=<20 premiers caractères de l'empreinte BLAKE3 de la politique>, qui change avec le contenu) et CNAME mta-sts vers le nom public de l'écoute [mta_sts] de l'hôte (exclusif) ; aucun sinon";

-- ----------------------------------------------------------------------------
-- fn::mail_sts_policy_get
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_sts_policy_get($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        domains: { checks: [
            |$v: any| fn::validation_array_length($v, 1, 100),
            |$v: any| array::map($v, |$d: any| fn::validation_domain($d, true))
        ], required: true },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field });
    };
    LET $p = $report.value;
    IF !fn::mail_can({ action: "worker" }) { RETURN fn::error_result("MAIL_PERMISSION_DENIED", $p.language, {}); };
    LET $ids = array::map(array::distinct(array::map($p.domains, |$d| fn::sanitize_lowercase($d))), |$d| type::record("mail_sts_policy", $d));
    LET $found = (SELECT record::id(id) AS domain, txt_id, mode, mx, max_age, fetched_at, expires_at FROM $ids WHERE expires_at > time::now());
    RETURN fn::result_ok({ policies: $found });
} COMMENT "Politiques MTA-STS en cache encore valides des domaines destinataires ({ domains : 1 à 100 noms }) : { policies : [{ domain, txt_id, mode, mx, max_age, fetched_at, expires_at }] } (un domaine sans politique valide en cache est absent). Droit : session système, compte de service";

-- ----------------------------------------------------------------------------
-- fn::mail_sts_policy_store
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_sts_policy_store($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        domain: { checks: [|$v: any| fn::validation_domain($v, true)], required: true },
        txt_id: { checks: [|$v: any| fn::validation_alphanumeric($v, false), |$v: any| fn::validation_required_string($v, 1, 32)] },
        mode: { checks: [|$v: any| fn::validation_enum($v, ["enforce", "testing", "none"], true)] },
        mx: { checks: [
            |$v: any| fn::validation_array_length($v, 0, 32),
            |$v: any| array::map($v, |$m: any| fn::validation_dns_name($m, false, true, NONE))
        ] },
        max_age: { checks: [|$v: any| fn::validation_integer($v, 0, 31557600)] },
        error: { checks: [|$v: any| fn::validation_enum($v, ["sts-policy-fetch-error", "sts-policy-invalid", "sts-webpki-invalid"], true)] },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field });
    };
    LET $p = $report.value;
    IF !fn::mail_can({ action: "worker" }) { RETURN fn::error_result("MAIL_PERMISSION_DENIED", $p.language, {}); };
    LET $id = type::record("mail_sts_policy", fn::sanitize_lowercase($p.domain));
    LET $known = (SELECT txt_id, mode, mx, max_age FROM ONLY $id);
    -- Échec de lecture : noté sur la politique en cache, qui reste appliquée jusqu'à son
    -- expiration (RFC 8461 §5.1) ; sans politique en cache, rien n'est écrit
    IF $p.error IS NOT NONE {
        IF $p.txt_id IS NOT NONE OR $p.mode IS NOT NONE OR $p.mx IS NOT NONE OR $p.max_age IS NOT NONE {
            RETURN fn::error_result("MAIL_STS_POLICY_INVALID", $p.language, { reason: "error_with_policy" });
        };
        IF $known IS NONE { RETURN fn::result_ok({ stored: false, changed: false }); };
        LET $noted = (UPDATE ONLY $id SET last_error = { kind: $p.error, at: time::now() }, failures += 1);
        IF $noted == NONE { RETURN fn::error_result("MAIL_WRITE_FORBIDDEN", $p.language, { table: "mail_sts_policy" }); };
        RETURN fn::result_ok({ stored: false, changed: false });
    };
    IF $p.txt_id IS NONE OR $p.mode IS NONE OR $p.mx IS NONE OR $p.max_age IS NONE {
        RETURN fn::error_result("MAIL_STS_POLICY_INVALID", $p.language, { reason: "incomplete" });
    };
    IF array::len($p.mx) = 0 AND $p.mode != "none" { RETURN fn::error_result("MAIL_STS_POLICY_INVALID", $p.language, { reason: "mx" }); };
    LET $mx = array::map($p.mx, |$m| fn::sanitize_lowercase($m));
    LET $now = time::now();
    LET $content = {
        txt_id: $p.txt_id, mode: $p.mode, mx: $mx, max_age: $p.max_age,
        fetched_at: $now, expires_at: $now + duration::from_secs($p.max_age), last_error: NONE, failures: 0
    };
    LET $saved = IF $known IS NONE { (CREATE ONLY $id CONTENT $content) } ELSE { (UPDATE ONLY $id CONTENT $content) };
    IF $saved == NONE { RETURN fn::error_result("MAIL_WRITE_FORBIDDEN", $p.language, { table: "mail_sts_policy" }); };
    RETURN fn::result_ok({
        stored: true,
        changed: $known IS NONE OR $known.txt_id != $p.txt_id OR $known.mode != $p.mode OR $known.mx != $mx OR $known.max_age != $p.max_age
    });
} COMMENT "Range une politique MTA-STS lue ({ domain, txt_id (id= du TXT, 1 à 32 lettres ou chiffres), mode (enforce, testing, none), mx (0 à 32 motifs ; au moins un hors du mode none), max_age (0 à 31 557 600 s) } : lue maintenant, valable max_age, dernier échec effacé) ou note un échec de lecture ({ domain, error : sts-policy-fetch-error, sts-policy-invalid, sts-webpki-invalid } : sur la politique en cache seulement, qui reste appliquée jusqu'à son expiration ; rien n'est écrit sans politique en cache). Rend { stored, changed (politique nouvelle ou différente) } ; MAIL_STS_POLICY_INVALID (politique incomplète, sans motif mx hors du mode none, échec accompagné d'une politique). Droit : session système, compte de service";

-- ----------------------------------------------------------------------------
-- fn::mail_sts_due
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_sts_due($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        limit: { checks: [|$v: any| fn::validation_integer($v, 1, 1000)], default: 100 },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field });
    };
    LET $p = $report.value;
    IF !fn::mail_can({ action: "worker" }) { RETURN fn::error_result("MAIL_PERMISSION_DENIED", $p.language, {}); };
    -- Expirées depuis plus de 7 jours : retirées (index expires_at)
    LET $stale = (SELECT VALUE id FROM mail_sts_policy WHERE expires_at < time::now() - 7d ORDER BY expires_at LIMIT $p.limit);
    LET $removed = IF array::len($stale) = 0 { [] } ELSE { (DELETE $stale RETURN BEFORE) };
    IF array::len($stale) > 0 AND array::len($removed) = 0 { RETURN fn::error_result("MAIL_WRITE_FORBIDDEN", $p.language, { table: "mail_sts_policy" }); };
    -- Encore valides et qui expirent dans les 24 heures : à relire, les plus proches d'abord
    LET $refresh = (SELECT VALUE record::id(id) FROM mail_sts_policy
        WHERE expires_at > time::now() AND expires_at < time::now() + 24h ORDER BY expires_at LIMIT $p.limit);
    RETURN fn::result_ok({ refresh: $refresh, expired: array::len($removed) });
} COMMENT "Tâche mail.sts_refresh ({ limit : 1 à 1 000, 100 par défaut }) : retire les politiques MTA-STS expirées depuis plus de 7 jours (limit au plus) et rend les domaines dont la politique encore valide expire dans les 24 heures, les plus proches d'abord : { refresh : [domaines], expired (retirées) }. Droit : session système, compte de service";

-- ----------------------------------------------------------------------------
-- fn::mail_sts_policy_serve
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_sts_policy_serve($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        host: { checks: [|$v: any| fn::validation_dns_name($v, false, false, NONE)], required: true },
        mx: { checks: [
            |$v: any| fn::validation_array_length($v, 1, 5),
            |$v: any| array::map($v, |$m: any| fn::validation_domain($m, true))
        ], required: true },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field });
    };
    LET $p = $report.value;
    IF !fn::mail_can({ action: "worker" }) { RETURN fn::error_result("MAIL_PERMISSION_DENIED", $p.language, {}); };
    LET $host = fn::sanitize_lowercase($p.host);
    IF !string::starts_with($host, "mta-sts.") { RETURN fn::error_result("MAIL_STS_NOT_PUBLISHED", $p.language, {}); };
    LET $name = string::slice($host, 8);
    LET $domain = (SELECT state, mta_sts FROM ONLY mail_domain WHERE name = $name LIMIT 1);
    IF $domain IS NONE OR $domain.state != "active" OR ($domain.mta_sts.mode ?? "none") = "none" {
        RETURN fn::error_result("MAIL_STS_NOT_PUBLISHED", $p.language, {});
    };
    RETURN fn::result_ok({
        body: fn::mail_sts_policy_text($domain.mta_sts.mode, $domain.mta_sts.max_age, $p.mx),
        max_age: $domain.mta_sts.max_age
    });
} COMMENT "Politique MTA-STS d'un de nos domaines servie par l'hôte lyxal-groupware ({ host : nom demandé, mta-sts.<domaine> ; mx : 1 à 5 MX publiés par l'hôte, [dns.publish] mx_hosts }) : { body (texte canonique, fn::mail_sts_policy_text), max_age } ; MAIL_STS_NOT_PUBLISHED pour un nom qui n'est pas mta-sts.<domaine>, un domaine inconnu, désactivé ou en mode none (aucun détail : la réponse HTTP est la même 404). Droit : session système, compte de service";
