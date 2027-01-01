-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- FONCTIONS : scripts Sieve (filtres à la réception) et identifiants déjà vus
-- MODULE    : lyxal_mail
-- ============================================================================
-- Lot 10 (plan du lot 10, §7, §8, §9.2). Scripts du titulaire seulement (écriture, activation,
-- lecture du texte), sous sa session (ManageSieve au sous-lot 10d) ; jamais l'administrateur de
-- l'organisation (décision M11), qui ne voit que les comptes dont le script actif redirige, sans
-- nom ni texte (question Q2, fn::mail_sieve_redirect_list). Le texte est compilé en Rust
-- (lyxal_mail_proto::sieve) avant fn::mail_sieve_script_put, qui reçoit le texte et son résumé.
-- La remise (session système, compte de service mail.worker) lit le script actif par
-- fn::mail_recipient_resolve (script et version), son texte par fn::mail_sieve_prepare quand son
-- cache ne l'a pas, réserve les identifiants déjà vus par fn::mail_sieve_seen_claim (une seule
-- remise simultanée les voit « non vus »), et note un script qui ne compile plus par
-- fn::mail_sieve_script_broken. Entrées contrôlées par lyxal_core
-- (fn::validation_fields_execute) ; les limites de l'organisation sont appliquées ici et par la
-- garde de la table (fn::mail_sieve_script_refusal), qu'une écriture directe ne contourne pas.

-- ----------------------------------------------------------------------------
-- Internes : contrôle du nom, du résumé, du titulaire ; limites ; clés
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_sieve_name_check($name: any) -> object {
    LET $text = fn::validation_required_string($name, 1, 128);
    IF !$text.valid { RETURN $text; };
    -- Caractères de contrôle et séparateurs U+2028, U+2029 (RFC 5804 §1.6, RFC 9661 §2.1)
    RETURN fn::validation_regex($text.value, "^[^\\p{Cc}\\x{2028}\\x{2029}]+$");
} COMMENT "Interne : contrôle d'un nom de script par lyxal_core : chaîne de 1 à 128 caractères (espaces de bord retirés), sans caractère de contrôle ni séparateur U+2028 ou U+2029 ; résultat du premier validateur en échec, sinon du dernier ({ valid, value, code, details })";

DEFINE FUNCTION OVERWRITE fn::mail_sieve_params_error($report: object, $language: any) -> object {
    LET $lang = IF type::is_string($language) { $language } ELSE { NONE };
    LET $codes = $report.by_field.name ?? [];
    -- Nom présent mais refusé (vide, trop long, caractère de contrôle), seule erreur
    LET $named = array::len(object::keys($report.by_field)) = 1 AND array::len($codes) > 0
        AND array::all($codes, |$c| $c IN ["CORE_VALIDATION_BLANK", "CORE_VALIDATION_TOO_SHORT", "CORE_VALIDATION_TOO_LONG", "CORE_VALIDATION_FORMAT"]);
    RETURN IF $named { fn::error_result("MAIL_SIEVE_NAME_INVALID", $lang, { fields: { name: $codes } }) } ELSE { fn::error_result("MAIL_INVALID_PARAMETERS", $lang, { fields: $report.by_field }) };
} COMMENT "Interne : erreur d'un rapport de paramètres invalide d'une écriture de script ($report, $language) : MAIL_SIEVE_NAME_INVALID si seul le nom est refusé (vide, trop long, caractère de contrôle), sinon MAIL_INVALID_PARAMETERS ; détail { fields }";

DEFINE FUNCTION OVERWRITE fn::mail_sieve_summary_check($summary: any) -> object {
    LET $flag = { checks: [|$v: any| fn::validation_boolean($v)], required: true };
    RETURN fn::validation_fields_execute($summary, {
        requires: { checks: [|$v: any| fn::validation_array_length($v, 0, 64), |$v: any| array::map($v, |$r: any| fn::validation_required_string($r, 1, 64))], required: true },
        redirect: $flag, redirect_dynamic: $flag, vacation: $flag, reject: $flag, editheader: $flag, include: $flag
    }, "reject");
} COMMENT "Interne : contrôle du résumé d'un script remis par Rust ({ requires : 64 extensions de 1 à 64 caractères au plus, redirect, redirect_dynamic, vacation, reject, editheader, include : booléens exigés }) ; rapport de lyxal_core";

DEFINE FUNCTION OVERWRITE fn::mail_sieve_owner_check($account: any, $write: bool, $worker: bool) -> object {
    LET $target = fn::mail_session_account($account);
    LET $row = IF $target IS NONE { NONE } ELSE { (SELECT id, tenant, identity, state FROM ONLY $target) };
    IF $row == NONE { RETURN { code: "MAIL_ACCOUNT_NOT_FOUND" }; };
    -- Contrôle complet une fois par appel ; la lecture des scripts n'a ensuite que la règle allégée
    IF !fn::mail_can({ action: "sieve", tenant: $row.tenant, account: $row.id }) AND !($worker AND fn::mail_can({ action: "worker" })) {
        RETURN { code: "MAIL_PERMISSION_DENIED" };
    };
    IF $write AND $row.state != "active" { RETURN { code: IF $row.state = "deleting" { "MAIL_ACCOUNT_DELETING" } ELSE { "MAIL_ACCOUNT_DISABLED" } }; };
    RETURN { code: NONE, account: $row };
} COMMENT "Interne : compte visé par une fonction des scripts ($account, absent : celui de la session ; $write : écriture, compte actif exigé ; $worker : compte de service admis) : { code: NONE, account: { id, tenant, identity, state } }, ou { code } (MAIL_ACCOUNT_NOT_FOUND : absent ou invisible ; MAIL_PERMISSION_DENIED : ni titulaire avec mail.mailbox.access, ni compte de service admis ; MAIL_ACCOUNT_DELETING, MAIL_ACCOUNT_DISABLED)";

DEFINE FUNCTION OVERWRITE fn::mail_sieve_limits($tenant: record<auth_organization>, $account: record<mail_account>) -> object {
    LET $settings = fn::mail_settings_effective({ tenant: $tenant });
    LET $used = (SELECT count() AS count, math::sum(size) AS total FROM mail_sieve_script WHERE account = $account GROUP ALL)[0];
    RETURN {
        max_scripts: $settings.sieve_max_scripts, max_script_bytes: $settings.sieve_max_script_bytes, max_total_bytes: $settings.sieve_max_total_bytes,
        count: $used.count ?? 0, total: $used.total ?? 0
    };
} COMMENT "Interne : limites effectives des scripts de l'organisation ($tenant) et usage du compte ($account) : { max_scripts, max_script_bytes, max_total_bytes, count, total (octets) }";

DEFINE FUNCTION OVERWRITE fn::mail_sieve_space_code($limits: object, $replaced: option<int>, $size: int) -> option<string> {
    IF $size > $limits.max_script_bytes { RETURN "MAIL_SIEVE_SCRIPT_TOO_LARGE"; };
    IF $replaced IS NONE AND $limits.count >= $limits.max_scripts { RETURN "MAIL_SIEVE_SCRIPT_LIMIT"; };
    RETURN IF $limits.total - ($replaced ?? 0) + $size > $limits.max_total_bytes { "MAIL_SIEVE_SPACE_EXCEEDED" } ELSE { NONE };
} COMMENT "Interne : place pour un script de $size octets ($limits : fn::mail_sieve_limits ; $replaced : taille du script remplacé du même nom, NONE pour un nouveau) : NONE, ou MAIL_SIEVE_SCRIPT_TOO_LARGE, MAIL_SIEVE_SCRIPT_LIMIT, MAIL_SIEVE_SPACE_EXCEEDED";

DEFINE FUNCTION OVERWRITE fn::mail_account_addresses($account: record<mail_account>) -> object {
    -- La première est l'adresse d'envoi du compte
    LET $primary = (SELECT address, state, domain.subaddress_separator AS separator FROM ONLY (SELECT VALUE primary_address FROM ONLY $account));
    LET $own = (SELECT VALUE address FROM mail_address WHERE account = $account AND state = "active" ORDER BY address);
    LET $aliases = (SELECT VALUE address FROM mail_address WHERE targets CONTAINS $account AND state = "active" ORDER BY address);
    RETURN {
        addresses: array::distinct(array::concat(IF $primary.state = "active" { [$primary.address] } ELSE { [] }, $own, $aliases)),
        separator: $primary.separator
    };
} COMMENT "Interne : adresses qui désignent le compte $account : { addresses (adresse principale, autres adresses actives, puis alias actifs qui le visent), separator (séparateur de sous-adresse du domaine de l'adresse principale, NONE sans) }";

DEFINE FUNCTION OVERWRITE fn::mail_sieve_seen_key($account: record<mail_account>, $hash: string) -> record<mail_sieve_seen> {
    RETURN type::record("mail_sieve_seen", string::concat(<string> record::id($account), "_", $hash));
} COMMENT "Interne : identifiant d'un identifiant déjà vu (mail_sieve_seen:⟨<clé du compte>_<empreinte>⟩)";

DEFINE FUNCTION OVERWRITE fn::mail_sieve_seen_purge($limit: int) -> int {
    LET $due = (SELECT VALUE id FROM mail_sieve_seen WHERE expires_at < time::now() ORDER BY expires_at LIMIT $limit);
    IF array::len($due) = 0 { RETURN 0; };
    LET $removed = (DELETE $due RETURN BEFORE);
    IF array::len($removed) = 0 { THROW "MAIL_WRITE_FORBIDDEN"; };
    RETURN array::len($removed);
} COMMENT "Interne : identifiants déjà vus échus retirés ($limit au plus, par l'index expires_at) ; nombre retiré ; suppression filtrée : THROW MAIL_WRITE_FORBIDDEN (maintenance de fn::mail_delivery_purge)";

-- ----------------------------------------------------------------------------
-- Garde (internes, appelées par events/mail_guards.surql)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_sieve_script_refusal($previous: any, $next: any) -> option<string> {
    -- Suppression emportée par celle de l'organisation (cascade) : toujours permise
    IF $next IS NONE AND !record::exists($previous.tenant) { RETURN NONE; };
    LET $holder = (SELECT tenant, identity, state FROM ONLY ($next ?? $previous).account);
    IF $next IS NONE {
        -- Le script actif ne se supprime qu'avec son compte (purge, cascade)
        RETURN IF $previous.active AND $holder IS NOT NONE AND $holder.state != "deleting" { "MAIL_SIEVE_SCRIPT_ACTIVE" } ELSE { NONE };
    };
    IF $holder == NONE OR $holder.tenant != $next.tenant { RETURN "MAIL_WRITE_FORBIDDEN"; };
    IF $next.broken IS NOT NONE AND $next.broken.version != $next.version { RETURN "MAIL_WRITE_FORBIDDEN"; };
    IF $next.active != ($next.activated_at IS NOT NONE) { RETURN "MAIL_WRITE_FORBIDDEN"; };
    IF $previous IS NONE {
        -- Titulaire recopié du compte (règle de lecture par fiche) ; créé inactif, version 1
        IF $holder.identity IS NONE OR $next.owner != $holder.identity OR $next.version != 1 OR $next.active OR $next.broken IS NOT NONE { RETURN "MAIL_WRITE_FORBIDDEN"; };
    } ELSE {
        -- Version qui ne fait qu'avancer ; texte et résumé ne changent pas sans elle
        IF $next.version < $previous.version OR (($next.content != $previous.content OR $next.summary != $previous.summary) AND $next.version = $previous.version) { RETURN "MAIL_WRITE_FORBIDDEN"; };
        -- Compte de service : ne note que le script cassé
        IF !fn::mail_can({ action: "sieve", tenant: $next.tenant, account: $next.account })
            AND array::any(["name", "content", "summary", "version", "active", "activated_at"], |$f| $previous[$f] != $next[$f]) { RETURN "MAIL_WRITE_FORBIDDEN"; };
        IF $next.active AND !$previous.active AND $next.broken IS NOT NONE { RETURN "MAIL_SIEVE_SCRIPT_INVALID"; };
    };
    -- Écriture du titulaire (création, texte, nom, activation) : compte actif
    LET $writing = $previous IS NONE OR $next.version != $previous.version OR $next.name != $previous.name OR ($next.active AND !$previous.active);
    IF $writing AND $holder.state != "active" { RETURN IF $holder.state = "deleting" { "MAIL_ACCOUNT_DELETING" } ELSE { "MAIL_ACCOUNT_DISABLED" }; };
    IF $previous IS NOT NONE AND $next.size = $previous.size { RETURN NONE; };
    -- Limites de l'organisation, l'écriture comprise (l'événement suit l'écriture)
    LET $limits = fn::mail_sieve_limits($next.tenant, $next.account);
    RETURN IF $next.size > $limits.max_script_bytes { "MAIL_SIEVE_SCRIPT_TOO_LARGE" }
        ELSE IF $previous IS NONE AND $limits.count > $limits.max_scripts { "MAIL_SIEVE_SCRIPT_LIMIT" }
        ELSE IF $limits.total > $limits.max_total_bytes { "MAIL_SIEVE_SPACE_EXCEEDED" }
        ELSE { NONE };
} COMMENT "Interne : garde de mail_sieve_script ($previous, $next) : organisation du compte, titulaire recopié, création inactive en version 1 ; version qui ne fait qu'avancer, texte et résumé changés avec elle ; script cassé noté pour sa version ; activated_at posé avec active ; le compte de service ne change que broken ; script cassé jamais activé (MAIL_SIEVE_SCRIPT_INVALID) ; script actif supprimé seulement avec son compte (MAIL_SIEVE_SCRIPT_ACTIVE) ; création, texte, nom ou activation sur un compte actif (MAIL_ACCOUNT_DISABLED, MAIL_ACCOUNT_DELETING) ; taille, nombre et volume sous les limites de l'organisation (MAIL_SIEVE_SCRIPT_TOO_LARGE, MAIL_SIEVE_SCRIPT_LIMIT, MAIL_SIEVE_SPACE_EXCEEDED) ; NONE si l'écriture est permise";

DEFINE FUNCTION OVERWRITE fn::mail_sieve_seen_refusal($previous: any, $next: any) -> option<string> {
    IF $next IS NONE { RETURN NONE; };
    LET $holder = (SELECT tenant FROM ONLY $next.account);
    RETURN IF $holder == NONE OR $holder.tenant != $next.tenant
        OR !string::starts_with(<string> record::id($next.id), string::concat(<string> record::id($next.account), "_"))
        OR $next.expires_at > time::now() + 31d { "MAIL_WRITE_FORBIDDEN" } ELSE { NONE };
} COMMENT "Interne : garde de mail_sieve_seen ($previous, $next) : organisation du compte, identifiant tiré du compte, échéance à 31 jours au plus ; NONE si l'écriture est permise";

-- ----------------------------------------------------------------------------
-- fn::mail_sieve_script_list
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_sieve_script_list($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        account: { checks: [|$v: any| fn::validation_record($v, "mail_account")] },
        limit: { checks: [|$v: any| fn::validation_integer($v, 1, 256)], default: 32 },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field });
    };
    LET $p = $report.value;
    LET $owner = fn::mail_sieve_owner_check($p.account, false, false);
    IF $owner.code IS NOT NONE { RETURN fn::error_result($owner.code, $p.language, {}); };
    LET $rows = (SELECT id, name, name_key, active, size, version, broken, updated_at FROM mail_sieve_script WHERE account = $owner.account.id ORDER BY name_key LIMIT $p.limit + 1);
    RETURN fn::result_ok({
        items: array::map(array::slice($rows, 0, $p.limit), |$row| { script: $row.id, name: $row.name, active: $row.active, size: $row.size, version: $row.version, broken: $row.broken IS NOT NONE, updated_at: $row.updated_at }),
        has_more: array::len($rows) > $p.limit
    });
} COMMENT "Scripts Sieve d'un compte ({ account (absent : celui de la session), limit : 32, 256 au plus }), sans leur texte, par nom sans la casse : { items : [{ script, name, active, size (octets), version, broken (texte qui ne compile plus), updated_at }], has_more }. Droit : titulaire du compte";

-- ----------------------------------------------------------------------------
-- fn::mail_sieve_script_get
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_sieve_script_get($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        script: { checks: [|$v: any| fn::validation_record($v, "mail_sieve_script")] },
        account: { checks: [|$v: any| fn::validation_record($v, "mail_account")] },
        name: { checks: [|$v: any| fn::validation_required_string($v, 1, 128)] },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    -- Un script, ou un nom (dans un compte)
    IF !$report.valid OR ($report.value.script IS NONE) = ($report.value.name IS NONE) OR ($report.value.script IS NOT NONE AND $report.value.account IS NOT NONE) {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: IF $report.valid { { script: ["script_or_name"] } } ELSE { $report.by_field } });
    };
    LET $p = $report.value;
    LET $found = IF $p.script IS NOT NONE { (SELECT VALUE account FROM ONLY $p.script) } ELSE { $p.account };
    IF $p.script IS NOT NONE AND $found IS NONE { RETURN fn::error_result("MAIL_SIEVE_SCRIPT_NOT_FOUND", $p.language, {}); };
    LET $owner = fn::mail_sieve_owner_check($found, false, true);
    IF $owner.code IS NOT NONE { RETURN fn::error_result($owner.code, $p.language, {}); };
    LET $row = IF $p.script IS NOT NONE {
        (SELECT id, name, content, active, size, version, summary, broken FROM ONLY $p.script)
    } ELSE {
        (SELECT id, name, content, active, size, version, summary, broken FROM ONLY mail_sieve_script WHERE account = $owner.account.id AND name_key = fn::sanitize_lowercase($p.name) LIMIT 1)
    };
    IF $row == NONE { RETURN fn::error_result("MAIL_SIEVE_SCRIPT_NOT_FOUND", $p.language, {}); };
    RETURN fn::result_ok({ script: $row.id, name: $row.name, content: $row.content, active: $row.active, size: $row.size, version: $row.version, summary: $row.summary, broken: $row.broken IS NOT NONE });
} COMMENT "Script Sieve avec son texte ({ script }, ou { account (absent : celui de la session), name : sans la casse }) : { script, name, content, active, size, version, summary, broken } ; absent ou invisible : MAIL_SIEVE_SCRIPT_NOT_FOUND. Droit : titulaire du compte, compte de service ; jamais l'administrateur (décision M11)";

-- ----------------------------------------------------------------------------
-- fn::mail_sieve_script_put
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_sieve_script_put($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        account: { checks: [|$v: any| fn::validation_record($v, "mail_account")] },
        name: { checks: [|$v: any| fn::mail_sieve_name_check($v)], required: true },
        content: { checks: [|$v: any| fn::validation_max_length($v, 1048576)], required: true },
        summary: { checks: [|$v: any| fn::mail_sieve_summary_check($v)], required: true },
        version: { checks: [|$v: any| fn::validation_integer($v, 1, NONE)] },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid {
        RETURN fn::mail_sieve_params_error($report, $params.language);
    };
    LET $p = $report.value;
    LET $owner = fn::mail_sieve_owner_check($p.account, true, false);
    IF $owner.code IS NOT NONE { RETURN fn::error_result($owner.code, $p.language, {}); };
    LET $account = $owner.account;
    LET $existing = (SELECT id, version, size FROM ONLY mail_sieve_script WHERE account = $account.id AND name_key = fn::sanitize_lowercase($p.name) LIMIT 1);
    -- Version attendue (écriture conditionnelle) : le texte a changé depuis sa lecture
    IF $p.version IS NOT NONE AND ($existing IS NONE OR $existing.version != $p.version) {
        RETURN fn::error_result("MAIL_SIEVE_VERSION_CONFLICT", $p.language, { version: $existing.version });
    };
    LET $size = array::len(<array><bytes> $p.content);
    LET $limits = fn::mail_sieve_limits($account.tenant, $account.id);
    LET $space = fn::mail_sieve_space_code($limits, $existing.size, $size);
    IF $space IS NOT NONE {
        RETURN fn::error_result($space, $p.language, { size: $size, max_scripts: $limits.max_scripts, max_script_bytes: $limits.max_script_bytes, max_total_bytes: $limits.max_total_bytes });
    };
    LET $written = IF $existing IS NONE {
        (CREATE ONLY type::record("mail_sieve_script", string::concat("s", string::replace(<string> rand::uuid::v7(), "-", ""))) CONTENT {
            tenant: $account.tenant, account: $account.id, owner: $account.identity, name: $p.name, content: $p.content, summary: $p.summary
        })
    } ELSE {
        (UPDATE ONLY $existing.id SET name = $p.name, content = $p.content, summary = $p.summary, version = $existing.version + 1, broken = NONE)
    };
    IF $written == NONE { RETURN fn::error_result("MAIL_WRITE_FORBIDDEN", $p.language, { table: "mail_sieve_script" }); };
    RETURN fn::result_ok({ script: $written.id, created: $existing IS NONE, version: $written.version });
} COMMENT "Écrit un script Sieve compilé par Rust ({ account (absent : celui de la session), name (1 à 128 caractères, sans caractère de contrôle), content (texte), summary (résumé de la compilation), version (attendue : sinon MAIL_SIEVE_VERSION_CONFLICT) }) : crée le script (inactif), ou remplace le texte du script de même nom sans la casse (version + 1, script cassé effacé ; un script actif le reste et publie mail.sieve.activated) ; taille (MAIL_SIEVE_SCRIPT_TOO_LARGE), nombre (MAIL_SIEVE_SCRIPT_LIMIT) et volume (MAIL_SIEVE_SPACE_EXCEEDED) contrôlés ; nom refusé : MAIL_SIEVE_NAME_INVALID ; { script, created, version }. Droit : titulaire du compte";

-- ----------------------------------------------------------------------------
-- fn::mail_sieve_script_space
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_sieve_script_space($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        account: { checks: [|$v: any| fn::validation_record($v, "mail_account")] },
        name: { checks: [|$v: any| fn::validation_required_string($v, 1, 128)], required: true },
        size: { checks: [|$v: any| fn::validation_integer($v, 0, NONE)], required: true },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field });
    };
    LET $p = $report.value;
    LET $owner = fn::mail_sieve_owner_check($p.account, false, false);
    IF $owner.code IS NOT NONE { RETURN fn::error_result($owner.code, $p.language, {}); };
    LET $replaced = (SELECT VALUE size FROM ONLY mail_sieve_script WHERE account = $owner.account.id AND name_key = fn::sanitize_lowercase($p.name) LIMIT 1);
    LET $code = fn::mail_sieve_space_code(fn::mail_sieve_limits($owner.account.tenant, $owner.account.id), $replaced, $p.size);
    RETURN fn::result_ok({ allowed: $code IS NONE, code: $code });
} COMMENT "Place pour un script (HAVESPACE de ManageSieve : { account (absent : celui de la session), name, size (octets) }), le script de même nom remplacé compris : { allowed, code (NONE, MAIL_SIEVE_SCRIPT_LIMIT, MAIL_SIEVE_SCRIPT_TOO_LARGE, MAIL_SIEVE_SPACE_EXCEEDED) }. Droit : titulaire du compte";

-- ----------------------------------------------------------------------------
-- fn::mail_sieve_script_activate
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_sieve_script_activate($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        account: { checks: [|$v: any| fn::validation_record($v, "mail_account")] },
        script: { checks: [|$v: any| fn::validation_record($v, "mail_sieve_script")] },
        name: { checks: [|$v: any| fn::validation_required_string($v, 1, 128)] },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    -- Un script, ou un nom (dans un compte), ou aucun des deux (désactivation)
    IF !$report.valid OR ($report.value.script IS NOT NONE AND $report.value.name IS NOT NONE) {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: IF $report.valid { { script: ["script_or_name"] } } ELSE { $report.by_field } });
    };
    LET $p = $report.value;
    -- Projections sans le texte : l'activation ne lit ni ne rend jamais content (SETACTIVE)
    LET $found = IF $p.script IS NONE { NONE } ELSE { (SELECT id, account, version, broken FROM ONLY $p.script) };
    IF $p.script IS NOT NONE AND ($found == NONE OR ($p.account IS NOT NONE AND $p.account != $found.account)) { RETURN fn::error_result("MAIL_SIEVE_SCRIPT_NOT_FOUND", $p.language, {}); };
    LET $owner = fn::mail_sieve_owner_check($found.account ?? $p.account, true, false);
    IF $owner.code IS NOT NONE { RETURN fn::error_result($owner.code, $p.language, {}); };
    LET $row = IF $p.name IS NONE { $found } ELSE {
        (SELECT id, account, version, broken FROM ONLY mail_sieve_script WHERE account = $owner.account.id AND name_key = fn::sanitize_lowercase($p.name) LIMIT 1)
    };
    IF $p.name IS NOT NONE AND $row == NONE { RETURN fn::error_result("MAIL_SIEVE_SCRIPT_NOT_FOUND", $p.language, {}); };
    IF $row IS NOT NONE AND $row.broken IS NOT NONE { RETURN fn::error_result("MAIL_SIEVE_SCRIPT_INVALID", $p.language, { version: $row.version }); };
    LET $previous = (SELECT VALUE id FROM ONLY mail_sieve_script WHERE active_account = $owner.account.id LIMIT 1);
    IF $previous = $row.id { RETURN fn::result_ok({ active: $previous, previous: $previous }); };
    -- Une transaction : l'ancien désactivé d'abord (un seul actif par compte, index unique)
    IF $previous IS NOT NONE {
        LET $off = (UPDATE ONLY $previous SET active = false, activated_at = NONE RETURN id);
        IF $off == NONE { RETURN fn::error_result("MAIL_WRITE_FORBIDDEN", $p.language, { table: "mail_sieve_script" }); };
    };
    IF $row IS NOT NONE {
        LET $on = (UPDATE ONLY $row.id SET active = true, activated_at = time::now() RETURN id);
        IF $on == NONE { THROW "MAIL_WRITE_FORBIDDEN"; };
    };
    RETURN fn::result_ok({ active: $row.id, previous: $previous });
} COMMENT "Active un script Sieve du compte, ou aucun ({ script, ou name (sans la casse, dans le compte : SETACTIVE de ManageSieve), ou ni l'un ni l'autre : désactive le script actif ; account (absent : celui du script, sinon de la session) }) dans une transaction, sans lire le texte : l'ancien script actif est désactivé (mail.sieve.deactivated), le nouveau activé (mail.sieve.activated) ; script et nom ensemble : MAIL_INVALID_PARAMETERS ; absent ou d'un autre compte : MAIL_SIEVE_SCRIPT_NOT_FOUND ; script qui ne compile plus : MAIL_SIEVE_SCRIPT_INVALID ; { active (script actif ou NONE), previous (ancien script actif ou NONE) }. Droit : titulaire du compte";

-- ----------------------------------------------------------------------------
-- fn::mail_sieve_script_rename
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_sieve_script_rename($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        script: { checks: [|$v: any| fn::validation_record($v, "mail_sieve_script")], required: true },
        name: { checks: [|$v: any| fn::mail_sieve_name_check($v)], required: true },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid {
        RETURN fn::mail_sieve_params_error($report, $params.language);
    };
    LET $p = $report.value;
    LET $row = (SELECT id, account, name FROM ONLY $p.script);
    IF $row == NONE { RETURN fn::error_result("MAIL_SIEVE_SCRIPT_NOT_FOUND", $p.language, {}); };
    LET $owner = fn::mail_sieve_owner_check($row.account, true, false);
    IF $owner.code IS NOT NONE { RETURN fn::error_result($owner.code, $p.language, {}); };
    LET $taken = (SELECT VALUE id FROM ONLY mail_sieve_script WHERE account = $row.account AND name_key = fn::sanitize_lowercase($p.name) LIMIT 1);
    IF $taken IS NOT NONE AND $taken != $row.id { RETURN fn::error_result("MAIL_SIEVE_SCRIPT_EXISTS", $p.language, { script: <string> record::id($taken) }); };
    LET $renamed = (UPDATE ONLY $row.id SET name = $p.name);
    IF $renamed == NONE { RETURN fn::error_result("MAIL_WRITE_FORBIDDEN", $p.language, { table: "mail_sieve_script" }); };
    RETURN fn::result_ok({ script: $renamed.id, name: $renamed.name });
} COMMENT "Renomme un script Sieve ({ script, name }) ; nom pris par un autre script du compte, sans la casse : MAIL_SIEVE_SCRIPT_EXISTS (détail script : sa clé) ; nom refusé : MAIL_SIEVE_NAME_INVALID ; texte et version inchangés ; { script, name }. Droit : titulaire du compte";

-- ----------------------------------------------------------------------------
-- fn::mail_sieve_script_delete
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_sieve_script_delete($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        script: { checks: [|$v: any| fn::validation_record($v, "mail_sieve_script")], required: true },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field });
    };
    LET $p = $report.value;
    LET $row = (SELECT id, account, active FROM ONLY $p.script);
    IF $row == NONE { RETURN fn::error_result("MAIL_SIEVE_SCRIPT_NOT_FOUND", $p.language, {}); };
    LET $owner = fn::mail_sieve_owner_check($row.account, true, false);
    IF $owner.code IS NOT NONE { RETURN fn::error_result($owner.code, $p.language, {}); };
    IF $row.active { RETURN fn::error_result("MAIL_SIEVE_SCRIPT_ACTIVE", $p.language, {}); };
    LET $deleted = (DELETE ONLY $row.id RETURN BEFORE);
    IF $deleted == NONE { RETURN fn::error_result("MAIL_WRITE_FORBIDDEN", $p.language, { table: "mail_sieve_script" }); };
    RETURN fn::result_ok({ script: $deleted.id });
} COMMENT "Supprime un script Sieve ({ script }) ; le script actif ne se supprime pas (MAIL_SIEVE_SCRIPT_ACTIVE : désactiver d'abord) ; { script }. Droit : titulaire du compte";

-- ----------------------------------------------------------------------------
-- fn::mail_sieve_prepare
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_sieve_prepare($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        account: { checks: [|$v: any| fn::validation_record($v, "mail_account")], required: true },
        script: { checks: [|$v: any| fn::validation_record($v, "mail_sieve_script")], required: true },
        version: { checks: [|$v: any| fn::validation_integer($v, 1, NONE)], required: true },
        content: { checks: [|$v: any| fn::validation_boolean($v)], default: true },
        mailboxes: { checks: [|$v: any| fn::validation_boolean($v)], default: false },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field });
    };
    LET $p = $report.value;
    IF !fn::mail_can({ action: "worker" }) { RETURN fn::error_result("MAIL_PERMISSION_DENIED", $p.language, {}); };
    LET $row = (SELECT id, account, content, version, broken FROM ONLY $p.script);
    IF $row == NONE OR $row.account != $p.account { RETURN fn::error_result("MAIL_SIEVE_SCRIPT_NOT_FOUND", $p.language, {}); };
    IF !record::exists($p.account) { RETURN fn::error_result("MAIL_ACCOUNT_NOT_FOUND", $p.language, {}); };
    LET $known = fn::mail_account_addresses($p.account);
    RETURN fn::result_ok({
        script: $row.id, version: $row.version, broken: $row.broken IS NOT NONE,
        content: IF $p.content OR $row.version != $p.version { $row.content } ELSE { NONE },
        addresses: $known.addresses, separator: $known.separator,
        mailboxes: IF $p.mailboxes { (SELECT id, path, role FROM mail_mailbox WHERE account = $p.account ORDER BY path) } ELSE { NONE }
    });
} COMMENT "Préparation de l'exécution d'un script par la remise ({ account, script, version (celle du cache du nœud), content (vrai par défaut ; faux si le nœud a le texte), mailboxes (faux par défaut) }) : { script, version (la plus récente), broken, content (texte, rendu aussi quand la version a changé), addresses (adresse principale, autres adresses actives, puis alias actifs qui le désignent), separator (séparateur de sous-adresse du domaine de l'adresse principale, NONE sans), mailboxes ([{ id, path, role }] si demandés) } ; script d'un autre compte : MAIL_SIEVE_SCRIPT_NOT_FOUND. Droit : session système, compte de service";

-- ----------------------------------------------------------------------------
-- fn::mail_sieve_seen_claim
-- ----------------------------------------------------------------------------
-- Lecture et réservation dans une seule transaction : deux remises simultanées (même compte,
-- même correspondant, même nœud ou deux nœuds) écrivent la même fiche ; la transaction perdante
-- échoue en conflit, est rejouée par l'appelant et lit alors la réservation de l'autre (« déjà
-- vu »). Réservation courte (15 minutes au plus) : l'inscription de la remise (dans sa
-- transaction, fn::mail_delivery_commit) pose l'échéance de la période ; une remise qui
-- n'inscrit pas l'identifiant (réponse d'absence non envoyée, exécution arrêtée) le libère à la
-- fin de la réservation.

DEFINE FUNCTION OVERWRITE fn::mail_sieve_seen_claim($params: object) {
    LET $now = time::now();
    LET $report = fn::validation_fields_execute($params, {
        account: { checks: [|$v: any| fn::validation_record($v, "mail_account")], required: true },
        delivery_key: { checks: [|$v: any| fn::validation_hexadecimal($v, 64, 64, false)], required: true },
        hash: { checks: [|$v: any| fn::validation_hexadecimal($v, 32, 32, false)], required: true },
        expires_at: { checks: [|$v: any| fn::validation_datetime($v, $now, $now + 31d)], required: true },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field });
    };
    LET $p = $report.value;
    IF !fn::mail_can({ action: "worker" }) { RETURN fn::error_result("MAIL_PERMISSION_DENIED", $p.language, {}); };
    LET $account = (SELECT id, tenant FROM ONLY $p.account);
    IF $account == NONE { RETURN fn::error_result("MAIL_ACCOUNT_NOT_FOUND", $p.language, { account: <string> $p.account }); };
    LET $key = fn::mail_sieve_seen_key($account.id, fn::sanitize_lowercase($p.hash));
    LET $delivery = fn::sanitize_lowercase($p.delivery_key);
    LET $known = (SELECT expires_at, delivery FROM ONLY $key);
    -- Vu (inscrit par une remise, ou réservé par une autre remise) et non échu
    IF $known IS NOT NONE AND $known.expires_at > $now AND $known.delivery != $delivery { RETURN fn::result_ok({ seen: true }); };
    LET $lease = IF $p.expires_at < $now + 15m { $p.expires_at } ELSE { $now + 15m };
    LET $claimed = (UPSERT ONLY $key SET tenant = $account.tenant, account = $account.id, expires_at = $lease, delivery = $delivery);
    IF $claimed == NONE { RETURN fn::error_result("MAIL_WRITE_FORBIDDEN", $p.language, { table: "mail_sieve_seen" }); };
    RETURN fn::result_ok({ seen: false });
} COMMENT "Réserve un identifiant déjà vu d'un compte pour une remise ({ account, delivery_key (empreinte de la remise, 64 chiffres hexadécimaux), hash (empreinte de l'identifiant, 32 chiffres hexadécimaux, calculée en Rust), expires_at (échéance de la période, 31 jours au plus) }) : identifiant non échu inscrit ou réservé par une autre remise : { seen: true }, rien n'est écrit ; sinon réservé pour cette remise jusqu'à expires_at, 15 minutes au plus (l'inscription de la remise pose l'échéance de la période) : { seen: false } ; même remise rejouée : réservation renouvelée, { seen: false }. Lecture et écriture dans une transaction : de deux remises simultanées, une seule voit l'identifiant non vu (l'autre échoue en conflit, rejouée par l'appelant). Droit : session système, compte de service";

-- ----------------------------------------------------------------------------
-- fn::mail_sieve_script_broken
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_sieve_script_broken($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        script: { checks: [|$v: any| fn::validation_record($v, "mail_sieve_script")], required: true },
        version: { checks: [|$v: any| fn::validation_integer($v, 1, NONE)], required: true },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field });
    };
    LET $p = $report.value;
    IF !fn::mail_can({ action: "worker" }) { RETURN fn::error_result("MAIL_PERMISSION_DENIED", $p.language, {}); };
    LET $row = (SELECT id, version, broken FROM ONLY $p.script);
    IF $row == NONE { RETURN fn::error_result("MAIL_SIEVE_SCRIPT_NOT_FOUND", $p.language, {}); };
    -- Texte réécrit depuis : la nouvelle version sera compilée à son tour
    IF $row.version != $p.version OR $row.broken IS NOT NONE { RETURN fn::result_ok({ marked: false }); };
    LET $marked = (UPDATE ONLY $row.id SET broken = { version: $row.version, at: time::now() });
    IF $marked == NONE { RETURN fn::error_result("MAIL_WRITE_FORBIDDEN", $p.language, { table: "mail_sieve_script" }); };
    RETURN fn::result_ok({ marked: true });
} COMMENT "Note qu'un script ne compile plus ({ script, version : celle qui a échoué }) : broken posé si la version est encore la sienne (sinon rien : { marked: false }) ; un script cassé n'est plus rendu par fn::mail_recipient_resolve et ne s'active pas ; effacé à la réécriture du texte ; { marked }. Droit : session système, compte de service";

-- ----------------------------------------------------------------------------
-- fn::mail_sieve_redirect_list
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_sieve_redirect_list($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        tenant: { checks: [|$v: any| fn::validation_record($v, "auth_organization")], required: true },
        limit: { checks: [|$v: any| fn::validation_integer($v, 1, 500)], default: 100 },
        after: { checks: [|$v: any| fn::validation_record($v, "mail_sieve_script")] },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field });
    };
    LET $p = $report.value;
    IF !fn::mail_can({ action: "manage", tenant: $p.tenant }) { RETURN fn::error_result("MAIL_PERMISSION_DENIED", $p.language, {}); };
    LET $rows = (SELECT id, account, activated_at, summary FROM mail_sieve_script
        WHERE tenant = $p.tenant AND active = true AND (summary.redirect OR summary.redirect_dynamic) AND ($p.after IS NONE OR id > $p.after)
        ORDER BY id LIMIT $p.limit + 1);
    LET $page = array::slice($rows, 0, $p.limit);
    RETURN fn::result_ok({
        items: array::map($page, |$row| { account: $row.account, script: $row.id, activated_at: $row.activated_at, redirect_dynamic: $row.summary.redirect_dynamic }),
        next: IF array::len($rows) > $p.limit { array::last($page).id } ELSE { NONE }
    });
} COMMENT "Comptes de l'organisation dont le script actif redirige (question Q2 : { tenant, limit : 100, 500 au plus, after : curseur }) : { items : [{ account, script, activated_at, redirect_dynamic (cible tirée d'une variable) }], next } ; ni nom, ni texte, ni adresse de destination (décision M11). Droit : administrateur du courrier de l'organisation (mail.domain.manage), session système";
