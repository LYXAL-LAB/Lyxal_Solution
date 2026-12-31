-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- FONCTIONS : lectures d'objets et synchronisation
-- MODULE    : lyxal_calendar
-- ============================================================================

DEFINE FUNCTION OVERWRITE fn::calendar_objects_project($rows: array) -> array {
    -- Un seul SELECT pour la page : une fonction ou une fermeture par ligne coûte cinq fois plus
    RETURN (SELECT id AS object, name, uid, component, seq, schedule_seq, size, starts_at, ends_at, recurring, privacy, exact, instances.key AS instances, event_created, event_updated, announced, draft, created_at, updated_at AS modified_at FROM $rows);
} COMMENT "Interne : fiches d'objets rendues à l'appelant, dans l'ordre de $rows";

DEFINE FUNCTION OVERWRITE fn::calendar_object_get_many($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        calendar: { checks: [|$v: any| fn::validation_path_segment($v, 255)], required: true },
        -- Noms gardés tels quels : une espace en tête fait un autre objet
        names: { checks: [|$v: any| fn::validation_array_length($v, 1, 1000), |$v: any| object::extend(fn::validation_array_of_strings($v, true, NONE, 255), { value: $v })], required: true },
        content: { checks: [|$v: any| fn::validation_boolean($v)], default: false },
        max_bytes: { checks: [|$v: any| fn::validation_integer($v, 0, NONE)] },
        person: { checks: [|$v: any| fn::calendar_person_check($v)] },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::error_result("CALENDAR_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field }); };
    LET $p = $report.value;
    LET $person = fn::calendar_person({ person: $p.person });
    IF $person == NONE { RETURN fn::error_result("CALENDAR_PERMISSION_DENIED", $p.language, {}); };
    LET $found = fn::calendar_resolve($person, $p.calendar);
    IF $found == NONE { RETURN fn::error_result("CALENDAR_NOT_FOUND", $p.language, {}); };
    IF $p.person IS NONE AND !fn::calendar_level_allows($found.level, "write") { RETURN fn::error_result("CALENDAR_ACCESS_DENIED", $p.language, {}); };
    LET $home = $found.collection.id;
    -- Un objet introuvable garde sa place, avec son seul nom
    LET $rows = fn::calendar_objects_project($p.names.map(|$name| (SELECT * FROM ONLY calendar_object WHERE collection = $home AND name = $name LIMIT 1) ?? { name: $name }));
    IF !$p.content { RETURN fn::result_ok({ epoch: $found.collection.epoch, level: $found.level, addresses: [], items: (SELECT name, IF object != NONE { $this } AS object FROM $rows) }); };
    -- Tailles relues avec les textes : au-delà de max_bytes, l'objet suivant est rendu sans le sien et clôt la réponse
    LET $kept = IF $p.max_bytes != NONE {
        array::fold($rows, { count: 0, bytes: 0 }, |$acc, $one| {
            LET $bytes = $acc.bytes + ($one.size ?? 0) + ($one.announced ?? 0);
            RETURN IF $bytes > $p.max_bytes { { count: $acc.count, bytes: $bytes } } ELSE { { count: $acc.count + 1, bytes: $bytes } };
        }).count
    } ELSE { array::len($rows) };
    LET $writes = fn::calendar_level_allows($found.level, "write");
    LET $read = (SELECT name, IF object != NONE { $this } AS object, IF object != NONE { type::record("calendar_body", record::id(object)).{ content, sealed_key } } AS body,
        IF $writes AND announced > 0 { type::record("calendar_announced", record::id(object)).{ content, sealed_key } } AS told FROM array::slice($rows, 0, $kept));
    LET $items = array::concat(
        (SELECT name, object, body.content AS content, body.sealed_key AS sealed_key, told AS announced FROM $read),
        (SELECT name, $this AS object, true AS too_long FROM array::slice($rows, $kept, $kept + 1))
    );
    -- L'hôte masque ce que lit quelqu'un qui n'écrit pas : une date refusée par le propriétaire doit rester libre
    LET $owner = $found.collection.owner;
    LET $addresses = IF $owner IS NONE OR $writes { [] } ELSE { fn::calendar_addresses({ identity: $owner, tenant: $found.collection.tenant }) };
    RETURN fn::result_ok({ epoch: $found.collection.epoch, level: $found.level, addresses: $addresses, items: $items });
} COMMENT "Lit des objets par leur nom ({ calendar, names (1 à 1 000), content (texte chiffré et clé scellée compris), max_bytes (octets de texte en tout) }) : { epoch, level, addresses (celles du propriétaire, avec le contenu lu au nom de quelqu'un qui n'écrit pas ; sinon []), items : { name, object (absent : introuvable), content, sealed_key, announced (version que les invités ont, si elle diffère et si la personne écrit dans l'agenda : { content, sealed_key }), too_long } }, dans l'ordre demandé ; le premier texte qui dépasserait max_bytes n'est pas lu (too_long) et clôt la réponse. Une égalité par nom : IN parcourrait tout l'agenda. Droit : écrire dans l'agenda, ou session système au nom de person ({ identity, tenant })";

DEFINE FUNCTION OVERWRITE fn::calendar_object_list($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        calendar: { checks: [|$v: any| fn::validation_path_segment($v, 255)], required: true },
        after: { checks: [|$v: any| fn::validation_path_segment($v, 255)] },
        from: { checks: [|$v: any| fn::validation_datetime($v, NONE, NONE)] },
        until: { checks: [|$v: any| fn::validation_datetime($v, NONE, NONE)] },
        components: { checks: [|$v: any| fn::validation_array_of_strings($v, false, NONE, NONE), |$v: any| $v.map(|$name| fn::validation_enum($name, ["VEVENT", "VTODO", "VJOURNAL"], true)), |$v: any| fn::validation_array_unique($v), |$v: any| fn::validation_array_length($v, 1, 3)] },
        limit: { checks: [|$v: any| fn::validation_integer($v, 1, 1000)], default: 1000 },
        person: { checks: [|$v: any| fn::calendar_person_check($v)] },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::error_result("CALENDAR_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field }); };
    LET $p = $report.value;
    LET $person = fn::calendar_person({ person: $p.person });
    IF $person == NONE { RETURN fn::error_result("CALENDAR_PERMISSION_DENIED", $p.language, {}); };
    LET $found = fn::calendar_resolve($person, $p.calendar);
    IF $found == NONE { RETURN fn::error_result("CALENDAR_NOT_FOUND", $p.language, {}); };
    IF $p.person IS NONE AND !fn::calendar_level_allows($found.level, "write") { RETURN fn::error_result("CALENDAR_ACCESS_DENIED", $p.language, {}); };
    LET $id = $found.collection.id;
    LET $previous_name = $p.after ?? "";
    LET $kinds = $p.components ?? ["VEVENT", "VTODO", "VJOURNAL"];
    LET $room = $p.limit + 1;
    LET $rows = IF $p.from IS NONE AND $p.until IS NONE {
        -- L'index rend les noms dans l'ordre ; avec ORDER BY, LIMIT ne bornerait pas la lecture
        (SELECT * FROM calendar_object WITH INDEX calendar_object_name WHERE collection = $id AND name > $previous_name AND component IN $kinds LIMIT $room)
    } ELSE {
        LET $from = $p.from ?? d"0001-01-01T00:00:00Z";
        LET $until = $p.until ?? d"9999-12-31T23:59:59Z";
        -- Index des fins imposé : une période récente ne relit pas les années passées
        (SELECT * FROM calendar_object WITH INDEX calendar_object_ends WHERE collection = $id AND ends_at >= $from AND starts_at <= $until AND name > $previous_name AND component IN $kinds ORDER BY name LIMIT $room)
    };
    RETURN fn::result_ok({ epoch: $found.collection.epoch, level: $found.level, items: fn::calendar_objects_project(array::slice($rows, 0, $p.limit)), more: array::len($rows) > $p.limit });
} COMMENT "Objets d'un agenda, triés par nom ({ calendar, after (dernier nom reçu), from et until (chacun facultatif : ceux qui peuvent toucher cette période, bornes comprises ; les occurrences se jugent sur le texte), components, limit }) : { epoch, level, items, more }. Droit : écrire dans l'agenda, ou session système au nom de person ({ identity, tenant })";

DEFINE FUNCTION OVERWRITE fn::calendar_changes($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        calendar: { checks: [|$v: any| fn::validation_path_segment($v, 255)], required: true },
        epoch: { checks: [|$v: any| fn::validation_required_string($v, 1, 64)] },
        since: { checks: [|$v: any| fn::validation_integer($v, 0, 9007199254740991)], default: 0 },
        until: { checks: [|$v: any| fn::validation_integer($v, 0, 9007199254740991)] },
        initial: { checks: [|$v: any| fn::validation_boolean($v)], default: false },
        limit: { checks: [|$v: any| fn::validation_integer($v, 1, 1000)], default: 1000 },
        person: { checks: [|$v: any| fn::calendar_person_check($v)] },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::error_result("CALENDAR_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field }); };
    LET $p = $report.value;
    LET $person = fn::calendar_person({ person: $p.person });
    IF $person == NONE { RETURN fn::error_result("CALENDAR_PERMISSION_DENIED", $p.language, {}); };
    LET $found = fn::calendar_resolve($person, $p.calendar);
    IF $found == NONE { RETURN fn::error_result("CALENDAR_NOT_FOUND", $p.language, {}); };
    IF $p.person IS NONE AND !fn::calendar_level_allows($found.level, "write") { RETURN fn::error_result("CALENDAR_ACCESS_DENIED", $p.language, {}); };
    LET $collection = $found.collection;
    LET $until = $p.until ?? $collection.seq;
    IF ($p.epoch IS NOT NONE AND $p.epoch != $collection.epoch) OR (!$p.initial AND ($p.epoch IS NONE OR $p.since < $collection.floor)) OR $p.since > $until OR $until > $collection.seq {
        RETURN fn::error_result("CALENDAR_SYNC_TOKEN_EXPIRED", $p.language, {});
    };
    LET $id = $collection.id;
    LET $since = $p.since;
    LET $room = $p.limit + 1;
    -- L'index rend les numéros dans l'ordre ; avec ORDER BY, LIMIT ne bornerait pas la lecture
    LET $present = (SELECT * FROM calendar_object WITH INDEX calendar_object_seq WHERE collection = $id AND seq > $since AND seq <= $until LIMIT $room);
    LET $gone = IF $p.initial { [] } ELSE { (SELECT name, seq FROM calendar_tombstone WITH INDEX calendar_tombstone_seq WHERE collection = $id AND seq > $since AND seq <= $until AND name IS NOT NONE LIMIT $room) };
    LET $all = array::concat((SELECT name, seq, $this AS object FROM fn::calendar_objects_project($present)), $gone);
    LET $sorted = (SELECT * FROM $all ORDER BY seq);
    -- Un renommage laisse deux lignes au même numéro : la page ne les sépare pas
    LET $cut = IF array::len($sorted) <= $p.limit { NONE } ELSE IF $sorted[$p.limit - 1].seq = $sorted[$p.limit].seq { $p.limit + 1 } ELSE { $p.limit };
    LET $page = IF $cut IS NONE { $sorted } ELSE { array::slice($sorted, 0, $cut) };
    LET $more = array::len($sorted) > array::len($page);
    RETURN fn::result_ok({ epoch: $collection.epoch, level: $found.level, seq: IF $more { array::last($page).seq } ELSE { $until }, until: $until, more: $more, changes: $page });
} COMMENT "Changements d'un agenda depuis un numéro ({ calendar, epoch, since, until (borne haute de la première page, à redonner aux suivantes), initial (première synchronisation : présents seulement), limit }) : { epoch, level, seq (numéro atteint : le prochain since), until, more, changes : { name, seq, object (absent : supprimé) } }, triés par numéro. CALENDAR_SYNC_TOKEN_EXPIRED : autre époque, suppressions oubliées ou numéro inconnu. Droit : écrire dans l'agenda, ou session système au nom de person ({ identity, tenant })";
