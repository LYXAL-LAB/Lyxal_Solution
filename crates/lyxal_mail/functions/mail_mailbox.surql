-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- FONCTIONS : dossiers
-- MODULE    : lyxal_mail
-- ============================================================================
-- Lus et écrits par le titulaire du compte (et le compte de service), jamais par
-- l'administrateur de l'organisation (décision M11). Un dossier invisible est introuvable. Un
-- chemin se met en forme une fois (fn::mail_mailbox_path_parse : espaces Unicode normalisés, segments nettoyés, INBOX
-- quelle que soit sa casse) ; créer ou renommer vers un chemin crée ses parents manquants dans la
-- même transaction (lot 8, décision I12, CREATE et RENAME d'IMAP).

-- ----------------------------------------------------------------------------
-- fn::mail_mailbox_create
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_mailbox_create($params: object) {
    LET $report = fn::validation_object_execute($params, {
        fields: {
            account: { pipeline: [{ rule: "record", options: { expected_table: "mail_account" } }] },
            name: { pipeline: [{ rule: "required_string", options: { min_length: 1, max_length: 255 } }] },
            parent: { pipeline: [{ rule: "record", options: { expected_table: "mail_mailbox" } }] },
            path: { pipeline: [{ rule: "required_string", options: { min_length: 1, max_length: 4096 } }] },
            role: { pipeline: [{ rule: "enum", options: { allowed: ["drafts", "sent", "junk", "trash", "archive"], case_sensitive: true } }] },
            language: { pipeline: [{ rule: "language_code", options: { allow_alpha3: false } }], default: "fr" }
        },
        unknown_keys: "reject"
    }, 20);
    -- Un nom (et son parent), ou un chemin complet
    IF !$report.valid OR ($report.value.path IS NONE) = ($report.value.name IS NONE) OR ($report.value.path IS NOT NONE AND $report.value.parent IS NOT NONE) {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: IF $report.valid { { path: ["name_or_path"] } } ELSE { $report.by_field } });
    };
    LET $p = fn::sanitize_object_execute($report.value, { fields: { name: { pipeline: [{ rule: "normalize_unicode", options: { collapse_whitespace: false } }, { rule: "remove_control_chars", options: { preserve_layout: false } }, { rule: "trim" }] } }, unknown_keys: "keep" }, 20);
    -- Nom : un segment de chemin, sans « / » ni caractère joker IMAP (« * », « % »)
    IF $p.name IS NOT NONE AND (!fn::validation_regex($p.name, "^[^/*%]+$").valid OR !fn::validation_max_length($p.name, 255).valid) {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", $p.language, { fields: { name: ["format"] } });
    };
    LET $above = IF $p.parent IS NONE { NONE } ELSE { (SELECT id, account, path FROM ONLY $p.parent) };
    IF $p.parent IS NOT NONE AND $above == NONE { RETURN fn::error_result("MAIL_MAILBOX_NOT_FOUND", $p.language, { mailbox: <string> $p.parent }); };
    IF $above IS NOT NONE AND $p.account IS NOT NONE AND $p.account != $above.account {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", $p.language, { fields: { parent: ["other_account"] } });
    };
    LET $parsed = fn::mail_mailbox_path_parse($p.path ?? (IF $above IS NONE { $p.name } ELSE { string::concat($above.path, "/", $p.name) }));
    IF !$parsed.valid { RETURN fn::error_result("MAIL_INVALID_PARAMETERS", $p.language, { fields: IF $p.path IS NONE { { name: [$parsed.reason] } } ELSE { { path: [$parsed.reason] } } }); };
    LET $target = fn::mail_session_account($p.account ?? $above.account);
    LET $account = IF $target IS NONE { NONE } ELSE { (SELECT id, tenant, identity, state FROM ONLY $target) };
    IF $account == NONE { RETURN fn::error_result("MAIL_ACCOUNT_NOT_FOUND", $p.language, {}); };
    IF !fn::mail_can({ action: "mailbox", tenant: $account.tenant, account: $account.id }) { RETURN fn::error_result("MAIL_PERMISSION_DENIED", $p.language, {}); };
    IF $account.state != "active" { RETURN fn::error_result(IF $account.state = "deleting" { "MAIL_ACCOUNT_DELETING" } ELSE { "MAIL_ACCOUNT_DISABLED" }, $p.language, {}); };
    -- INBOX (quelle que soit sa casse : fn::mail_mailbox_path_parse) est toujours celui du compte
    IF array::len(SELECT VALUE id FROM mail_mailbox WHERE account = $account.id AND path = $parsed.path LIMIT 1) > 0 {
        RETURN fn::error_result("MAIL_MAILBOX_EXISTS", $p.language, {});
    };
    IF $p.role IS NOT NONE AND array::len(SELECT VALUE id FROM mail_mailbox WHERE account = $account.id AND role = $p.role LIMIT 1) > 0 {
        RETURN fn::error_result("MAIL_MAILBOX_ROLE_TAKEN", $p.language, { role: $p.role });
    };
    -- Parents manquants créés d'abord (chemin), puis le dossier, avec son rôle
    LET $count = array::len($parsed.segments);
    LET $parents = fn::mail_mailbox_ensure($account, array::slice($parsed.segments, 0, $count - 1), 1);
    IF $parents.code IS NOT NONE { RETURN fn::error_result($parents.code, $p.language, $parents.details); };
    LET $modseq = fn::mail_modseq_next($account.id);
    LET $created = (CREATE ONLY mail_mailbox CONTENT {
        tenant: $account.tenant, account: $account.id, owner: $account.identity, parent: $parents.parent, name: $parsed.segments[$count - 1], path: $parsed.path, role: $p.role,
        uid_validity: (SELECT VALUE uid_validity_next FROM ONLY $account.id), modseq: $modseq, highest_modseq: $modseq
    });
    IF $created == NONE { RETURN fn::error_result("MAIL_WRITE_FORBIDDEN", $p.language, { table: "mail_mailbox" }); };
    RETURN fn::result_ok($created);
} COMMENT "Crée un dossier ({ name et parent, ou path (chemin complet, segments séparés par « / », 16 au plus ; un « / » final est ignoré : CREATE d'IMAP) ; role (drafts, sent, junk, trash, archive) ; account (absent : celui du parent, sinon celui de la session) }) : les parents manquants d'un chemin sont créés dans la même transaction, le rôle va au dernier dossier ; UIDVALIDITY tirée du compteur du compte (un dossier recréé sous un ancien nom en reçoit une plus grande) ; chaque dossier créé est abonné ; INBOX réservé quelle que soit sa casse (MAIL_MAILBOX_EXISTS), MAIL_MAILBOX_ROLE_TAKEN, MAIL_MAILBOX_LIMIT (parents compris). Droit : titulaire du compte";

-- ----------------------------------------------------------------------------
-- fn::mail_mailbox_get
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_mailbox_get($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        mailbox: { checks: [|$v: any| fn::validation_record($v, "mail_mailbox")], required: true },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field });
    };
    LET $p = $report.value;
    LET $mailbox = (SELECT * FROM ONLY $p.mailbox);
    IF $mailbox == NONE { RETURN fn::error_result("MAIL_MAILBOX_NOT_FOUND", $p.language, { mailbox: <string> $p.mailbox }); };
    -- Contrôle complet une fois par appel (min_aal compris) : la lecture du dossier n'a passé que la règle allégée
    IF !fn::mail_can({ action: "mailbox", tenant: $mailbox.tenant, account: $mailbox.account }) { RETURN fn::error_result("MAIL_PERMISSION_DENIED", $p.language, {}); };
    LET $max = fn::mail_settings_effective({ tenant: $mailbox.tenant }).max_keywords_per_mailbox;
    RETURN fn::result_ok(object::extend($mailbox, { keywords_full: array::len($mailbox.keywords) >= $max }));
} COMMENT "Dossier ({ mailbox }) et ses compteurs tenus (total, unseen, deleted_count, size, uid_next, uid_validity, highest_modseq), mots-clés en usage (keywords) et keywords_full (limite de l'organisation atteinte : aucun mot-clé nouveau, \\* retiré de PERMANENTFLAGS). Droit : titulaire du compte";

-- ----------------------------------------------------------------------------
-- fn::mail_mailbox_list
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_mailbox_list($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        account: { checks: [|$v: any| fn::validation_record($v, "mail_account")] },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field });
    };
    LET $p = $report.value;
    LET $target = fn::mail_session_account($p.account);
    LET $account = IF $target IS NONE { NONE } ELSE { (SELECT id, tenant FROM ONLY $target) };
    IF $account == NONE { RETURN fn::error_result("MAIL_ACCOUNT_NOT_FOUND", $p.language, {}); };
    IF !fn::mail_can({ action: "mailbox", tenant: $account.tenant, account: $account.id }) { RETURN fn::error_result("MAIL_PERMISSION_DENIED", $p.language, {}); };
    LET $max = fn::mail_settings_effective({ tenant: $account.tenant }).max_keywords_per_mailbox;
    RETURN fn::result_ok(array::map((SELECT * FROM mail_mailbox WHERE account = $account.id ORDER BY path, id), |$box| object::extend($box, { keywords_full: array::len($box.keywords) >= $max })));
} COMMENT "Dossiers d'un compte ({ account }, absent : celui de la session), triés par chemin, compteurs compris (lus tels quels, aucun calcul), mots-clés en usage et keywords_full (comme fn::mail_mailbox_get). Droit : titulaire du compte";

-- ----------------------------------------------------------------------------
-- fn::mail_mailbox_update
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_mailbox_update($params: object) {
    LET $report = fn::validation_object_execute($params, {
        fields: {
            mailbox: { pipeline: [{ rule: "record", options: { expected_table: "mail_mailbox" } }], required: true },
            name: { pipeline: [{ rule: "required_string", options: { min_length: 1, max_length: 255 } }] },
            parent: { pipeline: [{ rule: "record", options: { expected_table: "mail_mailbox" } }] },
            path: { pipeline: [{ rule: "required_string", options: { min_length: 1, max_length: 4096 } }] },
            role: { pipeline: [{ rule: "enum", options: { allowed: ["drafts", "sent", "junk", "trash", "archive"], case_sensitive: true } }] },
            sort_order: { pipeline: [{ rule: "integer", options: { min_value: 0, max_value: 2147483647 } }] },
            clear: { pipeline: [{ rule: "array_of_strings", options: { allow_empty: true } }, { rule: "each", options: { pipeline: [{ rule: "enum", options: { allowed: ["parent", "role"], case_sensitive: true } }] } }], default: [] },
            language: { pipeline: [{ rule: "language_code", options: { allow_alpha3: false } }], default: "fr" }
        },
        unknown_keys: "reject"
    }, 20);
    -- Un chemin complet remplace nom et parent
    IF !$report.valid OR ($report.value.path IS NOT NONE AND ($report.value.name IS NOT NONE OR $report.value.parent IS NOT NONE OR "parent" IN $report.value.clear)) {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: IF $report.valid { { path: ["name_or_path"] } } ELSE { $report.by_field } });
    };
    LET $p = fn::sanitize_object_execute($report.value, { fields: { name: { pipeline: [{ rule: "normalize_unicode", options: { collapse_whitespace: false } }, { rule: "remove_control_chars", options: { preserve_layout: false } }, { rule: "trim" }] } }, unknown_keys: "keep" }, 20);
    IF $p.name IS NOT NONE AND (!fn::validation_regex($p.name, "^[^/*%]+$").valid OR !fn::validation_max_length($p.name, 255).valid) {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", $p.language, { fields: { name: ["format"] } });
    };
    LET $mailbox = (SELECT * FROM ONLY $p.mailbox);
    IF $mailbox == NONE { RETURN fn::error_result("MAIL_MAILBOX_NOT_FOUND", $p.language, { mailbox: <string> $p.mailbox }); };
    -- Contrôle complet une fois par appel (min_aal compris) : la lecture du dossier n'a passé que la règle allégée
    IF !fn::mail_can({ action: "mailbox", tenant: $mailbox.tenant, account: $mailbox.account }) { RETURN fn::error_result("MAIL_PERMISSION_DENIED", $p.language, {}); };
    LET $holder = (SELECT id, tenant, identity, state FROM ONLY $mailbox.account);
    IF $holder.state != "active" { RETURN fn::error_result(IF $holder.state = "deleting" { "MAIL_ACCOUNT_DELETING" } ELSE { "MAIL_ACCOUNT_DISABLED" }, $p.language, {}); };
    -- Nouveau chemin : donné, ou calculé depuis le nom et le parent
    LET $parent_id = IF "parent" IN $p.clear { NONE } ELSE { $p.parent ?? $mailbox.parent };
    LET $above = IF $p.path IS NOT NONE OR $parent_id IS NONE { NONE } ELSE { (SELECT id, account, path FROM ONLY $parent_id) };
    IF $p.path IS NONE AND $parent_id IS NOT NONE AND ($above == NONE OR $above.account != $mailbox.account) { RETURN fn::error_result("MAIL_MAILBOX_NOT_FOUND", $p.language, { mailbox: <string> $parent_id }); };
    LET $name = $p.name ?? $mailbox.name;
    LET $parsed = fn::mail_mailbox_path_parse($p.path ?? (IF $above IS NONE { $name } ELSE { string::concat($above.path, "/", $name) }));
    IF !$parsed.valid { RETURN fn::error_result("MAIL_INVALID_PARAMETERS", $p.language, { fields: IF $p.path IS NONE { { name: [$parsed.reason] } } ELSE { { path: [$parsed.reason] } } }); };
    LET $path = $parsed.path;
    LET $role = IF "role" IN $p.clear { NONE } ELSE { $p.role ?? $mailbox.role };
    -- La boîte de réception ne se renomme ni ne se déplace (RENAME INBOX refusé, X4), et garde son rôle
    IF $mailbox.role = "inbox" AND ($path != $mailbox.path OR $role != "inbox") { RETURN fn::error_result("MAIL_MAILBOX_PROTECTED", $p.language, {}); };
    -- Un déplacement sous lui-même ou sous un de ses sous-dossiers ferait une boucle
    IF string::starts_with($path, string::concat($mailbox.path, "/")) { RETURN fn::error_result("MAIL_INVALID_PARAMETERS", $p.language, { fields: { parent: ["cycle"] } }); };
    IF $path != $mailbox.path AND array::len(SELECT VALUE id FROM mail_mailbox WHERE account = $mailbox.account AND path = $path LIMIT 1) > 0 {
        RETURN fn::error_result("MAIL_MAILBOX_EXISTS", $p.language, {});
    };
    IF $role IS NOT NONE AND $role != $mailbox.role AND array::len(SELECT VALUE id FROM mail_mailbox WHERE account = $mailbox.account AND role = $role LIMIT 1) > 0 {
        RETURN fn::error_result("MAIL_MAILBOX_ROLE_TAKEN", $p.language, { role: $role });
    };
    LET $sort_order = $p.sort_order ?? $mailbox.sort_order;
    IF $path = $mailbox.path AND $role = $mailbox.role AND $sort_order = $mailbox.sort_order { RETURN fn::result_ok($mailbox); };
    -- Chemin donné : parents manquants créés dans la transaction
    LET $count = array::len($parsed.segments);
    LET $parents = IF $path = $mailbox.path { { code: NONE, parent: $mailbox.parent } } ELSE { fn::mail_mailbox_ensure($holder, array::slice($parsed.segments, 0, $count - 1), 0) };
    IF $parents.code IS NOT NONE { RETURN fn::error_result($parents.code, $p.language, $parents.details); };
    LET $modseq = fn::mail_modseq_next($mailbox.account);
    LET $updated = (UPDATE ONLY $mailbox.id SET name = $parsed.segments[$count - 1], parent = $parents.parent, path = $path, role = $role, sort_order = $sort_order, modseq = $modseq);
    IF $updated == NONE { RETURN fn::error_result("MAIL_WRITE_FORBIDDEN", $p.language, { table: "mail_mailbox" }); };
    -- Renommage ou déplacement : chemins des sous-dossiers réécrits (parents d'abord), puis
    -- abonnements du chemin et de ses sous-chemins déplacés (RFC 9051 §6.3.5, comme Mox et Dovecot)
    IF $path != $mailbox.path {
        LET $prefix = string::concat($mailbox.path, "/");
        FOR $child IN (SELECT id, path FROM mail_mailbox WHERE account = $mailbox.account AND string::starts_with(path, $prefix) ORDER BY path) {
            UPDATE $child.id SET path = string::concat($path, string::slice($child.path, string::len($mailbox.path))), modseq = $modseq;
        };
        LET $owner = (SELECT VALUE identity FROM ONLY $mailbox.account);
        FOR $subscription IN (SELECT id, path FROM mail_subscription WHERE account = $mailbox.account AND (path = $mailbox.path OR string::starts_with(path, $prefix))) {
            LET $moved = string::concat($path, string::slice($subscription.path, string::len($mailbox.path)));
            DELETE $subscription.id;
            IF !record::exists(fn::mail_subscription_key($mailbox.account, $moved)) {
                CREATE fn::mail_subscription_key($mailbox.account, $moved) CONTENT { tenant: $mailbox.tenant, account: $mailbox.account, owner: $owner, path: $moved };
            };
        };
    };
    RETURN fn::result_ok((SELECT * FROM ONLY $mailbox.id));
} COMMENT "Modifie un dossier ({ mailbox ; name, parent ou path (chemin complet : renommage et déplacement en un appel, parents manquants créés, RENAME d'IMAP) ; role, sort_order, clear (parent : premier niveau ; role) }) : un renommage ou un déplacement réécrit les chemins des sous-dossiers et déplace les abonnements du chemin et de ses sous-chemins dans la même transaction, et garde l'UIDVALIDITY ; la boîte de réception ne se renomme pas (MAIL_MAILBOX_PROTECTED, RENAME INBOX refusé) ; MAIL_MAILBOX_EXISTS, MAIL_MAILBOX_ROLE_TAKEN, MAIL_MAILBOX_LIMIT (parents créés), boucle refusée. Droit : titulaire du compte";

-- ----------------------------------------------------------------------------
-- Chemins (internes)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_mailbox_path_parse($path: string) -> object {
    -- Espaces Unicode normalisés et caractères de contrôle retirés (lyxal_core ; la forme NFC n'a pas de
    -- primitive dans le Core : la session la pose avant l'appel) ; un « / » final désigne le dossier lui-même (RFC 9051 §6.3.4)
    LET $clean = fn::sanitize_remove_control_chars(fn::sanitize_normalize_unicode($path, false), false);
    LET $whole = IF string::ends_with($clean, "/") { string::slice($clean, 0, string::len($clean) - 1) } ELSE { $clean };
    LET $raw = array::map(string::split($whole, "/"), |$segment| fn::sanitize_trim($segment));
    -- INBOX ne dépend pas de la casse (RFC 9051 §5.1) ; tout autre nom est gardé tel qu'écrit
    LET $segments = array::map($raw, |$segment, $rank| IF $rank = 0 AND fn::validation_forbidden_values($segment, ["INBOX"], false, false).code = "CORE_VALIDATION_FORBIDDEN" { "INBOX" } ELSE { $segment });
    LET $joined = array::join($segments, "/");
    LET $reason = IF array::len($segments) > 16 { "too_deep" }
        ELSE IF array::any($segments, |$segment| !fn::validation_not_blank($segment).valid) { "empty_segment" }
        ELSE IF array::any($segments, |$segment| !fn::validation_max_length($segment, 255).valid) { "segment_too_long" }
        ELSE IF array::any($segments, |$segment| !fn::validation_regex($segment, "^[^*%]+$").valid) { "format" }
        ELSE IF !fn::validation_max_length($joined, 1024).valid { "path_too_long" }
        ELSE { NONE };
    RETURN { valid: $reason IS NONE, reason: $reason, path: $joined, segments: $segments };
} COMMENT "Interne : chemin de dossier mis en forme ($path) : espaces Unicode normalisés et caractères de contrôle retirés (fn::sanitize_normalize_unicode, fn::sanitize_remove_control_chars), « / » final ignoré, segments débarrassés de leurs espaces de bord, premier segment INBOX quelle que soit sa casse ; { valid, reason (too_deep : plus de 16 niveaux ; empty_segment ; segment_too_long : plus de 255 caractères ; format : joker IMAP « * » ou « % » ; path_too_long : plus de 1 024 caractères), path, segments }";

DEFINE FUNCTION OVERWRITE fn::mail_mailbox_ensure($account: object, $segments: array<string>, $extra: int) -> object {
    LET $count = array::len($segments);
    LET $prefixes = array::map(<array> (0..$count), |$rank| array::join(array::slice($segments, 0, $rank + 1), "/"));
    LET $known = (SELECT id, path FROM mail_mailbox WHERE account = $account.id AND path IN $prefixes);
    -- Limite de dossiers : ceux à créer ici, plus ceux que l'appelant créera ensuite ($extra)
    LET $max = fn::mail_settings_effective({ tenant: $account.tenant }).max_mailboxes_per_account;
    IF (SELECT VALUE mailbox_count FROM ONLY $account.id) + $count - array::len($known) + $extra > $max {
        RETURN { code: "MAIL_MAILBOX_LIMIT", details: { max_mailboxes_per_account: $max } };
    };
    LET $state = array::fold(<array> (0..$count), { parent: NONE, failed: false }, |$acc, $rank| {
        IF $acc.failed { RETURN $acc; };
        LET $found = array::find($known, |$row| $row.path = $prefixes[$rank]);
        IF $found IS NOT NONE { RETURN { parent: $found.id, failed: false }; };
        LET $modseq = fn::mail_modseq_next($account.id);
        LET $made = (CREATE ONLY mail_mailbox CONTENT {
            tenant: $account.tenant, account: $account.id, owner: $account.identity, parent: $acc.parent, name: $segments[$rank], path: $prefixes[$rank],
            uid_validity: (SELECT VALUE uid_validity_next FROM ONLY $account.id), modseq: $modseq, highest_modseq: $modseq
        });
        RETURN IF $made == NONE { { parent: NONE, failed: true } } ELSE { { parent: $made.id, failed: false } };
    });
    IF $state.failed { RETURN { code: "MAIL_WRITE_FORBIDDEN", details: { table: "mail_mailbox" } }; };
    RETURN { code: NONE, parent: $state.parent };
} COMMENT "Interne : dossiers du chemin $segments (segments mis en forme) dans le compte ($account : id, tenant, identity), les manquants créés du plus haut au plus profond, sans rôle (chacun abonné par l'événement des dossiers) ; limite de dossiers du compte comptée avec $extra dossiers que l'appelant créera ensuite ; { code: NONE, parent : dernier dossier du chemin (NONE pour un chemin vide) }, ou { code (MAIL_MAILBOX_LIMIT, MAIL_WRITE_FORBIDDEN), details }";

-- ----------------------------------------------------------------------------
-- fn::mail_mailbox_delete
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_mailbox_delete($params: object) {
    LET $report = fn::validation_object_execute($params, {
        fields: {
            mailbox: { pipeline: [{ rule: "record", options: { expected_table: "mail_mailbox" } }], required: true },
            remove_messages: { pipeline: [{ rule: "boolean" }], default: false },
            language: { pipeline: [{ rule: "language_code", options: { allow_alpha3: false } }], default: "fr" }
        },
        unknown_keys: "reject"
    }, 20);
    IF !$report.valid {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field });
    };
    LET $p = $report.value;
    LET $mailbox = (SELECT id, tenant, account, role, total FROM ONLY $p.mailbox);
    IF $mailbox == NONE { RETURN fn::error_result("MAIL_MAILBOX_NOT_FOUND", $p.language, { mailbox: <string> $p.mailbox }); };
    -- Contrôle complet une fois par appel (min_aal compris) : la lecture du dossier n'a passé que la règle allégée
    IF !fn::mail_can({ action: "mailbox", tenant: $mailbox.tenant, account: $mailbox.account }) { RETURN fn::error_result("MAIL_PERMISSION_DENIED", $p.language, {}); };
    LET $state = (SELECT VALUE state FROM ONLY $mailbox.account);
    IF $state != "active" { RETURN fn::error_result(IF $state = "deleting" { "MAIL_ACCOUNT_DELETING" } ELSE { "MAIL_ACCOUNT_DISABLED" }, $p.language, {}); };
    IF $mailbox.role = "inbox" { RETURN fn::error_result("MAIL_MAILBOX_PROTECTED", $p.language, {}); };
    IF array::len(SELECT VALUE id FROM mail_mailbox WHERE account = $mailbox.account AND parent = $mailbox.id LIMIT 1) > 0 {
        RETURN fn::error_result("MAIL_MAILBOX_HAS_CHILDREN", $p.language, {});
    };
    IF $mailbox.total > 0 AND !$p.remove_messages { RETURN fn::error_result("MAIL_MAILBOX_NOT_EMPTY", $p.language, { total: $mailbox.total }); };
    -- Au-delà de 5 000 messages : vidage par lots d'abord (fn::mail_message_expunge)
    IF $mailbox.total > 5000 { RETURN fn::error_result("MAIL_MAILBOX_TOO_LARGE", $p.language, { total: $mailbox.total, max: 5000 }); };
    LET $expunged = IF $mailbox.total > 0 { array::len(DELETE mail_message WHERE mailbox = $mailbox.id RETURN BEFORE) } ELSE { 0 };
    LET $deleted = (DELETE ONLY $mailbox.id RETURN BEFORE);
    IF $deleted == NONE OR $expunged != $mailbox.total { RETURN fn::error_result("MAIL_WRITE_FORBIDDEN", $p.language, { table: "mail_mailbox" }); };
    RETURN fn::result_ok({ deleted: true, expunged: $expunged });
} COMMENT "Supprime un dossier ({ mailbox, remove_messages (faux par défaut) }) : refus pour la boîte de réception (MAIL_MAILBOX_PROTECTED), un dossier parent (MAIL_MAILBOX_HAS_CHILDREN), un dossier non vide sans remove_messages (MAIL_MAILBOX_NOT_EMPTY) ou de plus de 5 000 messages (MAIL_MAILBOX_TOO_LARGE : vider d'abord par lots, fn::mail_message_expunge en mode all) ; pierres tombales des messages et du dossier ; les abonnements au chemin restent (RFC 9051 §6.3.7 : \\NonExistent) ; { deleted, expunged }. Droit : titulaire du compte";

-- ----------------------------------------------------------------------------
-- fn::mail_mailbox_scope
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_mailbox_scope($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        mailbox: { checks: [|$v: any| fn::validation_record($v, "mail_mailbox")], required: true },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field });
    };
    LET $p = $report.value;
    LET $mailbox = (SELECT id, tenant, account, uid_next FROM ONLY $p.mailbox);
    IF $mailbox == NONE { RETURN fn::error_result("MAIL_MAILBOX_NOT_FOUND", $p.language, { mailbox: <string> $p.mailbox }); };
    IF !fn::mail_can({ action: "mailbox", tenant: $mailbox.tenant, account: $mailbox.account }) { RETURN fn::error_result("MAIL_PERMISSION_DENIED", $p.language, {}); };
    RETURN fn::result_ok({ mailbox: $mailbox.id, account: $mailbox.account, tenant: $mailbox.tenant, uid_next: $mailbox.uid_next });
} COMMENT "Contrôle des droits du titulaire sur un dossier avant une lecture sous la session système de l'hôte ({ mailbox }) : le seul contrôle fn::mail_can d'une recherche dans l'index plein texte (fn::mail_search_text_resolve) ou d'une lecture des clés des messages (fn::mail_message_keys : SORT, THREAD, photographie de POP3), fait au nom de l'utilisateur ; { mailbox, account, tenant, uid_next } ; dossier invisible : MAIL_MAILBOX_NOT_FOUND ; autre identité : MAIL_PERMISSION_DENIED. La session de l'hôte ne lit l'index ou les clés qu'après ce contrôle (décisions du CTO après le sous-lot 9a et du 2026-12-03). Droit : titulaire du compte, compte de service";
