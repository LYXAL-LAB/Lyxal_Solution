-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- FONCTIONS : lectures de contacts et synchronisation
-- MODULE    : lyxal_contacts
-- ============================================================================

DEFINE FUNCTION OVERWRITE fn::contacts_cards_project($rows: array) -> array {
    -- Un seul SELECT pour la page : une fonction ou une fermeture par ligne coûte cinq fois plus
    RETURN (SELECT id, name, uid, kind, display_name, organization, emails, seq, size, created_at, updated_at AS modified_at FROM $rows);
} COMMENT "Interne : fiches de contacts rendues à l'appelant, dans l'ordre de $rows";

DEFINE FUNCTION OVERWRITE fn::contacts_cards_light($rows: array) -> array {
    RETURN (SELECT id, book, uid, kind, display_name, given, surname, organization, emails, members, card_created AS created, card_updated AS updated, size, clear_bytes, seq FROM $rows);
} COMMENT "Interne : ce qui se lit en clair de fiches ($rows), pour les filtrer et les trier";

DEFINE FUNCTION OVERWRITE fn::contacts_card_get_many($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        book: { checks: [|$v: any| fn::validation_path_segment($v, 255)], required: true },
        -- Noms gardés tels quels : une espace en tête fait un autre contact
        names: { checks: [|$v: any| fn::validation_array_length($v, 1, 1000), |$v: any| object::extend(fn::validation_array_of_strings($v, true, NONE, 255), { value: $v })], required: true },
        content: { checks: [|$v: any| fn::validation_boolean($v)], default: false },
        max_bytes: { checks: [|$v: any| fn::validation_integer($v, 0, NONE)] },
        person: { checks: [|$v: any| fn::contacts_person_check($v)] },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::error_result("CONTACTS_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field }); };
    LET $p = $report.value;
    LET $person = fn::contacts_person({ person: $p.person });
    IF $person == NONE { RETURN fn::error_result("CONTACTS_PERMISSION_DENIED", $p.language, {}); };
    LET $found = fn::contacts_resolve($person, $p.book);
    IF $found == NONE { RETURN fn::error_result("CONTACTS_NOT_FOUND", $p.language, {}); };
    LET $home = $found.book.id;
    -- Un contact introuvable garde sa place, avec son seul nom
    LET $rows = fn::contacts_cards_project($p.names.map(|$name| (SELECT * FROM ONLY contacts_card WHERE book = $home AND name = $name LIMIT 1) ?? { name: $name }));
    IF !$p.content { RETURN fn::result_ok({ epoch: $found.book.epoch, level: $found.level, items: (SELECT name, IF id != NONE { $this } AS card FROM $rows) }); };
    -- Tailles relues avec les textes : au-delà de max_bytes, le contact suivant est rendu sans le sien et clôt la réponse
    LET $kept = IF $p.max_bytes != NONE {
        array::fold($rows, { count: 0, bytes: 0 }, |$acc, $one| {
            LET $bytes = $acc.bytes + ($one.size ?? 0);
            RETURN IF $bytes > $p.max_bytes { { count: $acc.count, bytes: $bytes } } ELSE { { count: $acc.count + 1, bytes: $bytes } };
        }).count
    } ELSE { array::len($rows) };
    LET $read = (SELECT name, IF id != NONE { $this } AS card, IF id != NONE { type::record("contacts_body", record::id(id)).{ content, sealed_key } } AS body FROM array::slice($rows, 0, $kept));
    LET $items = array::concat(
        (SELECT name, card, body.content AS content, body.sealed_key AS sealed_key FROM $read),
        (SELECT name, $this AS card, true AS too_long FROM array::slice($rows, $kept, $kept + 1))
    );
    RETURN fn::result_ok({ epoch: $found.book.epoch, level: $found.level, items: $items });
} COMMENT "Lit des contacts par leur nom ({ book, names (1 à 1 000), content (texte chiffré et clé scellée compris), max_bytes (octets de texte en tout) }) : { epoch, level, items : { name, card (absent : introuvable), content, sealed_key, too_long } }, dans l'ordre demandé ; le premier texte qui dépasserait max_bytes n'est pas lu (too_long) et clôt la réponse. Une égalité par nom : IN parcourrait tout le carnet. Droit : lire le carnet, ou session système au nom de person ({ identity, tenant })";

DEFINE FUNCTION OVERWRITE fn::contacts_card_list($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        book: { checks: [|$v: any| fn::validation_path_segment($v, 255)], required: true },
        after: { checks: [|$v: any| fn::validation_path_segment($v, 255)] },
        limit: { checks: [|$v: any| fn::validation_integer($v, 1, 1000)], default: 1000 },
        person: { checks: [|$v: any| fn::contacts_person_check($v)] },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::error_result("CONTACTS_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field }); };
    LET $p = $report.value;
    LET $person = fn::contacts_person({ person: $p.person });
    IF $person == NONE { RETURN fn::error_result("CONTACTS_PERMISSION_DENIED", $p.language, {}); };
    LET $found = fn::contacts_resolve($person, $p.book);
    IF $found == NONE { RETURN fn::error_result("CONTACTS_NOT_FOUND", $p.language, {}); };
    LET $id = $found.book.id;
    LET $previous_name = $p.after ?? "";
    LET $room = $p.limit + 1;
    -- L'index rend les noms dans l'ordre ; avec ORDER BY, LIMIT ne bornerait pas la lecture
    LET $rows = (SELECT * FROM contacts_card WITH INDEX contacts_card_name WHERE book = $id AND name > $previous_name LIMIT $room);
    RETURN fn::result_ok({ epoch: $found.book.epoch, level: $found.level, items: fn::contacts_cards_project(array::slice($rows, 0, $p.limit)), more: array::len($rows) > $p.limit });
} COMMENT "Contacts d'un carnet, triés par nom ({ book, after (dernier nom reçu), limit }) : { epoch, level, items, more }. Droit : lire le carnet, ou session système au nom de person ({ identity, tenant })";

DEFINE FUNCTION OVERWRITE fn::contacts_changes($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        book: { checks: [|$v: any| fn::validation_path_segment($v, 255)], required: true },
        epoch: { checks: [|$v: any| fn::validation_required_string($v, 1, 64)] },
        since: { checks: [|$v: any| fn::validation_integer($v, 0, 9007199254740991)], default: 0 },
        until: { checks: [|$v: any| fn::validation_integer($v, 0, 9007199254740991)] },
        initial: { checks: [|$v: any| fn::validation_boolean($v)], default: false },
        limit: { checks: [|$v: any| fn::validation_integer($v, 1, 1000)], default: 1000 },
        person: { checks: [|$v: any| fn::contacts_person_check($v)] },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::error_result("CONTACTS_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field }); };
    LET $p = $report.value;
    LET $person = fn::contacts_person({ person: $p.person });
    IF $person == NONE { RETURN fn::error_result("CONTACTS_PERMISSION_DENIED", $p.language, {}); };
    LET $found = fn::contacts_resolve($person, $p.book);
    IF $found == NONE { RETURN fn::error_result("CONTACTS_NOT_FOUND", $p.language, {}); };
    LET $book = $found.book;
    LET $until = $p.until ?? $book.seq;
    IF ($p.epoch IS NOT NONE AND $p.epoch != $book.epoch) OR (!$p.initial AND ($p.epoch IS NONE OR $p.since < $book.floor)) OR $p.since > $until OR $until > $book.seq {
        RETURN fn::error_result("CONTACTS_SYNC_TOKEN_EXPIRED", $p.language, {});
    };
    LET $id = $book.id;
    LET $since = $p.since;
    LET $room = $p.limit + 1;
    -- L'index rend les numéros dans l'ordre ; avec ORDER BY, LIMIT ne bornerait pas la lecture
    LET $present = (SELECT * FROM contacts_card WITH INDEX contacts_card_seq WHERE book = $id AND seq > $since AND seq <= $until LIMIT $room);
    LET $gone = IF $p.initial { [] } ELSE { (SELECT name, seq FROM contacts_tombstone WITH INDEX contacts_tombstone_seq WHERE book = $id AND seq > $since AND seq <= $until AND name IS NOT NONE LIMIT $room) };
    LET $all = array::concat((SELECT name, seq, $this AS card FROM fn::contacts_cards_project($present)), $gone);
    LET $sorted = (SELECT * FROM $all ORDER BY seq);
    -- Un renommage laisse deux lignes au même numéro : la page ne les sépare pas
    LET $cut = IF array::len($sorted) <= $p.limit { NONE } ELSE IF $sorted[$p.limit - 1].seq = $sorted[$p.limit].seq { $p.limit + 1 } ELSE { $p.limit };
    LET $page = IF $cut IS NONE { $sorted } ELSE { array::slice($sorted, 0, $cut) };
    LET $more = array::len($sorted) > array::len($page);
    RETURN fn::result_ok({ epoch: $book.epoch, level: $found.level, seq: IF $more { array::last($page).seq } ELSE { $until }, until: $until, more: $more, changes: $page });
} COMMENT "Changements d'un carnet depuis un numéro ({ book, epoch, since, until (borne haute de la première page, à redonner aux suivantes), initial (première synchronisation : présents seulement), limit }) : { epoch, level, seq (numéro atteint : le prochain since), until, more, changes : { name, seq, card (absent : supprimé) } }, triés par numéro. CONTACTS_SYNC_TOKEN_EXPIRED : autre époque, suppressions oubliées ou numéro inconnu. Droit : lire le carnet, ou session système au nom de person ({ identity, tenant })";
