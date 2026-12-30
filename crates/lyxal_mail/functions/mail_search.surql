-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- FONCTIONS : recherche sur les métadonnées des messages (SEARCH d'IMAP)
-- MODULE    : lyxal_mail
-- ============================================================================
-- Lot 8, décision I17 (§13) : critères de la RFC 9051 §6.4.4 évalués sur les fiches en base
-- (drapeaux, mots-clés, tailles, dates, numéros de modification, identifiants, enveloppe), sans
-- lire aucun fichier. Parcours du dossier par plages d'UID bornées, une fenêtre par appel ; la
-- session enchaîne les appels (next_uid) et borne le total. Critères simples (\Seen, \Deleted,
-- niés ou non, seuls ou à deux : SEARCH UNSEEN, UNDELETED…) : lecture des seuls messages trouvés
-- par les index (dossier, seen) et (dossier, deleted), en un appel (sous-lot 8e).
--
-- Lot 9 (plan du lot 9, §3.6.5, décisions R1 et R4 ; décisions du CTO après 9a) : feuille text,
-- un ensemble d'UID calculé une fois par recherche et gardé par la session d'une fenêtre à
-- l'autre. La session contrôle d'abord les droits du titulaire sur le dossier, une fois
-- (fn::mail_mailbox_scope, fn::mail_can) ; puis, sous la session système de l'hôte, elle lit
-- l'index plein texte des contenus du compte (fn::mail_search_text_resolve : jetons opaques
-- calculés en Rust avec la clé de recherche du compte, à une version du découpage) ; un document
-- trouvé devient des UID du dossier par sa liste de messages. Elle passe à chaque fenêtre la part
-- des ensembles qui la concerne (texts : found, un ensemble par feuille, et unindexed). Un contenu
-- pas encore indexé à cette version (pending, failed, autre version) n'est ni trouvé ni écarté :
-- sa feuille vaut vrai sous un nombre pair de not, faux sous un nombre impair (sur-ensemble du
-- résultat), et ses UID retenus sont rendus dans unindexed, que la session vérifie en lisant le
-- message (lecture bornée du lot 8) : jamais un résultat faux pendant un rattrapage. Feuilles text
-- dans la conjonction de tête (cas courant) : programme fait de ces seules feuilles rendu sans
-- lire les messages ; sinon candidats épars lus par leurs identifiants, en un appel ; sinon
-- parcours par fenêtres. Le texte cherché n'arrive jamais ici en clair.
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
--   { op: "sent_before" | "sent_since", value: datetime }           en-tête Date (<, >=) : SENTBEFORE, SENTON, SENTSINCE ; date
--                                                        lue à l'heure locale de l'en-tête (sent_offset), value à minuit UTC du jour cherché
--   { op: "modseq", value }                              MODSEQ (numéro au moins égal)
--   { op: "email_id" | "thread_id", value }              EMAILID, THREADID (OBJECTID)
--   { op: "header", field: from|to|cc|bcc|subject|message-id|in-reply-to|references, value }
--                                                        sous-chaîne sans casse dans l'enveloppe (noms et adresses décodés)
--   { op: "text", set }                                  texte (BODY, TEXT, SUBJECT…, sous-lot 9b) : ensemble set (0 à 31)
--                                                        du paramètre texts (UID trouvés par l'index, et non indexés)
-- Opérateurs : { op: "not" } (un opérande), { op: "and", count } et { op: "or", count } (count
-- opérandes, 2 à 1 000). 1 000 nœuds, 64 niveaux de pile, 16 Kio sérialisés au plus.

-- ----------------------------------------------------------------------------
-- fn::mail_message_search
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_message_search($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        mailbox: { checks: [|$v: any| fn::validation_record($v, "mail_mailbox")], required: true },
        criteria: { checks: [|$v: any| fn::validation_array_length($v, 1, 1000), |$v: any| fn::validation_max_serialized_length($v, 16384), |$v: any| fn::mail_search_check($v, "mailbox")], required: true },
        uid_min: { checks: [|$v: any| fn::validation_integer($v, 1, 4294967295)] },
        uid_max: { checks: [|$v: any| fn::validation_integer($v, 1, 4294967295)] },
        limit: { checks: [|$v: any| fn::validation_integer($v, 1000, 50000)], default: 5000 },
        texts: { checks: [|$v: any| fn::mail_search_texts_check($v)] },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field });
    };
    LET $p = $report.value;
    -- Ensembles des feuilles text exigés avec une feuille text, un par rang nommé
    LET $sets = $p.criteria[WHERE op = "text"].set;
    LET $has_text = array::len($sets) > 0;
    IF $has_text AND $p.texts IS NONE {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", $p.language, { fields: { texts: ["CORE_VALIDATION_REQUIRED"] } });
    };
    IF $has_text AND math::max($sets) >= array::len($p.texts.found) {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", $p.language, { fields: { texts: ["missing_set"] } });
    };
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
    LET $from = $p.uid_min ?? 1;
    LET $to = math::min([$p.uid_max ?? 4294967295, $mailbox.uid_next - 1]);
    IF !$has_text {
        -- Critères simples (\Seen, \Deleted et leurs négations) : lecture par les index
        -- (dossier, seen) et (dossier, deleted), des seuls messages trouvés (banc du sous-lot 8e)
        LET $indexed = fn::mail_search_indexed($mailbox.id, $program, $from, $to);
        IF $indexed IS NOT NONE {
            RETURN fn::result_ok({ uids: $indexed, scanned: array::len($indexed), next_uid: NONE, unindexed: [] });
        };
    };
    IF $from > $to { RETURN fn::result_ok({ uids: [], scanned: 0, next_uid: NONE, unindexed: [] }); };
    -- Ensembles de la session (index plein texte), ramenés à la fenêtre
    LET $texts = IF $has_text {
        { found: array::map($p.texts.found, |$set| $set[WHERE $this >= $from AND $this <= $to]), unindexed: $p.texts.unindexed[WHERE $this >= $from AND $this <= $to] }
    } ELSE { NONE };
    -- Feuilles text dans la conjonction de tête : le programme n'est fait que d'elles, résultat sans
    -- lecture des messages (les listes des documents ne nomment que des messages qui existent) ;
    -- sinon candidats épars (un sur quatre au plus) lus par leurs identifiants, en un appel (une
    -- lecture par identifiant coûte environ quatre fois une lecture par plage : banc du sous-lot 9a)
    LET $head = IF $has_text { fn::mail_search_text_candidates($program, $texts) } ELSE { NONE };
    IF $head IS NOT NONE AND $head.pure {
        RETURN fn::result_ok({ uids: $head.candidates, scanned: array::len($head.candidates), next_uid: NONE, unindexed: array::sort::asc($head.unindexed) });
    };
    IF $head IS NOT NONE AND array::len($head.candidates) <= $p.limit AND array::len($head.candidates) * 4 <= $to - $from + 1 {
        LET $picked = fn::mail_message_rows(fn::mail_message_uids_resolve($mailbox.id, $head.candidates), $mailbox.id, "search");
        RETURN fn::result_ok(object::extend(fn::mail_search_match($program, $picked, $texts), { scanned: array::len($picked), next_uid: NONE }));
    };
    LET $rows = fn::mail_message_uid_page($mailbox.id, $from, $to, $p.limit, "search");
    LET $last = array::last($rows);
    RETURN fn::result_ok(object::extend(fn::mail_search_match($program, $rows, $texts), {
        scanned: array::len($rows),
        next_uid: IF array::len($rows) < $p.limit OR $last.uid >= $to { NONE } ELSE { $last.uid + 1 }
    }));
} COMMENT "Recherche dans les messages d'un dossier ({ mailbox, criteria (programme postfixe de critères : en-tête de functions/mail_search.surql ; 1 000 nœuds, 64 niveaux, 16 Kio au plus), uid_min, uid_max, limit (messages parcourus par appel : 5 000, de 1 000 à 50 000), texts (exigé avec une feuille text : { found : un ensemble d'UID par feuille text, nommé par son rang set ; unindexed : UID dont le contenu n'est pas indexé } ; 50 000 UID au plus par ensemble, calculés par fn::mail_search_text_resolve et gardés par la session ; seuls ceux de la fenêtre comptent) }) : une fenêtre de messages par UID croissant, lue par plages d'identifiants bornées, aucun fichier lu ; critères simples (conjonction d'une ou deux feuilles \\Seen et \\Deleted, niées ou non) lus en un appel par les index (dossier, seen) et (dossier, deleted), 500 000 trouvés au plus (fn::mail_search_indexed) ; feuilles text prises dans les ensembles texts, en un appel quand des feuilles text forment le programme ou sa conjonction de tête (programme fait de ces seules feuilles : sans lire les messages ; sinon candidats lus par leurs identifiants quand ils sont au plus limit et au plus un UID sur quatre de la plage) ; { uids : UID qui satisfont les critères, scanned : messages parcourus (trouvés, pour une lecture par index), next_uid : uid_min de l'appel suivant (NONE : dossier parcouru jusqu'à uid_max), unindexed : UID de uids dont le contenu n'est pas encore indexé à text_version, à vérifier par la session (feuille text supposée vraie sous un nombre pair de not, fausse sous un nombre impair) } ; MAIL_SEARCH_LIMIT au-delà de 5 000 000 évaluations ((nœuds + intervalles d'UID) × limit) par appel. Droit : titulaire du compte";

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

DEFINE FUNCTION OVERWRITE fn::mail_search_check($criteria: any, $scope: string) -> object {
    LET $common = ["all", "flag", "keyword", "larger", "smaller", "received_before", "received_since", "header", "text"];
    LET $leaves = array::concat($common, IF $scope = "account" { ["mailbox", "mailbox_other", "attachment", "thread_some", "thread_all"] }
        ELSE { ["uid", "sent_before", "sent_since", "modseq", "email_id", "thread_id"] });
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
} COMMENT "Interne : contrôle d'un programme de critères de recherche ($criteria, liste déjà bornée ; $scope : mailbox, feuilles d'IMAP dans un dossier, ou account, feuilles de JMAP dans tout un compte) pour fn::validation_fields_execute : chaque nœud connu, ses valeurs contrôlées par les primitives de lyxal_core (fn::mail_search_leaf_valid), assez d'opérandes pour chaque opérateur, pile de 64 niveaux au plus, un seul résultat ; résultat d'un validateur ({ valid, value, code : format, details : { reason (op, value, count, operands, too_deep), position } })";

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
        ELSE IF $op = "keyword" { $keys == ["value"] AND fn::validation_required_string($node.value, 1, 255).valid AND fn::validation_regex($node.value, fn::mail_keyword_pattern()).valid }
        ELSE IF $op IN ["larger", "smaller", "modseq"] { $keys == ["value"] AND fn::validation_integer($node.value, 0, NONE).valid }
        ELSE IF $op IN ["received_before", "received_since", "sent_before", "sent_since"] { $keys == ["value"] AND fn::validation_datetime($node.value, NONE, NONE).valid }
        ELSE IF $op IN ["email_id", "thread_id"] { $keys == ["value"] AND fn::validation_required_string($node.value, 1, 128).valid }
        ELSE IF $op = "header" {
            array::sort::asc($keys) == ["field", "value"]
                AND fn::validation_enum($node.field, ["from", "to", "cc", "bcc", "subject", "message-id", "in-reply-to", "references"], true).valid
                AND type::is_string($node.value) AND fn::validation_max_length($node.value, 1024).valid
        }
        ELSE IF $op = "text" { $keys == ["set"] AND fn::validation_integer($node.set, 0, 31).valid }
        ELSE IF $op = "attachment" { array::len($keys) == 0 }
        ELSE IF $op = "mailbox" { $keys == ["value"] AND fn::validation_required_string($node.value, 1, 255).valid }
        ELSE IF $op = "mailbox_other" { $keys == ["values"] AND fn::validation_array_length($node.values, 1, 500).valid AND fn::validation_array_of_strings($node.values, false, 1, 255).valid }
        ELSE IF $op IN ["thread_some", "thread_all"] {
            $keys == ["value"] AND fn::validation_required_string($node.value, 1, 255).valid AND fn::validation_regex($node.value, fn::mail_keyword_pattern()).valid
        }
        ELSE { false };
} COMMENT "Interne : vrai si la feuille de critère $node a exactement les champs de son opération et des valeurs valides (primitives de lyxal_core) : uid (1 à 1 000 intervalles { min, max } d'UID), flag (nom d'un drapeau système), keyword (atome IMAP), larger, smaller, modseq (entier positif), dates (datetime), email_id et thread_id (texte de 128 caractères au plus), header (champ de l'enveloppe, texte de 1 024 caractères au plus, vide permis : présence du champ), text (rang set de son ensemble dans le paramètre texts, 0 à 31)";

DEFINE FUNCTION OVERWRITE fn::mail_search_match($program: array, $rows: array, $texts: option<object>) -> object {
    -- Évaluation par ensembles d'UID sur toute la fenêtre : une feuille est un filtre natif de la
    -- fenêtre ($rows[WHERE …], environ 1,5 µs par message), un opérateur une opération
    -- d'ensembles (not : complément, and : complément du complément, or : union ; array::intersect
    -- coûte le produit des tailles, array::complement est haché) ; aucune fermeture par message
    -- (banc du lot 8b : 110 µs par message pour une pile évaluée message par message).
    -- Chaque entrée de la pile est { sure, extra } : UID qui satisfont sûrement le nœud, et UID
    -- incertains (contenu pas encore indexé, feuilles text seulement) qui le satisfont peut-être ;
    -- sans feuille text, extra reste vide et ne coûte rien
    LET $all = $rows.uid;
    LET $within = |$set: array| array::complement($all, array::complement($all, $set));
    LET $open = IF $texts IS NONE { [] } ELSE { $within($texts.unindexed) };
    LET $state = array::fold($program, { stack: [], text: 0 }, |$acc, $node| {
        LET $size = array::len($acc.stack);
        IF $node.op IN ["not", "and", "or"] {
            LET $count = IF $node.op = "not" { 1 } ELSE { $node.count };
            LET $operands = array::slice($acc.stack, $size - $count, $size);
            LET $certain = array::all($operands, |$o| array::len($o.extra) = 0);
            LET $sure = IF $node.op = "not" { array::complement($all, IF $certain { $operands[0].sure } ELSE { array::union($operands[0].sure, $operands[0].extra) }) }
                ELSE IF $node.op = "or" { array::fold(array::slice($operands, 1), $operands[0].sure, |$set, $o| array::union($set, $o.sure)) }
                ELSE { array::fold(array::slice($operands, 1), $operands[0].sure, |$set, $o| array::complement($set, array::complement($set, $o.sure))) };
            -- Incertains : not les garde ; or et and les recalculent sur les ensembles possibles
            LET $possible = IF $certain OR $node.op != "and" { [] } ELSE { array::map($operands, |$o| array::union($o.sure, $o.extra)) };
            LET $extra = IF $certain { [] } ELSE IF $node.op = "not" { $operands[0].extra }
                ELSE IF $node.op = "or" { array::complement(array::fold($operands, [], |$set, $o| array::union($set, $o.extra)), $sure) }
                ELSE { array::complement(array::fold(array::slice($possible, 1), $possible[0], |$set, $p| array::complement($set, array::complement($set, $p))), $sure) };
            RETURN { stack: array::append(array::slice($acc.stack, 0, $size - $count), { sure: $sure, extra: $extra }), text: $acc.text };
        };
        IF $node.op = "text" {
            -- Trouvés par l'index ; pas encore indexés : incertains
            LET $found = $within($texts.found[$node.set]);
            RETURN { stack: array::append($acc.stack, { sure: $found, extra: array::complement($open, $found) }), text: $acc.text };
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
            -- Jour de l'en-tête Date dans son propre fuseau (sous-lot 9d, question Q6) : date ramenée à
            -- l'heure locale de l'en-tête (sent_offset, en minutes), comparée en secondes à minuit du jour cherché
            ELSE IF $node.op = "sent_before" { $rows[WHERE sent_at IS NOT NONE AND time::unix(sent_at) + (sent_offset ?? 0) * 60 < time::unix($wanted)].uid }
            ELSE IF $node.op = "sent_since" { $rows[WHERE sent_at IS NOT NONE AND time::unix(sent_at) + (sent_offset ?? 0) * 60 >= time::unix($wanted)].uid }
            ELSE IF $node.op = "modseq" { $rows[WHERE modseq >= $wanted].uid }
            ELSE IF $node.op = "email_id" { $rows[WHERE email_id = $wanted].uid }
            ELSE IF $node.op = "thread_id" { $rows[WHERE thread = $wanted].uid }
            -- Feuilles d'un compte entier (fn::mail_query_program)
            ELSE IF $node.op = "mailbox" { $rows[WHERE mailbox = $wanted].uid }
            ELSE IF $node.op = "mailbox_other" { $rows[WHERE mailbox NOT IN $node.values].uid }
            ELSE IF $node.op = "attachment" { $rows[WHERE has_attachment = true].uid }
            ELSE IF $node.op = "threads" { $rows[WHERE thread IN $node.values].uid }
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
        RETURN { stack: array::append($acc.stack, { sure: $hits, extra: [] }), text: $acc.text };
    });
    LET $top = $state.stack[0];
    RETURN {
        uids: array::sort::asc(IF array::len($top.extra) = 0 { $top.sure } ELSE { array::union($top.sure, $top.extra) }),
        unindexed: array::sort::asc($top.extra)
    };
} COMMENT "Interne : UID des messages de la fenêtre $rows (projection search de fn::mail_message_rows) qui satisfont le programme de critères $program (contrôlé par fn::mail_search_check, valeurs cherchées sans casse déjà en minuscules) ; $texts : NONE sans feuille text, sinon ensembles de la session ({ found : UID trouvés par chaque feuille text, nommés par son rang set ; unindexed : UID dont le contenu n'est pas encore indexé }). Évaluation par ensembles d'UID (filtres natifs de la fenêtre, complément, union), sans récursion ni fermeture par message ; en-têtes cherchés dans l'enveloppe (sous-chaîne, sans casse : noms, adresses et groupes pour from, to, cc, bcc) ; un champ absent ne satisfait aucun critère d'en-tête ; un message pas encore indexé satisfait peut-être une feuille text. { uids : UID croissants qui satisfont sûrement ou peut-être les critères ; unindexed : ceux d'entre eux qui ne les satisfont que peut-être, à vérifier par la session }";

-- ----------------------------------------------------------------------------
-- Index plein texte (internes, lot 9)
-- ----------------------------------------------------------------------------
-- Lectures faites sous la session système de l'hôte (décision du CTO après 9a : la règle de
-- lecture de mail_search_doc évaluée sur 50 000 fiches coûtait 4,8 s), après le seul contrôle des
-- droits du titulaire (fn::mail_mailbox_scope), hors de toute fermeture quand c'est possible. Un
-- jeton est propre au compte (clé de recherche) ; le filtre account garde la recherche dans le
-- compte du dossier contrôlé. Les messages trouvés sont ramenés au dossier par une plage de
-- leurs identifiants (<clé du dossier>_<10^10 + UID>), sans IN (qui parcourt toute la table).

DEFINE FUNCTION OVERWRITE fn::mail_search_contents($account: record<mail_account>, $groups: array, $version: int) -> option<array> {
    -- Index plein texte seul dans la requête, compte, état et version filtrés sur les trouvés : dans
    -- une fermeture, SurrealDB 3.3.4 choisirait sinon l'index (account, state, version) et testerait
    -- chaque fiche du compte (banc du sous-lot 9a : 35 ms contre 2 ms pour 3 000 fiches). Premier
    -- groupe hors de toute fermeture ; groupes suivants : intersection hachée
    LET $first = array::join($groups[0], " ");
    LET $hits = (SELECT account, state, version, messages FROM mail_search_doc WHERE terms @1,OR@ $first LIMIT 500001);
    IF array::len($hits) > 500000 { RETURN NONE; };
    LET $found = array::flatten($hits[WHERE account = $account AND state = "indexed" AND version = $version].messages);
    IF array::len($groups) = 1 { RETURN $found; };
    LET $state = array::fold(array::slice($groups, 1), { messages: $found, over: false }, |$acc, $group| {
        IF $acc.over OR array::len($acc.messages) = 0 { RETURN $acc; };
        LET $query = array::join($group, " ");
        LET $more = (SELECT account, state, version, messages FROM mail_search_doc WHERE terms @1,OR@ $query LIMIT 500001);
        IF array::len($more) > 500000 { RETURN { messages: [], over: true }; };
        LET $set = array::flatten($more[WHERE account = $account AND state = "indexed" AND version = $version].messages);
        RETURN { messages: array::complement($acc.messages, array::complement($acc.messages, $set)), over: false };
    });
    RETURN IF $state.over { NONE } ELSE { $state.messages };
} COMMENT "Interne : messages des contenus du compte $account indexés à la version $version qui portent les jetons $groups (conjonction de groupes, chaque groupe une disjonction de jetons : terms @1,OR@ de l'index plein texte, un groupe après l'autre), NONE au-delà de 500 000 contenus trouvés par un groupe";

DEFINE FUNCTION OVERWRITE fn::mail_search_unindexed($account: record<mail_account>, $version: int) -> option<array> {
    -- Lus par l'index (account, state, version) : à indexer, en échec, indexés à une autre version
    LET $pending = (SELECT VALUE messages FROM mail_search_doc WHERE account = $account AND state = "pending" LIMIT 50001);
    LET $failed = (SELECT VALUE messages FROM mail_search_doc WHERE account = $account AND state = "failed" LIMIT 50001);
    LET $older = (SELECT VALUE messages FROM mail_search_doc WHERE account = $account AND state = "indexed" AND version < $version LIMIT 50001);
    LET $newer = (SELECT VALUE messages FROM mail_search_doc WHERE account = $account AND state = "indexed" AND version > $version LIMIT 50001);
    IF array::len($pending) + array::len($failed) + array::len($older) + array::len($newer) > 50000 { RETURN NONE; };
    RETURN array::flatten($pending + $failed + $older + $newer);
} COMMENT "Interne : messages des contenus du compte $account qui ne sont pas indexés à la version $version (pending, failed, indexed à une autre version ; jamais skipped : un contenu protégé pour l'utilisateur n'est cherché que par ses métadonnées) ; NONE au-delà de 50 000 contenus (index en construction)";

DEFINE FUNCTION OVERWRITE fn::mail_search_uids($messages: array, $mailbox: record<mail_mailbox>, $from: int, $to: int) -> array<int> {
    -- Plage des identifiants du dossier, puis UID lu dans la clé (largeur fixe après le préfixe)
    LET $low = fn::mail_message_key($mailbox, $from);
    LET $high = fn::mail_message_key($mailbox, $to + 1);
    LET $prefix = string::len(<string> record::id($mailbox)) + 1;
    RETURN array::map($messages[WHERE $this >= $low AND $this < $high], |$message| <int> string::slice(<string> record::id($message), $prefix) - 10000000000);
} COMMENT "Interne : UID des messages $messages (identifiants mail_message) qui sont dans le dossier $mailbox avec un UID compris entre $from et $to : plage d'identifiants du dossier (fn::mail_message_key), UID lu dans la clé, sans lecture";

DEFINE FUNCTION OVERWRITE fn::mail_search_text_sets($mailbox: object, $leaves: array, $version: int, $from: int, $to: int) -> option<object> {
    LET $unindexed = fn::mail_search_unindexed($mailbox.account, $version);
    IF $unindexed IS NONE { RETURN NONE; };
    -- Une feuille (cas courant) : lue hors de toute fermeture
    LET $found = IF array::len($leaves) = 1 { [fn::mail_search_contents($mailbox.account, $leaves[0].terms, $version)] }
        ELSE { array::map($leaves, |$leaf| fn::mail_search_contents($mailbox.account, $leaf.terms, $version)) };
    IF array::any($found, |$set| $set IS NONE) { RETURN NONE; };
    RETURN {
        found: array::map($found, |$set| fn::mail_search_uids($set, $mailbox.id, $from, $to)),
        unindexed: fn::mail_search_uids($unindexed, $mailbox.id, $from, $to)
    };
} COMMENT "Interne : ensembles d'UID du dossier ($mailbox : id, account ; UID de $from à $to) pour les feuilles $leaves ({ terms : groupes de jetons }), jetons de la version $version : { found : UID trouvés par chaque feuille, dans l'ordre ; unindexed : UID dont le contenu n'est pas indexé à cette version } ; NONE au-delà des bornes de fn::mail_search_contents ou de fn::mail_search_unindexed";

DEFINE FUNCTION OVERWRITE fn::mail_search_text_candidates($program: array, $texts: object) -> option<object> {
    -- Opérandes de la conjonction de tête (ou la seule feuille) : rang de chaque feuille text, -1 pour un autre nœud
    LET $size = array::len($program);
    LET $root = $program[$size - 1];
    LET $operands = IF $root.op = "text" { [$root.set] } ELSE IF $root.op = "and" {
        array::fold(array::slice($program, 0, $size - 1), { stack: [], text: 0 }, |$acc, $node| {
            LET $depth = array::len($acc.stack);
            IF $node.op IN ["not", "and", "or"] {
                LET $count = IF $node.op = "not" { 1 } ELSE { $node.count };
                RETURN { stack: array::append(array::slice($acc.stack, 0, $depth - $count), -1), text: $acc.text };
            };
            IF $node.op = "text" { RETURN { stack: array::append($acc.stack, $node.set), text: $acc.text }; };
            RETURN { stack: array::append($acc.stack, -1), text: $acc.text };
        }).stack
    } ELSE { [] };
    LET $head = $operands[WHERE $this >= 0];
    IF array::len($head) = 0 { RETURN NONE; };
    -- Candidats : trouvés ou pas encore indexés, pour chaque feuille text de tête ; sûrs : trouvés par toutes
    LET $within = |$sets: array| array::fold(array::slice($sets, 1), $sets[0], |$set, $more| array::complement($set, array::complement($set, $more)));
    LET $candidates = array::sort::asc($within(array::map($head, |$rank| array::union($texts.found[$rank], $texts.unindexed))));
    LET $sure = $within(array::map($head, |$rank| $texts.found[$rank]));
    RETURN { candidates: $candidates, unindexed: array::complement($candidates, $sure), pure: array::len($head) = array::len($operands) };
} COMMENT "Interne : candidats d'un programme $program dont une feuille text est la racine ou un opérande de la conjonction de tête ($texts : ensembles de la session, ramenés à la fenêtre) : { candidates : intersection, pour ces feuilles, des UID trouvés et des UID pas encore indexés, croissants ; unindexed : ceux qui ne sont pas trouvés par toutes ces feuilles ; pure : le programme n'est fait que de ces feuilles (résultat sans lecture des messages) } ; NONE si aucune feuille text n'est en tête (parcours par fenêtres)";

-- ----------------------------------------------------------------------------
-- fn::mail_search_texts_check (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_search_texts_check($texts: any) -> object {
    LET $valid = type::is_object($texts) AND array::sort::asc(object::keys($texts)) == ["found", "unindexed"]
        AND fn::validation_array_length($texts.found, 1, 32).valid
        AND array::all($texts.found, |$set| fn::validation_array_length($set, 0, 50000).valid AND fn::validation_array_integers($set, 1, 4294967295).valid)
        AND fn::validation_array_length($texts.unindexed, 0, 50000).valid AND fn::validation_array_integers($texts.unindexed, 1, 4294967295).valid;
    RETURN IF $valid { { valid: true, value: $texts, code: NONE, details: {} } } ELSE { { valid: false, value: NONE, code: "format", details: {} } };
} COMMENT "Interne : contrôle des ensembles des feuilles text ($texts : { found : 1 à 32 ensembles, unindexed }, chacun de 0 à 50 000 UID) par les primitives de lyxal_core, pour fn::validation_fields_execute ; résultat d'un validateur (code format)";

-- ----------------------------------------------------------------------------
-- fn::mail_search_text_resolve
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_search_text_resolve($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        mailbox: { checks: [|$v: any| fn::validation_record($v, "mail_mailbox")], required: true },
        account: { checks: [|$v: any| fn::validation_record($v, "mail_account")], required: true },
        leaves: { checks: [|$v: any| fn::validation_array_length($v, 1, 32), |$v: any| fn::validation_max_serialized_length($v, 65536), |$v: any| fn::mail_search_leaves_check($v)], required: true },
        text_version: { checks: [|$v: any| fn::validation_integer($v, 1, 1000000)], required: true },
        uid_min: { checks: [|$v: any| fn::validation_integer($v, 1, 4294967295)] },
        uid_max: { checks: [|$v: any| fn::validation_integer($v, 1, 4294967295)] },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field });
    };
    LET $p = $report.value;
    -- Session système de l'hôte seulement : la session a déjà contrôlé le titulaire
    -- (fn::mail_mailbox_scope) ; aucune autre identité ne lit l'index par ici
    IF !fn::auth_session_valid({}).system { RETURN fn::error_result("MAIL_PERMISSION_DENIED", $p.language, {}); };
    LET $mailbox = (SELECT id, account, uid_next FROM ONLY $p.mailbox);
    IF $mailbox == NONE OR $mailbox.account != $p.account { RETURN fn::error_result("MAIL_MAILBOX_NOT_FOUND", $p.language, { mailbox: <string> $p.mailbox }); };
    LET $from = $p.uid_min ?? 1;
    LET $to = math::min([$p.uid_max ?? 4294967295, $mailbox.uid_next - 1]);
    IF $from > $to { RETURN fn::result_ok({ found: array::map($p.leaves, |$leaf| []), unindexed: [] }); };
    LET $sets = fn::mail_search_text_sets($mailbox, $p.leaves, $p.text_version, $from, $to);
    IF $sets IS NONE {
        RETURN fn::error_result("MAIL_SEARCH_LIMIT", $p.language, { max_documents: 500000, max_unindexed_documents: 50000 });
    };
    RETURN fn::result_ok({ found: array::map($sets.found, |$set| array::sort::asc($set)), unindexed: array::sort::asc($sets.unindexed) });
} COMMENT "Ensembles d'UID d'un dossier pour des critères de texte, lus dans l'index plein texte de son compte ({ mailbox, account (compte du dossier, rendu par fn::mail_mailbox_scope), leaves : 1 à 32 × { terms : 1 à 32 groupes de 1 à 16 jetons opaques (16 caractères base32 en minuscules) }, text_version (version du découpage des jetons), uid_min, uid_max }) : { found : UID croissants trouvés par chaque feuille (contenus indexés à cette version qui portent un jeton de chaque groupe), unindexed : UID dont le contenu n'est pas indexé à cette version (pending, failed, autre version) } ; MAIL_SEARCH_LIMIT au-delà de 500 000 documents trouvés par un groupe ou de 50 000 documents du compte pas encore indexés ; dossier absent ou d'un autre compte : MAIL_MAILBOX_NOT_FOUND. Droit : session système de l'hôte seulement, après le contrôle du titulaire par fn::mail_mailbox_scope (décision du CTO après le sous-lot 9a)";

DEFINE FUNCTION OVERWRITE fn::mail_search_account_resolve($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        account: { checks: [|$v: any| fn::validation_record($v, "mail_account")], required: true },
        leaves: { checks: [|$v: any| fn::validation_array_length($v, 1, 32), |$v: any| fn::validation_max_serialized_length($v, 65536), |$v: any| fn::mail_search_leaves_check($v)], required: true },
        text_version: { checks: [|$v: any| fn::validation_integer($v, 1, 1000000)], required: true },
        max_keys: { checks: [|$v: any| fn::validation_integer($v, 1, 10000000)], default: 10000 },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field });
    };
    LET $p = $report.value;
    -- Session système de l'hôte seulement, qui a déjà contrôlé le titulaire (fn::mail_account_scope)
    IF !fn::auth_session_valid({}).system { RETURN fn::error_result("MAIL_PERMISSION_DENIED", $p.language, {}); };
    LET $unindexed = fn::mail_search_unindexed($p.account, $p.text_version);
    -- Une feuille (cas courant) : lue hors de toute fermeture
    LET $found = IF array::len($p.leaves) = 1 { [fn::mail_search_contents($p.account, $p.leaves[0].terms, $p.text_version)] }
        ELSE { array::map($p.leaves, |$leaf| fn::mail_search_contents($p.account, $leaf.terms, $p.text_version)) };
    IF $unindexed IS NONE OR array::any($found, |$set| $set IS NONE OR array::len($set) > 50000) {
        RETURN fn::error_result("MAIL_SEARCH_LIMIT", $p.language, { max_messages: 50000, max_unindexed_documents: 50000 });
    };
    LET $total = array::len($unindexed) + math::sum(array::map($found, |$set| array::len($set)));
    IF $total > $p.max_keys { RETURN fn::result_ok({ found: [], unindexed: [], more: true, total: $total }); };
    LET $keys = |$set: array| array::map($set, |$message| <string> record::id($message));
    RETURN fn::result_ok({ found: array::map($found, |$set| $keys($set)), unindexed: $keys($unindexed), more: false, total: $total });
} COMMENT "Messages d'un compte pour des critères de texte, lus dans son index plein texte ({ account (contrôlé par fn::mail_account_scope), leaves : 1 à 32 × { terms : 1 à 32 groupes de 1 à 16 jetons opaques }, text_version, max_keys (clés rendues au plus, tous ensembles réunis, 10 000 par défaut) }) : { found : clés de mail_message trouvées par chaque feuille, \\Deleted compris ; unindexed : clés dont le contenu n'est pas indexé à cette version, à vérifier en lisant le message ; more (vrai, sans aucune clé : elles dépassent max_keys) ; total (clés trouvées) } ; MAIL_SEARCH_LIMIT au-delà de 50 000 messages par feuille ou de 50 000 contenus pas encore indexés. Session système de l'hôte seulement : toute autre identité reçoit MAIL_PERMISSION_DENIED";

DEFINE FUNCTION OVERWRITE fn::mail_search_leaves_check($leaves: any) -> object {
    LET $valid = array::all($leaves, |$leaf| type::is_object($leaf) AND object::keys($leaf) == ["terms"]
        AND fn::validation_array_length($leaf.terms, 1, 32).valid
        AND array::all($leaf.terms, |$group| fn::validation_array_length($group, 1, 16).valid
            AND array::all($group, |$term| fn::validation_regex($term, "^[a-z2-7]{16}$").valid)));
    RETURN IF $valid { { valid: true, value: $leaves, code: NONE, details: {} } } ELSE { { valid: false, value: NONE, code: "format", details: {} } };
} COMMENT "Interne : contrôle des feuilles de texte de fn::mail_search_text_resolve et de fn::mail_search_account_resolve ($leaves, liste déjà bornée : chacune { terms : 1 à 32 groupes de 1 à 16 jetons opaques de 16 caractères base32 en minuscules }) par les primitives de lyxal_core, pour fn::validation_fields_execute ; résultat d'un validateur (code format)";
