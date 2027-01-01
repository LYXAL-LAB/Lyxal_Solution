-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- FONCTIONS : carnets
-- MODULE    : lyxal_contacts
-- ============================================================================
-- Lus par leur propriétaire et par ceux avec qui il les partage. Un carnet invisible est introuvable. L'adresse et le nom
-- sont dans la vue de la personne ; une écriture touche la vue et le carnet ensemble, ou rien.

DEFINE FUNCTION OVERWRITE fn::contacts_book_insert($person: object, $key: string, $name: string, $fields: object) -> object {
    IF (SELECT VALUE id FROM ONLY contacts_view WHERE identity = $person.identity AND tenant = $person.tenant AND key = $key LIMIT 1) IS NOT NONE { RETURN { code: "CONTACTS_KEY_EXISTS" }; };
    LET $draft = {
        tenant: $person.tenant, owner: $person.identity, epoch: rand::string(12)
    };
    LET $refusal = fn::contacts_book_refusal(NONE, object::extend($draft, { state: "active", seq: 0, floor: 0, card_count: 0, total_size: 0 }));
    IF $refusal IS NOT NONE { RETURN { code: $refusal }; };
    LET $book = (CREATE ONLY contacts_book CONTENT $draft);
    IF $book == NONE { RETURN { code: "CONTACTS_WRITE_FORBIDDEN" }; };
    LET $view = (CREATE ONLY contacts_view CONTENT {
        tenant: $person.tenant, identity: $person.identity, book: $book.id, key: $key, name: $name, description: $fields.description,
        properties: $fields.properties ?? [], sort_order: $fields.sort_order ?? 0
    });
    -- Carnet sans vue : invisible à jamais ; la transaction est annulée
    IF $view == NONE { THROW "CONTACTS_WRITE_FORBIDDEN"; };
    RETURN { book: fn::contacts_project($view, $book, "owner") };
} COMMENT "Interne : crée un carnet et la vue de son propriétaire ($person, $key, $name, $fields) : { book } ou { code }";

DEFINE FUNCTION OVERWRITE fn::contacts_share_open($person: object, $shared: object) -> object {
    LET $opened = (CREATE ONLY contacts_view CONTENT { tenant: $person.tenant, identity: $person.identity, book: $shared.book.id, key: string::concat("partage-", rand::string(16)), name: $shared.name });
    IF $opened == NONE { THROW "CONTACTS_WRITE_FORBIDDEN"; };
    RETURN $opened;
} COMMENT "Interne : donne à une personne ($person) l'adresse et la vue d'un carnet partagé avec elle et jamais ouvert ($shared : un élément de fn::contacts_shared) : sa vue";

DEFINE FUNCTION OVERWRITE fn::contacts_book_open($person: object, $id: record<contacts_book>) -> option<object> {
    LET $view = (SELECT * FROM ONLY contacts_view WHERE book = $id AND identity = $person.identity LIMIT 1);
    IF $view == NONE {
        LET $shared = fn::contacts_shared($person).find(|$one| $one.book.id = $id);
        RETURN IF $shared == NONE { NONE } ELSE { { view: fn::contacts_share_open($person, $shared), book: $shared.book, level: $shared.level } };
    };
    LET $book = (SELECT * FROM ONLY $id);
    IF $book == NONE OR $book.state != "active" { RETURN NONE; };
    LET $level = fn::contacts_level($person, $book);
    RETURN IF $level IS NONE { NONE } ELSE { { view: $view, book: $book, level: $level } };
} COMMENT "Interne : carnet que la personne ($person) lit, par son identifiant ($id), ôté de chez elle compris : { view, book, level }, ou NONE ; un partage jamais ouvert reçoit sa vue";

DEFINE FUNCTION OVERWRITE fn::contacts_home_open($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::error_result("CONTACTS_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field }); };
    LET $p = $report.value;
    LET $person = fn::contacts_person({});
    IF $person == NONE { RETURN fn::error_result("CONTACTS_PERMISSION_DENIED", $p.language, {}); };
    -- Un carnet partagé reçoit son adresse et sa vue à la première ouverture
    FOR $one IN fn::contacts_shared($person).filter(|$one| $one.view == NONE) {
        fn::contacts_share_open($person, $one);
    };
    LET $views = (SELECT * FROM contacts_view WHERE identity = $person.identity AND tenant = $person.tenant AND !hidden ORDER BY key LIMIT 1000);
    LET $known = $views.map(|$view| {
        LET $book = (SELECT * FROM ONLY $view.book);
        IF $book == NONE OR $book.state != "active" { RETURN NONE; };
        LET $level = fn::contacts_level($person, $book);
        RETURN IF $level IS NONE { NONE } ELSE { fn::contacts_project($view, $book, $level) };
    }).filter(|$book| $book != NONE);
    IF $known.any(|$book| $book.level = "owner") { RETURN fn::result_ok($known); };
    LET $created = fn::contacts_book_insert($person, "contacts", "Contacts", {});
    IF $created.code IS NOT NONE { RETURN fn::error_result($created.code, $p.language, {}); };
    RETURN fn::result_ok(array::concat([$created.book], $known));
} COMMENT "Carnets de la personne et ceux partagés avec elle, dans son organisation active ({}), triés par adresse ; un premier carnet (« Contacts ») est créé si elle n'en possède aucun : un appareil sans carnet ne propose pas d'écrire. Droit : contacts.access";

DEFINE FUNCTION OVERWRITE fn::contacts_book_create($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        book: { checks: [|$v: any| fn::validation_path_segment($v, 255)], required: true },
        name: { checks: [|$v: any| fn::validation_required_string($v, 1, 255), |$v: any| { valid: true, value: fn::sanitize_remove_control_chars($v, false) }, |$v: any| fn::validation_required_string($v, 1, 255)] },
        description: { checks: [|$v: any| fn::validation_max_length($v, 4096)] },
        sort_order: { checks: [|$v: any| fn::validation_integer($v, 0, 2147483647)] },
        properties: { checks: [|$v: any| fn::validation_array_length($v, 0, 64), |$v: any| fn::validation_max_serialized_length($v, 16384), |$v: any| $v.map(|$item| fn::validation_fields_execute($item, {
            name: { checks: [|$x: any| fn::validation_required_string($x, 1, 512)], required: true }, value: { checks: [|$x: any| fn::validation_max_length($x, 16384)], required: true }
        }, "reject"))] },
        expected: { checks: [|$v: any| fn::validation_array_objects($v, false), |$v: any| fn::validation_array_length($v, 0, 128)], default: [] },
        account: { checks: [|$v: any| fn::contacts_account_check($v)] },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::error_result("CONTACTS_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field }); };
    LET $p = $report.value;
    LET $person = fn::contacts_person({});
    IF $person == NONE { RETURN fn::error_result("CONTACTS_PERMISSION_DENIED", $p.language, {}); };
    LET $before = fn::contacts_account_state($person, $p.account);
    IF !fn::contacts_books_hold($before, $p.account) { RETURN fn::error_result("CONTACTS_STATE_CHANGED", $p.language, {}); };
    IF !fn::contacts_expected_holds($person, $p.expected) { RETURN fn::error_result("CONTACTS_CHANGED", $p.language, {}); };
    LET $created = fn::contacts_book_insert($person, $p.book, $p.name ?? $p.book, $p);
    IF $created.code IS NOT NONE { RETURN fn::error_result($created.code, $p.language, {}); };
    RETURN fn::result_ok(fn::contacts_with_state($person, $p.account, $before, $created.book));
} COMMENT "Crée un carnet ({ book (segment d'adresse, choisi par le logiciel), name (absent : l'adresse), description, sort_order, properties ({ name, value }, 64 et 16 Kio au plus), expected (états lus, fn::contacts_expected_holds), account (fn::contacts_account_check) }) : CONTACTS_KEY_EXISTS, CONTACTS_BOOK_LIMIT. Droit : contacts.access";

DEFINE FUNCTION OVERWRITE fn::contacts_book_get($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        book: { checks: [|$v: any| fn::validation_path_segment($v, 255)], required: true },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::error_result("CONTACTS_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field }); };
    LET $p = $report.value;
    LET $person = fn::contacts_person({});
    IF $person == NONE { RETURN fn::error_result("CONTACTS_PERMISSION_DENIED", $p.language, {}); };
    LET $found = fn::contacts_resolve($person, $p.book);
    IF $found == NONE { RETURN fn::error_result("CONTACTS_NOT_FOUND", $p.language, {}); };
    RETURN fn::result_ok(fn::contacts_project($found.view, $found.book, $found.level));
} COMMENT "Lit un carnet de la personne ({ book }). Droit : contacts.access";

DEFINE FUNCTION OVERWRITE fn::contacts_book_update($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        book: { checks: [|$v: any| fn::contacts_place_check($v)], required: true },
        name: { checks: [|$v: any| fn::validation_required_string($v, 1, 255), |$v: any| { valid: true, value: fn::sanitize_remove_control_chars($v, false) }, |$v: any| fn::validation_required_string($v, 1, 255)] },
        description: { checks: [|$v: any| fn::validation_max_length($v, 4096)] },
        sort_order: { checks: [|$v: any| fn::validation_integer($v, 0, 2147483647)] },
        subscribed: { checks: [|$v: any| fn::validation_boolean($v)] },
        properties: { checks: [|$v: any| fn::validation_array_length($v, 0, 64), |$v: any| fn::validation_max_serialized_length($v, 16384), |$v: any| $v.map(|$item| fn::validation_fields_execute($item, {
            name: { checks: [|$x: any| fn::validation_required_string($x, 1, 512)], required: true }, value: { checks: [|$x: any| fn::validation_max_length($x, 16384)], required: true }
        }, "reject"))] },
        clear: { checks: [|$v: any| fn::validation_array_of_strings($v, true, NONE, NONE), |$v: any| $v.map(|$name| fn::validation_enum($name, ["name", "description"], true))], default: [] },
        expected: { checks: [|$v: any| fn::validation_array_objects($v, false), |$v: any| fn::validation_array_length($v, 0, 128)], default: [] },
        account: { checks: [|$v: any| fn::contacts_account_check($v)] },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::error_result("CONTACTS_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field }); };
    LET $p = $report.value;
    LET $person = fn::contacts_person({});
    IF $person == NONE { RETURN fn::error_result("CONTACTS_PERMISSION_DENIED", $p.language, {}); };
    LET $before = fn::contacts_account_state($person, $p.account);
    IF !fn::contacts_books_hold($before, $p.account) { RETURN fn::error_result("CONTACTS_STATE_CHANGED", $p.language, {}); };
    IF !fn::contacts_expected_holds($person, $p.expected) { RETURN fn::error_result("CONTACTS_CHANGED", $p.language, {}); };
    LET $found = fn::contacts_resolve($person, $p.book);
    IF $found == NONE { RETURN fn::error_result("CONTACTS_NOT_FOUND", $p.language, {}); };
    IF $p.subscribed == false AND $found.level = "owner" { RETURN fn::error_result("CONTACTS_INVALID_PARAMETERS", $p.language, { fields: { subscribed: ["owner"] } }); };
    LET $pick = |$names: array<string>| object::from_entries($names.filter(|$name| $p[$name] IS NOT NONE OR $name IN $p.clear).map(|$name| [$name, IF $name IN $p.clear { NONE } ELSE { $p[$name] }]));
    LET $changes = object::extend($pick(["name", "description", "properties", "sort_order"]), IF $p.subscribed IS NONE { {} } ELSE { { hidden: !$p.subscribed } });
    -- Nom retiré : l'adresse en tient lieu
    LET $view = (UPDATE ONLY $found.view.id MERGE IF "name" IN $p.clear { object::extend($changes, { name: $found.view.key }) } ELSE { $changes });
    IF $view == NONE { RETURN fn::error_result("CONTACTS_WRITE_FORBIDDEN", $p.language, { table: "contacts_view" }); };
    RETURN fn::result_ok(fn::contacts_with_state($person, $p.account, $before, fn::contacts_project($view, $found.book, $found.level)));
} COMMENT "Modifie un carnet ({ book (adresse, ou identifiant : partage ôté de chez soi ou jamais ouvert compris, il reçoit alors sa vue), name, description, sort_order, subscribed (carnet partagé : faux l'ôte de chez soi), properties (remplace la liste entière), clear : champs effacés, expected, account }), en entier ou pas du tout ; un champ absent est gardé. Tout est propre à la personne. Droit : lire le carnet";

DEFINE FUNCTION OVERWRITE fn::contacts_book_delete($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        book: { checks: [|$v: any| fn::contacts_place_check($v)], required: true },
        if_empty: { checks: [|$v: any| fn::validation_boolean($v)], default: false },
        expected: { checks: [|$v: any| fn::validation_array_objects($v, false), |$v: any| fn::validation_array_length($v, 0, 128)], default: [] },
        account: { checks: [|$v: any| fn::contacts_account_check($v)] },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::error_result("CONTACTS_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field }); };
    LET $p = $report.value;
    LET $person = fn::contacts_person({});
    IF $person == NONE { RETURN fn::error_result("CONTACTS_PERMISSION_DENIED", $p.language, {}); };
    LET $before = fn::contacts_account_state($person, $p.account);
    IF !fn::contacts_books_hold($before, $p.account) { RETURN fn::error_result("CONTACTS_STATE_CHANGED", $p.language, {}); };
    IF !fn::contacts_expected_holds($person, $p.expected) { RETURN fn::error_result("CONTACTS_CHANGED", $p.language, {}); };
    LET $found = fn::contacts_resolve($person, $p.book);
    IF $found == NONE { RETURN fn::error_result("CONTACTS_NOT_FOUND", $p.language, {}); };
    -- Partagé : ôté de chez soi seulement (fn::contacts_shared_set le remontre)
    IF $found.level != "owner" {
        IF $p.account IS NOT NONE { RETURN fn::error_result("CONTACTS_ACCESS_DENIED", $p.language, {}); };
        IF (UPDATE ONLY $found.view.id SET hidden = true) == NONE { RETURN fn::error_result("CONTACTS_WRITE_FORBIDDEN", $p.language, { table: "contacts_view" }); };
        RETURN fn::result_ok({ book: $found.book.id });
    };
    IF $p.if_empty AND $found.book.card_count > 0 { RETURN fn::error_result("CONTACTS_BOOK_NOT_EMPTY", $p.language, {}); };
    LET $closed = (UPDATE ONLY $found.book.id SET state = "deleting");
    IF $closed == NONE { RETURN fn::error_result("CONTACTS_WRITE_FORBIDDEN", $p.language, { table: "contacts_book" }); };
    DELETE contacts_view WHERE book = $closed.id;
    RETURN fn::result_ok(fn::contacts_with_state($person, $p.account, $before, { book: $closed.id }));
} COMMENT "Supprime un carnet ({ book (adresse ou identifiant), if_empty (refuser s'il a des contacts), expected, account }) : invisible tout de suite, adresse libérée ; ses contacts sont effacés ensuite par étapes (fn::contacts_purge). Partagé : masqué chez la personne seulement, ou refusé avec account. CONTACTS_BOOK_NOT_EMPTY avec if_empty si le sien a encore des contacts. Droit : lire le carnet";

DEFINE FUNCTION OVERWRITE fn::contacts_book_default_set($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        book: { checks: [|$v: any| fn::contacts_place_check($v)], required: true },
        account: { checks: [|$v: any| fn::contacts_account_check($v)] },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::error_result("CONTACTS_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field }); };
    LET $p = $report.value;
    LET $person = fn::contacts_person({});
    IF $person == NONE { RETURN fn::error_result("CONTACTS_PERMISSION_DENIED", $p.language, {}); };
    LET $before = fn::contacts_account_state($person, $p.account);
    IF !fn::contacts_books_hold($before, $p.account) { RETURN fn::error_result("CONTACTS_STATE_CHANGED", $p.language, {}); };
    LET $found = fn::contacts_resolve($person, $p.book);
    IF $found == NONE { RETURN fn::error_result("CONTACTS_NOT_FOUND", $p.language, {}); };
    IF $found.level != "owner" { RETURN fn::error_result("CONTACTS_ACCESS_DENIED", $p.language, {}); };
    IF (UPDATE ONLY $found.view.id SET default_at = time::now()) == NONE { RETURN fn::error_result("CONTACTS_WRITE_FORBIDDEN", $p.language, { table: "contacts_view" }); };
    RETURN fn::result_ok(fn::contacts_with_state($person, $p.account, $before, { book: $found.book.id }));
} COMMENT "Choisit le carnet par défaut de la personne, un des siens ({ book (adresse ou identifiant), account }) : { book }. S'il est supprimé, le choix précédent revaut, sinon le plus ancien carnet. Droit : posséder le carnet";

DEFINE FUNCTION OVERWRITE fn::contacts_book_list($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        tenant: { checks: [|$v: any| fn::validation_record($v, "auth_organization")], required: true },
        identity: { checks: [|$v: any| fn::validation_record($v, "auth_identity")] },
        departed: { checks: [|$v: any| fn::validation_boolean($v)], default: false },
        limit: { checks: [|$v: any| fn::validation_integer($v, 1, 200)], default: 50 },
        start: { checks: [|$v: any| fn::validation_integer($v, 0, 1000000)], default: 0 },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::error_result("CONTACTS_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field }); };
    LET $p = $report.value;
    IF !fn::contacts_can({ action: "manage", tenant: $p.tenant }) { RETURN fn::error_result("CONTACTS_PERMISSION_DENIED", $p.language, {}); };
    LET $rows = (SELECT id, owner, card_count, total_size, state, departed_at, created_at, updated_at FROM contacts_book
        WHERE tenant = $p.tenant AND ($p.identity IS NONE OR owner = $p.identity) AND (!$p.departed OR departed_at IS NOT NONE)
        ORDER BY created_at, id LIMIT $p.limit + 1 START $p.start);
    RETURN fn::result_ok({ items: array::slice($rows, 0, $p.limit), more: array::len($rows) > $p.limit });
} COMMENT "Carnets d'une organisation, pour l'administrateur ({ tenant, identity, departed (seulement ceux d'une personne partie), limit, start }) : { items, more } ; propriétaire, compteurs et état, jamais le nom ni un contenu. Droit : contacts.manage";

DEFINE FUNCTION OVERWRITE fn::contacts_owner_present($book: object) -> option<bool> {
    IF $book.owner IS NONE { RETURN false; };
    LET $check = fn::auth_organization_member_check({ organization: <string> $book.tenant, identity: <string> $book.owner });
    RETURN IF $check.ok { $check.data.state IS NOT NONE } ELSE { NONE };
} COMMENT "Interne : le propriétaire d'un carnet est-il encore dans l'organisation (adhésion suspendue comprise) ; NONE si l'appelant n'a pas le droit de le savoir";

DEFINE FUNCTION OVERWRITE fn::contacts_book_transfer($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        book: { checks: [|$v: any| fn::validation_record($v, "contacts_book")], required: true },
        identity: { checks: [|$v: any| fn::validation_record($v, "auth_identity")], required: true },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::error_result("CONTACTS_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field }); };
    LET $p = $report.value;
    LET $book = (SELECT * FROM ONLY $p.book);
    IF $book == NONE OR $book.state != "active" { RETURN fn::error_result("CONTACTS_NOT_FOUND", $p.language, {}); };
    IF !fn::contacts_can({ action: "manage", tenant: $book.tenant }) { RETURN fn::error_result("CONTACTS_PERMISSION_DENIED", $p.language, {}); };
    LET $member = fn::auth_organization_member_check({ organization: <string> $book.tenant, identity: <string> $p.identity });
    LET $present = fn::contacts_owner_present($book);
    IF !$member.ok OR $present IS NONE { RETURN fn::error_result("CONTACTS_PERMISSION_DENIED", $p.language, {}); };
    IF !$member.data.member { RETURN fn::error_result("CONTACTS_INVALID_PARAMETERS", $p.language, { fields: { identity: ["not_member"] } }); };
    -- Le carnet d'une personne présente ne se prend pas : l'administrateur le lirait
    IF $present { RETURN fn::error_result("CONTACTS_OWNER_PRESENT", $p.language, {}); };
    LET $moved = (UPDATE ONLY $book.id SET owner = $p.identity, departed_at = NONE);
    IF $moved == NONE { RETURN fn::error_result("CONTACTS_WRITE_FORBIDDEN", $p.language, { table: "contacts_book" }); };
    DELETE contacts_view WHERE book = $moved.id AND identity IN [$book.owner, $p.identity];
    CREATE contacts_view CONTENT { tenant: $moved.tenant, identity: $p.identity, book: $moved.id, key: string::concat("transfert-", <string> record::id($moved.id)), name: "Carnet transféré" };
    RETURN fn::result_ok({ book: $moved.id, owner: $moved.owner });
} COMMENT "Donne le carnet d'une personne partie à un membre actif de l'organisation ({ book, identity }), sans le lire : il apparaît chez lui sous « Carnet transféré ». CONTACTS_OWNER_PRESENT si le propriétaire est encore membre. Droits : contacts.manage et auth.member.read";

DEFINE FUNCTION OVERWRITE fn::contacts_home_property_set($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        name: { checks: [|$v: any| fn::validation_required_string($v, 1, 512)], required: true },
        value: { checks: [|$v: any| fn::validation_required_string($v, 1, 16384)] },
        book: { checks: [|$v: any| fn::validation_path_segment($v, 255)] },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::error_result("CONTACTS_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field }); };
    LET $p = $report.value;
    IF ($p.value IS NONE) != ($p.book IS NONE) { RETURN fn::error_result("CONTACTS_INVALID_PARAMETERS", $p.language, { fields: { book: "value et book vont ensemble" } }); };
    LET $person = fn::contacts_person({});
    IF $person == NONE { RETURN fn::error_result("CONTACTS_PERMISSION_DENIED", $p.language, {}); };
    LET $target = IF $p.book IS NONE { NONE } ELSE { fn::contacts_resolve($person, $p.book) };
    IF $p.book IS NOT NONE AND $target == NONE { RETURN fn::error_result("CONTACTS_NOT_FOUND", $p.language, {}); };
    LET $name = $p.name;
    LET $views = (SELECT id, properties FROM contacts_view WHERE identity = $person.identity AND tenant = $person.tenant);
    LET $next = $views.map(|$view| {
        LET $kept = $view.properties.filter(|$one| $one.name != $name);
        LET $all = IF $view.id == $target.view.id { array::append($kept, { name: $name, value: $p.value }) } ELSE { $kept };
        RETURN { id: $view.id, before: $view.properties, after: $all };
    });
    LET $changed = $next.filter(|$one| $one.before != $one.after);
    IF $changed.any(|$one| !fn::validation_array_length($one.after, 0, 64).valid OR !fn::validation_max_serialized_length($one.after, 16384).valid) {
        RETURN fn::error_result("CONTACTS_INVALID_PARAMETERS", $p.language, { fields: { value: "trop de propriétés dans ce carnet" } });
    };
    -- Toutes les vues sont écrites, même inchangées : deux réglages simultanés se heurtent, le second est
    -- rejoué et voit le premier
    FOR $one IN IF array::is_empty($changed) { [] } ELSE { $next } {
        IF (UPDATE ONLY $one.id SET properties = $one.after) == NONE { THROW "CONTACTS_WRITE_FORBIDDEN"; };
    };
    RETURN fn::result_ok({ changed: array::len($changed) });
} COMMENT "Propriété DAV du dossier des carnets ({ name, value, book }), rangée avec le seul carnet book et ôtée des autres ; sans value ni book, ôtée partout. Tous les carnets de la personne ou aucun. Droit : contacts.access";
