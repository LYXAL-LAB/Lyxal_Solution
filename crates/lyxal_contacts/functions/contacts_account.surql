-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- FONCTIONS : comptes d'une personne, changements d'un compte, lecture par identifiant (JMAP)
-- MODULE    : lyxal_contacts
-- ============================================================================
-- Un compte par propriétaire. L'état d'un client est, par carnet, le numéro reçu ; une suppression se
-- dit par l'identifiant, d'où card et create_seq des pierres tombales. La session système ignore les
-- permissions : chaque lecture part des carnets que fn::contacts_readable a laissés passer.
-- Les identifiants sont des records, pas des textes : 50 carnets se contrôlent en 1 ms au lieu de 25.

DEFINE FUNCTION OVERWRITE fn::contacts_readable($person: object, $ids: array) -> array {
    LET $tenant = $person.tenant;
    LET $identity = $person.identity;
    LET $books = (SELECT id, owner, epoch, seq, floor, card_count FROM $ids WHERE state = "active" AND tenant = $tenant);
    -- Partages lus une fois pour tous les carnets
    LET $shares = IF $books.all(|$book| $book.owner = $identity) { [] } ELSE {
        LET $grantees = fn::contacts_grantees($person);
        (SELECT out, level FROM contacts_access WHERE in IN $grantees AND tenant = $tenant)
    };
    RETURN $books.map(|$book| object::extend($book, {
        level: IF $book.owner = $identity { "owner" } ELSE { fn::contacts_best_level($shares.filter(|$share| $share.out = $book.id).level) }
    })).filter(|$book| fn::contacts_level_allows($book.level, "read"));
} COMMENT "Interne : parmi ces carnets ($ids), ceux que la personne ($person : { identity, tenant }) lit, masqués compris : { id, owner, epoch, seq, floor, card_count, level }";

DEFINE FUNCTION OVERWRITE fn::contacts_account_books($person: object) -> array {
    LET $identity = $person.identity;
    LET $tenant = $person.tenant;
    LET $mine = (SELECT book.* AS book, $this AS view, "owner" AS level, name FROM contacts_view WHERE identity = $identity AND tenant = $tenant)
        .filter(|$one| $one.book.owner = $identity AND $one.book.state = "active");
    -- Le dernier choisi, sinon le premier créé
    LET $chosen = (SELECT book.id AS id, book.created_at AS created_at, view.default_at AS default_at FROM $mine ORDER BY default_at DESC, created_at, id LIMIT 1)[0].id;
    RETURN (SELECT book.owner AS owner, book.created_at AS created_at, {
        id: book.id, book: view.key, name: view.name ?? name, sort_order: view.sort_order ?? 0, subscribed: !(view.hidden ?? false), default: book.id = $chosen,
        level: level, epoch: book.epoch, seq: book.seq, floor: book.floor, card_count: book.card_count,
        -- Jusqu'à 16 Kio par carnet : lue à la demande (fn::contacts_account_details)
        details: string::slice(crypto::blake3(<string> [view.description]), 0, 16)
    } AS book FROM array::concat($mine, fn::contacts_shared($person)) ORDER BY created_at);
} COMMENT "Interne : carnets que la personne ($person) lit, masqués et jamais ouverts compris, par date de création : [{ owner, created_at, book (fn::contacts_account_list) }]";

DEFINE FUNCTION OVERWRITE fn::contacts_account_check($v: any) -> object {
    RETURN fn::validation_fields_execute($v, {
        owner: { checks: [|$x: any| fn::validation_record($x, "auth_identity")] },
        cards: { checks: [|$x: any| fn::validation_array_length($x, 0, 1000), |$x: any| fn::validation_array_objects($x, false)] },
        books: { checks: [|$x: any| fn::validation_array_length($x, 0, 1000), |$x: any| fn::validation_array_objects($x, false)] }
    }, "reject");
} COMMENT "Interne : contrôle du paramètre account des écritures JMAP ({ owner (absent : propriétaire supprimé), cards ([{ id, epoch, seq }] : état exigé des fiches, tous les carnets du compte), books ([{ id, name, details, sort_order, subscribed, default, level }] : état exigé des carnets) })";

DEFINE FUNCTION OVERWRITE fn::contacts_cards_hold($person: object, $account: any) -> bool {
    IF $account.cards IS NONE { RETURN true; };
    LET $owner = $account.owner;
    LET $tenant = $person.tenant;
    LET $ids = (SELECT VALUE id FROM contacts_book WHERE owner = $owner AND state = "active" AND tenant = $tenant);
    RETURN (SELECT id, epoch, seq FROM fn::contacts_readable($person, $ids) ORDER BY id) == (SELECT id, epoch, seq FROM $account.cards ORDER BY id);
} COMMENT "Interne : vrai si les fiches du compte ($account : fn::contacts_account_check) sont encore dans l'état exigé, dans la transaction de l'écriture ; sans état exigé, toujours";

DEFINE FUNCTION OVERWRITE fn::contacts_account_state($person: object, $account: any) -> option<array> {
    RETURN IF $account IS NONE { NONE } ELSE { fn::contacts_account_books($person).filter(|$one| $one.owner = $account.owner).book };
} COMMENT "Interne : carnets du compte ($account) que la personne voit à cet instant de la transaction ; NONE sans compte";

DEFINE FUNCTION OVERWRITE fn::contacts_books_hold($now: option<array>, $account: any) -> bool {
    RETURN $account.books IS NONE
        OR (SELECT id, name, details, sort_order, subscribed, default, level FROM $now ORDER BY id) == (SELECT id, name, details, sort_order, subscribed, default, level FROM $account.books ORDER BY id);
} COMMENT "Interne : vrai si les carnets ($now : fn::contacts_account_state) sont encore dans l'état exigé par $account ; sans état exigé, toujours";

DEFINE FUNCTION OVERWRITE fn::contacts_with_state($person: object, $account: any, $held: option<array>, $result: object) -> object {
    RETURN IF $account IS NONE { $result } ELSE { object::extend($result, { account: { before: $held, after: fn::contacts_account_state($person, $account) } }) };
} COMMENT "Interne : résultat d'une écriture de carnet, avec les carnets du compte avant ($held) et après elle quand un compte est nommé";

DEFINE FUNCTION OVERWRITE fn::contacts_account_list($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        person: { checks: [|$v: any| fn::contacts_person_check($v)] },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::error_result("CONTACTS_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field }); };
    LET $p = $report.value;
    LET $person = fn::contacts_person({ person: $p.person });
    IF $person == NONE { RETURN fn::error_result("CONTACTS_PERMISSION_DENIED", $p.language, {}); };
    LET $identity = $person.identity;
    LET $tenant = $person.tenant;
    LET $books = fn::contacts_account_books($person);
    LET $owners = array::distinct(array::concat([$identity], $books.owner));
    -- Noms lus par la session système seule
    LET $answers = IF $p.person IS NONE { [] } ELSE {
        array::clump($owners.filter(|$owner| $owner IS NOT NONE), 200).map(|$some| fn::auth_member_names({ organization: <string> $tenant, identities: $some }))
    };
    IF $answers.any(|$one| !$one.ok) { RETURN fn::error_result("CONTACTS_NAMES_UNAVAILABLE", $p.language, {}); };
    LET $names = array::flatten($answers.data);
    RETURN fn::result_ok($owners.map(|$owner| {
        owner: $owner, name: $names.find(|$one| $one.identity = $owner).name, books: $books.filter(|$one| $one.owner = $owner).book
    }));
} COMMENT "Comptes d'une personne, un par propriétaire de carnets qu'elle lit, le sien d'abord, même vide ({}) : [{ owner (NONE : propriétaire supprimé), name (nom affiché, session système seulement ; vide ou absent sans nom), books : [{ id, book (son adresse ; absente s'il n'a jamais été ouvert), name, sort_order, subscribed (faux : ôté de chez soi), default (fn::contacts_book_default_set), level, epoch, seq, floor, card_count, details (empreinte de sa description, rendue par fn::contacts_account_details) }] }]. Droit : contacts.access, ou session système au nom de person ({ identity, tenant })";

DEFINE FUNCTION OVERWRITE fn::contacts_account_details($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        books: { checks: [|$v: any| fn::validation_array_length($v, 1, 50), |$v: any| fn::validation_array_of_records($v, "contacts_book", false)], required: true },
        person: { checks: [|$v: any| fn::contacts_person_check($v)] },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::error_result("CONTACTS_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field }); };
    LET $p = $report.value;
    LET $person = fn::contacts_person({ person: $p.person });
    IF $person == NONE { RETURN fn::error_result("CONTACTS_PERMISSION_DENIED", $p.language, {}); };
    LET $identity = $person.identity;
    LET $tenant = $person.tenant;
    LET $readable = fn::contacts_readable($person, $p.books).id;
    LET $views = (SELECT book, description FROM contacts_view WHERE identity = $identity AND tenant = $tenant AND book IN $readable);
    RETURN fn::result_ok($readable.map(|$id| { id: $id, description: $views.find(|$one| $one.book = $id).description }));
} COMMENT "Ce que fn::contacts_account_list ne dit que par son empreinte, pour 50 carnets au plus ({ books, person }) : [{ id, description }], sans ceux que la personne ne lit pas ou plus. Droit : contacts.access, ou session système au nom de person ({ identity, tenant })";

DEFINE FUNCTION OVERWRITE fn::contacts_account_changes($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        books: { checks: [|$v: any| fn::validation_array_length($v, 0, 1000), |$v: any| fn::validation_array_objects($v, false),
            |$v: any| object::extend(fn::validation_array_of_records($v.id, "contacts_book", false), { value: $v }),
            |$v: any| object::extend(fn::validation_array_integers($v.since, 0, 9007199254740991), { value: $v }),
            |$v: any| object::extend(fn::validation_array_integers($v.base, 0, 9007199254740991), { value: $v })], default: [] },
        initial: { checks: [|$v: any| fn::validation_array_length($v, 0, 1000), |$v: any| fn::validation_array_of_records($v, "contacts_book", false)], default: [] },
        limit: { checks: [|$v: any| fn::validation_integer($v, 1, 5000)], default: 500 },
        person: { checks: [|$v: any| fn::contacts_person_check($v)] },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::error_result("CONTACTS_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field }); };
    LET $p = $report.value;
    LET $ids = array::concat($p.books.id, $p.initial);
    IF array::len(array::distinct($ids)) != array::len($ids) { RETURN fn::error_result("CONTACTS_INVALID_PARAMETERS", $p.language, { fields: { books: ["duplicate"] } }); };
    LET $person = fn::contacts_person({ person: $p.person });
    IF $person == NONE { RETURN fn::error_result("CONTACTS_PERMISSION_DENIED", $p.language, {}); };
    LET $found = fn::contacts_readable($person, $ids);
    IF array::len($found) != array::len($ids) { RETURN fn::error_result("CONTACTS_NOT_FOUND", $p.language, {}); };
    LET $given = $p.books;
    LET $states = $found.map(|$book| {
        LET $one = $given.find(|$one| $one.id = $book.id) ?? { since: 0, base: 0 };
        RETURN { id: $book.id, seq: $book.seq, floor: $book.floor, since: $one.since, base: $one.base, had: IF $one.base > 0 { $one.base } ELSE { $one.since } };
    });
    -- Suppressions oubliées depuis ce que le client avait, ou numéro inconnu
    IF $states.any(|$one| $one.base > $one.since OR $one.since > $one.seq OR ($one.had > 0 AND $one.had < $one.floor)) { RETURN fn::error_result("CONTACTS_SYNC_TOKEN_EXPIRED", $p.language, {}); };
    -- Un carnet entier tient dans la page si son numéro n'a pas avancé de plus que la place restante : une fiche par numéro
    -- au plus. Le premier qui n'y tient pas est lu à part, borné, et clôt la page : dans une fermeture, ou avec ORDER BY, LIMIT
    -- ne borne pas la lecture ; l'index rend les numéros dans l'ordre
    LET $moved = $states.filter(|$one| $one.since < $one.seq);
    LET $fit = array::fold($moved, { left: $p.limit, count: 0, open: true }, |$acc, $one| {
        LET $left = $acc.left - ($one.seq - $one.since);
        RETURN IF $acc.open AND $left >= 0 { { left: $left, count: $acc.count + 1, open: true } } ELSE { object::extend($acc, { open: false }) };
    });
    LET $whole = array::slice($moved, 0, $fit.count);
    LET $large = IF $fit.left > 0 { $moved[$fit.count] } ELSE { NONE };
    LET $place = $large.id;
    LET $since = $large.since;
    LET $base = $large.base;
    LET $room = $fit.left + 1;
    LET $rows = IF $large == NONE { [] } ELSE { array::concat(
        (SELECT id, seq, create_seq > $base AS arrived, false AS gone FROM contacts_card WITH INDEX contacts_card_seq WHERE book = $place AND seq > $since LIMIT $room),
        (SELECT card AS id, seq, true AS gone FROM contacts_tombstone WITH INDEX contacts_tombstone_seq WHERE book = $place AND seq > $since AND card IS NOT NONE LIMIT $room)
    ) };
    LET $sorted = (SELECT * FROM $rows ORDER BY seq);
    LET $cut = array::len($sorted) > $fit.left;
    LET $kept = array::slice($sorted, 0, $fit.left);
    LET $parts = $whole.map(|$one| array::concat(
        (SELECT id, seq, create_seq > $one.base AS arrived, false AS gone FROM contacts_card WHERE book = $one.id AND seq > $one.since),
        (SELECT card AS id, seq, true AS gone FROM contacts_tombstone WHERE book = $one.id AND seq > $one.since AND card IS NOT NONE)
    ));
    LET $all = array::concat(array::flatten($parts), $kept);
    LET $page = {
        present: $all.filter(|$row| !$row.gone), gone: $all.filter(|$row| $row.gone).id,
        reached: array::concat($whole.map(|$one| { id: $one.id, seq: $one.seq }), IF $large == NONE { [] } ELSE { [{ id: $place, seq: IF $cut { array::last($kept).seq } ELSE { $large.seq } }] }),
        more: $cut OR array::len($moved) > $fit.count + (IF $large == NONE { 0 } ELSE { 1 })
    };
    LET $arrived = $page.present.filter(|$row| $row.arrived).id;
    -- Encore dans un carnet du compte : dite de ce côté-là
    LET $gone = array::distinct($page.gone);
    LET $absent = array::complement($gone, (SELECT VALUE id FROM $gone WHERE book IN $ids));
    -- Ce que le client avait se lit sur toutes les pierres tombales de la fiche, pas seulement celles de cette page
    LET $asked = IF $states.any(|$one| $one.base > 0) { array::concat($arrived, $absent) } ELSE { $absent };
    LET $stones = $asked.map(|$id| (SELECT card, book, seq, create_seq FROM contacts_tombstone WHERE card = $id)).flatten();
    LET $places = array::distinct($stones.book);
    LET $marks = $states.filter(|$one| $one.id IN $places).map(|$one| {
        LET $rows = (SELECT card, create_seq FROM $stones WHERE book = $one.id AND seq > $one.base AND create_seq <= $one.since);
        RETURN { received: $rows.card, known: (SELECT VALUE card FROM $rows WHERE create_seq <= $one.base) };
    });
    LET $known = array::flatten($marks.known);
    RETURN fn::result_ok({
        created: array::complement($arrived, $known), updated: array::concat($page.present.filter(|$row| !$row.arrived).id, array::intersect($arrived, $known)),
        destroyed: array::intersect($absent, array::flatten($marks.received)), reached: $page.reached, more: $page.more
    });
} COMMENT "Changements d'un compte ({ books : [{ id, since (numéro reçu), base (numéro du début : celui de l'état d'où est partie une suite de pages, 0 pour un carnet neuf) }] (1 000 au plus), initial : carnets dont le client n'a rien, limit (500 ; 5 000 au plus) }) : { created, updated, destroyed (identifiants), reached : [{ id, seq }] (carnets qui ont avancé : leur prochain since), more (rappeler avec les mêmes base ; à la fin, base = since) }. books et initial donnent tous les carnets du compte : une fiche déplacée de l'un à l'autre est modifiée. Une page peut être vide. CONTACTS_NOT_FOUND : un carnet n'est plus lisible ; CONTACTS_SYNC_TOKEN_EXPIRED : suppressions oubliées depuis, ou numéro inconnu. Droit : lire chaque carnet, ou session système au nom de person ({ identity, tenant })";

DEFINE FUNCTION OVERWRITE fn::contacts_card_find($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        cards: { checks: [|$v: any| fn::validation_array_length($v, 1, 500), |$v: any| fn::validation_array_of_records($v, "contacts_card", false)], required: true },
        content: { checks: [|$v: any| fn::validation_boolean($v)], default: false },
        max_bytes: { checks: [|$v: any| fn::validation_integer($v, 0, NONE)] },
        person: { checks: [|$v: any| fn::contacts_person_check($v)] },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::error_result("CONTACTS_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field }); };
    LET $p = $report.value;
    LET $person = fn::contacts_person({ person: $p.person });
    IF $person == NONE { RETURN fn::error_result("CONTACTS_PERMISSION_DENIED", $p.language, {}); };
    LET $given = $p.cards;
    LET $places = array::distinct(SELECT VALUE book FROM $given);
    LET $books = (SELECT id, level, epoch FROM fn::contacts_readable($person, $places));
    LET $open = $books.id;
    -- Une fiche inconnue ou interdite garde sa place, avec son seul identifiant
    LET $rows = (SELECT id, IF name != NONE { id.book } AS book, IF name != NONE { $this } AS card
        FROM fn::contacts_cards_project($given.map(|$id| (SELECT * FROM ONLY $id WHERE book IN $open) ?? { id: $id })));
    IF !$p.content { RETURN fn::result_ok({ books: $books, items: $rows }); };
    -- Tailles relues avec les textes : au-delà de max_bytes, la fiche suivante est rendue sans le sien et clôt la réponse
    LET $kept = IF $p.max_bytes != NONE {
        array::fold($rows, { count: 0, bytes: 0 }, |$acc, $one| {
            LET $bytes = $acc.bytes + ($one.card.size ?? 0);
            RETURN IF $bytes > $p.max_bytes { { count: $acc.count, bytes: $bytes } } ELSE { { count: $acc.count + 1, bytes: $bytes } };
        }).count
    } ELSE { array::len($rows) };
    LET $read = (SELECT id, book, card, IF card != NONE { type::record("contacts_body", record::id(id)).{ content, sealed_key } } AS body FROM array::slice($rows, 0, $kept));
    LET $items = array::concat(
        (SELECT id, book, card, body.content AS content, body.sealed_key AS sealed_key FROM $read),
        (SELECT id, book, card, true AS too_long FROM array::slice($rows, $kept, $kept + 1))
    );
    RETURN fn::result_ok({ books: $books, items: $items });
} COMMENT "Lit des contacts par leur identifiant ({ cards (1 à 500), content (texte chiffré et clé scellée compris), max_bytes (octets de texte en tout) }) : { books : [{ id, level, epoch }] (carnets lus), items : [{ id, book, card, content, sealed_key, too_long }] }, dans l'ordre demandé ; inconnu et interdit : id seul ; le premier texte qui dépasserait max_bytes n'est pas lu (too_long) et clôt la réponse. Droit : lire le carnet de chacun, ou session système au nom de person ({ identity, tenant })";

DEFINE FUNCTION OVERWRITE fn::contacts_cards_page($books: array, $rows: array, $next: any, $most: int) -> object {
    IF math::sum($rows.clear_bytes) <= $most { RETURN { items: $rows, next: $next }; };
    -- Coupée : dans l'ordre des carnets puis des numéros, pour reprendre après la dernière rendue
    LET $sorted = (SELECT *, array::find_index($books, book) AS rank FROM $rows ORDER BY rank, seq);
    LET $count = array::fold($sorted.clear_bytes, { count: 0, bytes: 0 }, |$acc, $bytes| {
        LET $sum = $acc.bytes + $bytes;
        RETURN { count: IF $acc.count = 0 OR $sum <= $most { $acc.count + 1 } ELSE { $acc.count }, bytes: $sum };
    }).count;
    LET $items = (SELECT * OMIT rank FROM array::slice($sorted, 0, $count));
    LET $last = array::last($items);
    RETURN { items: $items, next: IF $count = array::len($sorted) { $next } ELSE { { book: $last.book, seq: $last.seq } } };
} COMMENT "Interne : page de fiches légères ($rows) ramenée à $most octets en clair (clear_bytes), une fiche au moins ; $next : suite de la page entière ; $books : ordre des carnets";

DEFINE FUNCTION OVERWRITE fn::contacts_card_scan($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        books: { checks: [|$v: any| fn::validation_array_length($v, 1, 1000), |$v: any| fn::validation_array_of_records($v, "contacts_book", false)], required: true },
        uid: { checks: [|$v: any| fn::validation_required_string($v, 1, 1024)] },
        after: { checks: [|$v: any| fn::validation_fields_execute($v, {
            book: { checks: [|$x: any| object::extend(fn::validation_array_of_records([$x], "contacts_book", false), { value: $x })], required: true }, seq: { checks: [|$x: any| fn::validation_integer($x, 0, 9007199254740991)], required: true }
        }, "reject")] },
        limit: { checks: [|$v: any| fn::validation_integer($v, 1, 5000)], default: 5000 },
        max_bytes: { checks: [|$v: any| fn::validation_integer($v, 1, 2097152)], default: 2097152 },
        person: { checks: [|$v: any| fn::contacts_person_check($v)] },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::error_result("CONTACTS_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field }); };
    LET $p = $report.value;
    LET $ids = $p.books;
    IF array::len(array::distinct($ids)) != array::len($ids) { RETURN fn::error_result("CONTACTS_INVALID_PARAMETERS", $p.language, { fields: { books: ["duplicate"] } }); };
    IF $p.after IS NOT NONE AND $p.after.book NOT IN $ids { RETURN fn::error_result("CONTACTS_INVALID_PARAMETERS", $p.language, { fields: { after: ["unknown"] } }); };
    LET $person = fn::contacts_person({ person: $p.person });
    IF $person == NONE { RETURN fn::error_result("CONTACTS_PERMISSION_DENIED", $p.language, {}); };
    LET $found = fn::contacts_readable($person, $ids);
    IF array::len($found) != array::len($ids) { RETURN fn::error_result("CONTACTS_NOT_FOUND", $p.language, {}); };
    LET $from = IF $p.after IS NONE { 0 } ELSE { array::find_index($ids, $p.after.book) };
    LET $since = $p.after.seq ?? 0;
    IF $p.uid IS NOT NONE {
        LET $uid = $p.uid;
        LET $holders = array::flatten(array::slice($ids, $from).map(|$book| (SELECT * FROM contacts_card WHERE book = $book AND uid = $uid LIMIT 1)));
        LET $rest = $holders.filter(|$one| $one.book != $p.after.book OR $one.seq > $since);
        RETURN fn::result_ok(fn::contacts_cards_page($ids, fn::contacts_cards_light($rest), NONE, $p.max_bytes));
    };
    LET $order = array::slice($ids, $from).map(|$id| {
        LET $book = $found.find(|$one| $one.id = $id);
        LET $start = IF $id = $p.after.book { $since } ELSE { 0 };
        RETURN { id: $id, since: $start, most: math::min([$book.card_count, $book.seq - $start]) };
    });
    -- Carnets qui tiennent entiers dans la page, puis le premier qui déborde, lu à part et borné : dans une fermeture, ou avec
    -- ORDER BY, LIMIT ne borne pas la lecture ; l'index rend les numéros dans l'ordre
    LET $fit = array::fold($order, { left: $p.limit, count: 0, open: true }, |$acc, $one| {
        LET $left = $acc.left - $one.most;
        RETURN IF $acc.open AND $left >= 0 { { left: $left, count: $acc.count + 1, open: true } } ELSE { object::extend($acc, { open: false }) };
    });
    LET $fitting = array::slice($order, 0, $fit.count).filter(|$one| $one.most > 0);
    -- Une ligne lue dans une fermeture coûte trois fois plus : le plus gros de ces carnets est lu dehors. Les deux lectures hors
    -- fermeture prennent tout de suite les champs de fn::contacts_cards_light : un second passage coûterait 45 ms pour 5 000
    LET $main = $fitting.find(|$one| $one.most = math::max($fitting.most)) ?? { id: NONE, since: 0 };
    LET $heavy = $main.id;
    LET $past = $main.since;
    LET $whole = array::concat(
        IF $heavy = NONE { [] } ELSE { (SELECT id, book, uid, kind, display_name, given, surname, organization, emails, members, card_created AS created, card_updated AS updated, size, clear_bytes, seq FROM contacts_card WITH INDEX contacts_card_seq WHERE book = $heavy AND seq > $past) },
        fn::contacts_cards_light(array::flatten($fitting.filter(|$one| $one.id != $heavy).map(|$one| (SELECT * FROM contacts_card WHERE book = $one.id AND seq > $one.since))))
    );
    LET $large = $order[$fit.count];
    IF $large == NONE { RETURN fn::result_ok(fn::contacts_cards_page($ids, $whole, NONE, $p.max_bytes)); };
    LET $place = $large.id;
    LET $start = $large.since;
    LET $left = $fit.left;
    LET $rows = (SELECT id, book, uid, kind, display_name, given, surname, organization, emails, members, card_created AS created, card_updated AS updated, size, clear_bytes, seq FROM contacts_card WITH INDEX contacts_card_seq WHERE book = $place AND seq > $start LIMIT $left);
    RETURN fn::result_ok(fn::contacts_cards_page($ids, array::concat($whole, $rows), { book: $place, seq: array::last($rows).seq ?? $start }, $p.max_bytes));
} COMMENT "Fiches légères de carnets, pour filtrer et trier sans ouvrir de texte ({ books (1 à 1 000), uid (seulement celles qui le portent), after (le next de la page d'avant, mêmes books), limit (5 000 au plus), max_bytes (texte en clair d'une page, 2 Mio au plus : elle s'arrête avant, après une fiche au moins), person }) : { items : [{ id, book, uid, kind, display_name, given, surname, organization, emails, members, created et updated (dates dites par la fiche), size, clear_bytes, seq }], next (absent : fini) }. Une fiche modifiée entre deux pages peut revenir, avec un seq plus grand ; aucune n'est oubliée tant qu'elle reste dans son carnet. CONTACTS_NOT_FOUND : un carnet n'est pas lisible. Droit : lire chaque carnet, ou session système au nom de person ({ identity, tenant })";
