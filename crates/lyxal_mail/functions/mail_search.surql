-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- FONCTIONS : recherche sur les métadonnées des messages (SEARCH d'IMAP)
-- MODULE    : lyxal_mail
-- ============================================================================
-- Lot 8, décision I17 (§13) : critères de la RFC 9051 §6.4.4 évalués sur les fiches en base
-- (drapeaux, mots-clés, tailles, dates, numéros de modification, identifiants, enveloppe), sans
-- lire aucun fichier ; le texte des messages (BODY, TEXT, autres en-têtes) est cherché par la
-- session Rust, dans des bornes étroites, jusqu'à l'index du lot 9 (qui réécrira cette fonction
-- en place). Parcours du dossier par plages d'UID bornées, une fenêtre par appel ; la session
-- enchaîne les appels (next_uid) et borne le total. Critères simples (\Seen, \Deleted, niés
-- ou non, seuls ou à deux : SEARCH UNSEEN, UNDELETED…) : lecture des seuls messages trouvés par
-- les index (dossier, seen) et (dossier, deleted), en un appel (sous-lot 8e).
--
-- Critères : un programme en notation postfixe (l'arbre de la recherche aplati, chaque nœud après
-- ses opérandes), évalué par une pile d'ensembles d'UID, sans récursion : SurrealDB 3.3.4 refuse une fonction qui
-- s'appelle sur une dizaine de niveaux (profondeur de calcul). Feuilles :
--   { op: "all" }                                        ALL
--   { op: "uid", ranges: [{ min, max }, …] }             ensemble d'UID (1 000 intervalles au plus)
--   { op: "flag", name: seen|answered|flagged|deleted|draft }   drapeau posé (UN… : suivi de not)
--   { op: "keyword", value }                             KEYWORD (insensible à la casse)
--   { op: "larger" | "smaller", value: octets }          LARGER, SMALLER (taille en clair)
--   { op: "received_before" | "received_since", value: datetime }   date interne (<, >=) : BEFORE, ON, SINCE, OLDER, YOUNGER
--   { op: "sent_before" | "sent_since", value: datetime }           en-tête Date (<, >=) : SENTBEFORE, SENTON, SENTSINCE
--   { op: "modseq", value }                              MODSEQ (numéro au moins égal)
--   { op: "email_id" | "thread_id", value }              EMAILID, THREADID (OBJECTID)
--   { op: "header", field: from|to|cc|bcc|subject|message-id|in-reply-to|references, value }
--                                                        sous-chaîne sans casse dans l'enveloppe (noms et adresses décodés)
-- Opérateurs : { op: "not" } (un opérande), { op: "and", count } et { op: "or", count } (count
-- opérandes, 2 à 1 000). 1 000 nœuds, 64 niveaux de pile, 16 Kio sérialisés au plus.

-- ----------------------------------------------------------------------------
-- fn::mail_message_search
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_message_search($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        mailbox: { checks: [|$v: any| fn::validation_record($v, "mail_mailbox")], required: true },
        criteria: { checks: [|$v: any| fn::validation_array_length($v, 1, 1000), |$v: any| fn::validation_max_serialized_length($v, 16384), |$v: any| fn::mail_search_check($v)], required: true },
        uid_min: { checks: [|$v: any| fn::validation_integer($v, 1, 4294967295)] },
        uid_max: { checks: [|$v: any| fn::validation_integer($v, 1, 4294967295)] },
        limit: { checks: [|$v: any| fn::validation_integer($v, 1000, 50000)], default: 5000 },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field });
    };
    LET $p = $report.value;
    -- Budget d'une fenêtre : filtres (nœuds et intervalles d'UID) évalués sur chaque message parcouru
    LET $nodes = array::len($p.criteria) + math::sum(array::map($p.criteria, |$node| array::len($node.ranges ?? [])));
    IF $nodes * $p.limit > 5000000 {
        RETURN fn::error_result("MAIL_SEARCH_LIMIT", $p.language, { max_evaluations: 5000000, nodes: $nodes, limit: $p.limit });
    };
    LET $mailbox = (SELECT id, tenant, account, uid_next FROM ONLY $p.mailbox);
    IF $mailbox == NONE { RETURN fn::error_result("MAIL_MAILBOX_NOT_FOUND", $p.language, { mailbox: <string> $p.mailbox }); };
    IF !fn::mail_can({ action: "mailbox", tenant: $mailbox.tenant, account: $mailbox.account }) { RETURN fn::error_result("MAIL_PERMISSION_DENIED", $p.language, {}); };
    -- Valeurs cherchées sans casse mises en minuscules une fois (mots-clés rangés en minuscules)
    LET $program = array::map($p.criteria, |$node| IF $node.op IN ["keyword", "header"] { object::extend($node, { value: string::lowercase($node.value) }) } ELSE { $node });
    LET $to = math::min([$p.uid_max ?? 4294967295, $mailbox.uid_next - 1]);
    -- Critères simples (\Seen, \Deleted et leurs négations) : lecture par les index
    -- (dossier, seen) et (dossier, deleted), des seuls messages trouvés (banc du sous-lot 8e)
    LET $indexed = fn::mail_search_indexed($mailbox.id, $program, $p.uid_min ?? 1, $to);
    IF $indexed IS NOT NONE {
        RETURN fn::result_ok({ uids: $indexed, scanned: array::len($indexed), next_uid: NONE });
    };
    LET $rows = fn::mail_message_uid_page($mailbox.id, $p.uid_min ?? 1, $to, $p.limit, "search");
    LET $last = array::last($rows);
    RETURN fn::result_ok({
        uids: fn::mail_search_match($program, $rows),
        scanned: array::len($rows),
        next_uid: IF array::len($rows) < $p.limit OR $last.uid >= $to { NONE } ELSE { $last.uid + 1 }
    });
} COMMENT "Recherche sur les métadonnées des messages d'un dossier ({ mailbox, criteria (programme postfixe de critères : en-tête de functions/mail_search.surql ; 1 000 nœuds, 64 niveaux, 16 Kio au plus), uid_min, uid_max, limit (messages parcourus par appel : 5 000, de 1 000 à 50 000) }) : une fenêtre de messages par UID croissant, lue par plages d'identifiants bornées, aucun fichier lu ; critères simples (conjonction d'une ou deux feuilles \\Seen et \\Deleted, niées ou non) lus en un appel par les index (dossier, seen) et (dossier, deleted), 500 000 trouvés au plus (fn::mail_search_indexed) ; { uids : UID qui satisfont les critères, scanned : messages parcourus (trouvés, pour une lecture par index), next_uid : uid_min de l'appel suivant (NONE : dossier parcouru jusqu'à uid_max) } ; MAIL_SEARCH_LIMIT au-delà de 5 000 000 évaluations ((nœuds + intervalles d'UID) × limit) par appel. Droit : titulaire du compte";

-- ----------------------------------------------------------------------------
-- Critères (internes)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_search_indexed($mailbox: record<mail_mailbox>, $program: array, $from: int, $to: int) -> option<array> {
    IF $from > $to { RETURN []; };
    -- Programme réduit à une conjonction de feuilles \Seen et \Deleted, chacune niée ou non :
    -- valeur voulue de chaque drapeau ; tout autre programme rend NONE (parcours par fenêtres)
    LET $last = array::last($program);
    LET $body = IF $last.op = "and" { array::slice($program, 0, array::len($program) - 1) } ELSE { $program };
    LET $terms = array::fold($body, [], |$acc, $node| {
        LET $top = array::last($acc);
        RETURN IF $node.op = "flag" AND $node.name IN ["seen", "deleted"] { array::append($acc, { name: $node.name, want: true, negated: false }) }
            ELSE IF $node.op = "not" AND $top IS NOT NONE AND $top.name IS NOT NONE AND !$top.negated { array::append(array::slice($acc, 0, array::len($acc) - 1), { name: $top.name, want: false, negated: true }) }
            ELSE { array::append($acc, { name: NONE }) };
    });
    LET $names = $terms.name;
    LET $simple = array::len($terms) > 0 AND array::len($terms) <= 2 AND array::all($names, |$n| $n IS NOT NONE) AND array::len(array::distinct($names)) = array::len($names)
        AND (IF $last.op = "and" { $last.count = array::len($terms) } ELSE { array::len($terms) = 1 });
    IF !$simple { RETURN NONE; };
    LET $seen = $terms[WHERE name = "seen"][0].want;
    LET $deleted = $terms[WHERE name = "deleted"][0].want;
    -- Au-delà de 500 000 trouvés : parcours par fenêtres (les trouvés ne se lisent pas par pages
    -- sans tri, et un tri par UID ferait parcourir l'index (dossier, uid))
    LET $found = IF $seen IS NOT NONE AND $deleted IS NOT NONE {
        (SELECT VALUE uid FROM mail_message WHERE mailbox = $mailbox AND seen = $seen AND deleted = $deleted AND uid >= $from AND uid <= $to LIMIT 500001)
    } ELSE IF $seen IS NOT NONE {
        (SELECT VALUE uid FROM mail_message WHERE mailbox = $mailbox AND seen = $seen AND uid >= $from AND uid <= $to LIMIT 500001)
    } ELSE {
        (SELECT VALUE uid FROM mail_message WHERE mailbox = $mailbox AND deleted = $deleted AND uid >= $from AND uid <= $to LIMIT 500001)
    };
    RETURN IF array::len($found) > 500000 { NONE } ELSE { array::sort::asc($found) };
} COMMENT "Interne : UID croissants des messages du dossier $mailbox d'UID compris entre $from et $to qui satisfont le programme $program, lus par les index (dossier, seen) et (dossier, deleted) quand le programme est une conjonction d'une ou deux feuilles \\Seen et \\Deleted, niées ou non (SEARCH UNSEEN, UNDELETED…), 500 000 trouvés au plus, permissions de la table comprises ; NONE pour tout autre programme ou au-delà (parcours par fenêtres de fn::mail_message_search)";

DEFINE FUNCTION OVERWRITE fn::mail_search_check($criteria: any) -> object {
    LET $leaves = ["all", "uid", "flag", "keyword", "larger", "smaller", "received_before", "received_since", "sent_before", "sent_since", "modseq", "email_id", "thread_id", "header"];
    LET $state = array::fold($criteria, { height: 0, depth: 0, error: NONE, position: 0 }, |$acc, $node, $position| {
        IF $acc.error IS NOT NONE { RETURN $acc; };
        LET $op = IF type::is_object($node) { $node.op } ELSE { NONE };
        LET $known = fn::validation_enum($op, array::concat($leaves, ["not", "and", "or"]), true).valid;
        LET $error = IF !$known { "op" }
            ELSE IF $op IN $leaves AND !fn::mail_search_leaf_valid($node) { "value" }
            ELSE IF $op IN ["and", "or"] AND !fn::validation_integer($node.count, 2, 1000).valid { "count" }
            ELSE { NONE };
        -- Nœud refusé : accumulateur en échec rendu avant tout calcul sur une valeur non contrôlée
        IF $error IS NOT NONE { RETURN object::extend($acc, { error: $error, position: $position }); };
        LET $operands = IF $op = "not" { 1 } ELSE IF $op IN ["and", "or"] { $node.count } ELSE { 0 };
        IF $acc.height < $operands { RETURN object::extend($acc, { error: "operands", position: $position }); };
        LET $height = $acc.height - $operands + 1;
        RETURN { height: $height, depth: math::max([$acc.depth, $height]), error: NONE, position: $position };
    });
    LET $reason = IF $state.error IS NOT NONE { $state.error } ELSE IF $state.depth > 64 { "too_deep" } ELSE IF $state.height != 1 { "operands" } ELSE { NONE };
    RETURN IF $reason IS NONE { { valid: true, value: $criteria, code: NONE, details: {} } } ELSE {
        { valid: false, value: NONE, code: "format", details: { reason: $reason, position: $state.position } }
    };
} COMMENT "Interne : contrôle d'un programme de critères de recherche ($criteria, liste déjà bornée) pour fn::validation_fields_execute : chaque nœud connu, ses valeurs contrôlées par les primitives de lyxal_core (fn::mail_search_leaf_valid), assez d'opérandes pour chaque opérateur, pile de 64 niveaux au plus, un seul résultat ; résultat d'un validateur ({ valid, value, code : format, details : { reason (op, value, count, operands, too_deep), position } })";

DEFINE FUNCTION OVERWRITE fn::mail_search_leaf_valid($node: object) -> bool {
    LET $op = $node.op;
    LET $keys = array::complement(object::keys($node), ["op"]);
    RETURN IF $op = "all" { array::len($keys) == 0 }
        ELSE IF $op = "uid" {
            $keys == ["ranges"] AND fn::validation_array_length($node.ranges, 1, 1000).valid
                AND array::all($node.ranges, |$range| type::is_object($range) AND array::sort::asc(object::keys($range)) == ["max", "min"]
                    AND fn::validation_integer($range.min, 1, 4294967295).valid AND fn::validation_integer($range.max, 1, 4294967295).valid AND $range.min <= $range.max)
        }
        ELSE IF $op = "flag" { $keys == ["name"] AND fn::validation_enum($node.name, ["seen", "answered", "flagged", "deleted", "draft"], true).valid }
        ELSE IF $op = "keyword" { $keys == ["value"] AND fn::validation_required_string($node.value, 1, 128).valid AND fn::validation_regex($node.value, fn::mail_keyword_pattern()).valid }
        ELSE IF $op IN ["larger", "smaller", "modseq"] { $keys == ["value"] AND fn::validation_integer($node.value, 0, NONE).valid }
        ELSE IF $op IN ["received_before", "received_since", "sent_before", "sent_since"] { $keys == ["value"] AND fn::validation_datetime($node.value, NONE, NONE).valid }
        ELSE IF $op IN ["email_id", "thread_id"] { $keys == ["value"] AND fn::validation_required_string($node.value, 1, 128).valid }
        ELSE IF $op = "header" {
            array::sort::asc($keys) == ["field", "value"]
                AND fn::validation_enum($node.field, ["from", "to", "cc", "bcc", "subject", "message-id", "in-reply-to", "references"], true).valid
                AND type::is_string($node.value) AND fn::validation_max_length($node.value, 1024).valid
        }
        ELSE { false };
} COMMENT "Interne : vrai si la feuille de critère $node a exactement les champs de son opération et des valeurs valides (primitives de lyxal_core) : uid (1 à 1 000 intervalles { min, max } d'UID), flag (nom d'un drapeau système), keyword (atome IMAP), larger, smaller, modseq (entier positif), dates (datetime), email_id et thread_id (texte de 128 caractères au plus), header (champ de l'enveloppe, texte de 1 024 caractères au plus, vide permis : présence du champ)";

DEFINE FUNCTION OVERWRITE fn::mail_search_match($program: array, $rows: array) -> array {
    -- Évaluation par ensembles d'UID sur toute la fenêtre : une feuille est un filtre natif de la
    -- fenêtre ($rows[WHERE …], environ 1,5 µs par message), un opérateur une opération
    -- d'ensembles (not : complément, and : complément du complément, or : union) ; aucune
    -- fermeture par message (banc du lot 8b : 110 µs par message pour une pile évaluée message par
    -- message)
    LET $all = $rows.uid;
    LET $stack = array::fold($program, [], |$stack, $node| {
        LET $size = array::len($stack);
        IF $node.op IN ["not", "and", "or"] {
            LET $count = IF $node.op = "not" { 1 } ELSE { $node.count };
            LET $operands = array::slice($stack, $size - $count, $size);
            LET $merged = IF $node.op = "not" { array::complement($all, $operands[0]) }
                ELSE IF $node.op = "or" { array::fold(array::slice($operands, 1), $operands[0], |$acc, $set| array::union($acc, $set)) }
                ELSE { array::fold(array::slice($operands, 1), $operands[0], |$acc, $set| array::complement($acc, array::complement($acc, $set))) };
            RETURN array::append(array::slice($stack, 0, $size - $count), $merged);
        };
        LET $wanted = $node.value;
        LET $hits = IF $node.op = "all" { $all }
            ELSE IF $node.op = "uid" { array::fold($node.ranges, [], |$acc, $range| array::union($acc, $rows[WHERE uid >= $range.min AND uid <= $range.max].uid)) }
            ELSE IF $node.op = "flag" {
                IF $node.name = "seen" { $rows[WHERE seen = true].uid }
                ELSE IF $node.name = "answered" { $rows[WHERE answered = true].uid }
                ELSE IF $node.name = "flagged" { $rows[WHERE flagged = true].uid }
                ELSE IF $node.name = "deleted" { $rows[WHERE deleted = true].uid }
                ELSE { $rows[WHERE draft = true].uid }
            }
            ELSE IF $node.op = "keyword" { $rows[WHERE keywords CONTAINS $wanted].uid }
            ELSE IF $node.op = "larger" { $rows[WHERE size > $wanted].uid }
            ELSE IF $node.op = "smaller" { $rows[WHERE size < $wanted].uid }
            ELSE IF $node.op = "received_before" { $rows[WHERE received_at < $wanted].uid }
            ELSE IF $node.op = "received_since" { $rows[WHERE received_at >= $wanted].uid }
            ELSE IF $node.op = "sent_before" { $rows[WHERE sent_at IS NOT NONE AND sent_at < $wanted].uid }
            ELSE IF $node.op = "sent_since" { $rows[WHERE sent_at IS NOT NONE AND sent_at >= $wanted].uid }
            ELSE IF $node.op = "modseq" { $rows[WHERE modseq >= $wanted].uid }
            ELSE IF $node.op = "email_id" { $rows[WHERE email_id = $wanted].uid }
            ELSE IF $node.op = "thread_id" { $rows[WHERE thread = $wanted].uid }
            ELSE IF $node.field = "subject" { $rows[WHERE envelope.subject IS NOT NONE AND string::contains(string::lowercase(envelope.subject), $wanted)].uid }
            ELSE IF $node.field = "message-id" { $rows[WHERE message_id IS NOT NONE AND string::contains(string::lowercase(message_id), $wanted)].uid }
            ELSE IF $node.field = "in-reply-to" { $rows[WHERE envelope.in_reply_to IS NOT NONE AND string::contains(string::lowercase(array::join(envelope.in_reply_to, " ")), $wanted)].uid }
            ELSE IF $node.field = "references" { $rows[WHERE envelope.references IS NOT NONE AND string::contains(string::lowercase(array::join(envelope.references, " ")), $wanted)].uid }
            ELSE {
                -- Adresses : noms, adresses et groupes du champ, lignes séparées (un champ absent ou sans
                -- adresse ne satisfait rien, pas même HEADER To "")
                LET $field = $node.field;
                $rows[WHERE array::len(envelope[$field] ?? []) > 0 AND string::contains(string::lowercase(array::join(array::flatten([envelope[$field].name, envelope[$field].address, envelope[$field].group])[WHERE $this IS NOT NONE], "\n")), $wanted)].uid
            };
        RETURN array::append($stack, $hits);
    });
    RETURN array::sort::asc($stack[0]);
} COMMENT "Interne : UID des messages de la fenêtre $rows (projection search de fn::mail_message_rows) qui satisfont le programme de critères $program (contrôlé par fn::mail_search_check, valeurs cherchées sans casse déjà en minuscules), croissants : évaluation par ensembles d'UID (filtres natifs de la fenêtre, complément, union), sans récursion ni fermeture par message ; en-têtes cherchés dans l'enveloppe (sous-chaîne, sans casse : noms, adresses et groupes pour from, to, cc, bcc) ; un champ absent ne satisfait aucun critère d'en-tête";
