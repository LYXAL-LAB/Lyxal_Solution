-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- FONCTIONS : écriture JMAP d'un compte (RFC 8620 §5.3, RFC 8621 §2.5, §4.6 à §4.8)
-- MODULE    : lyxal_mail
-- ============================================================================
-- Chaque fonction est une transaction : état du compte comparé à if_state (ifInState), objets
-- rattachés au compte, écriture par les fonctions déjà utilisées par IMAP, puis états d'avant et
-- d'après. Un refus après une première écriture lève (THROW) le code de l'erreur : rien n'est gardé.
-- Appelées au nom du titulaire, ou par la session système de l'hôte après un contrôle du titulaire
-- (preuve AccountGrant) : la session système contourne les permissions, chaque dossier et chaque
-- message est donc comparé au compte ici. Un objet d'un autre compte répond comme un inconnu.

-- ----------------------------------------------------------------------------
-- Communs (internes)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_jmap_write_open($account: record<mail_account>, $if_state: option<int>, $type: string) -> object {
    LET $loaded = fn::mail_changes_account($account);
    IF $loaded.code IS NOT NONE { RETURN { code: $loaded.code }; };
    LET $state = (SELECT VALUE state FROM ONLY $account);
    IF $state != "active" { RETURN { code: IF $state = "deleting" { "MAIL_ACCOUNT_DELETING" } ELSE { "MAIL_ACCOUNT_DISABLED" } }; };
    LET $current = fn::mail_jmap_type_state($loaded.account, $type).state;
    IF $if_state IS NOT NONE AND $if_state != $current { RETURN { code: "MAIL_STATE_MISMATCH" }; };
    RETURN { code: NONE, state: $current };
} COMMENT "Interne : ouverture d'une écriture JMAP : droits du titulaire, compte actif, état courant du type $type (email, mailbox, identity, submission, vacation, sieve) égal à $if_state s'il est donné : { code: NONE, state (d'avant l'écriture) }, ou { code } (MAIL_STATE_MISMATCH, erreurs du compte)";

DEFINE FUNCTION OVERWRITE fn::mail_jmap_result($result: object) -> any {
    IF !$result.ok { THROW $result.error.code; };
    RETURN $result.data;
} COMMENT "Interne : données de la réponse d'une fonction ; en échec, THROW de son code : toute la transaction est annulée";

DEFINE FUNCTION OVERWRITE fn::mail_jmap_messages($account: record<mail_account>, $emails: array<string>) -> array {
    RETURN array::flatten(array::map($emails, |$id| (SELECT id, email_id, mailbox FROM mail_message WHERE account = $account AND email_id = $id AND visible_modseq IS NOT NONE LIMIT 1)));
} COMMENT "Interne : { id, email_id, mailbox } des messages visibles par JMAP du compte $account parmi $emails ; un inconnu est sauté";

-- ----------------------------------------------------------------------------
-- fn::mail_email_create
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_email_create($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        account: { checks: [|$v: any| fn::validation_record($v, "mail_account")], required: true },
        if_state: { checks: [|$v: any| fn::validation_integer($v, 0, NONE)] },
        message: { checks: [|$v: any| fn::validation_object($v)], required: true },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field });
    };
    LET $p = $report.value;
    LET $opened = fn::mail_jmap_write_open($p.account, $p.if_state, "email");
    IF $opened.code IS NOT NONE { RETURN fn::error_result($opened.code, $p.language, {}); };
    -- Dossier inconnu ou d'un autre compte : même réponse ; fn::mail_message_create contrôle le reste
    LET $target = $p.message.mailbox;
    IF !fn::validation_record($target, "mail_mailbox").valid OR (SELECT VALUE account FROM ONLY type::record(<string> $target)) != $p.account {
        RETURN fn::error_result("MAIL_MAILBOX_NOT_FOUND", $p.language, {});
    };
    LET $created = fn::mail_message_create($p.message);
    -- Première écriture : rendue telle quelle (un dépassement de quota garde sa marque)
    IF !$created.ok { RETURN $created; };
    RETURN fn::result_ok({
        email_id: $created.data.email_id, thread: $created.data.thread, size: $created.data.size,
        old_state: $opened.state, new_state: (SELECT VALUE states.email FROM ONLY $p.account)
    });
} COMMENT "Email/set create, Email/import et Email/copy : inscrit un message dans un compte ({ account, if_state (ifInState), message (paramètres de fn::mail_message_create, dossier du compte exigé) }) : { email_id, thread, size, old_state, new_state (états Email) } ; MAIL_STATE_MISMATCH, MAIL_MAILBOX_NOT_FOUND et erreurs de fn::mail_message_create. Droit : titulaire du compte, compte de service";

-- ----------------------------------------------------------------------------
-- fn::mail_email_update
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_email_update($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        account: { checks: [|$v: any| fn::validation_record($v, "mail_account")], required: true },
        if_state: { checks: [|$v: any| fn::validation_integer($v, 0, NONE)] },
        emails: { checks: [|$v: any| fn::validation_array_of_strings($v, false, 1, 255), |$v: any| fn::validation_array_length($v, 1, 50), |$v: any| fn::validation_array_unique($v)], required: true },
        mailbox: { checks: [|$v: any| fn::validation_record($v, "mail_mailbox")] },
        add: { checks: [|$v: any| fn::mail_keywords_check($v)] },
        remove: { checks: [|$v: any| fn::mail_keywords_check($v)] },
        replace: { checks: [|$v: any| fn::mail_keywords_check($v)] },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field });
    };
    LET $p = $report.value;
    LET $opened = fn::mail_jmap_write_open($p.account, $p.if_state, "email");
    IF $opened.code IS NOT NONE { RETURN fn::error_result($opened.code, $p.language, {}); };
    LET $rows = fn::mail_jmap_messages($p.account, $p.emails);
    LET $missing = array::complement($p.emails, $rows.email_id);
    IF array::len($rows) = 0 { RETURN fn::result_ok({ updated: [], missing: $missing, old_state: $opened.state, new_state: $opened.state }); };
    -- Un déplacement donne une nouvelle fiche : les mots-clés vont ensuite à celle-ci
    LET $ids = IF $p.mailbox IS NONE { $rows.id } ELSE {
        LET $moved = fn::mail_jmap_result(fn::mail_message_move({ messages: array::map($rows, |$m| <string> $m.id), target: <string> $p.mailbox })).moved;
        array::map($rows, |$m| {
            LET $step = array::find($moved, |$x| $x.from = $m.id);
            RETURN IF $step IS NONE { $m.id } ELSE { $step.id };
        })
    };
    IF $p.add IS NOT NONE OR $p.remove IS NOT NONE OR $p.replace IS NOT NONE {
        fn::mail_jmap_result(fn::mail_message_flags_set({ messages: array::map($ids, |$id| <string> $id), add: $p.add, remove: $p.remove, replace: $p.replace }));
    };
    RETURN fn::result_ok({ updated: $rows.email_id, missing: $missing, old_state: $opened.state, new_state: (SELECT VALUE states.email FROM ONLY $p.account) });
} COMMENT "Email/set update : même changement sur des messages d'un compte, tout ou rien ({ account, if_state (ifInState), emails (email_id, 50 au plus), mailbox (dossier où les ranger), add et remove, ou replace (mots-clés, comme fn::mail_message_flags_set) }) : dossier et mots-clés en une transaction, apprentissage anti-spam compris ; { updated, missing (inconnus, \\Deleted ou d'un autre compte : les autres sont changés), old_state, new_state (états Email) } ; MAIL_STATE_MISMATCH, MAIL_MAILBOX_NOT_FOUND, MAIL_KEYWORD_LIMIT. Droit : titulaire du compte, compte de service";

-- ----------------------------------------------------------------------------
-- fn::mail_email_destroy
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_email_destroy($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        account: { checks: [|$v: any| fn::validation_record($v, "mail_account")], required: true },
        if_state: { checks: [|$v: any| fn::validation_integer($v, 0, NONE)] },
        emails: { checks: [|$v: any| fn::validation_array_of_strings($v, false, 1, 255), |$v: any| fn::validation_array_length($v, 1, 50), |$v: any| fn::validation_array_unique($v)], required: true },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field });
    };
    LET $p = $report.value;
    LET $opened = fn::mail_jmap_write_open($p.account, $p.if_state, "email");
    IF $opened.code IS NOT NONE { RETURN fn::error_result($opened.code, $p.language, {}); };
    LET $rows = fn::mail_jmap_messages($p.account, $p.emails);
    FOR $mailbox IN array::distinct($rows.mailbox) {
        LET $mine = array::filter($rows, |$m| $m.mailbox = $mailbox);
        fn::mail_jmap_result(fn::mail_message_expunge({ mailbox: <string> $mailbox, messages: array::map($mine, |$m| <string> $m.id) }));
    };
    RETURN fn::result_ok({ destroyed: $rows.email_id, missing: array::complement($p.emails, $rows.email_id), old_state: $opened.state, new_state: (SELECT VALUE states.email FROM ONLY $p.account) });
} COMMENT "Email/set destroy : efface définitivement des messages d'un compte, de tout dossier, tout ou rien ({ account, if_state (ifInState), emails (email_id, 50 au plus) }) : { destroyed, missing (inconnus, \\Deleted ou d'un autre compte : les autres sont effacés), old_state, new_state (états Email) } ; MAIL_STATE_MISMATCH. Droit : titulaire du compte, compte de service";

-- ----------------------------------------------------------------------------
-- fn::mail_jmap_mailbox_create
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_jmap_mailbox_create($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        account: { checks: [|$v: any| fn::validation_record($v, "mail_account")], required: true },
        if_state: { checks: [|$v: any| fn::validation_integer($v, 0, NONE)] },
        name: { checks: [|$v: any| fn::validation_required_string($v, 1, 255)], required: true },
        parent: { checks: [|$v: any| fn::validation_record($v, "mail_mailbox")] },
        role: { checks: [|$v: any| fn::validation_required_string($v, 1, 64)] },
        sort_order: { checks: [|$v: any| fn::validation_integer($v, 0, 2147483647)], default: 0 },
        subscribed: { checks: [|$v: any| fn::validation_boolean($v)], default: true },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field });
    };
    LET $p = $report.value;
    LET $opened = fn::mail_jmap_write_open($p.account, $p.if_state, "mailbox");
    IF $opened.code IS NOT NONE { RETURN fn::error_result($opened.code, $p.language, {}); };
    IF $p.parent IS NOT NONE AND (SELECT VALUE account FROM ONLY $p.parent) != $p.account { RETURN fn::error_result("MAIL_MAILBOX_NOT_FOUND", $p.language, {}); };
    LET $created = fn::mail_mailbox_create({ account: <string> $p.account, name: $p.name, parent: IF $p.parent IS NONE { NONE } ELSE { <string> $p.parent }, role: $p.role });
    IF !$created.ok { RETURN $created; };
    LET $id = $created.data.id;
    IF $p.sort_order != $created.data.sort_order { fn::mail_jmap_result(fn::mail_mailbox_update({ mailbox: <string> $id, sort_order: $p.sort_order })); };
    fn::mail_jmap_result(fn::mail_subscription_set({ account: <string> $p.account, path: $created.data.path, subscribed: $p.subscribed }));
    RETURN fn::result_ok({ mailbox: $id, old_state: $opened.state, new_state: (SELECT VALUE states.mailbox FROM ONLY $p.account) });
} COMMENT "Mailbox/set create ({ account, if_state (ifInState), name, parent, role, sort_order : 0, subscribed : vrai }) : dossier créé avec son rang et son abonnement en une transaction ; { mailbox, old_state, new_state (états Mailbox) } ; MAIL_STATE_MISMATCH, MAIL_MAILBOX_NOT_FOUND (parent inconnu ou d'un autre compte) et erreurs de fn::mail_mailbox_create. Droit : titulaire du compte, compte de service";

-- ----------------------------------------------------------------------------
-- fn::mail_jmap_mailbox_update
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_jmap_mailbox_update($params: object) {
    LET $change = {
        mailbox: { checks: [|$v: any| fn::validation_record($v, "mail_mailbox")], required: true },
        name: { checks: [|$v: any| fn::validation_required_string($v, 1, 255)] },
        parent: { checks: [|$v: any| fn::validation_record($v, "mail_mailbox")] },
        role: { checks: [|$v: any| fn::validation_required_string($v, 1, 64)] },
        sort_order: { checks: [|$v: any| fn::validation_integer($v, 0, 2147483647)] },
        clear: { checks: [|$v: any| fn::validation_array_length($v, 0, 2), |$v: any| array::map($v, |$x: any| fn::validation_enum($x, ["parent", "role"], true))], default: [] },
        subscribed: { checks: [|$v: any| fn::validation_boolean($v)] }
    };
    LET $report = fn::validation_fields_execute($params, {
        account: { checks: [|$v: any| fn::validation_record($v, "mail_account")], required: true },
        if_state: { checks: [|$v: any| fn::validation_integer($v, 0, NONE)] },
        updates: { checks: [|$v: any| fn::validation_array_length($v, 1, 500)], required: true },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    LET $reports = IF $report.valid { array::map($report.value.updates, |$u| fn::validation_fields_execute($u, $change, "reject")) } ELSE { [$report] };
    LET $wrong = array::find($reports, |$r| !$r.valid);
    IF $wrong IS NOT NONE {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $wrong.by_field });
    };
    LET $p = $report.value;
    LET $opened = fn::mail_jmap_write_open($p.account, $p.if_state, "mailbox");
    IF $opened.code IS NOT NONE { RETURN fn::error_result($opened.code, $p.language, {}); };
    LET $plans = array::map($reports, |$r| { new: $r.value, old: (SELECT id, account, name, parent, role FROM ONLY $r.value.mailbox) });
    IF array::any($plans, |$x| $x.old == NONE OR $x.old.account != $p.account) { RETURN fn::error_result("MAIL_MAILBOX_NOT_FOUND", $p.language, {}); };
    -- Un dossier à rôle garde son nom et sa place, tant que le même changement ne lui retire pas son rôle
    IF array::any($plans, |$x| $x.old.role IS NOT NONE AND "role" NOTINSIDE $x.new.clear
        AND (($x.new.name ?? $x.old.name) != $x.old.name OR ("parent" IN $x.new.clear AND $x.old.parent IS NOT NONE) OR ($x.new.parent IS NOT NONE AND $x.new.parent != $x.old.parent))) {
        RETURN fn::error_result("MAIL_MAILBOX_PROTECTED", $p.language, {});
    };
    -- Plusieurs dossiers : noms, places et rôles libérés d'abord, pour que deux dossiers puissent les échanger
    LET $several = array::len($plans) > 1;
    IF $several {
        FOR $x IN array::filter($plans, |$x| $x.old.role != "inbox") {
            fn::mail_jmap_result(fn::mail_mailbox_update({ mailbox: <string> $x.old.id, name: <string> rand::uuid::v7(), clear: ["parent", "role"] }));
        };
    };
    LET $written = array::map($plans, |$x| {
        LET $above = IF "parent" IN $x.new.clear { NONE } ELSE { $x.new.parent ?? (IF $several { $x.old.parent } ELSE { NONE }) };
        LET $role = IF "role" IN $x.new.clear { NONE } ELSE { $x.new.role ?? (IF $several AND $x.old.role != "inbox" { $x.old.role } ELSE { NONE }) };
        LET $made = fn::mail_mailbox_update({
            mailbox: <string> $x.old.id, name: $x.new.name ?? (IF $several { $x.old.name } ELSE { NONE }), parent: IF $above IS NONE { NONE } ELSE { <string> $above },
            role: $role, sort_order: $x.new.sort_order, clear: $x.new.clear
        });
        IF $several { fn::mail_jmap_result($made); };
        RETURN $made;
    });
    -- Un seul changement refusé : rien n'est écrit, l'erreur est rendue avec ses détails
    IF !$written[0].ok { RETURN $written[0]; };
    FOR $rank IN 0..array::len($plans) {
        LET $subscribed = $plans[$rank].new.subscribed;
        IF $subscribed IS NOT NONE {
            LET $id = $plans[$rank].old.id;
            fn::mail_jmap_result(fn::mail_subscription_set({ account: <string> $p.account, path: (SELECT VALUE path FROM ONLY $id), subscribed: $subscribed }));
        };
    };
    RETURN fn::result_ok({ mailboxes: $plans.old.id, old_state: $opened.state, new_state: (SELECT VALUE states.mailbox FROM ONLY $p.account) });
} COMMENT "Mailbox/set update : dossiers d'un compte modifiés, tout ou rien ({ account, if_state (ifInState), updates : [{ mailbox, name, parent, role, sort_order, clear (parent : premier niveau ; role), subscribed }] }) ; à plusieurs, noms, places et rôles sont libérés d'abord : deux dossiers peuvent les échanger ; un dossier à rôle ne se renomme ni ne se déplace (MAIL_MAILBOX_PROTECTED) ; { mailboxes, old_state, new_state (états Mailbox) } ; MAIL_STATE_MISMATCH, MAIL_MAILBOX_NOT_FOUND (dossier ou parent inconnu ou d'un autre compte) et erreurs de fn::mail_mailbox_update. Droit : titulaire du compte, compte de service";

-- ----------------------------------------------------------------------------
-- fn::mail_jmap_mailbox_destroy
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_jmap_mailbox_destroy($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        account: { checks: [|$v: any| fn::validation_record($v, "mail_account")], required: true },
        if_state: { checks: [|$v: any| fn::validation_integer($v, 0, NONE)] },
        mailbox: { checks: [|$v: any| fn::validation_record($v, "mail_mailbox")], required: true },
        remove_messages: { checks: [|$v: any| fn::validation_boolean($v)], default: false },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field });
    };
    LET $p = $report.value;
    LET $opened = fn::mail_jmap_write_open($p.account, $p.if_state, "mailbox");
    IF $opened.code IS NOT NONE { RETURN fn::error_result($opened.code, $p.language, {}); };
    LET $mailbox = (SELECT id, account, role, total, visible_total FROM ONLY $p.mailbox);
    IF $mailbox == NONE OR $mailbox.account != $p.account { RETURN fn::error_result("MAIL_MAILBOX_NOT_FOUND", $p.language, {}); };
    IF $mailbox.role IS NOT NONE { RETURN fn::error_result("MAIL_MAILBOX_PROTECTED", $p.language, {}); };
    IF array::len(SELECT VALUE id FROM mail_mailbox WHERE account = $p.account AND parent = $mailbox.id LIMIT 1) > 0 { RETURN fn::error_result("MAIL_MAILBOX_HAS_CHILDREN", $p.language, {}); };
    -- Des messages \Deleted seuls n'existent pas pour JMAP : le dossier y est vide
    LET $remove = $p.remove_messages OR $mailbox.visible_total = 0;
    -- 100 à la fois : chaque message effacé coûte trois suppressions, et la méthode a 20 s
    LET $batch = $remove AND $mailbox.total > 100;
    LET $box = $mailbox.id;
    LET $written = IF $batch {
        fn::mail_message_expunge({ mailbox: <string> $box, messages: (SELECT VALUE <string> id FROM mail_message WHERE mailbox = $box LIMIT 100) })
    } ELSE {
        fn::mail_mailbox_delete({ mailbox: <string> $mailbox.id, remove_messages: $remove })
    };
    IF !$written.ok { RETURN $written; };
    RETURN fn::result_ok({ destroyed: !$batch, old_state: $opened.state, new_state: (SELECT VALUE states.mailbox FROM ONLY $p.account) });
} COMMENT "Mailbox/set destroy ({ account, if_state (ifInState), mailbox, remove_messages : faux (onDestroyRemoveEmails) }) : dossier sans rôle ni sous-dossier supprimé, avec ses messages si remove_messages (ou si tous sont \\Deleted) ; plus de 100 messages : 100 sont effacés et destroyed est faux, à rappeler ; { destroyed, old_state, new_state (états Mailbox) } ; MAIL_STATE_MISMATCH, MAIL_MAILBOX_NOT_FOUND, MAIL_MAILBOX_PROTECTED, MAIL_MAILBOX_HAS_CHILDREN, MAIL_MAILBOX_NOT_EMPTY. Droit : titulaire du compte, compte de service";
