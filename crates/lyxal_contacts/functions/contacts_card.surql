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
        size: $p.size, display_name: $p.display_name, organization: $p.organization, emails: $p.emails, members: $p.members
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
} COMMENT "Interne : écrit la fiche et le texte d'un contact ($book, $previous : la fiche remplacée ou NONE, $p : { card, name, uid, kind, display_name, organization, emails, members, size, content, sealed_key }) : { seq }, ou { code, details }";

DEFINE FUNCTION OVERWRITE fn::contacts_card_put($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        book: { checks: [|$v: any| fn::validation_path_segment($v, 255)], required: true },
        name: { checks: [|$v: any| fn::validation_path_segment($v, 255)], required: true },
        card: { checks: [|$v: any| fn::validation_record($v, "contacts_card")], required: true },
        uid: { checks: [|$v: any| fn::validation_required_string($v, 1, 1024)], required: true },
        kind: { checks: [|$v: any| fn::validation_enum($v, ["individual", "group"], true)], required: true },
        display_name: { checks: [|$v: any| fn::validation_max_length($v, 255)], required: true },
        organization: { checks: [|$v: any| fn::validation_max_length($v, 255)] },
        emails: { checks: [|$v: any| fn::validation_array_of_strings($v, true, NONE, 320), |$v: any| fn::validation_array_length($v, 0, 50)], default: [] },
        members: { checks: [|$v: any| fn::validation_array_length($v, 0, 5000), |$v: any| object::extend(fn::validation_array_of_strings($v, true, NONE, 1024), { value: $v })], default: [] },
        size: { checks: [|$v: any| fn::validation_integer($v, 1, 1073741824)], required: true },
        content: { checks: [|$v: any| fn::validation_bytes($v, 1, 1114112)], required: true },
        sealed_key: { checks: [|$v: any| fn::validation_required_string($v, 8, 1024), |$v: any| fn::validation_starts_with($v, ["enc:v2:"], true, false)], required: true },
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
    LET $book = $found.book;
    LET $home = $book.id;
    LET $name = $p.name;
    LET $uid = $p.uid;
    LET $previous = (SELECT * FROM ONLY contacts_card WHERE book = $home AND name = $name LIMIT 1);
    -- La clé du texte est liée au contact : l'identifiant annoncé est celui de la fiche, ou un nouveau
    IF (IF $previous == NONE { record::exists($p.card) } ELSE { $previous.id != $p.card }) { RETURN fn::error_result("CONTACTS_CHANGED", $p.language, {}); };
    LET $holder = IF $previous == NONE { (SELECT VALUE name FROM ONLY contacts_card WHERE book = $home AND uid = $uid LIMIT 1) }
        ELSE IF $previous.uid != $p.uid { $previous.name } ELSE { NONE };
    IF $holder IS NOT NONE { RETURN fn::error_result("CONTACTS_UID_CONFLICT", $p.language, { name: $holder }); };
    LET $stored = fn::contacts_card_store($book, $previous, $p);
    IF $stored.code IS NOT NONE { RETURN fn::error_result($stored.code, $p.language, $stored.details); };
    RETURN fn::result_ok({ created: $previous == NONE, epoch: $book.epoch, seq: $stored.seq });
} COMMENT "Écrit un contact ({ book, name, card (identifiant lié à la clé du texte : celui de la fiche, ou un nouveau), uid, kind (individual, group), display_name, organization, emails (50 au plus), members (UID des membres d'un groupe, 5 000 au plus), size (avant chiffrement), content (texte chiffré), sealed_key, expected }) : { created, epoch, seq } (ETag). CONTACTS_CHANGED si un état attendu ne vaut plus ; CONTACTS_UID_CONFLICT ({ name } : le contact qui porte l'UID, ou le contact remplacé s'il en porte un autre, RFC 6352 §6.3.2.1) ; CONTACTS_CARD_TOO_LARGE, CONTACTS_CARD_LIMIT, CONTACTS_QUOTA_EXCEEDED. Droit : écrire dans le carnet";

DEFINE FUNCTION OVERWRITE fn::contacts_card_delete($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        book: { checks: [|$v: any| fn::validation_path_segment($v, 255)], required: true },
        name: { checks: [|$v: any| fn::validation_path_segment($v, 255)], required: true },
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
    LET $home = $found.book.id;
    LET $name = $p.name;
    LET $card = (SELECT VALUE id FROM ONLY contacts_card WHERE book = $home AND name = $name LIMIT 1);
    IF $card IS NONE { RETURN fn::error_result("CONTACTS_CARD_NOT_FOUND", $p.language, {}); };
    LET $removed = (DELETE ONLY $card RETURN BEFORE);
    IF $removed == NONE { RETURN fn::error_result("CONTACTS_WRITE_FORBIDDEN", $p.language, { table: "contacts_card" }); };
    RETURN fn::result_ok({ card: $card });
} COMMENT "Supprime un contact et son texte ({ book, name, expected }) ; une pierre tombale en garde le nom pour la synchronisation. Droit : écrire dans le carnet";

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
    IF $holder != NONE AND $holder.id != $card.id AND $holder.id != $target { RETURN fn::error_result("CONTACTS_UID_CONFLICT", $p.language, { name: $holder.name }); };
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
