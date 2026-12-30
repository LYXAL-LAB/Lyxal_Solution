-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- FONCTIONS : recherche JMAP dans tout un compte (Email/query, Email/queryChanges)
-- MODULE    : lyxal_mail
-- ============================================================================
-- Sous-lot 12d (RFC 8621 §4.4, §4.5). Les messages sont parcourus par la vue par date
-- (mail_message_date), du compte ou d'un dossier, une fenêtre par appel ; la session enchaîne les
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
-- Dates, ordre : réception décroissante, puis ordre de la vue (compte : email_id croissant ;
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
    LET $box = IF $p.mailbox IS NONE { NONE } ELSE { (SELECT id, total, received_min, received_max, account FROM ONLY $p.mailbox) };
    IF $p.mailbox IS NOT NONE AND ($box == NONE OR $box.account != $account) { RETURN fn::result_ok($nothing); };
    LET $page = IF $p.messages IS NOT NONE { { rows: fn::mail_query_named($account, $p.messages), next: NONE } }
        ELSE { fn::mail_query_page($account, $box, $p.after, $p.limit, array::len($criteria) > 0 OR $p.keys) };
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

DEFINE FUNCTION OVERWRITE fn::mail_query_page($account: record<mail_account>, $box: option<object>, $after: option<string>, $want: int, $full: bool) -> object {
    LET $prefix = string::concat(<string> record::id($box.id ?? $account), "_");
    IF $after IS NOT NONE AND !string::starts_with($after, $prefix) { RETURN { rows: [], next: "invalid" }; };
    IF $box IS NONE {
        -- Après le curseur exclu : « ! » suit l'identifiant exact et précède tout autre
        LET $from = IF $after IS NONE { $prefix } ELSE { string::concat($after, "!") };
        LET $got = fn::mail_query_rows(type::record("mail_message_date", $from..string::concat($prefix, "~")), $want, $full, false);
        RETURN { rows: $got.row, next: IF array::len($got) < $want { NONE } ELSE { <string> record::id(array::last($got).id) } };
    };
    IF $box.total < 1 OR $box.received_min IS NONE { RETURN { rows: [], next: NONE }; };
    -- Vue d'un dossier rangée du plus ancien au plus récent : ORDER BY id DESC avec LIMIT y est faux
    -- (SurrealDB 3.3.4) ; fenêtres de dates lues entières, dimensionnées sur la densité du dossier
    LET $low = time::micros($box.received_min);
    LET $top = IF $after IS NONE { time::micros($box.received_max) + 1 } ELSE { <int> string::split($after, "_")[array::len(string::split($after, "_")) - 2] - 10000000000000000 };
    LET $high = $after ?? fn::mail_message_date_key_text($box.id, $top, 0);
    LET $span = math::max([1, <int> math::ceil(<float> (time::micros($box.received_max) + 1 - $low) * <float> $want * 1.2 / <float> $box.total)]);
    LET $first = math::max([$low, $top - $span]);
    -- Première fenêtre hors de toute fermeture ; un dossier régulier n'en demande pas d'autre
    LET $rows = fn::mail_query_rows(type::record("mail_message_date", fn::mail_message_date_key_text($box.id, $first, 0)..$high), NONE, $full, true);
    LET $state = IF array::len($rows) >= $want OR $first <= $low { { rows: $rows, at: $first } } ELSE {
        array::fold(<array> (0..40), { rows: $rows, at: $first, span: fn::mail_page_span($want - array::len($rows), $span, array::len($rows)) }, |$acc, $step| {
            IF array::len($acc.rows) >= $want OR $acc.at <= $low { RETURN $acc; };
            LET $from = math::max([$low, $acc.at - $acc.span]);
            LET $more = fn::mail_query_rows(type::record("mail_message_date", fn::mail_message_date_key_text($box.id, $from, 0)..fn::mail_message_date_key_text($box.id, $acc.at, 0)), NONE, $full, true);
            LET $all = $acc.rows + $more;
            RETURN { rows: $all, at: $from, span: fn::mail_page_span(math::max([1, $want - array::len($all)]), $acc.span, array::len($more)) };
        })
    };
    LET $page = array::slice($state.rows, 0, $want);
    -- Fenêtres épuisées sans atteindre le plus ancien : la suivante reprend à la dernière date lue
    RETURN {
        rows: $page.row,
        next: IF array::len($state.rows) > $want { <string> record::id(array::last($page).id) }
            ELSE IF $state.at <= $low { NONE }
            ELSE { <string> fn::mail_message_date_key_text($box.id, $state.at, 0) }
    };
} COMMENT "Interne : jusqu'à $want messages (\\Deleted compris pour un dossier) de la vue par date du compte $account, ou du dossier $box ({ id, total, received_min, received_max }), du plus récent au plus ancien, après le curseur $after ; $full : champs des critères et des clés de tri compris : { rows, next (NONE : plus rien ; invalid : curseur d'une autre vue) }";

DEFINE FUNCTION OVERWRITE fn::mail_query_rows($source: any, $want: option<int>, $full: bool, $newest: bool) -> array {
    -- Fiche lue par le lien de la vue : 5 000 messages en 90 ms, moitié moins que par une liste
    -- d'identifiants
    RETURN IF $newest AND $full {
        (SELECT id, message.{ uid: record::id(id), email_id, thread, mailbox, deleted, seen, answered, flagged, draft, keywords, size, received_at, sent_at, sent_offset, message_id, envelope, has_attachment, base_subject, sort_display_from, sort_display_to } AS row FROM $source ORDER BY id DESC)
    } ELSE IF $newest {
        (SELECT id, message.{ uid: record::id(id), email_id, thread, deleted, received_at } AS row FROM $source ORDER BY id DESC)
    } ELSE IF $full {
        (SELECT id, message.{ uid: record::id(id), email_id, thread, mailbox, deleted, seen, answered, flagged, draft, keywords, size, received_at, sent_at, sent_offset, message_id, envelope, has_attachment, base_subject, sort_display_from, sort_display_to } AS row FROM $source ORDER BY id LIMIT $want)
    } ELSE {
        (SELECT id, message.{ uid: record::id(id), email_id, thread, deleted, received_at } AS row FROM $source ORDER BY id LIMIT $want)
    };
} COMMENT "Interne : messages des fiches de la plage $source de mail_message_date, dans l'ordre de leurs identifiants : [{ id, row }] ; $newest : ordre inverse, plage lue entière ; sinon $want au plus ; $full : champs des critères et des clés de tri compris";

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
    RETURN fn::result_ok({ removed: $removed, added: fn::mail_query_ranks($account, $box.id, $added), total: $total, state: $opened.top });
} COMMENT "Email/queryChanges (RFC 8621 §4.5) d'une requête sans autre filtre que le dossier, triée par réception ({ account (absent : celui de la session), since (state de fn::mail_email_query), mailbox (absent : tout le compte), max_changes }) : { removed (email_id à retirer d'abord : effacés, sortis du dossier, \\Deleted, ou qui avaient pu être déjà là), added : [{ id, rank (rang dans les nouveaux résultats, réception décroissante) }] par rang croissant, total, state }. MAIL_QUERY_CHANGES_TOO_MANY au-delà de max_changes ; MAIL_QUERY_CHANGES_UNSUPPORTED : dossier disparu, plus de 5 000 messages touchés ou de 1 000 apparus ; MAIL_CHANGES_TOO_OLD, MAIL_CHANGES_UNAVAILABLE : comme fn::mail_email_changes. Droit : titulaire du compte, compte de service";

DEFINE FUNCTION OVERWRITE fn::mail_query_ranks($account: record<mail_account>, $box: option<record<mail_mailbox>>, $added: array) -> array<object> {
    IF array::len($added) = 0 { RETURN []; };
    -- Clés dans la vue, puis nombre de fiches entre deux ajouts voisins : chaque fiche comptée une fois
    IF $box IS NONE {
        LET $keys = (SELECT email_id AS id, record::id(fn::mail_account_date_key($account, received_at, email_id)) AS key FROM $added ORDER BY key);
        LET $start = string::concat(<string> record::id($account), "_");
        RETURN array::fold($keys, { from: $start, rank: 0, out: [] }, |$acc, $row| {
            LET $gap = (SELECT count() FROM type::record("mail_message_date", $acc.from..$row.key) GROUP ALL)[0].count ?? 0;
            RETURN { from: $row.key, rank: $acc.rank + $gap, out: array::append($acc.out, { id: $row.id, rank: $acc.rank + $gap }) };
        }).out;
    };
    -- Vue d'un dossier : les plus récents ont les plus grandes clés, et les \Deleted y sont encore
    LET $keys = (SELECT email_id AS id, fn::mail_message_date_key_text(mailbox, time::micros(received_at), uid) AS key FROM $added ORDER BY key DESC);
    LET $hidden = (SELECT VALUE fn::mail_message_date_key_text(mailbox, time::micros(received_at), uid) FROM mail_message WHERE mailbox = $box AND deleted = true);
    LET $end = string::concat(<string> record::id($box), "_~");
    RETURN array::fold($keys, { to: $end, rank: 0, out: [] }, |$acc, $row| {
        LET $key = $row.key;
        LET $newer = (SELECT count() FROM type::record("mail_message_date", string::concat($key, "!")..$acc.to) GROUP ALL)[0].count ?? 0;
        LET $rank = $acc.rank + $newer;
        LET $unseen = array::len($hidden[WHERE $this > $key]);
        -- La fiche $key elle-même entre dans le compte du suivant
        RETURN { to: string::concat($key, "!"), rank: $rank, out: array::append($acc.out, { id: $row.id, rank: $rank - $unseen }) };
    }).out;
} COMMENT "Interne : rang (à partir de 0) de chaque message $added ({ email_id, mailbox, uid, received_at }) parmi les messages visibles du compte $account, ou du dossier $box, par réception décroissante : [{ id, rank }] par rang croissant ; plages de la vue par date comptées une seule fois chacune";
