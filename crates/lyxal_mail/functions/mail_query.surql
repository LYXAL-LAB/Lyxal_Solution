-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- FONCTIONS : recherche JMAP dans tout un compte (Email/query, Email/queryChanges)
-- MODULE    : lyxal_mail
-- ============================================================================
-- Sous-lot 12d (RFC 8621 §4.4, §4.5). Les messages sont parcourus par date, du
-- compte (index account_order) ou d'un dossier (index mailbox_order), une fenêtre par appel ; la session enchaîne les
-- appels (next) et s'arrête dès qu'elle a sa page. Un message \Deleted n'existe pas.
--
-- Critères : programme postfixe de functions/mail_search.surql, sans les feuilles uid et modseq,
-- avec les feuilles du compte entier :
--   { op: "mailbox", value }              message dans ce dossier (clé)
--   { op: "mailbox_other", values }       message dans un dossier hors de cette liste (1 à 500 clés)
--   { op: "attachment" }                  pièce jointe
--   { op: "thread_some" | "thread_all", value }
--                                         mot-clé ($seen, $answered, $flagged, $draft : drapeaux)
--                                         sur un message du fil au moins, sur tous
-- Ici, uid est la clé de la fiche mail_message : unique dans tout le compte.
-- Dates, ordre : réception décroissante, puis (compte : email_id croissant ;
-- dossier : UID décroissant).

-- ----------------------------------------------------------------------------
-- fn::mail_email_query
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_email_query($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        account: { checks: [|$v: any| fn::validation_record($v, "mail_account")] },
        criteria: { checks: [|$v: any| fn::validation_array_length($v, 1, 1000), |$v: any| fn::validation_max_serialized_length($v, 65536), |$v: any| fn::mail_search_check($v, "account")] },
        mailbox: { checks: [|$v: any| fn::validation_record($v, "mail_mailbox")] },
        after: { checks: [|$v: any| fn::validation_required_string($v, 1, 255)] },
        messages: { checks: [|$v: any| fn::validation_array_length($v, 1, 1000), |$v: any| fn::validation_array_of_strings($v, false, 1, 255)] },
        texts: { checks: [|$v: any| fn::mail_query_texts_check($v)] },
        limit: { checks: [|$v: any| fn::validation_integer($v, 1, 5000)], default: 500 },
        keys: { checks: [|$v: any| fn::validation_boolean($v)], default: false },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field });
    };
    LET $p = $report.value;
    LET $criteria = $p.criteria ?? [];
    LET $sets = $criteria[WHERE op = "text"].set;
    IF array::len($sets) > 0 AND ($p.texts IS NONE OR math::max($sets) >= array::len($p.texts.found)) {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", $p.language, { fields: { texts: ["missing_set"] } });
    };
    LET $loaded = fn::mail_changes_account($p.account);
    IF $loaded.code IS NOT NONE { RETURN fn::error_result($loaded.code, $p.language, {}); };
    LET $account = $loaded.account.id;
    LET $state = $loaded.account.states.email;
    LET $nothing = { rows: [], matched: NONE, unindexed: [], next: NONE, state: $state };
    -- Dossier inconnu, disparu ou d'un autre compte : aucun résultat, sans distinction
    LET $box = IF $p.mailbox IS NONE { NONE } ELSE { (SELECT id, account FROM ONLY $p.mailbox) };
    IF $p.mailbox IS NOT NONE AND ($box == NONE OR $box.account != $account) { RETURN fn::result_ok($nothing); };
    LET $page = IF $p.messages IS NOT NONE { { rows: fn::mail_query_named($account, $p.messages), next: NONE } }
        ELSE { fn::mail_query_page($account, $box.id, $p.after, $p.limit, array::len($criteria) > 0 OR $p.keys) };
    IF $page.next = "invalid" { RETURN fn::error_result("MAIL_QUERY_CURSOR_INVALID", $p.language, {}); };
    LET $rows = $page.rows[WHERE !deleted];
    LET $match = IF array::len($criteria) = 0 OR array::len($rows) = 0 { NONE } ELSE {
        fn::mail_search_match(fn::mail_query_program($account, $criteria, $rows), $rows, $p.texts)
    };
    -- Aucun message retenu (cas courant d'une recherche précise) : rien à rendre. Sinon l'appelant
    -- joint matched à rows : ici, une jointure coûterait le produit des tailles
    LET $kept = IF $match IS NOT NONE AND array::len($match.uids) = 0 { [] } ELSE { $rows };
    RETURN fn::result_ok({
        rows: IF $p.keys {
            (SELECT uid, email_id AS id, thread, received_at, {
                sent_at: sent_at ?? received_at, size: size, from: sort_display_from ?? "", to: sort_display_to ?? "", subject: string::slice(base_subject ?? "", 0, 255),
                seen: seen, answered: answered, flagged: flagged, draft: draft, keywords: keywords
            } AS keys FROM $kept)
        } ELSE { (SELECT uid, email_id AS id, thread, received_at FROM $kept) },
        matched: $match.uids, unindexed: $match.unindexed ?? [], next: $page.next, state: $state
    });
} COMMENT "Email/query (RFC 8621 §4.4) : une fenêtre des messages visibles d'un compte, du plus récent au plus ancien ({ account (absent : celui de la session), criteria (programme postfixe : en-tête de functions/mail_query.surql ; absent : tous), mailbox (fenêtre prise dans ce dossier seulement), after (next de la fenêtre précédente), limit (fiches parcourues : 500, 5 000 au plus), messages (1 000 clés de mail_message au plus, évaluées au lieu d'une fenêtre), texts ({ found : un ensemble de clés par feuille text, unindexed }), keys (clés de tri rendues) }) : { rows : [{ uid (clé de la fiche), id (email_id), thread, received_at, keys? }], matched (uid qui conviennent, triés ; NONE : toutes les lignes), unindexed (parmi eux, ceux dont le texte reste à vérifier en lisant le message), next (NONE : plus rien), state (Email, lu avec la fenêtre) }. Dossier inconnu ou d'autrui : aucun message. Droit : titulaire du compte, compte de service";

-- ----------------------------------------------------------------------------
-- Fenêtres (internes)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_query_page($account: record<mail_account>, $box: option<record<mail_mailbox>>, $after: option<string>, $want: int, $full: bool) -> object {
    LET $prefix = string::concat(<string> record::id($box ?? $account), "_");
    IF $after IS NOT NONE AND !string::starts_with($after, $prefix) { RETURN { rows: [], next: "invalid" }; };
    LET $rows = fn::mail_query_rows($account, $box, $after ?? $prefix, string::concat($prefix, "~"), $want, $full);
    RETURN { rows: $rows, next: IF array::len($rows) < $want { NONE } ELSE { array::last($rows).rank } };
} COMMENT "Interne : jusqu'à $want messages du compte $account, ou de son dossier $box (\\Deleted compris), du plus récent au plus ancien, après le curseur $after (rank du dernier message rendu) ; $full : champs des critères et des clés de tri compris : { rows, next (NONE : plus rien ; invalid : curseur d'un autre dossier ou compte) }";

DEFINE FUNCTION OVERWRITE fn::mail_query_rows($account: record<mail_account>, $box: option<record<mail_mailbox>>, $from: string, $to: string, $want: int, $full: bool) -> array {
    -- Conditions de l'arrêt par LIMIT et de l'ordre : functions/mail_access.surql. Le compte et le
    -- dossier sont contrôlés sur chaque fiche, en plus des bornes : la session système lit tout
    RETURN IF $box IS NONE {
        IF $full {
            (SELECT account_order AS rank, record::id(id) AS uid, email_id, thread, mailbox, deleted, seen, answered, flagged, draft, keywords, size, received_at, sent_at, sent_offset, message_id, envelope, has_attachment, base_subject, sort_display_from, sort_display_to
            FROM mail_message WITH INDEX mail_message_account_order WHERE account_order > $from AND account_order < $to AND account = $account LIMIT $want)
        } ELSE {
            (SELECT account_order AS rank, record::id(id) AS uid, email_id, thread, deleted, received_at
            FROM mail_message WITH INDEX mail_message_account_order WHERE account_order > $from AND account_order < $to AND account = $account LIMIT $want)
        }
    } ELSE {
        IF $full {
            (SELECT mailbox_order AS rank, record::id(id) AS uid, email_id, thread, mailbox, deleted, seen, answered, flagged, draft, keywords, size, received_at, sent_at, sent_offset, message_id, envelope, has_attachment, base_subject, sort_display_from, sort_display_to
            FROM mail_message WITH INDEX mail_message_mailbox_order WHERE mailbox_order > $from AND mailbox_order < $to AND mailbox = $box AND account = $account LIMIT $want)
        } ELSE {
            (SELECT mailbox_order AS rank, record::id(id) AS uid, email_id, thread, deleted, received_at
            FROM mail_message WITH INDEX mail_message_mailbox_order WHERE mailbox_order > $from AND mailbox_order < $to AND mailbox = $box AND account = $account LIMIT $want)
        }
    };
} COMMENT "Interne : $want messages au plus du compte $account, ou de son dossier $box, dont la clé de date (account_order, ou mailbox_order) est comprise entre $from et $to, bornes exclues, par clé croissante : du plus récent au plus ancien ; rank : cette clé ; $full : champs des critères et des clés de tri compris";

DEFINE FUNCTION OVERWRITE fn::mail_query_named($account: record<mail_account>, $keys: array<string>) -> array {
    LET $ids = array::map($keys, |$key| type::record("mail_message", $key));
    RETURN (SELECT record::id(id) AS uid, email_id, thread, mailbox, deleted, seen, answered, flagged, draft, keywords, size, received_at, sent_at, sent_offset, message_id, envelope, has_attachment, base_subject, sort_display_from, sort_display_to
        FROM $ids WHERE account = $account);
} COMMENT "Interne : messages du compte $account nommés par leur clé ($keys) : mêmes champs que fn::mail_query_rows ; ceux qui n'existent plus ou sont d'un autre compte manquent";

-- ----------------------------------------------------------------------------
-- Critères (internes)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_query_program($account: record<mail_account>, $criteria: array, $rows: array) -> array {
    LET $asked = $criteria[WHERE op IN ["thread_some", "thread_all"]];
    -- Une lecture de l'index (account, thread) par fil : IN en coûte trente fois plus
    LET $mails = IF array::len($asked) = 0 { [] } ELSE {
        array::flatten(array::map(array::distinct($rows.thread), |$thread| (SELECT thread, seen, answered, flagged, draft, keywords FROM mail_message WHERE account = $account AND thread = $thread AND deleted = false)))
    };
    RETURN array::map($criteria, |$node| {
        IF $node.op IN ["thread_some", "thread_all"] { RETURN { op: "threads", values: fn::mail_query_threads($mails, $node) }; };
        IF $node.op IN ["keyword", "header"] { RETURN object::extend($node, { value: string::lowercase($node.value) }); };
        IF $node.op = "mailbox" { RETURN { op: "mailbox", value: type::record("mail_mailbox", $node.value) }; };
        IF $node.op = "mailbox_other" { RETURN { op: "mailbox_other", values: array::map($node.values, |$key| type::record("mail_mailbox", $key)) }; };
        RETURN $node;
    });
} COMMENT "Interne : programme prêt pour fn::mail_search_match : textes en minuscules, dossiers en identifiants, feuilles de fil remplacées par les fils de la fenêtre $rows qui leur conviennent ({ op: threads, values })";

DEFINE FUNCTION OVERWRITE fn::mail_query_threads($mails: array, $node: object) -> array<string> {
    LET $wanted = string::lowercase($node.value);
    LET $set = IF $wanted = "$seen" { $mails[WHERE seen] }
        ELSE IF $wanted = "$answered" { $mails[WHERE answered] }
        ELSE IF $wanted = "$flagged" { $mails[WHERE flagged] }
        ELSE IF $wanted = "$draft" { $mails[WHERE draft] }
        ELSE { $mails[WHERE keywords CONTAINS $wanted] };
    LET $some = array::distinct($set.thread);
    IF $node.op = "thread_some" { RETURN $some; };
    LET $lacking = IF $wanted = "$seen" { $mails[WHERE !seen] }
        ELSE IF $wanted = "$answered" { $mails[WHERE !answered] }
        ELSE IF $wanted = "$flagged" { $mails[WHERE !flagged] }
        ELSE IF $wanted = "$draft" { $mails[WHERE !draft] }
        ELSE { $mails[WHERE keywords CONTAINSNOT $wanted] };
    RETURN array::complement($some, array::distinct($lacking.thread));
} COMMENT "Interne : fils, parmi les messages visibles $mails ({ thread, drapeaux, keywords }), dont un message au moins (thread_some) ou tous (thread_all) portent le mot-clé value de la feuille $node ($seen, $answered, $flagged, $draft : drapeaux)";

DEFINE FUNCTION OVERWRITE fn::mail_query_texts_check($texts: any) -> object {
    LET $keys = |$set: any| fn::validation_array_length($set, 0, 1000).valid AND fn::validation_array_of_strings($set, true, 1, 255).valid;
    LET $valid = type::is_object($texts) AND array::sort::asc(object::keys($texts)) == ["found", "unindexed"]
        AND fn::validation_array_length($texts.found, 1, 32).valid AND array::all($texts.found, |$set| $keys($set)) AND $keys($texts.unindexed);
    RETURN IF $valid { { valid: true, value: $texts, code: NONE, details: {} } } ELSE { { valid: false, value: NONE, code: "format", details: {} } };
} COMMENT "Interne : contrôle des ensembles des feuilles text de fn::mail_email_query ($texts : { found : 1 à 32 ensembles, unindexed }, chacun de 1 000 clés de mail_message au plus) par les primitives de lyxal_core, pour fn::validation_fields_execute ; résultat d'un validateur (code format)";

-- ----------------------------------------------------------------------------
-- fn::mail_email_query_changes
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_email_query_changes($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        account: { checks: [|$v: any| fn::validation_record($v, "mail_account")] },
        since: { checks: [|$v: any| fn::validation_integer($v, 0, NONE)], required: true },
        mailbox: { checks: [|$v: any| fn::validation_record($v, "mail_mailbox")] },
        max_changes: { checks: [|$v: any| fn::validation_integer($v, 1, NONE)] },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field });
    };
    LET $p = $report.value;
    LET $opened = fn::mail_changes_open({ account: $params.account, since: $p.since, language: $p.language }, "email");
    IF $opened.error IS NOT NONE { RETURN $opened.error; };
    LET $account = $opened.account;
    LET $since = $p.since;
    LET $box = IF $p.mailbox IS NONE { NONE } ELSE { (SELECT id, account, visible_total FROM ONLY $p.mailbox) };
    IF $p.mailbox IS NOT NONE AND ($box == NONE OR $box.account != $account) {
        RETURN fn::error_result("MAIL_QUERY_CHANGES_UNSUPPORTED", $p.language, { reason: "mailbox" });
    };
    LET $total = $box.visible_total ?? math::sum(SELECT VALUE visible_total FROM mail_mailbox WHERE account = $account);
    IF $since = $opened.top { RETURN fn::result_ok({ removed: [], added: [], total: $total, state: $opened.top }); };
    LET $touched = (SELECT id, email_id, mailbox, uid, received_at, visible_modseq, create_modseq FROM mail_message WHERE account = $account AND modseq > $since ORDER BY modseq LIMIT 5001);
    LET $tombs = (SELECT email_id, mailbox FROM mail_tombstone WHERE account = $account AND modseq > $since AND kind = "message" ORDER BY modseq LIMIT 5001);
    IF array::len($touched) > 5000 OR array::len($tombs) > 5000 { RETURN fn::error_result("MAIL_QUERY_CHANGES_UNSUPPORTED", $p.language, { reason: "limit", limit: 5000 }); };
    LET $scope = <string> $box.id;
    LET $rows = IF $box IS NONE { $touched } ELSE { $touched[WHERE mailbox = $box.id] };
    LET $gone = IF $box IS NONE { $tombs } ELSE { $tombs[WHERE mailbox = $scope] };
    LET $visible = $rows[WHERE visible_modseq IS NOT NONE];
    -- Apparu depuis l'état : devenu visible, ou (dossier) inscrit ici par un déplacement
    LET $added = IF $box IS NONE { $visible[WHERE visible_modseq > $since] } ELSE { $visible[WHERE visible_modseq > $since OR create_modseq > $since] };
    LET $still = array::complement($visible.email_id, $added.email_id);
    -- Partis, et ajouts qui avaient pu être déjà dans les résultats (\Deleted posé puis retiré)
    LET $left = $gone.email_id + $rows[WHERE visible_modseq IS NONE].email_id + $added[WHERE create_modseq <= $since].email_id;
    LET $removed = array::distinct(array::complement($left, $still));
    LET $count = array::len($removed) + array::len($added);
    IF $p.max_changes IS NOT NONE AND $count > $p.max_changes { RETURN fn::error_result("MAIL_QUERY_CHANGES_TOO_MANY", $p.language, { changes: $count, max_changes: $p.max_changes }); };
    IF array::len($added) > 1000 { RETURN fn::error_result("MAIL_QUERY_CHANGES_UNSUPPORTED", $p.language, { reason: "limit", limit: 1000 }); };
    LET $ranks = fn::mail_query_ranks($account, $box.id, $added);
    IF $ranks IS NONE { RETURN fn::error_result("MAIL_QUERY_CHANGES_UNSUPPORTED", $p.language, { reason: "limit", limit: 20000 }); };
    RETURN fn::result_ok({ removed: $removed, added: $ranks, total: $total, state: $opened.top });
} COMMENT "Email/queryChanges (RFC 8621 §4.5) d'une requête sans autre filtre que le dossier, triée par réception ({ account (absent : celui de la session), since (state de fn::mail_email_query), mailbox (absent : tout le compte), max_changes }) : { removed (email_id à retirer d'abord : effacés, sortis du dossier, \\Deleted, ou qui avaient pu être déjà là), added : [{ id, rank (rang dans les nouveaux résultats, réception décroissante) }] par rang croissant, total, state }. MAIL_QUERY_CHANGES_TOO_MANY au-delà de max_changes ; MAIL_QUERY_CHANGES_UNSUPPORTED : dossier disparu, plus de 5 000 messages touchés ou de 1 000 apparus, ou un apparu derrière plus de 20 000 messages ; MAIL_CHANGES_TOO_OLD, MAIL_CHANGES_UNAVAILABLE : comme fn::mail_email_changes. Droit : titulaire du compte, compte de service";

DEFINE FUNCTION OVERWRITE fn::mail_query_ranks($account: record<mail_account>, $box: option<record<mail_mailbox>>, $added: array) -> option<array<object>> {
    IF array::len($added) = 0 { RETURN []; };
    LET $keys = IF $box IS NONE { (SELECT email_id AS id, fn::mail_account_date_key_text($account, received_at, email_id) AS key FROM $added ORDER BY key) }
        ELSE { (SELECT email_id AS id, fn::mail_message_date_key_text($box, received_at, uid) AS key FROM $added ORDER BY key) };
    -- Messages entre deux ajouts voisins, chacun lu une seule fois ; les \Deleted d'un dossier gardent
    -- leur clé et ne comptent pas. Au-delà de 20 000 messages lus : rangs non calculés
    RETURN array::fold($keys, { from: string::concat(<string> record::id($box ?? $account), "_"), read: 0, rank: 0, out: [] }, |$acc, $row| {
        IF $acc.out IS NONE { RETURN $acc; };
        LET $from = $acc.from;
        LET $key = $row.key;
        LET $left = 20001 - $acc.read;
        LET $gap = IF $box IS NONE { (SELECT VALUE deleted FROM mail_message WITH INDEX mail_message_account_order WHERE account_order >= $from AND account_order < $key AND account = $account LIMIT $left) }
            ELSE { (SELECT VALUE deleted FROM mail_message WITH INDEX mail_message_mailbox_order WHERE mailbox_order >= $from AND mailbox_order < $key AND mailbox = $box AND account = $account LIMIT $left) };
        LET $rank = $acc.rank + array::len($gap[WHERE $this = false]);
        LET $read = $acc.read + array::len($gap);
        RETURN { from: $key, read: $read, rank: $rank, out: IF $read > 20000 { NONE } ELSE { array::append($acc.out, { id: $row.id, rank: $rank }) } };
    }).out;
} COMMENT "Interne : rang (à partir de 0) de chaque message $added ({ email_id, uid, received_at }) parmi les messages visibles du compte $account, ou de son dossier $box, par réception décroissante : [{ id, rank }] par rang croissant ; NONE quand le plus ancien ajout a plus de 20 000 messages devant lui (coût borné)";
