-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- FONCTIONS : messages, synchronisation, fils
-- MODULE    : lyxal_mail
-- ============================================================================
-- Une fonction est une seule instruction, donc une seule transaction ; elle prend le prochain
-- numéro de modification du compte (fn::mail_modseq_next) et le pose sur ce qu'elle change ; les
-- événements tiennent compteurs, pierres tombales et lecteurs des contenus. Deux écritures
-- concurrentes dans un même compte se heurtent sur la fiche du compte : l'une est refusée pour
-- conflit de transaction et rejouée par le service Rust (lot 4d). Pages par curseur, jamais par
-- décalage. Drapeaux système écrits $seen, $answered, $flagged, $deleted, $draft (mots-clés JMAP).

-- ----------------------------------------------------------------------------
-- fn::mail_message_create
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_message_create($params: object) {
    LET $text = |$max| { pipeline: [{ rule: "optional_string", options: { max_length: $max } }] };
    LET $ids = |$max| { pipeline: [{ rule: "array_of_strings", options: { allow_empty: true, max_length: 2048 } }, { rule: "array_length", options: { max_length: $max } }] };
    LET $list = { pipeline: [{ rule: "array_length", options: { max_length: 1000 } }, { rule: "each", options: { pipeline: [{ rule: "is_object" }, { rule: "object", options: { schema: {
        fields: { name: $text(2048), address: $text(2048), group: $text(2048) }, unknown_keys: "reject"
    } } }] } }] };
    LET $report = fn::validation_object_execute($params, {
        fields: {
            content: { pipeline: [{ rule: "record", options: { expected_table: "mail_content" } }], required: true },
            mailbox: { pipeline: [{ rule: "record", options: { expected_table: "mail_mailbox" } }], required: true },
            received_at: { pipeline: [{ rule: "datetime", options: { min_value: d"1970-01-01T00:00:00Z" } }], required: true },
            sent_at: { pipeline: [{ rule: "datetime" }] },
            seen: { pipeline: [{ rule: "boolean" }], default: false },
            answered: { pipeline: [{ rule: "boolean" }], default: false },
            flagged: { pipeline: [{ rule: "boolean" }], default: false },
            deleted: { pipeline: [{ rule: "boolean" }], default: false },
            draft: { pipeline: [{ rule: "boolean" }], default: false },
            keywords: fn::mail_keywords_rule(),
            message_id: $text(2048),
            in_reply_to: $ids(100),
            references: $ids(1000),
            base_subject: $text(16384),
            subject_reply: { pipeline: [{ rule: "boolean" }], default: false },
            sent_offset: { pipeline: [{ rule: "integer", options: { min_value: -1439, max_value: 1439 } }] },
            sort_from: $text(64), sort_to: $text(64), sort_cc: $text(64), sort_display_from: $text(64), sort_display_to: $text(64),
            is_report: { pipeline: [{ rule: "boolean" }], default: false },
            envelope: { pipeline: [{ rule: "is_object" }, { rule: "object", options: { schema: {
                fields: {
                    date: { pipeline: [{ rule: "datetime" }] }, subject: $text(16384), message_id: $text(2048),
                    in_reply_to: $ids(100), references: $ids(1000),
                    from: $list, sender: $list, reply_to: $list, to: $list, cc: $list, bcc: $list
                },
                unknown_keys: "reject"
            } } }] },
            structure: { pipeline: [{ rule: "is_object" }, { rule: "max_serialized_length", options: { max_length: 1048576 } }] },
            has_attachment: { pipeline: [{ rule: "boolean" }], default: false },
            language: { pipeline: [{ rule: "language_code", options: { allow_alpha3: false } }], default: "fr" }
        },
        unknown_keys: "reject"
    }, 40);
    IF !$report.valid {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field });
    };
    LET $p = $report.value;
    LET $mailbox = (SELECT id, tenant, account, uid_next FROM ONLY $p.mailbox);
    IF $mailbox == NONE { RETURN fn::error_result("MAIL_MAILBOX_NOT_FOUND", $p.language, { mailbox: <string> $p.mailbox }); };
    -- Contrôle complet une fois par appel (min_aal compris) : la lecture du dossier n'a passé que la règle allégée
    IF !fn::mail_can({ action: "mailbox", tenant: $mailbox.tenant, account: $mailbox.account }) { RETURN fn::error_result("MAIL_PERMISSION_DENIED", $p.language, {}); };
    LET $account = (SELECT id, tenant, identity, state, used_bytes, quota_bytes, quota_exceeded_at FROM ONLY $mailbox.account);
    IF $account.state != "active" { RETURN fn::error_result(IF $account.state = "deleting" { "MAIL_ACCOUNT_DELETING" } ELSE { "MAIL_ACCOUNT_DISABLED" }, $p.language, {}); };
    LET $content = (SELECT id, account, state, size, refs, protection FROM ONLY $p.content);
    IF $content == NONE OR $content.account != $account.id { RETURN fn::error_result("MAIL_CONTENT_NOT_FOUND", $p.language, { content: <string> $p.content }); };
    -- Un contenu stocké s'inscrit une fois ; ses copies passent par fn::mail_message_copy
    IF $content.state != "stored" OR $content.refs > 0 { RETURN fn::error_result("MAIL_CONTENT_STATE_INVALID", $p.language, { state: $content.state }); };
    -- Contenu lu par le serveur (niveau A) : enveloppe et structure exigées (décision M8)
    IF $content.protection = "platform" AND ($p.envelope IS NONE OR $p.structure IS NONE) {
        RETURN fn::error_result("MAIL_MESSAGE_MALFORMED", $p.language, { fields: { envelope: IF $p.envelope IS NONE { ["required"] } ELSE { [] }, structure: IF $p.structure IS NONE { ["required"] } ELSE { [] } } });
    };
    LET $settings = fn::mail_settings_effective({ tenant: $account.tenant });
    IF $content.size > $settings.max_message_bytes { RETURN fn::error_result("MAIL_MESSAGE_TOO_LARGE", $p.language, { size: $content.size, max_message_bytes: $settings.max_message_bytes }); };
    LET $flags = fn::mail_flags_apply({ seen: $p.seen, answered: $p.answered, flagged: $p.flagged, deleted: $p.deleted, draft: $p.draft, keywords: [] }, $p.keywords ?? [], [], NONE);
    IF array::len($flags.keywords) > $settings.max_keywords_per_message { RETURN fn::error_result("MAIL_KEYWORD_LIMIT", $p.language, { max_keywords_per_message: $settings.max_keywords_per_message }); };
    IF !fn::mail_keywords_room([{ mailbox: $mailbox.id, keywords: $flags.keywords }], $settings.max_keywords_per_mailbox) {
        RETURN fn::error_result("MAIL_KEYWORD_LIMIT", $p.language, { max_keywords_per_mailbox: $settings.max_keywords_per_mailbox });
    };
    LET $quota = $account.quota_bytes ?? $settings.default_quota_bytes;
    IF $quota IS NOT NONE AND $account.used_bytes + $content.size > $quota {
        -- Premier refus depuis le dernier passage sous le quota : publie mail.quota.exceeded
        IF $account.quota_exceeded_at IS NONE { UPDATE $account.id SET quota_exceeded_at = time::now(); };
        RETURN fn::error_result("MAIL_QUOTA_EXCEEDED", $p.language, { quota_bytes: $quota, used_bytes: $account.used_bytes });
    };
    IF $mailbox.uid_next > 4294967295 { RETURN fn::error_result("MAIL_MAILBOX_UID_EXHAUSTED", $p.language, {}); };
    LET $thread = fn::mail_thread_assign({ account: $account.id, message_id: $p.message_id, in_reply_to: $p.in_reply_to, references: $p.references, base_subject: $p.base_subject, is_report: $p.is_report });
    LET $modseq = fn::mail_modseq_next($account.id);
    LET $created = (CREATE ONLY fn::mail_message_key($mailbox.id, $mailbox.uid_next) CONTENT {
        tenant: $account.tenant, account: $account.id, owner: $account.identity, mailbox: $mailbox.id, content: $content.id, protection: $content.protection, origin: "append", email_id: <string> rand::uuid::v7(),
        uid: $mailbox.uid_next, modseq: $modseq, create_modseq: $modseq, thread: $thread.thread, thread_orphan: $thread.orphan,
        received_at: $p.received_at, sent_at: $p.sent_at, sent_offset: IF $p.sent_at IS NONE { NONE } ELSE { $p.sent_offset }, size: $content.size,
        seen: $flags.seen, answered: $flags.answered, flagged: $flags.flagged, deleted: $flags.deleted, draft: $flags.draft, keywords: $flags.keywords,
        message_id: $p.message_id, base_subject: $p.base_subject, subject_reply: $p.subject_reply, has_attachment: $p.has_attachment, envelope: $p.envelope, structure: $p.structure,
        sort_from: $p.sort_from, sort_to: $p.sort_to, sort_cc: $p.sort_cc, sort_display_from: $p.sort_display_from, sort_display_to: $p.sort_display_to
    });
    IF $created == NONE { RETURN fn::error_result("MAIL_WRITE_FORBIDDEN", $p.language, { table: "mail_message" }); };
    RETURN fn::result_ok($created);
} COMMENT "Inscrit un message ({ content (stocké, jamais inscrit), mailbox, received_at, sent_at, sent_offset (décalage horaire de Date en minutes, −1 439 à 1 439 ; gardé avec sent_at seulement), seen, answered, flagged, deleted, draft, keywords, message_id, in_reply_to, references, base_subject, subject_reply (marque de réponse ou de transfert du sujet), sort_from, sort_to, sort_cc, sort_display_from, sort_display_to (clés de tri de SORT, 64 caractères au plus), is_report (avis de non-remise), envelope, structure, has_attachment }) : origine append, UID suivant du dossier, numéro de modification suivant du compte, fil (décision M7), compteurs et lecteurs du contenu ; enveloppe et structure exigées pour un contenu platform (MAIL_MESSAGE_MALFORMED) ; MAIL_MESSAGE_TOO_LARGE, MAIL_KEYWORD_LIMIT (message, ou mots-clés en usage du dossier), MAIL_MAILBOX_UID_EXHAUSTED ; quota contrôlé : MAIL_QUOTA_EXCEEDED, et mail.quota.exceeded au premier refus. Droit : titulaire du compte, compte de service";

-- ----------------------------------------------------------------------------
-- fn::mail_message_get
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_message_get($params: object) {
    LET $report = fn::validation_object_execute($params, {
        fields: {
            message: { pipeline: [{ rule: "record", options: { expected_table: "mail_message" } }], required: true },
            language: { pipeline: [{ rule: "language_code", options: { allow_alpha3: false } }], default: "fr" }
        },
        unknown_keys: "reject"
    }, 20);
    IF !$report.valid {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field });
    };
    LET $p = $report.value;
    LET $message = (SELECT *, content.key_fingerprint AS key_fingerprint FROM ONLY $p.message);
    -- Contrôle complet une fois par appel (la permission de la fiche est un contrôle allégé)
    IF $message == NONE OR !fn::mail_can({ action: "mailbox", tenant: $message.tenant, account: $message.account }) { RETURN fn::error_result("MAIL_MESSAGE_NOT_FOUND", $p.language, { message: <string> $p.message }); };
    RETURN fn::result_ok($message);
} COMMENT "Message ({ message }) : métadonnées, drapeaux, fil, enveloppe, structure, et protection du contenu (protection, key_fingerprint, décision M15). Droit : titulaire du compte";

-- ----------------------------------------------------------------------------
-- fn::mail_message_list
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_message_list($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        mailbox: { checks: [|$v: any| fn::validation_record($v, "mail_mailbox")], required: true },
        before: { checks: [|$v: any| fn::validation_fields_execute($v, {
            received_at: { checks: [|$d: any| fn::validation_datetime($d, NONE, NONE)], required: true },
            id: { checks: [|$d: any| fn::validation_record($d, "mail_message")], required: true }
        }, "reject")] },
        uid_min: { checks: [|$v: any| fn::validation_integer($v, 1, 4294967295)] },
        uid_max: { checks: [|$v: any| fn::validation_integer($v, 1, 4294967295)] },
        uids: { checks: [|$v: any| fn::validation_array_length($v, 1, 1000), |$v: any| fn::validation_array_integers($v, 1, 4294967295), |$v: any| fn::validation_array_unique($v)] },
        limit: { checks: [|$v: any| fn::validation_integer($v, 1, 50000)], default: 50 },
        fields: { checks: [|$v: any| fn::validation_enum($v, ["uid", "flags", "summary", "full"], true)], default: "summary" },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field });
    };
    LET $p = $report.value;
    LET $by_range = $p.uid_min IS NOT NONE OR $p.uid_max IS NOT NONE;
    -- Une seule sélection : curseur de date, plage d'UID ou liste d'UID ; projections uid et flags par UID seulement
    LET $refusal = IF array::len(array::filter([$p.before IS NOT NONE, $by_range, $p.uids IS NOT NONE], |$mode| $mode)) > 1 { { before: ["before_or_uid_range"] } }
        ELSE IF $p.before IS NOT NONE AND $p.fields IN ["uid", "flags"] { { before: ["uid_order_only"] } }
        ELSE IF $p.limit > { uid: 50000, flags: 5000, summary: 1000, full: 1000 }[$p.fields] { { limit: ["too_large_for_fields"] } }
        ELSE { NONE };
    IF $refusal IS NOT NONE { RETURN fn::error_result("MAIL_INVALID_PARAMETERS", $p.language, { fields: $refusal }); };
    LET $mailbox = (SELECT id, tenant, account, uid_next, total, received_min, received_max FROM ONLY $p.mailbox);
    IF $mailbox == NONE { RETURN fn::error_result("MAIL_MAILBOX_NOT_FOUND", $p.language, { mailbox: <string> $p.mailbox }); };
    -- Contrôle complet une fois par appel (min_aal compris) : la lecture du dossier n'a passé que la règle allégée
    IF !fn::mail_can({ action: "mailbox", tenant: $mailbox.tenant, account: $mailbox.account }) { RETURN fn::error_result("MAIL_PERMISSION_DENIED", $p.language, {}); };
    LET $by_uid = $by_range OR $p.fields IN ["uid", "flags"];
    -- Lectures par identifiants (décision P1) : seules les fiches lues sont parcourues
    LET $rows = IF $p.uids IS NOT NONE {
        fn::mail_message_rows(fn::mail_message_uids_resolve($mailbox.id, $p.uids), $mailbox.id, $p.fields)
    } ELSE IF $by_uid {
        fn::mail_message_uid_page($mailbox.id, $p.uid_min ?? 1, math::min([$p.uid_max ?? 4294967295, $mailbox.uid_next - 1]), $p.limit + 1, $p.fields)
    } ELSE {
        -- Date décroissante, UID pour départager deux messages de même date
        fn::mail_message_date_page($mailbox, $p.before, $p.limit + 1)
    };
    LET $page = IF $p.uids IS NOT NONE { $rows } ELSE { array::slice($rows, 0, $p.limit) };
    LET $items = IF $by_uid OR $p.uids IS NOT NONE OR $p.fields = "full" { $page } ELSE { array::map($page, |$m| object::remove($m, ["envelope", "structure"])) };
    LET $last = array::last($page);
    LET $next = IF $p.uids IS NOT NONE OR array::len($rows) <= $p.limit { NONE }
        ELSE IF $by_uid { { uid_min: (IF $p.fields = "uid" { $last } ELSE { $last.uid }) + 1 } }
        ELSE { { before: { received_at: $last.received_at, id: <string> $last.id } } };
    RETURN fn::result_ok({ items: $items, next: $next });
} COMMENT "Messages d'un dossier ({ mailbox ; une sélection : before ({ received_at, id } : curseur par date décroissante), uid_min / uid_max (plage d'UID croissants), ou uids (1 à 1 000 UID : ceux qui existent, par UID croissant, UID absents ignorés) ; sans sélection : par date, ou par UID pour les projections uid et flags ; limit (50 ; au plus 50 000 pour uid, 5 000 pour flags, 1 000 sinon) ; fields : uid (UID seuls, SELECT d'IMAP), flags (id, uid, modseq, drapeaux, mots-clés), summary (sans enveloppe ni structure), full }) : jamais par décalage ; lectures par plages d'identifiants bornées (seules les fiches rendues sont parcourues) ; { items (entiers pour uid), next (curseur suivant, NONE à la fin) }, protection du contenu comprise (summary, full). Clés de SORT et de THREAD, tailles de POP3 : fn::mail_message_keys. Droit : titulaire du compte";

-- ----------------------------------------------------------------------------
-- fn::mail_message_keys
-- ----------------------------------------------------------------------------

-- Lecture propre des clés de tri, des clés de fil et des tailles (décision du CTO après le
-- sous-lot 9d, appliquée au 9f) : une seule lecture bornée par appel, sans fenêtres ni tri par
-- SurrealDB, sous la session système de l'hôte après le seul contrôle du titulaire par
-- fn::mail_mailbox_scope (décision du CTO du 2026-12-03, comme fn::mail_search_text_resolve). L'ordre des clés d'identifiant est celui des UID (fn::mail_message_key_text : clé
-- posée à l'inscription et vérifiée par la garde ; une clé de dossier n'a pas de « _ ») : une
-- plage rend les fiches du seul dossier, par UID croissant, et LIMIT arrête son parcours (vérifié
-- sur SurrealDB 3.3.4 : 1 000 fiches d'une plage de 20 000 lues en 22 ms). Une liste
-- d'identifiants rend les fiches dans l'ordre de la liste. Seules les fiches lues sont
-- parcourues, sans règle de lecture par fiche (session système).

DEFINE FUNCTION OVERWRITE fn::mail_message_keys($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        mailbox: { checks: [|$v: any| fn::validation_record($v, "mail_mailbox")], required: true },
        account: { checks: [|$v: any| fn::validation_record($v, "mail_account")], required: true },
        uid_min: { checks: [|$v: any| fn::validation_integer($v, 1, 4294967295)] },
        uid_max: { checks: [|$v: any| fn::validation_integer($v, 1, 4294967295)] },
        uids: { checks: [|$v: any| fn::validation_array_length($v, 1, 5000), |$v: any| fn::validation_array_integers($v, 1, 4294967295), |$v: any| fn::validation_array_unique($v)] },
        limit: { checks: [|$v: any| fn::validation_integer($v, 1, 50000)] },
        fields: { checks: [|$v: any| fn::validation_enum($v, ["size", "sort", "thread"], true)], required: true },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field });
    };
    LET $p = $report.value;
    LET $max = { size: 50000, sort: 5000, thread: 5000 }[$p.fields];
    -- Une seule sélection : plage d'UID (avec limit) ou liste d'UID
    LET $refusal = IF $p.uids IS NOT NONE AND ($p.uid_min IS NOT NONE OR $p.uid_max IS NOT NONE OR $p.limit IS NOT NONE) { { uids: ["uids_or_uid_range"] } }
        ELSE IF ($p.limit ?? 0) > $max { { limit: ["too_large_for_fields"] } }
        ELSE IF array::len($p.uids ?? []) > $max { { uids: ["too_large_for_fields"] } }
        ELSE { NONE };
    IF $refusal IS NOT NONE { RETURN fn::error_result("MAIL_INVALID_PARAMETERS", $p.language, { fields: $refusal }); };
    -- Session système de l'hôte seulement : la session a déjà contrôlé le titulaire
    -- (fn::mail_mailbox_scope) ; aucune autre identité ne lit les clés par ici
    IF !fn::auth_session_valid({}).system { RETURN fn::error_result("MAIL_PERMISSION_DENIED", $p.language, {}); };
    LET $mailbox = (SELECT id, account, uid_next FROM ONLY $p.mailbox);
    IF $mailbox == NONE OR $mailbox.account != $p.account { RETURN fn::error_result("MAIL_MAILBOX_NOT_FOUND", $p.language, { mailbox: <string> $p.mailbox }); };
    IF $p.uids IS NOT NONE {
        RETURN fn::result_ok({ items: fn::mail_message_key_rows($mailbox.id, 0, 0, array::sort($p.uids), $p.fields, $max), next: NONE });
    };
    LET $from = $p.uid_min ?? 1;
    LET $to = math::min([$p.uid_max ?? 4294967295, $mailbox.uid_next - 1]);
    IF $from > $to { RETURN fn::result_ok({ items: [], next: NONE }); };
    LET $limit = $p.limit ?? $max;
    -- Une fiche de plus que la page : il en reste après
    LET $rows = fn::mail_message_key_rows($mailbox.id, $from, $to, NONE, $p.fields, $limit + 1);
    IF array::len($rows) <= $limit { RETURN fn::result_ok({ items: $rows, next: NONE }); };
    LET $page = array::slice($rows, 0, $limit);
    RETURN fn::result_ok({ items: $page, next: { uid_min: array::last($page).uid + 1 } });
} COMMENT "Clés des messages d'un dossier ({ mailbox, account (compte du dossier, rendu par fn::mail_mailbox_scope) ; une sélection : uid_min / uid_max (plage d'UID, avec limit) ou uids (1 à 5 000 UID : ceux qui existent, UID absents ignorés) ; limit (plage seulement : au plus 50 000 pour size, 5 000 pour sort et thread, ce maximum par défaut) ; fields : size (UID et taille rangée, photographie de la boîte de POP3), sort (clés de SORT : uid, dates, taille, sujet de base coupé à 256 caractères, clés de tri), thread (clés de THREAD : uid, dates, Message-ID, premier In-Reply-To, 50 dernières References, sujet de base coupé à 256 caractères, marque de réponse) }) : une lecture bornée par appel, sans fenêtres ; { items (par UID croissant), next ({ uid_min } de la page suivante d'une plage, NONE à la fin) } ; dossier absent ou d'un autre compte : MAIL_MAILBOX_NOT_FOUND. Droit : session système de l'hôte seulement, après le contrôle du titulaire par fn::mail_mailbox_scope (décision du CTO du 2026-12-03)";

DEFINE FUNCTION OVERWRITE fn::mail_message_key_rows($mailbox: record<mail_mailbox>, $from: int, $to: int, $uids: option<array<int>>, $fields: string, $limit: int) -> array {
    -- LIMIT n'arrête le parcours d'une plage que si elle est écrite dans FROM (une plage passée
    -- dans une variable est lue en entier, SurrealDB 3.3.4) : chaque projection a donc sa lecture
    -- par plage et sa lecture par identifiants
    LET $low = fn::mail_message_key_text($mailbox, $from);
    LET $high = fn::mail_message_key_text($mailbox, $to + 1);
    LET $ids = IF $uids IS NONE { [] } ELSE { fn::mail_message_uids_resolve($mailbox, $uids) };
    RETURN IF $fields = "size" {
        IF $uids IS NONE { (SELECT uid, size FROM type::record("mail_message", $low..$high) LIMIT $limit) }
        ELSE { (SELECT uid, size FROM $ids) }
    } ELSE IF $fields = "sort" {
        IF $uids IS NONE {
            (SELECT uid, received_at, sent_at, size, IF base_subject IS NONE { NONE } ELSE { string::slice(base_subject, 0, 256) } AS base_subject,
                sort_from, sort_to, sort_cc, sort_display_from, sort_display_to FROM type::record("mail_message", $low..$high) LIMIT $limit)
        } ELSE {
            (SELECT uid, received_at, sent_at, size, IF base_subject IS NONE { NONE } ELSE { string::slice(base_subject, 0, 256) } AS base_subject,
                sort_from, sort_to, sort_cc, sort_display_from, sort_display_to FROM $ids)
        }
    } ELSE {
        IF $uids IS NONE {
            (SELECT uid, received_at, sent_at, message_id, (envelope.in_reply_to ?? [])[0] AS in_reply_to, array::slice(envelope.references ?? [], -50) AS references,
                IF base_subject IS NONE { NONE } ELSE { string::slice(base_subject, 0, 256) } AS base_subject, subject_reply FROM type::record("mail_message", $low..$high) LIMIT $limit)
        } ELSE {
            (SELECT uid, received_at, sent_at, message_id, (envelope.in_reply_to ?? [])[0] AS in_reply_to, array::slice(envelope.references ?? [], -50) AS references,
                IF base_subject IS NONE { NONE } ELSE { string::slice(base_subject, 0, 256) } AS base_subject, subject_reply FROM $ids)
        }
    };
} COMMENT "Interne : messages du dossier $mailbox d'UID $uids (liste croissante : seules les fiches qui existent et sont lisibles sont rendues), ou, sans liste, au plus $limit messages d'UID compris entre $from et $to, par UID croissant (ordre des clés d'identifiant), selon la projection $fields : size (UID et taille), sort (clés de SORT), thread (clés de THREAD) ; LIMIT arrête le parcours de la plage";

-- ----------------------------------------------------------------------------
-- fn::mail_message_changes
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_message_changes($params: object) {
    LET $report = fn::validation_object_execute($params, {
        fields: {
            account: { pipeline: [{ rule: "record", options: { expected_table: "mail_account" } }] },
            mailbox: { pipeline: [{ rule: "record", options: { expected_table: "mail_mailbox" } }] },
            since: { pipeline: [{ rule: "integer", options: { min_value: 0 } }], required: true },
            limit: { pipeline: [{ rule: "integer", options: { min_value: 1, max_value: 5000 } }], default: 1000 },
            language: { pipeline: [{ rule: "language_code", options: { allow_alpha3: false } }], default: "fr" }
        },
        unknown_keys: "reject"
    }, 20);
    IF !$report.valid OR ($report.value.account IS NONE) = ($report.value.mailbox IS NONE) {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: IF $report.valid { { account: ["account_or_mailbox"] } } ELSE { $report.by_field } });
    };
    LET $p = $report.value;
    LET $mailbox = IF $p.mailbox IS NONE { NONE } ELSE { (SELECT id, account, highest_modseq FROM ONLY $p.mailbox) };
    IF $p.mailbox IS NOT NONE AND $mailbox == NONE { RETURN fn::error_result("MAIL_MAILBOX_NOT_FOUND", $p.language, { mailbox: <string> $p.mailbox }); };
    LET $account = (SELECT id, tenant, modseq, changes_floor FROM ONLY ($p.account ?? $mailbox.account));
    IF $account == NONE { RETURN fn::error_result("MAIL_ACCOUNT_NOT_FOUND", $p.language, {}); };
    IF !fn::mail_can({ action: "mailbox", tenant: $account.tenant, account: $account.id }) { RETURN fn::error_result("MAIL_PERMISSION_DENIED", $p.language, {}); };
    -- Effacements plus anciens purgés : resynchronisation complète (IMAP) ou cannotCalculateChanges (JMAP)
    IF $p.since < $account.changes_floor { RETURN fn::error_result("MAIL_CHANGES_TOO_OLD", $p.language, { since: $p.since, floor: $account.changes_floor }); };
    LET $box_key = IF $mailbox IS NONE { NONE } ELSE { <string> $mailbox.id };
    LET $changed_rows = IF $mailbox IS NONE {
        (SELECT id, mailbox, uid, modseq, seen, answered, flagged, deleted, draft, keywords FROM mail_message WHERE account = $account.id AND modseq > $p.since ORDER BY modseq, id LIMIT $p.limit + 1)
    } ELSE {
        (SELECT id, mailbox, uid, modseq, seen, answered, flagged, deleted, draft, keywords FROM mail_message WHERE mailbox = $mailbox.id AND modseq > $p.since ORDER BY modseq, id LIMIT $p.limit + 1)
    };
    LET $removed_rows = IF $mailbox IS NONE {
        (SELECT id, kind, mailbox, uid, object, modseq FROM mail_tombstone WHERE account = $account.id AND modseq > $p.since ORDER BY modseq, id LIMIT $p.limit + 1)
    } ELSE {
        (SELECT id, kind, mailbox, uid, object, modseq FROM mail_tombstone WHERE mailbox = $box_key AND modseq > $p.since ORDER BY modseq, id LIMIT $p.limit + 1)
    };
    -- Numéros de modification des deux listes (déjà triées), triés ensemble pour placer la coupure
    LET $modseqs = array::sort::asc(array::concat($changed_rows.modseq, $removed_rows.modseq));
    -- Coupure entre deux numéros de modification : un numéro n'est jamais rendu à moitié ; un
    -- numéro plus grand que limit (lot d'une seule écriture) est rendu en entier
    LET $cut = IF array::len($modseqs) <= $p.limit { NONE } ELSE { $modseqs[$p.limit] };
    LET $whole = IF $cut IS NONE OR $modseqs[0] < $cut { NONE } ELSE {
        IF $mailbox IS NONE {
            { changed: (SELECT id, mailbox, uid, modseq, seen, answered, flagged, deleted, draft, keywords FROM mail_message WHERE account = $account.id AND modseq = $cut ORDER BY id),
              removed: (SELECT id, kind, mailbox, uid, object, modseq FROM mail_tombstone WHERE account = $account.id AND modseq = $cut ORDER BY id) }
        } ELSE {
            { changed: (SELECT id, mailbox, uid, modseq, seen, answered, flagged, deleted, draft, keywords FROM mail_message WHERE mailbox = $mailbox.id AND modseq = $cut ORDER BY id),
              removed: (SELECT id, kind, mailbox, uid, object, modseq FROM mail_tombstone WHERE mailbox = $box_key AND modseq = $cut ORDER BY id) }
        }
    };
    LET $changed = IF $whole IS NOT NONE { $whole.changed } ELSE IF $cut IS NONE { $changed_rows } ELSE { array::filter($changed_rows, |$row| $row.modseq < $cut) };
    LET $removed = IF $whole IS NOT NONE { $whole.removed } ELSE IF $cut IS NONE { $removed_rows } ELSE { array::filter($removed_rows, |$row| $row.modseq < $cut) };
    LET $highest = IF $whole IS NOT NONE { $cut } ELSE IF $cut IS NOT NONE { $cut - 1 } ELSE IF $mailbox IS NONE { $account.modseq } ELSE { $mailbox.highest_modseq };
    -- Numéro rendu en entier : d'autres changements le suivent-ils ?
    LET $beyond = IF $whole IS NONE { $cut IS NOT NONE } ELSE IF $mailbox IS NONE {
        array::len(SELECT VALUE id FROM mail_message WHERE account = $account.id AND modseq > $cut LIMIT 1) > 0
            OR array::len(SELECT VALUE id FROM mail_tombstone WHERE account = $account.id AND modseq > $cut LIMIT 1) > 0
    } ELSE {
        array::len(SELECT VALUE id FROM mail_message WHERE mailbox = $mailbox.id AND modseq > $cut LIMIT 1) > 0
            OR array::len(SELECT VALUE id FROM mail_tombstone WHERE mailbox = $box_key AND modseq > $cut LIMIT 1) > 0
    };
    RETURN fn::result_ok({
        changed: $changed,
        removed: array::map($removed, |$row| object::remove($row, "id")),
        highest_modseq: math::max([$highest, $p.since]),
        more: $beyond
    });
} COMMENT "Changements d'un compte ({ account }) ou d'un dossier ({ mailbox }) depuis un numéro de modification ({ since }, limit : 1 000, 5 000 au plus) : { changed : messages créés ou modifiés (id, mailbox, uid, modseq, drapeaux, keywords), removed : effacements (kind, mailbox, uid, object, modseq), highest_modseq : numéro jusqu'auquel la réponse est complète (since de l'appel suivant), more } ; un numéro n'est jamais coupé entre deux pages ; MAIL_CHANGES_TOO_OLD sous le plancher du compte (effacements purgés). Droit : titulaire du compte";

-- ----------------------------------------------------------------------------
-- fn::mail_message_flags_set
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_message_flags_set($params: object) {
    LET $report = fn::validation_fields_execute($params, object::extend(fn::mail_message_target_fields(), {
        add: { checks: [|$v: any| fn::mail_keywords_check($v)] },
        remove: { checks: [|$v: any| fn::mail_keywords_check($v)] },
        replace: { checks: [|$v: any| fn::mail_keywords_check($v)] },
        unchanged_since: { checks: [|$v: any| fn::validation_integer($v, 0, NONE)] },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }), "reject");
    IF !$report.valid OR ($report.value.replace IS NOT NONE AND ($report.value.add IS NOT NONE OR $report.value.remove IS NOT NONE))
        OR ($report.value.replace IS NONE AND $report.value.add IS NONE AND $report.value.remove IS NONE) {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: IF $report.valid { { replace: ["replace_or_add_remove"] } } ELSE { $report.by_field } });
    };
    LET $p = $report.value;
    LET $loaded = fn::mail_message_targets($p);
    IF $loaded.code IS NOT NONE { RETURN fn::error_result($loaded.code, $p.language, $loaded.details); };
    -- UID tous absents : rien à changer
    IF array::len($loaded.rows) = 0 { RETURN fn::result_ok({ updated: [], unchanged: [], conflicts: [] }); };
    LET $settings = fn::mail_settings_effective({ tenant: $loaded.account.tenant });
    -- CONDSTORE (RFC 7162) : un message modifié depuis unchanged_since n'est pas touché
    LET $conflicts = array::filter($loaded.rows, |$m| $p.unchanged_since IS NOT NONE AND $m.modseq > $p.unchanged_since);
    LET $planned = array::map(array::filter($loaded.rows, |$m| $p.unchanged_since IS NONE OR $m.modseq <= $p.unchanged_since), |$m| {
        LET $flags = fn::mail_flags_apply($m, $p.add ?? [], $p.remove ?? [], $p.replace);
        RETURN object::extend($flags, { id: $m.id, uid: $m.uid, mailbox: $m.mailbox, modseq: $m.modseq, content: $m.content, previous: $m.keywords, changed: $flags.seen != $m.seen OR $flags.answered != $m.answered OR $flags.flagged != $m.flagged OR $flags.deleted != $m.deleted OR $flags.draft != $m.draft OR $flags.keywords != $m.keywords });
    });
    IF array::any($planned, |$m| array::len($m.keywords) > $settings.max_keywords_per_message) {
        RETURN fn::error_result("MAIL_KEYWORD_LIMIT", $p.language, { max_keywords_per_message: $settings.max_keywords_per_message });
    };
    LET $changes = array::filter($planned, |$m| $m.changed);
    IF !fn::mail_keywords_room($changes, $settings.max_keywords_per_mailbox) {
        RETURN fn::error_result("MAIL_KEYWORD_LIMIT", $p.language, { max_keywords_per_mailbox: $settings.max_keywords_per_mailbox });
    };
    LET $modseq = fn::mail_modseq_next($loaded.account.id);
    LET $written = array::map($changes, |$m| (UPDATE ONLY $m.id SET seen = $m.seen, answered = $m.answered, flagged = $m.flagged, deleted = $m.deleted, draft = $m.draft, keywords = $m.keywords, modseq = $modseq RETURN VALUE id));
    IF array::any($written, |$w| $w IS NONE) { RETURN fn::error_result("MAIL_WRITE_FORBIDDEN", $p.language, { table: "mail_message" }); };
    -- Apprentissage anti-spam (lot 11, §4.5) : $junk ou junk posé ⇒ indésirable, $notjunk ou nonjunk ⇒ sain
    LET $labels = array::filter(array::map($changes, |$m| {
        LET $label = fn::mail_spam_keyword_label($m.previous, $m.keywords);
        RETURN IF $label IS NONE { NONE } ELSE { { content: $m.content, label: $label, source: "keyword" } };
    }), |$i| $i IS NOT NONE);
    IF array::len($labels) > 0 { fn::mail_spam_learn($loaded.account, $settings, $labels); };
    LET $state = |$m, $at| { id: $m.id, uid: $m.uid, modseq: $at, seen: $m.seen, answered: $m.answered, flagged: $m.flagged, deleted: $m.deleted, draft: $m.draft, keywords: $m.keywords };
    RETURN fn::result_ok({
        updated: array::map($changes, |$m| $state($m, $modseq)),
        unchanged: array::map(array::filter($planned, |$m| !$m.changed), |$m| $state($m, $m.modseq)),
        conflicts: array::map($conflicts, |$m| { id: $m.id, uid: $m.uid, modseq: $m.modseq })
    });
} COMMENT "Change les drapeaux et mots-clés de messages d'un même compte ({ messages (1 à 500 identifiants), ou mailbox et uids (1 à 500 UID du dossier ; UID absents ignorés) ; add, remove, ou replace : $seen, $answered, $flagged, $deleted, $draft et mots-clés IMAP, mis en minuscules ; unchanged_since (CONDSTORE) }) : un numéro de modification pour l'appel, compteurs et mots-clés en usage des dossiers ; un message inchangé n'est pas réécrit ; { updated et unchanged : [{ id, uid, modseq, seen, answered, flagged, deleted, draft, keywords }] (état après l'appel : réponse FETCH sans relecture), conflicts : [{ id, uid, modseq }] (modifiés depuis unchanged_since, laissés tels quels) } ; MAIL_KEYWORD_LIMIT (message, ou mots-clés en usage d'un dossier) ; apprentissage anti-spam dans la même transaction (lot 11) : $junk ou junk ajouté, échantillon indésirable ; $notjunk ou nonjunk ajouté, échantillon sain (fn::mail_spam_learn, si l'organisation apprend). Droit : titulaire du compte";

-- ----------------------------------------------------------------------------
-- fn::mail_message_move
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_message_move($params: object) {
    LET $report = fn::validation_fields_execute($params, object::extend(fn::mail_message_target_fields(), {
        target: { checks: [|$v: any| fn::validation_record($v, "mail_mailbox")], required: true },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }), "reject");
    IF !$report.valid {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field });
    };
    LET $p = $report.value;
    LET $loaded = fn::mail_message_targets($p);
    IF $loaded.code IS NOT NONE { RETURN fn::error_result($loaded.code, $p.language, $loaded.details); };
    LET $target = (SELECT id, account, role, uid_next, uid_validity FROM ONLY $p.target);
    IF $target == NONE OR $target.account != $loaded.account.id { RETURN fn::error_result("MAIL_MAILBOX_NOT_FOUND", $p.language, { mailbox: <string> $p.target }); };
    -- Un message déjà dans le dossier cible reste inchangé (ni nouvel UID, ni numéro de modification)
    LET $rows = array::filter($loaded.rows, |$m| $m.mailbox != $target.id);
    LET $count = array::len($rows);
    IF $count = 0 { RETURN fn::result_ok({ moved: [], uid_validity: $target.uid_validity }); };
    IF $target.uid_next + $count - 1 > 4294967295 { RETURN fn::error_result("MAIL_MAILBOX_UID_EXHAUSTED", $p.language, {}); };
    LET $max_keywords = fn::mail_settings_effective({ tenant: $loaded.account.tenant }).max_keywords_per_mailbox;
    IF !fn::mail_keywords_room(array::map($rows, |$m| { mailbox: $target.id, keywords: $m.keywords }), $max_keywords) {
        RETURN fn::error_result("MAIL_KEYWORD_LIMIT", $p.language, { max_keywords_per_mailbox: $max_keywords });
    };
    -- Dossier et UID font partie de l'identifiant (décision P1) : pour chaque message, dans l'ordre
    -- des UID sources, l'ancienne fiche est retirée (pierre tombale à la source, numéro de
    -- modification suivant du compte, contenu libéré s'il n'a plus de lecteur) puis la nouvelle
    -- inscrite dans le dossier cible sous ce même numéro, sur le même contenu (qui redevient
    -- stocké), avec le même email_id (identifiant JMAP), le même fil et les mêmes drapeaux. Le
    -- volume du compte ne change pas : le quota n'est pas recompté.
    LET $moved = array::map(<array> (0..$count), |$i| {
        LET $source = $rows[$i];
        LET $gone = (DELETE ONLY $source.id RETURN BEFORE);
        IF $gone == NONE { RETURN NONE; };
        LET $modseq = (SELECT VALUE modseq FROM ONLY $source.account);
        LET $uid = $target.uid_next + $i;
        LET $created = (CREATE ONLY fn::mail_message_key($target.id, $uid) CONTENT {
            tenant: $source.tenant, account: $source.account, owner: $source.owner, mailbox: $target.id, content: $source.content, protection: $source.protection, origin: "move", email_id: $source.email_id,
            uid: $uid, modseq: $modseq, create_modseq: $modseq, visible_modseq: $source.visible_modseq, thread: $source.thread, thread_orphan: $source.thread_orphan,
            received_at: $source.received_at, sent_at: $source.sent_at, sent_offset: $source.sent_offset, size: $source.size,
            seen: $source.seen, answered: $source.answered, flagged: $source.flagged, deleted: $source.deleted, draft: $source.draft, keywords: $source.keywords,
            message_id: $source.message_id, base_subject: $source.base_subject, subject_reply: $source.subject_reply, has_attachment: $source.has_attachment, envelope: $source.envelope, structure: $source.structure,
            sort_from: $source.sort_from, sort_to: $source.sort_to, sort_cc: $source.sort_cc, sort_display_from: $source.sort_display_from, sort_display_to: $source.sort_display_to
        });
        RETURN IF $created == NONE { NONE } ELSE { { id: $created.id, from: $source.id, from_uid: $source.uid, uid: $uid, modseq: $modseq } };
    });
    IF array::any($moved, |$m| $m IS NONE) { RETURN fn::error_result("MAIL_WRITE_FORBIDDEN", $p.language, { table: "mail_message" }); };
    -- Apprentissage anti-spam (lot 11, §4.5) : vers Junk, indésirable ; hors de Junk (ni vers trash), sain
    fn::mail_spam_gesture($loaded.account, $rows, $target.role, "move");
    RETURN fn::result_ok({ moved: $moved, uid_validity: $target.uid_validity });
} COMMENT "Déplace des messages d'un même compte ({ messages (1 à 500 identifiants), ou mailbox et uids (1 à 500 UID du dossier source ; UID absents ignorés) ; target : dossier cible }) : nouvelle fiche dans le dossier cible (nouvel UID, donc nouvel identifiant ; même email_id JMAP, même contenu, même fil, mêmes drapeaux ; origine move, sans les résultats de réception), ancienne fiche retirée avec sa pierre tombale dans le dossier source, dans la même transaction ; un numéro de modification par message, commun à la pierre tombale et à la nouvelle fiche ; un message déjà dans le dossier cible reste inchangé et n'est pas rendu ; { moved : [{ id (nouvel identifiant), from (ancien), from_uid, uid, modseq }], uid_validity (du dossier cible : COPYUID) } ; MAIL_MAILBOX_UID_EXHAUSTED, MAIL_KEYWORD_LIMIT (mots-clés en usage du dossier cible) ; apprentissage anti-spam dans la même transaction (lot 11) : vers un dossier de rôle junk, échantillon indésirable ; hors de Junk vers un dossier qui n'est ni junk ni trash, échantillon sain (fn::mail_spam_gesture, si l'organisation apprend). Droit : titulaire du compte";

-- ----------------------------------------------------------------------------
-- fn::mail_message_copy
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_message_copy($params: object) {
    LET $report = fn::validation_fields_execute($params, object::extend(fn::mail_message_target_fields(), {
        target: { checks: [|$v: any| fn::validation_record($v, "mail_mailbox")], required: true },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }), "reject");
    IF !$report.valid {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field });
    };
    LET $p = $report.value;
    LET $loaded = fn::mail_message_targets($p);
    IF $loaded.code IS NOT NONE { RETURN fn::error_result($loaded.code, $p.language, $loaded.details); };
    LET $target = (SELECT id, account, role, uid_next, uid_validity FROM ONLY $p.target);
    IF $target == NONE OR $target.account != $loaded.account.id { RETURN fn::error_result("MAIL_MAILBOX_NOT_FOUND", $p.language, { mailbox: <string> $p.target }); };
    LET $count = array::len($loaded.rows);
    IF $count = 0 { RETURN fn::result_ok({ copied: [], uid_validity: $target.uid_validity }); };
    IF $target.uid_next + $count - 1 > 4294967295 { RETURN fn::error_result("MAIL_MAILBOX_UID_EXHAUSTED", $p.language, {}); };
    -- Une copie compte à nouveau dans le quota (contenu partagé, aucun octet recopié)
    LET $account = $loaded.account;
    LET $settings = fn::mail_settings_effective({ tenant: $account.tenant });
    LET $quota = $account.quota_bytes ?? $settings.default_quota_bytes;
    LET $added = math::sum(array::map($loaded.rows, |$m| $m.size));
    IF $quota IS NOT NONE AND $account.used_bytes + $added > $quota {
        IF $account.quota_exceeded_at IS NONE { UPDATE $account.id SET quota_exceeded_at = time::now(); };
        RETURN fn::error_result("MAIL_QUOTA_EXCEEDED", $p.language, { quota_bytes: $quota, used_bytes: $account.used_bytes });
    };
    IF !fn::mail_keywords_room(array::map($loaded.rows, |$m| { mailbox: $target.id, keywords: $m.keywords }), $settings.max_keywords_per_mailbox) {
        RETURN fn::error_result("MAIL_KEYWORD_LIMIT", $p.language, { max_keywords_per_mailbox: $settings.max_keywords_per_mailbox });
    };
    LET $modseq = fn::mail_modseq_next($account.id);
    LET $rows = $loaded.rows;
    LET $copied = array::map(<array> (0..$count), |$i| {
        LET $source = $rows[$i];
        LET $created = (CREATE ONLY fn::mail_message_key($target.id, $target.uid_next + $i) CONTENT {
            tenant: $source.tenant, account: $source.account, owner: $source.owner, mailbox: $target.id, content: $source.content, protection: $source.protection, origin: "copy", email_id: <string> rand::uuid::v7(),
            uid: $target.uid_next + $i, modseq: $modseq, create_modseq: $modseq, thread: $source.thread, thread_orphan: $source.thread_orphan,
            received_at: $source.received_at, sent_at: $source.sent_at, sent_offset: $source.sent_offset, size: $source.size,
            seen: $source.seen, answered: $source.answered, flagged: $source.flagged, deleted: $source.deleted, draft: $source.draft, keywords: $source.keywords,
            message_id: $source.message_id, base_subject: $source.base_subject, subject_reply: $source.subject_reply, has_attachment: $source.has_attachment, envelope: $source.envelope, structure: $source.structure,
            sort_from: $source.sort_from, sort_to: $source.sort_to, sort_cc: $source.sort_cc, sort_display_from: $source.sort_display_from, sort_display_to: $source.sort_display_to
        });
        RETURN IF $created == NONE { NONE } ELSE { { source: $source.id, source_uid: $source.uid, id: $created.id, uid: $created.uid } };
    });
    IF array::any($copied, |$c| $c IS NONE) { RETURN fn::error_result("MAIL_WRITE_FORBIDDEN", $p.language, { table: "mail_message" }); };
    -- Apprentissage anti-spam (lot 11, §4.5) : copie vers Junk, indésirable
    fn::mail_spam_gesture($account, $rows, $target.role, "copy");
    RETURN fn::result_ok({ copied: $copied, uid_validity: $target.uid_validity });
} COMMENT "Copie des messages d'un même compte ({ messages (1 à 500 identifiants), ou mailbox et uids (1 à 500 UID du dossier source ; UID absents ignorés) ; target : dossier cible }) : nouvelles fiches d'origine copy sur le même contenu (aucun octet recopié, lecteurs du contenu comptés), même fil, drapeaux et mots-clés gardés, nouveaux UID, un numéro de modification pour l'appel ; quota compté à nouveau (MAIL_QUOTA_EXCEEDED) ; { copied : [{ source, source_uid, id, uid }], uid_validity (du dossier cible : COPYUID) } ; MAIL_KEYWORD_LIMIT (mots-clés en usage du dossier cible) ; apprentissage anti-spam dans la même transaction (lot 11) : copie vers un dossier de rôle junk, échantillon indésirable (fn::mail_spam_gesture, si l'organisation apprend). Droit : titulaire du compte";

-- ----------------------------------------------------------------------------
-- fn::mail_message_expunge
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_message_expunge($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        mailbox: { checks: [|$v: any| fn::validation_record($v, "mail_mailbox")], required: true },
        messages: { checks: [|$v: any| fn::validation_array_length($v, 1, 500), |$v: any| fn::validation_array_unique($v), |$v: any| array::map($v, |$m: any| fn::validation_record($m, "mail_message"))] },
        uids: { checks: [|$v: any| fn::validation_array_length($v, 1, 500), |$v: any| fn::validation_array_integers($v, 1, 4294967295), |$v: any| fn::validation_array_unique($v)] },
        all: { checks: [|$v: any| fn::validation_boolean($v)], default: false },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid OR array::len(array::filter([$report.value.messages IS NOT NONE, $report.value.uids IS NOT NONE, $report.value.all == true], |$mode| $mode)) > 1 {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: IF $report.valid { { all: ["messages_uids_or_all"] } } ELSE { $report.by_field } });
    };
    LET $p = $report.value;
    LET $mailbox = (SELECT id, tenant, account, uid_next FROM ONLY $p.mailbox);
    IF $mailbox == NONE { RETURN fn::error_result("MAIL_MAILBOX_NOT_FOUND", $p.language, { mailbox: <string> $p.mailbox }); };
    -- Contrôle complet une fois par appel (min_aal compris) : la lecture du dossier n'a passé que la règle allégée
    IF !fn::mail_can({ action: "mailbox", tenant: $mailbox.tenant, account: $mailbox.account }) { RETURN fn::error_result("MAIL_PERMISSION_DENIED", $p.language, {}); };
    LET $account = (SELECT id, state, modseq FROM ONLY $mailbox.account);
    IF $account.state != "active" { RETURN fn::error_result(IF $account.state = "deleting" { "MAIL_ACCOUNT_DELETING" } ELSE { "MAIL_ACCOUNT_DISABLED" }, $p.language, {}); };
    -- Messages nommés (effacés, \Deleted ou non) ; UID nommés \Deleted (UID EXPUNGE, RFC 4315 ;
    -- UID absents ignorés) ; tous les messages (vidage d'un dossier, lu par plages d'UID bornées) ;
    -- sinon les \Deleted du dossier ; 500 par appel
    LET $candidates = IF $p.messages IS NOT NONE {
        (SELECT id, uid FROM $p.messages WHERE mailbox = $mailbox.id ORDER BY uid)
    } ELSE IF $p.uids IS NOT NONE {
        (SELECT id, uid FROM fn::mail_message_uids_resolve($mailbox.id, $p.uids) WHERE mailbox = $mailbox.id AND deleted = true ORDER BY uid)
    } ELSE IF $p.all {
        array::map(fn::mail_message_uid_page($mailbox.id, 1, $mailbox.uid_next - 1, 501, "uid"), |$uid| { id: fn::mail_message_key($mailbox.id, $uid), uid: $uid })
    } ELSE {
        -- Index (dossier, deleted) sans tri : un tri par UID ferait parcourir tout le dossier par
        -- l'index (dossier, uid), permission de chaque fiche comprise (banc du lot 8b : 6 s par lot
        -- de 500 dans un dossier de 100 000) ; les 501 premiers trouvés, rangés par UID ensuite
        array::map(array::sort::asc((SELECT VALUE uid FROM mail_message WHERE mailbox = $mailbox.id AND deleted = true LIMIT 501)), |$uid| { id: fn::mail_message_key($mailbox.id, $uid), uid: $uid })
    };
    IF $p.messages IS NOT NONE AND array::len($candidates) != array::len($p.messages) {
        RETURN fn::error_result("MAIL_MESSAGE_NOT_FOUND", $p.language, { messages: array::map(array::complement($p.messages, $candidates.id), |$m| <string> $m) });
    };
    LET $targets = array::slice($candidates, 0, 500);
    LET $ids = $targets.id;
    LET $deleted = IF array::len($ids) = 0 { [] } ELSE { (DELETE $ids RETURN BEFORE) };
    IF array::len($deleted) != array::len($ids) { RETURN fn::error_result("MAIL_WRITE_FORBIDDEN", $p.language, { table: "mail_message" }); };
    -- Numéros de modification des effacements, posés par les pierres tombales
    LET $keys = array::map($ids, |$id| <string> $id);
    LET $tombs = (SELECT object, uid, modseq FROM mail_tombstone WHERE account = $account.id AND modseq > $account.modseq AND kind = "message" AND object IN $keys ORDER BY modseq);
    RETURN fn::result_ok({
        expunged: array::map($tombs, |$t| { id: type::record($t.object), uid: $t.uid, modseq: $t.modseq }),
        more: array::len($candidates) > 500
    });
} COMMENT "Efface définitivement des messages d'un dossier ({ mailbox ; une sélection au plus : messages (1 à 500 identifiants, \\Deleted ou non), uids (1 à 500 UID : les \\Deleted parmi eux, UID EXPUNGE ; UID absents ignorés), all (tous les messages du dossier, 500 par appel : vidage avant suppression) ; sans sélection : les messages \\Deleted, 500 par appel }) : pierre tombale et numéro de modification par message, compteurs, lecteurs des contenus (un contenu sans lecteur est libéré, puis retiré avec son fichier par la maintenance) ; { expunged : [{ id, uid, modseq }], more (d'autres messages à effacer restent) }. Droit : titulaire du compte";

-- ----------------------------------------------------------------------------
-- fn::mail_thread_get
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_thread_get($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        account: { checks: [|$v: any| fn::validation_record($v, "mail_account")] },
        threads: { checks: [|$v: any| fn::validation_array_of_strings($v, true, 1, 255), |$v: any| fn::validation_array_length($v, 0, 500), |$v: any| fn::validation_array_unique($v)] },
        max_emails: { checks: [|$v: any| fn::validation_integer($v, 1, 1000000)], default: 10000 },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field });
    };
    LET $p = $report.value;
    LET $loaded = fn::mail_changes_account($p.account);
    IF $loaded.code IS NOT NONE { RETURN fn::error_result($loaded.code, $p.language, {}); };
    LET $account = $loaded.account.id;
    LET $state = $loaded.account.states.thread;
    LET $ids = $p.threads ?? (SELECT VALUE thread FROM mail_thread WHERE account = $account AND array::len(boxes) > 0 LIMIT 501);
    IF array::len($ids) > 500 { RETURN fn::result_ok({ threads: [], missing: [], more: true, total: 0, state: $state }); };
    -- Compté d'abord dans les fiches des fils : rien n'est lu au-delà de la borne
    LET $keys = array::map($ids, |$id| fn::mail_thread_key($account, $id));
    LET $total = math::sum((SELECT VALUE math::sum(boxes.total) FROM $keys));
    IF $total > $p.max_emails { RETURN fn::result_ok({ threads: [], missing: [], more: true, total: $total, state: $state }); };
    LET $threads = array::filter(array::map($ids, |$id| {
        id: $id,
        emails: (SELECT email_id, received_at FROM mail_message WHERE account = $account AND thread = $id AND visible_modseq IS NOT NONE ORDER BY received_at, email_id).email_id
    }), |$t| array::len($t.emails) > 0);
    RETURN fn::result_ok({ threads: $threads, missing: array::complement($ids, $threads.id), more: false, total: $total, state: $state });
} COMMENT "Thread/get (RFC 8621 §3) : fils d'un compte ({ account (absent : celui de la session), threads (500 au plus, sans doublon ; absent : tous), max_emails (messages rendus au plus, tous fils ensemble, 10 000 par défaut) }) : { threads : [{ id, emails (email_id des messages visibles par JMAP, \\Deleted exclus, par date de réception puis identifiant) }], missing (inconnus, vides ou d'un autre compte, sans distinction), more (vrai, sans aucun fil : le compte en a plus de 500 et threads est absent, ou leurs messages dépassent max_emails), total (messages des fils ; 0 si le compte a trop de fils), state (à passer à fn::mail_thread_changes) }. Droit : titulaire du compte, compte de service";

-- ----------------------------------------------------------------------------
-- Règles d'entrée et lecture de lots (internes)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_keyword_pattern() -> string {
    -- atome IMAP (RFC 9051) : ASCII visible sans ( ) { % * " \ ]
    RETURN "^[\\x21\\x23\\x24\\x26\\x27\\x2B-\\x5B\\x5E-\\x7A\\x7C-\\x7E]+$";
} COMMENT "Interne : expression d'un mot-clé (atome IMAP de la RFC 9051 : ASCII visible sans ( ) { % * \" \\ ]), seule définition, lue par fn::mail_keywords_rule et fn::mail_keywords_check";

DEFINE FUNCTION OVERWRITE fn::mail_keywords_rule() -> object {
    RETURN { pipeline: [
        { rule: "array_length", options: { max_length: 1000 } },
        { rule: "each", options: { pipeline: [
            { rule: "required_string", options: { min_length: 1, max_length: 255 } },
            { rule: "regex", options: { pattern: fn::mail_keyword_pattern() } }
        ] } }
    ] };
} COMMENT "Interne : règle d'entrée d'une liste de drapeaux et mots-clés (1 000 au plus, atomes IMAP de 255 caractères au plus) pour fn::validation_object_execute (inscription d'un message) ; la casse est ramenée aux minuscules par fn::mail_flags_apply";

DEFINE FUNCTION OVERWRITE fn::mail_keywords_check($keywords: any) -> any {
    LET $size = fn::validation_array_length($keywords, 0, 1000);
    IF !$size.valid { RETURN $size; };
    RETURN array::map($keywords, |$keyword: any| {
        LET $text = fn::validation_required_string($keyword, 1, 255);
        RETURN IF $text.valid { fn::validation_regex($text.value, fn::mail_keyword_pattern()) } ELSE { $text };
    });
} COMMENT "Interne : contrôle d'une liste de drapeaux et mots-clés pour fn::validation_fields_execute (même règle que fn::mail_keywords_rule : 1 000 au plus, atomes IMAP de 255 caractères au plus), par les primitives de lyxal_core : résultat de la liste, ou un résultat par mot-clé";

DEFINE FUNCTION OVERWRITE fn::mail_message_target_fields() -> object {
    RETURN {
        messages: { checks: [|$v: any| fn::validation_array_length($v, 1, 500), |$v: any| fn::validation_array_unique($v), |$v: any| array::map($v, |$m: any| fn::validation_record($m, "mail_message"))] },
        mailbox: { checks: [|$v: any| fn::validation_record($v, "mail_mailbox")] },
        uids: { checks: [|$v: any| fn::validation_array_length($v, 1, 500), |$v: any| fn::validation_array_integers($v, 1, 4294967295), |$v: any| fn::validation_array_unique($v)] }
    };
} COMMENT "Interne : contrôles d'entrée (fn::validation_fields_execute) des messages visés par une écriture : messages (1 à 500 identifiants distincts), ou mailbox et uids (1 à 500 UID distincts, de 1 à 4 294 967 295 : forme d'IMAP, décision I32)";

DEFINE FUNCTION OVERWRITE fn::mail_message_targets($params: object) -> object {
    IF $params.messages IS NOT NONE AND $params.mailbox IS NONE AND $params.uids IS NONE { RETURN fn::mail_messages_load($params.messages, NONE); };
    IF $params.messages IS NOT NONE OR $params.mailbox IS NONE OR $params.uids IS NONE {
        RETURN { code: "MAIL_INVALID_PARAMETERS", details: { fields: { messages: ["messages_or_mailbox_uids"] } } };
    };
    LET $mailbox = (SELECT id, tenant, account FROM ONLY $params.mailbox);
    IF $mailbox == NONE { RETURN { code: "MAIL_MAILBOX_NOT_FOUND", details: { mailbox: <string> $params.mailbox } }; };
    RETURN fn::mail_messages_load(fn::mail_message_uids_resolve($mailbox.id, $params.uids), $mailbox);
} COMMENT "Interne : messages visés par une écriture ($params contrôlés : messages, ou mailbox et uids ; l'un ou l'autre), lus sous les droits de l'appelant (fn::mail_messages_load) : { code: NONE, rows, account }, ou { code, details } (MAIL_INVALID_PARAMETERS : ni l'un ni l'autre, ou les deux ; MAIL_MAILBOX_NOT_FOUND ; codes de fn::mail_messages_load)";

DEFINE FUNCTION OVERWRITE fn::mail_message_uids_resolve($mailbox: record<mail_mailbox>, $uids: array<int>) -> array<record<mail_message>> {
    RETURN array::map($uids, |$uid| fn::mail_message_key($mailbox, $uid));
} COMMENT "Interne : identifiants des messages d'UID $uids du dossier $mailbox (fn::mail_message_key : la forme de la clé reste dans la base, décision I32) ; une lecture de ces identifiants ne rend que les fiches qui existent et sont lisibles (UID absents ignorés)";

DEFINE FUNCTION OVERWRITE fn::mail_messages_load($ids: array, $mailbox: option<object>) -> object {
    -- Ordre des UID (dans chaque dossier) : un déplacement ou une copie garde l'ordre des sources
    LET $read = (SELECT * FROM $ids ORDER BY mailbox, uid);
    IF $mailbox IS NOT NONE {
        -- UID d'un dossier ($mailbox) : contrôle complet sur son compte, UID absents ignorés
        IF !fn::mail_can({ action: "mailbox", tenant: $mailbox.tenant, account: $mailbox.account }) { RETURN { code: "MAIL_MAILBOX_NOT_FOUND", details: { mailbox: <string> $mailbox.id } }; };
    };
    -- Identifiants nommés : contrôle complet une fois par compte (un seul d'ordinaire), tous exigés ;
    -- la permission de la fiche est un contrôle allégé (règle de lecture des tables)
    LET $allowed = IF $mailbox IS NOT NONE { [$mailbox.account] } ELSE {
        array::filter(array::distinct($read.account), |$a| fn::mail_can({ action: "mailbox", tenant: (array::find($read, |$m| $m.account = $a)).tenant, account: $a }))
    };
    LET $rows = IF $mailbox IS NOT NONE { $read } ELSE { array::filter($read, |$m| $m.account IN $allowed) };
    IF $mailbox IS NONE AND array::len($rows) != array::len($ids) {
        RETURN { code: "MAIL_MESSAGE_NOT_FOUND", details: { messages: array::map(array::complement($ids, $rows.id), |$m| <string> $m) } };
    };
    LET $accounts = IF $mailbox IS NOT NONE { $allowed } ELSE { array::distinct($rows.account) };
    IF array::len($accounts) != 1 { RETURN { code: "MAIL_INVALID_PARAMETERS", details: { fields: { messages: ["one_account"] } } }; };
    LET $account = (SELECT id, tenant, state, used_bytes, quota_bytes, quota_exceeded_at FROM ONLY $accounts[0]);
    IF $account.state != "active" { RETURN { code: IF $account.state = "deleting" { "MAIL_ACCOUNT_DELETING" } ELSE { "MAIL_ACCOUNT_DISABLED" }, details: {} }; };
    RETURN { code: NONE, rows: $rows, account: $account };
} COMMENT "Interne : messages d'un lot ($ids) lus sous les droits de l'appelant ; $mailbox (NONE : identifiants nommés, tous exigés ; sinon { id, tenant, account } : identifiants tirés d'UID de ce dossier, absents ignorés) : { code: NONE, rows, account }, ou { code, details } : MAIL_MESSAGE_NOT_FOUND (identifiants absents ou invisibles), MAIL_MAILBOX_NOT_FOUND (dossier d'un compte non permis), MAIL_INVALID_PARAMETERS (plusieurs comptes), MAIL_ACCOUNT_DISABLED, MAIL_ACCOUNT_DELETING";

DEFINE FUNCTION OVERWRITE fn::mail_keywords_room($items: array<object>, $max: int) -> bool {
    -- Cas courant : aucun mot-clé, aucune lecture
    LET $tagged = array::filter($items, |$item| array::len($item.keywords) > 0);
    IF array::len($tagged) = 0 { RETURN true; };
    LET $boxes = (SELECT id, keywords FROM array::distinct($tagged.mailbox));
    RETURN array::all($boxes, |$box| array::len(fn::mail_keywords_merge($box.keywords, array::flatten(array::filter($tagged, |$item| $item.mailbox = $box.id).keywords))) <= $max);
} COMMENT "Interne : vrai si les mots-clés des messages à écrire ($items : [{ mailbox, keywords }]) tiennent dans les mots-clés en usage de leurs dossiers, $max au plus par dossier (décision I11 ; la garde des messages refuse sinon l'écriture : MAIL_KEYWORD_LIMIT)";

DEFINE FUNCTION OVERWRITE fn::mail_flags_apply($message: object, $add: array<string>, $remove: array<string>, $replace: option<array<string>>) -> object {
    LET $system = ["$seen", "$answered", "$flagged", "$deleted", "$draft"];
    LET $low = |$list| array::distinct(array::map($list, |$k| fn::sanitize_lowercase($k)));
    LET $plus = $low($add);
    LET $minus = $low($remove);
    LET $exact = IF $replace IS NONE { NONE } ELSE { $low($replace) };
    LET $flag = |$name, $current| IF $exact IS NOT NONE { $name IN $exact } ELSE IF $name IN $minus { false } ELSE IF $name IN $plus { true } ELSE { $current };
    LET $base = IF $exact IS NOT NONE { array::complement($exact, $system) } ELSE { array::complement(array::union($message.keywords ?? [], array::complement($plus, $system)), $minus) };
    RETURN {
        seen: $flag("$seen", $message.seen), answered: $flag("$answered", $message.answered), flagged: $flag("$flagged", $message.flagged),
        deleted: $flag("$deleted", $message.deleted), draft: $flag("$draft", $message.draft),
        keywords: array::sort::asc(array::distinct($base))
    };
} COMMENT "Interne : drapeaux système et mots-clés d'un message ($message : seen, answered, flagged, deleted, draft, keywords) après ajout ($add), retrait ($remove) ou remplacement ($replace, NONE : aucun) : noms en minuscules, $seen, $answered, $flagged, $deleted, $draft vers les booléens, autres mots-clés triés sans doublon (modèle de Mox)";

-- ----------------------------------------------------------------------------
-- Pages par plages d'identifiants bornées (internes, décision P1)
-- ----------------------------------------------------------------------------
-- Une plage sans borne haute, même avec LIMIT, parcourt toute la table dans une fonction
-- (SurrealDB 3.3.4) : chaque lecture est bornée des deux côtés, et la fenêtre suivante est
-- dimensionnée sur la densité observée (fenêtre vide : huit fois plus large), jusqu'à avoir
-- $want fiches ou atteindre la borne. Les UID effacés ne coûtent rien (une plage ne parcourt que
-- les fiches qui existent).

DEFINE FUNCTION OVERWRITE fn::mail_message_rows($source: any, $mailbox: record<mail_mailbox>, $fields: string) -> array {
    RETURN IF $fields = "uid" {
        (SELECT VALUE uid FROM $source WHERE mailbox = $mailbox ORDER BY uid)
    } ELSE IF $fields = "flags" {
        (SELECT id, uid, modseq, seen, answered, flagged, deleted, draft, keywords FROM $source WHERE mailbox = $mailbox ORDER BY uid)
    } ELSE IF $fields = "search" {
        (SELECT id, uid, modseq, seen, answered, flagged, deleted, draft, keywords, size, received_at, sent_at, sent_offset, email_id, thread, message_id, envelope FROM $source WHERE mailbox = $mailbox ORDER BY uid)
    } ELSE IF $fields = "summary" {
        (SELECT * OMIT envelope, structure FROM $source WHERE mailbox = $mailbox ORDER BY uid)
    } ELSE {
        (SELECT * FROM $source WHERE mailbox = $mailbox ORDER BY uid)
    };
} COMMENT "Interne : messages du dossier $mailbox lus dans $source (plage d'identifiants bornée, ou liste d'identifiants : seules les fiches qui existent et sont lisibles sont rendues), par UID croissant, selon la projection $fields : uid (UID seuls), flags (id, uid, modseq, drapeaux, mots-clés), search (champs des critères de recherche), summary (sans enveloppe ni structure), full";

DEFINE FUNCTION OVERWRITE fn::mail_message_uid_page($mailbox: record<mail_mailbox>, $from: int, $to: int, $want: int, $fields: string) -> array {
    IF $from > $to OR $want < 1 { RETURN []; };
    -- Deux premières fenêtres lues hors de toute fermeture : sous la session d'un membre, une
    -- lecture faite dans une fermeture (array::fold, array::map) évalue la règle de lecture de
    -- chaque fiche sans le cache de la session (environ 0,3 ms par fiche au lieu de 13 µs, banc du
    -- lot 8b) ; un dossier dense est lu en une ou deux fenêtres
    LET $end1 = math::min([$from + $want, $to + 1]);
    LET $first = fn::mail_message_rows(type::record("mail_message", fn::mail_message_key_text($mailbox, $from)..fn::mail_message_key_text($mailbox, $end1)), $mailbox, $fields);
    IF array::len($first) >= $want OR $end1 > $to { RETURN array::slice($first, 0, $want); };
    LET $span2 = fn::mail_page_span($want - array::len($first), $want, array::len($first));
    LET $end2 = math::min([$end1 + $span2, $to + 1]);
    LET $second = fn::mail_message_rows(type::record("mail_message", fn::mail_message_key_text($mailbox, $end1)..fn::mail_message_key_text($mailbox, $end2)), $mailbox, $fields);
    -- Opérateur + : array::concat refuse un résultat de plus de 1 Mio (estimé), soit quelques
    -- dizaines de milliers d'éléments (SurrealDB 3.3.4) ; une page de 50 000 UID le dépasse
    LET $rows = $first + $second;
    IF array::len($rows) >= $want OR $end2 > $to { RETURN array::slice($rows, 0, $want); };
    -- Dossier épars : fenêtres suivantes dimensionnées sur la densité observée
    LET $state = array::fold(<array> (0..40), { rows: $rows, from: $end2, span: fn::mail_page_span($want - array::len($rows), $span2, array::len($second)), done: false }, |$acc, $step| {
        IF $acc.done { RETURN $acc; };
        LET $end = math::min([$acc.from + $acc.span, $to + 1]);
        LET $got = fn::mail_message_rows(type::record("mail_message", fn::mail_message_key_text($mailbox, $acc.from)..fn::mail_message_key_text($mailbox, $end)), $mailbox, $fields);
        LET $all = $acc.rows + $got;
        LET $missing = $want - array::len($all);
        RETURN { rows: $all, from: $end, span: fn::mail_page_span($missing, $acc.span, array::len($got)), done: $missing <= 0 OR $end > $to };
    });
    RETURN array::slice($state.rows, 0, $want);
} COMMENT "Interne : jusqu'à $want messages du dossier $mailbox d'UID compris entre $from et $to, par UID croissant, dans la projection $fields de fn::mail_message_rows, lus par plages d'identifiants bornées (seules les fiches de chaque fenêtre sont parcourues, permissions de la table comprises) ; les deux premières fenêtres hors de toute fermeture (coût de la règle de lecture d'un membre)";

DEFINE FUNCTION OVERWRITE fn::mail_page_span($missing: int, $span: int, $got: int) -> int {
    -- Fenêtre vide : huit fois plus large ; sinon deux fois la largeur qui donnerait les fiches manquantes
    RETURN IF $got = 0 { $span * 8 } ELSE { math::max([1, <int> math::ceil(<float> $missing * <float> $span / <float> $got * 2.0)]) };
} COMMENT "Interne : largeur de la fenêtre d'UID suivante d'une page ($missing fiches manquantes, fenêtre précédente de $span UID qui en a rendu $got) : huit fois plus large si elle était vide, sinon deux fois la largeur estimée sur la densité observée";

DEFINE FUNCTION OVERWRITE fn::mail_message_date_page($mailbox: object, $cursor: any, $want: int) -> array {
    IF $want < 1 OR $mailbox.total < 1 OR $mailbox.received_min IS NONE { RETURN []; };
    LET $low = time::micros($mailbox.received_min);
    LET $top = time::micros($mailbox.received_max) + 1;
    -- Borne haute exclue : le curseur (date, UID tiré de l'identifiant), sinon après le plus récent
    LET $start = IF $cursor IS NONE { { micros: $top, uid: 0 } } ELSE {
        { micros: time::micros($cursor.received_at), uid: <int> array::last(string::split(<string> record::id($cursor.id), "_")) - 10000000000 }
    };
    -- Première fenêtre : densité moyenne du dossier, un cinquième de plus que la taille voulue (chaque fiche lue de trop coûte sa permission)
    LET $span0 = math::max([1, <int> math::ceil(<float> ($top - $low) * <float> $want * 1.2 / <float> $mailbox.total)]);
    LET $state = array::fold(<array> (0..40), { keys: [], high: fn::mail_message_date_key_text($mailbox.id, $start.micros, $start.uid), at: $start.micros, span: $span0, done: $start.micros < $low }, |$acc, $step| {
        IF $acc.done { RETURN $acc; };
        LET $from = math::max([$low, $acc.at - $acc.span]);
        LET $got = (SELECT id, message FROM type::record("mail_message_date", fn::mail_message_date_key_text($mailbox.id, $from, 0)..$acc.high)
            WHERE mailbox = $mailbox.id ORDER BY id DESC);
        LET $keys = array::concat($acc.keys, $got.message);
        LET $missing = $want - array::len($keys);
        LET $span = IF array::len($got) = 0 { $acc.span * 8 } ELSE { math::max([1, <int> math::ceil(<float> $missing * <float> $acc.span / <float> array::len($got) * 2.0)]) };
        RETURN { keys: $keys, high: fn::mail_message_date_key_text($mailbox.id, $from, 0), at: $from, span: $span, done: $missing <= 0 OR $from <= $low };
    });
    LET $ids = array::slice($state.keys, 0, $want);
    IF array::len($ids) = 0 { RETURN []; };
    LET $rows = (SELECT * FROM $ids);
    -- Ordre de la vue (date décroissante, puis UID décroissant)
    RETURN array::filter(array::map($ids, |$id| array::find($rows, |$row| $row.id = $id)), |$row| $row IS NOT NONE);
} COMMENT "Interne : jusqu'à $want messages du dossier ($mailbox : id, total, received_min, received_max) par date interne décroissante puis UID décroissant, avant le curseur $cursor ({ received_at, id } ; NONE : depuis le plus récent), protection du contenu comprise ; lus par plages bornées de la vue mail_message_date (fenêtres de dates dimensionnées sur la densité du dossier), puis par identifiants : seules les fiches lues sont parcourues, permissions des tables comprises";
