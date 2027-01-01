-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- FONCTIONS : agendas
-- MODULE    : lyxal_calendar
-- ============================================================================
-- Lus et écrits par leur propriétaire. Un agenda invisible est introuvable. L'adresse, le nom et la
-- couleur sont dans la vue de la personne ; une écriture touche la vue et l'agenda ensemble, ou rien.

DEFINE FUNCTION OVERWRITE fn::calendar_collection_insert($person: object, $key: string, $name: string, $fields: object) -> object {
    IF (SELECT VALUE id FROM ONLY calendar_view WHERE identity = $person.identity AND tenant = $person.tenant AND key = $key LIMIT 1) IS NOT NONE { RETURN { code: "CALENDAR_KEY_EXISTS" }; };
    LET $draft = {
        tenant: $person.tenant, owner: $person.identity, components: $fields.components ?? ["VEVENT", "VTODO", "VJOURNAL"], timezone: $fields.timezone, epoch: rand::string(12)
    };
    LET $refusal = fn::calendar_collection_refusal(NONE, object::extend($draft, { state: "active", seq: 0, floor: 0, object_count: 0, total_size: 0 }));
    IF $refusal IS NOT NONE { RETURN { code: $refusal }; };
    LET $collection = (CREATE ONLY calendar_collection CONTENT $draft);
    IF $collection == NONE { RETURN { code: "CALENDAR_WRITE_FORBIDDEN" }; };
    LET $view = (CREATE ONLY calendar_view CONTENT {
        tenant: $person.tenant, identity: $person.identity, collection: $collection.id, key: $key, name: $name, description: $fields.description, color: $fields.color,
        sort_order: $fields.sort_order, availability: $fields.availability ?? "all", visible: $fields.visible ?? true, properties: $fields.properties ?? []
    });
    -- Agenda sans vue : invisible à jamais ; la transaction est annulée
    IF $view == NONE { THROW "CALENDAR_WRITE_FORBIDDEN"; };
    RETURN { calendar: fn::calendar_project($view, $collection, "owner") };
} COMMENT "Interne : crée un agenda et la vue de son propriétaire ($person, $key, $name, $fields) : { calendar } ou { code }";

DEFINE FUNCTION OVERWRITE fn::calendar_share_open($person: object, $shared: object) -> object {
    LET $opened = (CREATE ONLY calendar_view CONTENT { tenant: $person.tenant, identity: $person.identity, collection: $shared.id, key: string::concat("partage-", rand::string(16)), name: $shared.name });
    IF $opened == NONE { THROW "CALENDAR_WRITE_FORBIDDEN"; };
    RETURN $opened;
} COMMENT "Interne : donne à une personne ($person) l'adresse et la vue d'un agenda partagé avec elle et jamais ouvert ($shared : un élément de fn::calendar_shared) : sa vue";

DEFINE FUNCTION OVERWRITE fn::calendar_collection_open($person: object, $id: record<calendar_collection>) -> option<object> {
    LET $view = (SELECT * FROM ONLY calendar_view WHERE collection = $id AND identity = $person.identity LIMIT 1);
    IF $view == NONE {
        LET $shared = fn::calendar_shared($person).find(|$one| $one.id = $id AND fn::calendar_level_allows($one.level, "read"));
        RETURN IF $shared == NONE { NONE } ELSE { { view: fn::calendar_share_open($person, $shared), collection: $shared.collection, level: $shared.level } };
    };
    LET $collection = (SELECT * FROM ONLY $id);
    IF $collection == NONE OR $collection.state != "active" { RETURN NONE; };
    LET $level = fn::calendar_level($person, $collection);
    RETURN IF fn::calendar_level_allows($level, "read") { { view: $view, collection: $collection, level: $level } } ELSE { NONE };
} COMMENT "Interne : agenda que la personne ($person) lit, par son identifiant ($id), ôté de chez elle compris : { view, collection, level }, ou NONE ; un partage jamais ouvert reçoit sa vue";

DEFINE FUNCTION OVERWRITE fn::calendar_home_open($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::error_result("CALENDAR_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field }); };
    LET $p = $report.value;
    LET $person = fn::calendar_person({});
    IF $person == NONE { RETURN fn::error_result("CALENDAR_PERMISSION_DENIED", $p.language, {}); };
    -- Un agenda partagé reçoit son adresse et sa vue à la première ouverture
    FOR $one IN fn::calendar_shared($person).filter(|$one| $one.view == NONE AND fn::calendar_level_allows($one.level, "read")) {
        fn::calendar_share_open($person, $one);
    };
    LET $views = (SELECT * FROM calendar_view WHERE identity = $person.identity AND tenant = $person.tenant AND !hidden ORDER BY key LIMIT 1000);
    LET $known = $views.map(|$view| {
        LET $collection = (SELECT * FROM ONLY $view.collection);
        IF $collection == NONE OR $collection.state != "active" { RETURN NONE; };
        LET $level = fn::calendar_level($person, $collection);
        RETURN IF fn::calendar_level_allows($level, "read") { fn::calendar_project($view, $collection, $level) } ELSE { NONE };
    }).filter(|$calendar| $calendar != NONE);
    IF $known.any(|$calendar| $calendar.level = "owner") { RETURN fn::result_ok($known); };
    LET $created = fn::calendar_collection_insert($person, "agenda", "Agenda", {});
    IF $created.code IS NOT NONE { RETURN fn::error_result($created.code, $p.language, {}); };
    RETURN fn::result_ok(array::concat([$created.calendar], $known));
} COMMENT "Agendas de la personne et ceux partagés avec elle, dans son organisation active ({}), triés par adresse ; un premier agenda (« Agenda ») est créé si elle n'en possède aucun : un appareil sans agenda ne propose pas d'écrire. Droit : calendar.access";

DEFINE FUNCTION OVERWRITE fn::calendar_collection_create($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        calendar: { checks: [|$v: any| fn::validation_path_segment($v, 255)], required: true },
        name: { checks: [|$v: any| fn::validation_required_string($v, 1, 255), |$v: any| { valid: true, value: fn::sanitize_remove_control_chars($v, false) }, |$v: any| fn::validation_required_string($v, 1, 255)] },
        components: { checks: [|$v: any| fn::validation_array_of_strings($v, false, NONE, NONE), |$v: any| $v.map(|$name| fn::validation_enum($name, ["VEVENT", "VTODO", "VJOURNAL"], true)), |$v: any| fn::validation_array_unique($v), |$v: any| fn::validation_array_length($v, 1, 3)] },
        description: { checks: [|$v: any| fn::validation_max_length($v, 4096)] },
        color: { checks: [|$v: any| fn::validation_color($v)] },
        sort_order: { checks: [|$v: any| fn::validation_integer($v, 0, 2147483647)] },
        availability: { checks: [|$v: any| fn::validation_enum($v, ["all", "attending", "none"], true)] },
        visible: { checks: [|$v: any| fn::validation_boolean($v)] },
        timezone: { checks: [|$v: any| fn::validation_timezone($v, true)] },
        properties: { checks: [|$v: any| fn::validation_array_length($v, 0, 64), |$v: any| fn::validation_max_serialized_length($v, 16384), |$v: any| $v.map(|$item| fn::validation_fields_execute($item, {
            name: { checks: [|$x: any| fn::validation_required_string($x, 1, 512)], required: true }, value: { checks: [|$x: any| fn::validation_max_length($x, 16384)], required: true }
        }, "reject"))] },
        expected: { checks: [|$v: any| fn::validation_array_objects($v, false), |$v: any| fn::validation_array_length($v, 0, 128)], default: [] },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::error_result("CALENDAR_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field }); };
    LET $p = $report.value;
    LET $person = fn::calendar_person({});
    IF $person == NONE { RETURN fn::error_result("CALENDAR_PERMISSION_DENIED", $p.language, {}); };
    IF !fn::calendar_expected_holds($person, $p.expected) { RETURN fn::error_result("CALENDAR_CHANGED", $p.language, {}); };
    -- Boîtes d'arrivée et de départ des invitations, dans le même dossier
    IF $p.calendar IN ["inbox", "outbox"] { RETURN fn::error_result("CALENDAR_KEY_EXISTS", $p.language, {}); };
    LET $created = fn::calendar_collection_insert($person, $p.calendar, $p.name ?? $p.calendar, $p);
    IF $created.code IS NOT NONE { RETURN fn::error_result($created.code, $p.language, {}); };
    RETURN fn::result_ok($created.calendar);
} COMMENT "Crée un agenda ({ calendar (segment d'adresse, choisi par le logiciel), name (absent : l'adresse), components (VEVENT, VTODO, VJOURNAL ; absent : tous), description, color, sort_order, availability (ce qui occupe la personne : all, attending, none), visible, timezone, properties ({ name, value }, 64 et 16 Kio au plus), expected (états lus, fn::calendar_expected_holds) }) : CALENDAR_KEY_EXISTS (inbox et outbox toujours), CALENDAR_COLLECTION_LIMIT. Droit : calendar.access";

DEFINE FUNCTION OVERWRITE fn::calendar_collection_get($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        calendar: { checks: [|$v: any| fn::validation_path_segment($v, 255)], required: true },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::error_result("CALENDAR_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field }); };
    LET $p = $report.value;
    LET $person = fn::calendar_person({});
    IF $person == NONE { RETURN fn::error_result("CALENDAR_PERMISSION_DENIED", $p.language, {}); };
    LET $found = fn::calendar_resolve($person, $p.calendar);
    IF $found == NONE { RETURN fn::error_result("CALENDAR_NOT_FOUND", $p.language, {}); };
    RETURN fn::result_ok(fn::calendar_project($found.view, $found.collection, $found.level));
} COMMENT "Lit un agenda de la personne ({ calendar }). Droit : calendar.access";

DEFINE FUNCTION OVERWRITE fn::calendar_collection_update($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        calendar: { checks: [|$v: any| fn::validation_path_segment($v, 255)] },
        id: { checks: [|$v: any| fn::validation_record($v, "calendar_collection")] },
        subscribed: { checks: [|$v: any| fn::validation_boolean($v)] },
        own_timezone: { checks: [|$v: any| fn::validation_timezone($v, true)] },
        name: { checks: [|$v: any| fn::validation_required_string($v, 1, 255), |$v: any| { valid: true, value: fn::sanitize_remove_control_chars($v, false) }, |$v: any| fn::validation_required_string($v, 1, 255)] },
        description: { checks: [|$v: any| fn::validation_max_length($v, 4096)] },
        color: { checks: [|$v: any| fn::validation_color($v)] },
        sort_order: { checks: [|$v: any| fn::validation_integer($v, 0, 2147483647)] },
        availability: { checks: [|$v: any| fn::validation_enum($v, ["all", "attending", "none"], true)] },
        visible: { checks: [|$v: any| fn::validation_boolean($v)] },
        timezone: { checks: [|$v: any| fn::validation_timezone($v, true)] },
        properties: { checks: [|$v: any| fn::validation_array_length($v, 0, 64), |$v: any| fn::validation_max_serialized_length($v, 16384), |$v: any| $v.map(|$item| fn::validation_fields_execute($item, {
            name: { checks: [|$x: any| fn::validation_required_string($x, 1, 512)], required: true }, value: { checks: [|$x: any| fn::validation_max_length($x, 16384)], required: true }
        }, "reject"))] },
        clear: { checks: [|$v: any| fn::validation_array_of_strings($v, true, NONE, NONE), |$v: any| $v.map(|$name| fn::validation_enum($name, ["name", "description", "color", "sort_order", "timezone", "own_timezone"], true))], default: [] },
        expected: { checks: [|$v: any| fn::validation_array_objects($v, false), |$v: any| fn::validation_array_length($v, 0, 128)], default: [] },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::error_result("CALENDAR_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field }); };
    LET $p = $report.value;
    IF ($p.id IS NONE) = ($p.calendar IS NONE) { RETURN fn::error_result("CALENDAR_INVALID_PARAMETERS", $p.language, { fields: { calendar: ["calendar ou id"] } }); };
    LET $person = fn::calendar_person({});
    IF $person == NONE { RETURN fn::error_result("CALENDAR_PERMISSION_DENIED", $p.language, {}); };
    IF !fn::calendar_expected_holds($person, $p.expected) { RETURN fn::error_result("CALENDAR_CHANGED", $p.language, {}); };
    LET $found = IF $p.id IS NONE { fn::calendar_resolve($person, $p.calendar) } ELSE { fn::calendar_collection_open($person, $p.id) };
    IF $found == NONE { RETURN fn::error_result("CALENDAR_NOT_FOUND", $p.language, {}); };
    -- Le sien : toujours chez soi, et son fuseau est celui de l'agenda
    LET $foreign = IF $p.subscribed == false { "subscribed" } ELSE IF $p.own_timezone IS NOT NONE { "own_timezone" } ELSE { NONE };
    IF $found.level = "owner" AND $foreign IS NOT NONE { RETURN fn::error_result("CALENDAR_INVALID_PARAMETERS", $p.language, { fields: object::from_entries([[$foreign, ["owner"]]]) }); };
    LET $pick = |$names: array<string>| object::from_entries($names.filter(|$name| $p[$name] IS NOT NONE OR $name IN $p.clear).map(|$name| [$name, IF $name IN $p.clear { NONE } ELSE { $p[$name] }]));
    LET $changes = array::fold([
        IF $p.subscribed IS NONE { {} } ELSE { { hidden: !$p.subscribed } },
        IF $p.own_timezone IS NONE AND "own_timezone" NOT IN $p.clear { {} } ELSE { { timezone: $p.own_timezone } }
    ], $pick(["name", "description", "color", "sort_order", "availability", "visible", "properties"]), |$acc, $one| object::extend($acc, $one));
    LET $own = $pick(["timezone"]);
    IF !object::is_empty($own) AND $found.level != "owner" { RETURN fn::error_result("CALENDAR_ACCESS_DENIED", $p.language, { field: "timezone" }); };
    -- Nom retiré : l'adresse en tient lieu
    LET $view = (UPDATE ONLY $found.view.id MERGE IF "name" IN $p.clear { object::extend($changes, { name: $found.view.key }) } ELSE { $changes });
    LET $collection = IF object::is_empty($own) { $found.collection } ELSE { (UPDATE ONLY $found.collection.id MERGE $own) };
    IF $view == NONE OR $collection == NONE { THROW "CALENDAR_WRITE_FORBIDDEN"; };
    RETURN fn::result_ok(fn::calendar_project($view, $collection, $found.level));
} COMMENT "Modifie un agenda ({ calendar, ou id (partage ôté de chez soi ou jamais ouvert compris : il reçoit alors sa vue), name, description, color, sort_order, availability (all, attending, none), visible, subscribed (agenda partagé : faux l'ôte de chez soi), own_timezone (son fuseau pour l'agenda d'un autre), timezone, properties (remplace la liste entière), clear : champs effacés, expected }), en entier ou pas du tout ; un champ absent est gardé. Nom, couleur et propriétés sont ceux de la personne ; timezone, au propriétaire seul. Droit : lire l'agenda";

DEFINE FUNCTION OVERWRITE fn::calendar_collection_delete($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        calendar: { checks: [|$v: any| fn::validation_path_segment($v, 255)], required: true },
        if_empty: { checks: [|$v: any| fn::validation_boolean($v)], default: false },
        expected: { checks: [|$v: any| fn::validation_array_objects($v, false), |$v: any| fn::validation_array_length($v, 0, 128)], default: [] },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::error_result("CALENDAR_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field }); };
    LET $p = $report.value;
    LET $person = fn::calendar_person({});
    IF $person == NONE { RETURN fn::error_result("CALENDAR_PERMISSION_DENIED", $p.language, {}); };
    IF !fn::calendar_expected_holds($person, $p.expected) { RETURN fn::error_result("CALENDAR_CHANGED", $p.language, {}); };
    LET $found = fn::calendar_resolve($person, $p.calendar);
    IF $found == NONE { RETURN fn::error_result("CALENDAR_NOT_FOUND", $p.language, {}); };
    -- Partagé : ôté de chez soi seulement (fn::calendar_shared_set le remontre)
    IF $found.level != "owner" {
        IF (UPDATE ONLY $found.view.id SET hidden = true) == NONE { RETURN fn::error_result("CALENDAR_WRITE_FORBIDDEN", $p.language, { table: "calendar_view" }); };
        RETURN fn::result_ok({ collection: $found.collection.id });
    };
    IF $p.if_empty AND $found.collection.object_count > 0 { RETURN fn::error_result("CALENDAR_NOT_EMPTY", $p.language, {}); };
    LET $closed = (UPDATE ONLY $found.collection.id SET state = "deleting");
    IF $closed == NONE { RETURN fn::error_result("CALENDAR_WRITE_FORBIDDEN", $p.language, { table: "calendar_collection" }); };
    DELETE calendar_view WHERE collection = $closed.id;
    RETURN fn::result_ok({ collection: $closed.id });
} COMMENT "Supprime un agenda ({ calendar, if_empty (refuser s'il a des objets, tâches et notes comprises), expected }) : invisible tout de suite, adresse libérée ; ses objets sont effacés ensuite par étapes (fn::calendar_purge). Partagé : masqué chez la personne seulement. CALENDAR_NOT_EMPTY avec if_empty si le sien a encore des objets. Droit : lire l'agenda";

DEFINE FUNCTION OVERWRITE fn::calendar_collection_list($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        tenant: { checks: [|$v: any| fn::validation_record($v, "auth_organization")], required: true },
        identity: { checks: [|$v: any| fn::validation_record($v, "auth_identity")] },
        departed: { checks: [|$v: any| fn::validation_boolean($v)], default: false },
        limit: { checks: [|$v: any| fn::validation_integer($v, 1, 200)], default: 50 },
        start: { checks: [|$v: any| fn::validation_integer($v, 0, 1000000)], default: 0 },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::error_result("CALENDAR_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field }); };
    LET $p = $report.value;
    IF !fn::calendar_can({ action: "manage", tenant: $p.tenant }) { RETURN fn::error_result("CALENDAR_PERMISSION_DENIED", $p.language, {}); };
    LET $rows = (SELECT id, owner, components, object_count, total_size, state, departed_at, created_at, updated_at FROM calendar_collection
        WHERE tenant = $p.tenant AND ($p.identity IS NONE OR owner = $p.identity) AND (!$p.departed OR departed_at IS NOT NONE)
        ORDER BY created_at, id LIMIT $p.limit + 1 START $p.start);
    RETURN fn::result_ok({ items: array::slice($rows, 0, $p.limit), more: array::len($rows) > $p.limit });
} COMMENT "Agendas d'une organisation, pour l'administrateur ({ tenant, identity, departed (seulement ceux d'une personne partie), limit, start }) : { items, more } ; propriétaire, compteurs et état, jamais le nom ni un contenu. Droit : calendar.manage";

DEFINE FUNCTION OVERWRITE fn::calendar_owner_present($collection: object) -> option<bool> {
    IF $collection.owner IS NONE { RETURN false; };
    LET $check = fn::auth_organization_member_check({ organization: <string> $collection.tenant, identity: <string> $collection.owner });
    RETURN IF $check.ok { $check.data.state IS NOT NONE } ELSE { NONE };
} COMMENT "Interne : le propriétaire d'un agenda est-il encore dans l'organisation (adhésion suspendue comprise) ; NONE si l'appelant n'a pas le droit de le savoir";

DEFINE FUNCTION OVERWRITE fn::calendar_collection_transfer($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        collection: { checks: [|$v: any| fn::validation_record($v, "calendar_collection")], required: true },
        identity: { checks: [|$v: any| fn::validation_record($v, "auth_identity")], required: true },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::error_result("CALENDAR_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field }); };
    LET $p = $report.value;
    LET $collection = (SELECT * FROM ONLY $p.collection);
    IF $collection == NONE OR $collection.state != "active" { RETURN fn::error_result("CALENDAR_NOT_FOUND", $p.language, {}); };
    IF !fn::calendar_can({ action: "manage", tenant: $collection.tenant }) { RETURN fn::error_result("CALENDAR_PERMISSION_DENIED", $p.language, {}); };
    LET $member = fn::auth_organization_member_check({ organization: <string> $collection.tenant, identity: <string> $p.identity });
    LET $present = fn::calendar_owner_present($collection);
    IF !$member.ok OR $present IS NONE { RETURN fn::error_result("CALENDAR_PERMISSION_DENIED", $p.language, {}); };
    IF !$member.data.member { RETURN fn::error_result("CALENDAR_INVALID_PARAMETERS", $p.language, { fields: { identity: ["not_member"] } }); };
    -- L'agenda d'une personne présente ne se prend pas : l'administrateur le lirait
    IF $present { RETURN fn::error_result("CALENDAR_OWNER_PRESENT", $p.language, {}); };
    LET $moved = (UPDATE ONLY $collection.id SET owner = $p.identity, departed_at = NONE);
    IF $moved == NONE { RETURN fn::error_result("CALENDAR_WRITE_FORBIDDEN", $p.language, { table: "calendar_collection" }); };
    DELETE calendar_view WHERE collection = $moved.id AND identity IN [$collection.owner, $p.identity];
    CREATE calendar_view CONTENT { tenant: $moved.tenant, identity: $p.identity, collection: $moved.id, key: string::concat("transfert-", <string> record::id($moved.id)), name: "Agenda transféré" };
    RETURN fn::result_ok({ collection: $moved.id, owner: $moved.owner });
} COMMENT "Donne l'agenda d'une personne partie à un membre actif de l'organisation ({ collection, identity }), sans le lire : il apparaît chez lui sous « Agenda transféré ». CALENDAR_OWNER_PRESENT si le propriétaire est encore membre. Droits : calendar.manage et auth.member.read";
