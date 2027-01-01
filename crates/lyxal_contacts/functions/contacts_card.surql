-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- FONCTIONS : écritures de contacts
-- MODULE    : lyxal_contacts
-- ============================================================================
-- Tout tient dans la transaction de l'appel : états relus, droit, règles (fn::contacts_card_refusal),
-- fiche, texte, numéro, compteurs et pierre tombale (gardes). Deux écritures simultanées d'un carnet se
-- heurtent sur sa ligne : l'une est rejouée par l'appelant, donc rejugée.
-- Les clés d'une recherche par index sont mises dans des variables simples : SurrealDB 3.3.4 parcourt
-- tout le carnet quand elles sont lues dans un objet qui porte des octets (0,4 s pour 10 000 contacts).

DEFINE FUNCTION OVERWRITE fn::contacts_card_store($book: object, $previous: any, $p: object) -> object {
    LET $next = {
        tenant: $book.tenant, book: $book.id, name: $p.name, uid: $p.uid, kind: $p.kind, seq: $book.seq + 1,
        size: $p.size, display_name: $p.display_name, given: $p.given, surname: $p.surname, card_created: $p.card_created, card_updated: $p.card_updated,
        organization: $p.organization, emails: $p.emails, members: $p.members, alone: IF $p.unique_uid { true } ELSE { NONE },
        create_seq: IF $previous == NONE OR $previous.book != $book.id { $book.seq + 1 } ELSE { $previous.create_seq }
    };
    LET $refusal = fn::contacts_card_refusal($previous, $next);
    IF $refusal IS NOT NONE { RETURN { code: $refusal, details: {} }; };
    LET $body = type::record("contacts_body", record::id($p.card));
    LET $content = { tenant: $book.tenant, card: $p.card, book: $book.id, content: $p.content, sealed_key: $p.sealed_key };
    LET $saved = IF $previous == NONE { (CREATE ONLY $p.card CONTENT $next) } ELSE { (UPDATE ONLY $p.card MERGE $next) };
    IF $saved == NONE { RETURN { code: "CONTACTS_WRITE_FORBIDDEN", details: { table: "contacts_card" } }; };
    LET $stored = IF $previous == NONE { (CREATE ONLY $body CONTENT $content) } ELSE { (UPDATE ONLY $body MERGE $content) };
    IF $stored == NONE { THROW "CONTACTS_WRITE_FORBIDDEN"; };
    RETURN { seq: $saved.seq };
} COMMENT "Interne : écrit la fiche et le texte d'un contact ($book : son carnet, nouveau ou non, $previous : la fiche remplacée ou NONE, $p : { card, name, uid, kind, display_name, given, surname, card_created, card_updated, organization, emails, members, unique_uid, size, content, sealed_key }) : { seq }, ou { code, details }";

DEFINE FUNCTION OVERWRITE fn::contacts_uid_holder($person: object, $owner: option<record<auth_identity>>, $uid: string, $card: record<contacts_card>) -> option<record<contacts_card>> {
    LET $tenant = $person.tenant;
    LET $books = (SELECT VALUE id FROM contacts_book WHERE owner = $owner AND state = "active" AND tenant = $tenant);
    -- Seulement les carnets que la personne lit : elle n'apprend rien des autres
    RETURN fn::contacts_readable($person, $books).map(|$book| {
        LET $home = $book.id;
        RETURN (SELECT VALUE id FROM ONLY contacts_card WHERE book = $home AND uid = $uid LIMIT 1);
    }).find(|$one| $one IS NOT NONE AND $one != $card);
} COMMENT "Interne : fiche autre que $card qui porte cet UID dans un des carnets de $owner que la personne ($person) lit, ou NONE";

DEFINE FUNCTION OVERWRITE fn::contacts_reached($books: array) -> array {
    RETURN (SELECT id, epoch, seq FROM array::distinct($books));
} COMMENT "Interne : numéro atteint par ces carnets ($books) à cet instant de la transaction";

DEFINE FUNCTION OVERWRITE fn::contacts_card_put($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        book: { checks: [|$v: any| fn::contacts_place_check($v)], required: true },
        name: { checks: [|$v: any| fn::validation_path_segment($v, 255)], required: true },
        card: { checks: [|$v: any| fn::validation_record($v, "contacts_card")], required: true },
        uid: { checks: [|$v: any| fn::validation_required_string($v, 1, 1024)], required: true },
        kind: { checks: [|$v: any| fn::validation_enum($v, ["individual", "group", "org", "location", "device", "application"], true)], required: true },
        display_name: { checks: [|$v: any| fn::validation_max_length($v, 255)], required: true },
        given: { checks: [|$v: any| fn::validation_max_length($v, 255)] },
        surname: { checks: [|$v: any| fn::validation_max_length($v, 255)] },
        card_created: { checks: [|$v: any| fn::validation_datetime($v, NONE, NONE)] },
        card_updated: { checks: [|$v: any| fn::validation_datetime($v, NONE, NONE)] },
        organization: { checks: [|$v: any| fn::validation_max_length($v, 255)] },
        emails: { checks: [|$v: any| fn::validation_array_of_strings($v, true, NONE, 320), |$v: any| fn::validation_array_length($v, 0, 50)], default: [] },
        members: { checks: [|$v: any| fn::validation_array_length($v, 0, 5000), |$v: any| object::extend(fn::validation_array_of_strings($v, true, NONE, 1024), { value: $v })], default: [] },
        size: { checks: [|$v: any| fn::validation_integer($v, 1, 1073741824)], required: true },
        content: { checks: [|$v: any| fn::validation_bytes($v, 1, 1114112)], required: true },
        sealed_key: { checks: [|$v: any| fn::validation_required_string($v, 8, 1024), |$v: any| fn::validation_starts_with($v, ["enc:v2:"], true, false)], required: true },
        to_book: { checks: [|$v: any| fn::contacts_place_check($v)] },
        unique_uid: { checks: [|$v: any| fn::validation_boolean($v)], default: false },
        expected: { checks: [|$v: any| fn::validation_array_objects($v, false), |$v: any| fn::validation_array_length($v, 0, 128)], default: [] },
        account: { checks: [|$v: any| fn::contacts_account_check($v)] },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::error_result("CONTACTS_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field }); };
    LET $p = $report.value;
    LET $person = fn::contacts_person({});
    IF $person == NONE { RETURN fn::error_result("CONTACTS_PERMISSION_DENIED", $p.language, {}); };
    IF !fn::contacts_cards_hold($person, $p.account) { RETURN fn::error_result("CONTACTS_STATE_CHANGED", $p.language, {}); };
    IF !fn::contacts_expected_holds($person, $p.expected) { RETURN fn::error_result("CONTACTS_CHANGED", $p.language, {}); };
    LET $found = fn::contacts_resolve($person, $p.book);
    IF $found == NONE OR ($p.account IS NOT NONE AND $found.book.owner != $p.account.owner) { RETURN fn::error_result("CONTACTS_NOT_FOUND", $p.language, {}); };
    IF !fn::contacts_level_allows($found.level, "write") { RETURN fn::error_result("CONTACTS_ACCESS_DENIED", $p.language, {}); };
    LET $to = IF $p.to_book IS NONE OR $p.to_book = $p.book { $found } ELSE { fn::contacts_resolve($person, $p.to_book) };
    IF $to == NONE { RETURN fn::error_result("CONTACTS_NOT_FOUND", $p.language, { field: "to_book" }); };
    IF !fn::contacts_level_allows($to.level, "write") { RETURN fn::error_result("CONTACTS_ACCESS_DENIED", $p.language, { field: "to_book" }); };
    LET $book = $to.book;
    LET $home = $found.book.id;
    LET $away = $book.id;
    LET $moves = $home != $away;
    LET $name = $p.name;
    LET $uid = $p.uid;
    LET $previous = (SELECT * FROM ONLY contacts_card WHERE book = $home AND name = $name LIMIT 1);
    -- La clé du texte est liée au contact : l'identifiant annoncé est celui de la fiche, ou un nouveau
    IF (IF $previous == NONE { record::exists($p.card) } ELSE { $previous.id != $p.card }) { RETURN fn::error_result("CONTACTS_CHANGED", $p.language, {}); };
    IF $moves AND $previous == NONE { RETURN fn::error_result("CONTACTS_CARD_NOT_FOUND", $p.language, {}); };
    -- Seulement à l'arrivée chez ce propriétaire : un double déjà là n'empêche pas de modifier la fiche
    IF $p.unique_uid AND ($previous == NONE OR $found.book.owner != $book.owner) {
        LET $twin = fn::contacts_uid_holder($person, $book.owner, $uid, $p.card);
        IF $twin IS NOT NONE { RETURN fn::error_result("CONTACTS_UID_EXISTS", $p.language, { card: <string> $twin }); };
    };
    LET $holder = IF $previous != NONE AND $previous.uid != $p.uid { $previous }
        ELSE IF $previous == NONE OR $moves { (SELECT id, name FROM ONLY contacts_card WHERE book = $away AND uid = $uid LIMIT 1) } ELSE { NONE };
    IF $holder != NONE { RETURN fn::error_result("CONTACTS_UID_CONFLICT", $p.language, { name: $holder.name, card: <string> $holder.id }); };
    -- Nom pris dans le carnet d'arrivée : celui de l'identifiant, l'appelant n'en a pas à choisir
    LET $names = IF $moves { [$name, string::concat(record::id($p.card), ".vcf")].filter(|$one| (SELECT VALUE id FROM ONLY contacts_card WHERE book = $away AND name = $one LIMIT 1) IS NONE) } ELSE { [$name] };
    IF array::is_empty($names) { RETURN fn::error_result("CONTACTS_NAME_EXISTS", $p.language, {}); };
    LET $stored = fn::contacts_card_store($book, $previous, object::extend($p, { name: $names[0] }));
    IF $stored.code IS NOT NONE { RETURN fn::error_result($stored.code, $p.language, $stored.details); };
    RETURN fn::result_ok({ created: $previous == NONE, epoch: $book.epoch, seq: $stored.seq, books: fn::contacts_reached([$away, $home]) });
} COMMENT "Écrit un contact ({ book (adresse ou identifiant), name, card (identifiant lié à la clé du texte : celui de la fiche, ou un nouveau), uid, kind (six sortes de la RFC 9553), display_name, given, surname, card_created, card_updated, organization, emails (50 au plus), members (UID des membres d'un groupe, 5 000 au plus), size (avant chiffrement), content (texte chiffré), sealed_key, to_book (la déplace aussi dans ce carnet, sous le même nom, ou celui de son identifiant s'il y est pris), unique_uid (à la création ou en changeant de propriétaire : un seul UID dans les carnets de ce propriétaire que la personne lit), expected, account (fn::contacts_account_check) }) : { created, epoch, seq (ETag, du carnet d'arrivée), books : [{ id, epoch, seq }] (carnets touchés, chacun avancé d'un numéro) }. CONTACTS_STATE_CHANGED si le compte n'est plus dans l'état exigé. CONTACTS_CHANGED si un état attendu ne vaut plus ; CONTACTS_UID_CONFLICT ({ name, card } : le contact qui porte l'UID, ou le contact remplacé s'il en porte un autre, RFC 6352 §6.3.2.1) ; CONTACTS_UID_EXISTS ({ card }) avec unique_uid ; CONTACTS_CARD_TOO_LARGE, CONTACTS_CARD_LIMIT, CONTACTS_QUOTA_EXCEEDED. Droit : écrire dans le carnet, et dans to_book";

DEFINE FUNCTION OVERWRITE fn::contacts_card_delete($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        book: { checks: [|$v: any| fn::contacts_place_check($v)], required: true },
        name: { checks: [|$v: any| fn::validation_path_segment($v, 255)], required: true },
        expected: { checks: [|$v: any| fn::validation_array_objects($v, false), |$v: any| fn::validation_array_length($v, 0, 128)], default: [] },
        account: { checks: [|$v: any| fn::contacts_account_check($v)] },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::error_result("CONTACTS_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field }); };
    LET $p = $report.value;
    LET $person = fn::contacts_person({});
    IF $person == NONE { RETURN fn::error_result("CONTACTS_PERMISSION_DENIED", $p.language, {}); };
    IF !fn::contacts_cards_hold($person, $p.account) { RETURN fn::error_result("CONTACTS_STATE_CHANGED", $p.language, {}); };
    IF !fn::contacts_expected_holds($person, $p.expected) { RETURN fn::error_result("CONTACTS_CHANGED", $p.language, {}); };
    LET $found = fn::contacts_resolve($person, $p.book);
    IF $found == NONE OR ($p.account IS NOT NONE AND $found.book.owner != $p.account.owner) { RETURN fn::error_result("CONTACTS_NOT_FOUND", $p.language, {}); };
    IF !fn::contacts_level_allows($found.level, "write") { RETURN fn::error_result("CONTACTS_ACCESS_DENIED", $p.language, {}); };
    LET $home = $found.book.id;
    LET $name = $p.name;
    LET $card = (SELECT VALUE id FROM ONLY contacts_card WHERE book = $home AND name = $name LIMIT 1);
    IF $card IS NONE { RETURN fn::error_result("CONTACTS_CARD_NOT_FOUND", $p.language, {}); };
    LET $removed = (DELETE ONLY $card RETURN BEFORE);
    IF $removed == NONE { RETURN fn::error_result("CONTACTS_WRITE_FORBIDDEN", $p.language, { table: "contacts_card" }); };
    RETURN fn::result_ok({ card: $card, books: fn::contacts_reached([$home]) });
} COMMENT "Supprime un contact et son texte ({ book (adresse ou identifiant), name, expected, account }) : { card, books } (fn::contacts_card_put) ; une pierre tombale en garde le nom pour la synchronisation. Droit : écrire dans le carnet";

DEFINE FUNCTION OVERWRITE fn::contacts_card_move($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        book: { checks: [|$v: any| fn::validation_path_segment($v, 255)], required: true },
        name: { checks: [|$v: any| fn::validation_path_segment($v, 255)], required: true },
        to_book: { checks: [|$v: any| fn::validation_path_segment($v, 255)], required: true },
        to_name: { checks: [|$v: any| fn::validation_path_segment($v, 255)], required: true },
        overwrite: { checks: [|$v: any| fn::validation_boolean($v)], default: false },
        expected: { checks: [|$v: any| fn::validation_array_objects($v, false), |$v: any| fn::validation_array_length($v, 0, 128)], default: [] },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::error_result("CONTACTS_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field }); };
    LET $p = $report.value;
    LET $person = fn::contacts_person({});
    IF $person == NONE { RETURN fn::error_result("CONTACTS_PERMISSION_DENIED", $p.language, {}); };
    IF !fn::contacts_expected_holds($person, $p.expected) { RETURN fn::error_result("CONTACTS_CHANGED", $p.language, {}); };
    LET $found = fn::contacts_resolve($person, $p.book);
    IF $found == NONE { RETURN fn::error_result("CONTACTS_NOT_FOUND", $p.language, {}); };
    IF !fn::contacts_level_allows($found.level, "write") { RETURN fn::error_result("CONTACTS_ACCESS_DENIED", $p.language, {}); };
    LET $to = IF $p.to_book = $p.book { $found } ELSE { fn::contacts_resolve($person, $p.to_book) };
    IF $to == NONE { RETURN fn::error_result("CONTACTS_NOT_FOUND", $p.language, { field: "to_book" }); };
    IF !fn::contacts_level_allows($to.level, "write") { RETURN fn::error_result("CONTACTS_ACCESS_DENIED", $p.language, { field: "to_book" }); };
    IF $p.to_book = $p.book AND $p.to_name = $p.name { RETURN fn::error_result("CONTACTS_INVALID_PARAMETERS", $p.language, { fields: { to_name: ["same"] } }); };
    LET $home = $found.book.id;
    LET $away = $to.book.id;
    LET $name = $p.name;
    LET $to_name = $p.to_name;
    LET $card = (SELECT * FROM ONLY contacts_card WHERE book = $home AND name = $name LIMIT 1);
    IF $card == NONE { RETURN fn::error_result("CONTACTS_CARD_NOT_FOUND", $p.language, {}); };
    LET $target = (SELECT VALUE id FROM ONLY contacts_card WHERE book = $away AND name = $to_name LIMIT 1);
    IF $target IS NOT NONE AND !$p.overwrite { RETURN fn::error_result("CONTACTS_NAME_EXISTS", $p.language, {}); };
    LET $uid = $card.uid;
    LET $holder = (SELECT id, name FROM ONLY contacts_card WHERE book = $away AND uid = $uid LIMIT 1);
    IF $holder != NONE AND $holder.id != $card.id AND $holder.id != $target { RETURN fn::error_result("CONTACTS_UID_CONFLICT", $p.language, { name: $holder.name, card: <string> $holder.id }); };
    LET $draft = object::extend($card, { book: $to.book.id, name: $p.to_name });
    LET $count = $to.book.seq + IF $target IS NONE { 1 } ELSE { 2 };
    -- Règles jugées avant d'effacer la destination : rien n'est écrit en cas de refus
    LET $refusal = IF $target IS NOT NONE { NONE } ELSE { fn::contacts_card_refusal($card, object::extend($draft, { seq: $to.book.seq + 1 })) };
    IF $refusal IS NOT NONE { RETURN fn::error_result($refusal, $p.language, {}); };
    IF $target IS NOT NONE { DELETE $target; };
    LET $moved = (UPDATE ONLY $card.id SET book = $to.book.id, name = $p.to_name, seq = $count, create_seq = IF $home = $away { $card.create_seq } ELSE { $count });
    IF $moved == NONE { THROW "CONTACTS_WRITE_FORBIDDEN"; };
    UPDATE type::record("contacts_body", record::id($card.id)) SET book = $to.book.id;
    RETURN fn::result_ok({ created: $target IS NONE, epoch: $to.book.epoch, seq: $moved.seq });
} COMMENT "Déplace ou renomme un contact ({ book, name, to_book, to_name, overwrite, expected }), sans toucher à son texte : { created, epoch, seq }. Une pierre tombale reste à l'ancienne adresse. CONTACTS_NAME_EXISTS sans overwrite, CONTACTS_UID_CONFLICT, et les refus d'une écriture. Droit : écrire dans les deux carnets";
