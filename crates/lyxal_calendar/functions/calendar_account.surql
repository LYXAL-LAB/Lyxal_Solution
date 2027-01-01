-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- FONCTIONS : comptes d'une personne, changements d'un compte, lecture par identifiant (JMAP)
-- MODULE    : lyxal_calendar
-- ============================================================================
-- Un compte par propriétaire. L'état d'un client est, par agenda, le numéro reçu ; une suppression se
-- dit par l'identifiant, d'où object et create_seq des pierres tombales. La session système ignore les
-- permissions : chaque lecture part des agendas que fn::calendar_readable a laissés passer.
-- Qui n'écrit pas dans un agenda n'en lit rien par sa propre session : l'hôte masque ce qui est privé.
-- Les identifiants sont des records, pas des textes : 50 agendas se contrôlent en 1 ms au lieu de 25.

DEFINE FUNCTION OVERWRITE fn::calendar_readable($person: object, $ids: array, $action: string) -> array {
    LET $tenant = $person.tenant;
    LET $identity = $person.identity;
    LET $collections = (SELECT id, owner, epoch, seq, floor FROM $ids WHERE state = "active" AND tenant = $tenant);
    -- Partages lus une fois pour tous les agendas
    LET $shares = IF $collections.all(|$collection| $collection.owner = $identity) { [] } ELSE {
        LET $grantees = fn::calendar_grantees($person);
        (SELECT out, level FROM calendar_access WHERE in IN $grantees AND tenant = $tenant)
    };
    RETURN $collections.map(|$collection| object::extend($collection, {
        level: IF $collection.owner = $identity { "owner" } ELSE { fn::calendar_best_level($shares.filter(|$share| $share.out = $collection.id).level) }
    })).filter(|$collection| fn::calendar_level_allows($collection.level, $action));
} COMMENT "Interne : parmi ces agendas ($ids), ceux que la personne ($person : { identity, tenant }) peut lire (read) ou modifier (write, $action), ôtés de chez soi compris : { id, owner, epoch, seq, floor, level }";

DEFINE FUNCTION OVERWRITE fn::calendar_account_list($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        person: { checks: [|$v: any| fn::calendar_person_check($v)] },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::error_result("CALENDAR_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field }); };
    LET $p = $report.value;
    LET $person = fn::calendar_person({ person: $p.person });
    IF $person == NONE { RETURN fn::error_result("CALENDAR_PERMISSION_DENIED", $p.language, {}); };
    LET $identity = $person.identity;
    LET $tenant = $person.tenant;
    LET $mine = (SELECT collection.* AS collection, $this AS view, "owner" AS level, name FROM calendar_view WHERE identity = $identity AND tenant = $tenant)
        .filter(|$one| $one.collection.owner = $identity AND $one.collection.state = "active");
    -- Celui qui reçoit ses invitations
    LET $chosen = fn::calendar_inbox_default($person, "VEVENT").id;
    LET $collections = (SELECT collection.owner AS owner, collection.created_at AS created_at, {
        id: collection.id, calendar: view.key, name: view.name ?? name, description: view.description, sort_order: view.sort_order, subscribed: !(view.hidden ?? false), default: collection.id = $chosen,
        level: level, epoch: collection.epoch, seq: collection.seq, floor: collection.floor, object_count: collection.object_count
    } AS calendar FROM array::concat($mine, fn::calendar_shared($person).filter(|$one| $one.collection != NONE AND fn::calendar_level_allows($one.level, "read"))) ORDER BY created_at);
    LET $owners = array::distinct(array::concat([$identity], $collections.owner));
    -- Noms lus par la session système seule
    LET $answers = IF $p.person IS NONE { [] } ELSE {
        array::clump($owners.filter(|$owner| $owner IS NOT NONE), 200).map(|$some| fn::auth_member_names({ organization: <string> $tenant, identities: $some }))
    };
    IF $answers.any(|$one| !$one.ok) { RETURN fn::error_result("CALENDAR_NAMES_UNAVAILABLE", $p.language, {}); };
    LET $names = array::flatten($answers.data);
    RETURN fn::result_ok($owners.map(|$owner| {
        owner: $owner, name: $names.find(|$one| $one.identity = $owner).name, calendars: $collections.filter(|$one| $one.owner = $owner).calendar
    }));
} COMMENT "Comptes d'une personne, un par propriétaire d'agendas qu'elle lit, le sien d'abord, même vide ({}) : [{ owner (NONE : propriétaire supprimé), name (nom affiché, session système seulement ; vide ou absent sans nom), calendars : [{ id, calendar (son adresse ; absente s'il n'a jamais été ouvert), name, description, sort_order, subscribed (faux : ôté de chez soi), default (celui qui reçoit ses invitations), level, epoch, seq, floor, object_count }] }]. Droit : calendar.access, ou session système au nom de person ({ identity, tenant })";

DEFINE FUNCTION OVERWRITE fn::calendar_account_changes($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        calendars: { checks: [|$v: any| fn::validation_array_length($v, 0, 1000), |$v: any| fn::validation_array_objects($v, false),
            |$v: any| object::extend(fn::validation_array_of_records($v.id, "calendar_collection", false), { value: $v }),
            |$v: any| object::extend(fn::validation_array_integers($v.since, 0, 9007199254740991), { value: $v }),
            |$v: any| object::extend(fn::validation_array_integers($v.base, 0, 9007199254740991), { value: $v })], default: [] },
        initial: { checks: [|$v: any| fn::validation_array_length($v, 0, 1000), |$v: any| fn::validation_array_of_records($v, "calendar_collection", false)], default: [] },
        limit: { checks: [|$v: any| fn::validation_integer($v, 1, 5000)], default: 500 },
        person: { checks: [|$v: any| fn::calendar_person_check($v)] },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::error_result("CALENDAR_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field }); };
    LET $p = $report.value;
    LET $ids = array::concat($p.calendars.id, $p.initial);
    IF array::len(array::distinct($ids)) != array::len($ids) { RETURN fn::error_result("CALENDAR_INVALID_PARAMETERS", $p.language, { fields: { calendars: ["duplicate"] } }); };
    LET $person = fn::calendar_person({ person: $p.person });
    IF $person == NONE { RETURN fn::error_result("CALENDAR_PERMISSION_DENIED", $p.language, {}); };
    LET $found = fn::calendar_readable($person, $ids, IF $p.person IS NONE { "write" } ELSE { "read" });
    IF array::len($found) != array::len($ids) { RETURN fn::error_result("CALENDAR_NOT_FOUND", $p.language, {}); };
    LET $given = $p.calendars;
    LET $states = $found.map(|$collection| {
        LET $one = $given.find(|$one| $one.id = $collection.id) ?? { since: 0, base: 0 };
        RETURN { id: $collection.id, seq: $collection.seq, floor: $collection.floor, since: $one.since, base: $one.base, had: IF $one.base > 0 { $one.base } ELSE { $one.since } };
    });
    -- Suppressions oubliées depuis ce que le client avait, ou numéro inconnu
    IF $states.any(|$one| $one.base > $one.since OR $one.since > $one.seq OR ($one.had > 0 AND $one.had < $one.floor)) { RETURN fn::error_result("CALENDAR_SYNC_TOKEN_EXPIRED", $p.language, {}); };
    -- Un agenda entier tient dans la page si son numéro n'a pas avancé de plus que la place restante : un objet par numéro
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
        (SELECT id, seq, create_seq > $base AS arrived, false AS gone FROM calendar_object WITH INDEX calendar_object_seq WHERE collection = $place AND component = "VEVENT" AND seq > $since LIMIT $room),
        (SELECT object AS id, seq, true AS gone FROM calendar_tombstone WITH INDEX calendar_tombstone_seq WHERE collection = $place AND seq > $since AND object IS NOT NONE LIMIT $room)
    ) };
    LET $sorted = (SELECT * FROM $rows ORDER BY seq);
    LET $cut = array::len($sorted) > $fit.left;
    LET $kept = array::slice($sorted, 0, $fit.left);
    LET $parts = $whole.map(|$one| array::concat(
        (SELECT id, seq, create_seq > $one.base AS arrived, false AS gone FROM calendar_object WHERE collection = $one.id AND component = "VEVENT" AND seq > $one.since),
        (SELECT object AS id, seq, true AS gone FROM calendar_tombstone WHERE collection = $one.id AND seq > $one.since AND object IS NOT NONE)
    ));
    LET $all = array::concat(array::flatten($parts), $kept);
    LET $page = {
        present: $all.filter(|$row| !$row.gone), gone: $all.filter(|$row| $row.gone).id,
        reached: array::concat($whole.map(|$one| { id: $one.id, seq: $one.seq }), IF $large == NONE { [] } ELSE { [{ id: $place, seq: IF $cut { array::last($kept).seq } ELSE { $large.seq } }] }),
        more: $cut OR array::len($moved) > $fit.count + (IF $large == NONE { 0 } ELSE { 1 })
    };
    LET $arrived = $page.present.filter(|$row| $row.arrived).id;
    -- Encore un événement d'un agenda du compte : dit de ce côté-là
    LET $gone = array::distinct($page.gone);
    LET $absent = array::complement($gone, (SELECT VALUE id FROM $gone WHERE collection IN $ids AND component = "VEVENT"));
    -- Ce que le client avait se lit sur toutes les pierres tombales de l'objet, pas seulement celles de cette page
    LET $asked = IF $states.any(|$one| $one.base > 0) { array::concat($arrived, $absent) } ELSE { $absent };
    LET $stones = $asked.map(|$id| (SELECT object, collection, seq, create_seq FROM calendar_tombstone WHERE object = $id)).flatten();
    LET $places = array::distinct($stones.collection);
    LET $marks = $states.filter(|$one| $one.id IN $places).map(|$one| {
        LET $rows = (SELECT object, create_seq FROM $stones WHERE collection = $one.id AND seq > $one.base AND create_seq <= $one.since);
        RETURN { received: $rows.object, known: (SELECT VALUE object FROM $rows WHERE create_seq <= $one.base) };
    });
    LET $known = array::flatten($marks.known);
    RETURN fn::result_ok({
        created: array::complement($arrived, $known), updated: array::concat($page.present.filter(|$row| !$row.arrived).id, array::intersect($arrived, $known)),
        destroyed: array::intersect($absent, array::flatten($marks.received)), reached: $page.reached, more: $page.more
    });
} COMMENT "Changements des événements d'un compte ({ calendars : [{ id, since (numéro reçu), base (numéro du début : celui de l'état d'où est partie une suite de pages, 0 pour un agenda neuf) }] (1 000 au plus), initial : agendas dont le client n'a rien, limit (500 ; 5 000 au plus) }) : { created, updated, destroyed (identifiants), reached : [{ id, seq }] (agendas qui ont avancé : leur prochain since), more (rappeler avec les mêmes base ; à la fin, base = since) }. calendars et initial donnent tous les agendas du compte : un objet déplacé de l'un à l'autre est modifié. Les tâches et les notes ne sont jamais dites ; un événement qui en devient une est supprimé. Une page peut être vide. CALENDAR_NOT_FOUND : un agenda n'est plus lisible ; CALENDAR_SYNC_TOKEN_EXPIRED : suppressions oubliées depuis, ou numéro inconnu. Droit : écrire dans chaque agenda, ou session système au nom de person ({ identity, tenant })";

DEFINE FUNCTION OVERWRITE fn::calendar_object_find($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        objects: { checks: [|$v: any| fn::validation_array_length($v, 1, 500), |$v: any| fn::validation_array_of_records($v, "calendar_object", false)], required: true },
        content: { checks: [|$v: any| fn::validation_boolean($v)], default: false },
        max_bytes: { checks: [|$v: any| fn::validation_integer($v, 0, NONE)] },
        person: { checks: [|$v: any| fn::calendar_person_check($v)] },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::error_result("CALENDAR_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field }); };
    LET $p = $report.value;
    LET $person = fn::calendar_person({ person: $p.person });
    IF $person == NONE { RETURN fn::error_result("CALENDAR_PERMISSION_DENIED", $p.language, {}); };
    LET $given = $p.objects;
    LET $places = array::distinct(SELECT VALUE collection FROM $given);
    LET $collections = (SELECT id, level, epoch, IF !$p.content OR owner IS NONE OR fn::calendar_level_allows(level, "write") { [] } ELSE { fn::calendar_addresses({ identity: owner, tenant: $person.tenant }) } AS addresses FROM fn::calendar_readable($person, $places, IF $p.person IS NONE { "write" } ELSE { "read" }));
    LET $open = $collections.id;
    -- Un objet inconnu ou interdit garde sa place, avec son seul identifiant
    LET $rows = (SELECT object AS id, IF name != NONE { object.collection } AS collection, IF name != NONE { $this } AS object
        FROM fn::calendar_objects_project($given.map(|$id| (SELECT * FROM ONLY $id WHERE collection IN $open) ?? { id: $id })));
    IF !$p.content { RETURN fn::result_ok({ calendars: $collections, items: $rows }); };
    -- Tailles relues avec les textes : au-delà de max_bytes, l'objet suivant est rendu sans le sien et clôt la réponse
    LET $kept = IF $p.max_bytes != NONE {
        array::fold($rows, { count: 0, bytes: 0 }, |$acc, $one| {
            LET $bytes = $acc.bytes + ($one.object.size ?? 0);
            RETURN IF $bytes > $p.max_bytes { { count: $acc.count, bytes: $bytes } } ELSE { { count: $acc.count + 1, bytes: $bytes } };
        }).count
    } ELSE { array::len($rows) };
    LET $read = (SELECT id, collection, object, IF object != NONE { type::record("calendar_body", record::id(id)).{ content, sealed_key } } AS body FROM array::slice($rows, 0, $kept));
    LET $items = array::concat(
        (SELECT id, collection, object, body.content AS content, body.sealed_key AS sealed_key FROM $read),
        (SELECT id, collection, object, true AS too_long FROM array::slice($rows, $kept, $kept + 1))
    );
    RETURN fn::result_ok({ calendars: $collections, items: $items });
} COMMENT "Lit des objets par leur identifiant ({ objects (1 à 500), content (texte chiffré et clé scellée compris), max_bytes (octets de texte en tout) }) : { calendars : [{ id, level, epoch, addresses }] (agendas lus), items : [{ id, collection, object, content, sealed_key, too_long }] }, dans l'ordre demandé ; inconnu et interdit : id seul ; le premier texte qui dépasserait max_bytes n'est pas lu (too_long) et clôt la réponse. Droit : écrire dans l'agenda de chacun, ou session système au nom de person ({ identity, tenant })";
