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
    LET $collections = (SELECT id, owner, epoch, seq, floor, object_count FROM $ids WHERE state = "active" AND tenant = $tenant);
    -- Partages lus une fois pour tous les agendas
    LET $shares = IF $collections.all(|$collection| $collection.owner = $identity) { [] } ELSE {
        LET $grantees = fn::calendar_grantees($person);
        (SELECT out, level FROM calendar_access WHERE in IN $grantees AND tenant = $tenant)
    };
    RETURN $collections.map(|$collection| object::extend($collection, {
        level: IF $collection.owner = $identity { "owner" } ELSE { fn::calendar_best_level($shares.filter(|$share| $share.out = $collection.id).level) }
    })).filter(|$collection| fn::calendar_level_allows($collection.level, $action));
} COMMENT "Interne : parmi ces agendas ($ids), ceux que la personne ($person : { identity, tenant }) peut lire (read) ou modifier (write, $action), ôtés de chez soi compris : { id, owner, epoch, seq, floor, object_count, level }";

DEFINE FUNCTION OVERWRITE fn::calendar_alarm_properties() -> array {
    RETURN ["{urn:ietf:params:xml:ns:caldav}default-alarm-vevent-datetime", "{urn:ietf:params:xml:ns:caldav}default-alarm-vevent-date"];
} COMMENT "Interne : noms des propriétés qui rangent les alarmes par défaut d'un agenda";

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
    LET $personal_seq = (SELECT VALUE personal_seq FROM ONLY calendar_inbox WHERE identity = $identity AND tenant = $tenant LIMIT 1) ?? 0;
    LET $alarms = fn::calendar_alarm_properties();
    -- Celui qui reçoit ses invitations
    LET $chosen = fn::calendar_inbox_default($person, "VEVENT").id;
    LET $collections = (SELECT collection.owner AS owner, collection.created_at AS created_at, {
        id: collection.id, calendar: view.key, name: view.name ?? name, color: view.color, sort_order: view.sort_order, subscribed: !(view.hidden ?? false), default: collection.id = $chosen,
        visible: view.visible ?? true, timezone: view.timezone ?? collection.timezone,
        -- Jusqu'à 80 Kio par agenda : lus à la demande (fn::calendar_account_details)
        details: string::slice(crypto::blake3(<string> [view.description, (view.properties ?? []).filter(|$one| $one.name IN $alarms)]), 0, 16),
        -- Seuls ses propres agendas disent si une personne est occupée
        availability: IF level = "owner" { view.availability } ELSE { "none" },
        level: level, epoch: collection.epoch, seq: collection.seq, floor: collection.floor
    } AS calendar FROM array::concat($mine, fn::calendar_shared($person).filter(|$one| $one.collection != NONE AND fn::calendar_level_allows($one.level, "read"))) WHERE collection.components CONTAINS "VEVENT" ORDER BY created_at);
    LET $owners = array::distinct(array::concat([$identity], $collections.owner));
    -- Noms lus par la session système seule
    LET $answers = IF $p.person IS NONE { [] } ELSE {
        array::clump($owners.filter(|$owner| $owner IS NOT NONE), 200).map(|$some| fn::auth_member_names({ organization: <string> $tenant, identities: $some }))
    };
    IF $answers.any(|$one| !$one.ok) { RETURN fn::error_result("CALENDAR_NAMES_UNAVAILABLE", $p.language, {}); };
    LET $names = array::flatten($answers.data);
    RETURN fn::result_ok($owners.map(|$owner| {
        owner: $owner, name: $names.find(|$one| $one.identity = $owner).name, personal_seq: $personal_seq, calendars: $collections.filter(|$one| $one.owner = $owner).calendar
    }));
} COMMENT "Comptes d'une personne, un par propriétaire d'agendas qu'elle lit, le sien d'abord, même vide ({}) : [{ owner (NONE : propriétaire supprimé), name (nom affiché, session système seulement ; vide ou absent sans nom), personal_seq (dernier numéro de ses valeurs personnelles), calendars : [{ id, calendar (son adresse ; absente s'il n'a jamais été ouvert), name, color, sort_order, subscribed (faux : ôté de chez soi), default (celui qui reçoit ses invitations), visible, timezone (le sien, sinon celui de l'agenda), details (empreinte de sa description et de ses alarmes par défaut, rendues par fn::calendar_account_details), availability (none pour l'agenda d'un autre), level, epoch, seq, floor }] }], sans les agendas qui n'acceptent pas d'événements. Le nombre d'objets n'est pas dit : il compterait les événements secrets. Droit : calendar.access, ou session système au nom de person ({ identity, tenant })";

DEFINE FUNCTION OVERWRITE fn::calendar_account_details($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        calendars: { checks: [|$v: any| fn::validation_array_length($v, 1, 50), |$v: any| fn::validation_array_of_records($v, "calendar_collection", false)], required: true },
        person: { checks: [|$v: any| fn::calendar_person_check($v)] },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::error_result("CALENDAR_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field }); };
    LET $p = $report.value;
    LET $person = fn::calendar_person({ person: $p.person });
    IF $person == NONE { RETURN fn::error_result("CALENDAR_PERMISSION_DENIED", $p.language, {}); };
    LET $identity = $person.identity;
    LET $tenant = $person.tenant;
    LET $alarms = fn::calendar_alarm_properties();
    LET $readable = fn::calendar_readable($person, $p.calendars, "read").id;
    LET $views = (SELECT collection, description, properties FROM calendar_view WHERE identity = $identity AND tenant = $tenant AND collection IN $readable);
    RETURN fn::result_ok($readable.map(|$id| {
        LET $view = $views.find(|$one| $one.collection = $id);
        RETURN { id: $id, description: $view.description, alarms: ($view.properties ?? []).filter(|$one| $one.name IN $alarms) };
    }));
} COMMENT "Ce que fn::calendar_account_list ne dit que par son empreinte, pour 50 agendas au plus ({ calendars, person }) : [{ id, description, alarms ([{ name, value }] : alarmes par défaut, telles que reçues) }], sans ceux que la personne ne lit pas ou plus. Droit : calendar.access, ou session système au nom de person ({ identity, tenant })";

DEFINE FUNCTION OVERWRITE fn::calendar_changes_expand($rows: array, $base: int) -> array {
    -- Presque aucun objet n'a de dates sans leur série : une ligne par objet, sans fermeture
    LET $plain = (SELECT id, NONE AS instance, id AS key, seq, create_seq > $base AS arrived, false AS gone FROM $rows WHERE instances IS NONE);
    LET $several = $rows.filter(|$row| $row.instances IS NOT NONE);
    IF array::is_empty($several) { RETURN $plain; };
    RETURN array::concat($plain, $several.map(|$row| $row.instances.map(|$one| {
        id: $row.id, instance: $one.key, key: [$row.id, $one.key], seq: $row.seq, arrived: $one.create_seq > $base, gone: false
    })).flatten());
} COMMENT "Interne : événements JMAP de ces fiches ($rows : { id, instances, seq, create_seq }), un par date reçue sans sa série : [{ id, instance, key (ce qui le distingue), seq, arrived (arrivé après $base), gone }]";

DEFINE FUNCTION OVERWRITE fn::calendar_privacies($mine: bool) -> array {
    RETURN IF $mine { ["public", "private", "secret"] } ELSE { ["public", "private"] };
} COMMENT "Interne : classes d'événements dont une personne apprend l'existence, propriétaire de l'agenda ($mine) ou non. Une liste, pas un OR : dans une fermeture, SurrealDB 3.3.4 abandonne alors l'index imposé, et l'ordre avec lui";

DEFINE FUNCTION OVERWRITE fn::calendar_changes_read($states: array, $limit: int) -> object {
    -- Un agenda entier est lu si son numéro n'a pas avancé de plus que la place restante : un objet par numéro au plus. Le
    -- premier qui n'y tient pas est lu à part, borné, et clôt la page : dans une fermeture, ou avec ORDER BY, LIMIT ne borne pas
    -- la lecture ; l'index rend les numéros dans l'ordre
    LET $moved = $states.filter(|$one| $one.since < $one.seq).map(|$one| object::extend($one, { seen: fn::calendar_privacies($one.mine), stones: IF $one.mine { [false, true] } ELSE { [false] } }));
    LET $fit = array::fold($moved, { left: $limit, count: 0, open: true }, |$acc, $one| {
        LET $left = $acc.left - ($one.seq - $one.since);
        RETURN IF $acc.open AND $left >= 0 { { left: $left, count: $acc.count + 1, open: true } } ELSE { object::extend($acc, { open: false }) };
    });
    LET $whole = array::slice($moved, 0, $fit.count);
    LET $parts = $whole.map(|$one| { place: $one.id, rows: array::concat(
        fn::calendar_changes_expand((SELECT id, seq, create_seq, instances FROM calendar_object WHERE collection = $one.id AND component = "VEVENT" AND seq > $one.since AND privacy IN $one.seen), $one.base),
        (SELECT object AS id, instance, IF instance IS NONE { object } ELSE { [object, instance] } AS key, seq, false AS arrived, true AS gone FROM calendar_tombstone WHERE collection = $one.id AND seq > $one.since AND object IS NOT NONE AND secret IN $one.stones)
    ) });
    -- Une ligne de plus que la place restante : une lecture coupée se voit toujours, au numéro où elle s'arrête
    LET $room = $limit - array::len(array::flatten($parts.rows)) + 1;
    LET $large = IF $room > 1 { $moved[$fit.count] } ELSE { NONE };
    LET $place = $large.id;
    LET $since = $large.since;
    LET $seen = $large.seen;
    LET $stones = $large.stones;
    LET $tail = IF $large == NONE { [] } ELSE { [{ place: $place, rows: array::concat(
        fn::calendar_changes_expand((SELECT id, seq, create_seq, instances FROM calendar_object WITH INDEX calendar_object_seq WHERE collection = $place AND component = "VEVENT" AND seq > $since AND privacy IN $seen LIMIT $room), $large.base),
        (SELECT object AS id, instance, IF instance IS NONE { object } ELSE { [object, instance] } AS key, seq, false AS arrived, true AS gone FROM calendar_tombstone WITH INDEX calendar_tombstone_seq WHERE collection = $place AND seq > $since AND object IS NOT NONE AND secret IN $stones LIMIT $room)
    ) }] };
    LET $all = array::concat($parts, $tail);
    LET $fits = array::len(array::flatten($all.rows)) <= $limit;
    IF $fits { RETURN { rows: array::flatten($all.rows), reached: array::slice($moved, 0, array::len($all)).map(|$one| { id: $one.id, seq: $one.seq }), more: array::len($moved) > array::len($all) }; };
    -- Coupée entre deux numéros : ce qu'une même écriture a changé reste ensemble
    LET $cut = array::fold($all, { rows: [], reached: [], open: true }, |$acc, $one| {
        IF !$acc.open { RETURN $acc; };
        LET $left = $limit - array::len($acc.rows);
        LET $state = $moved.find(|$state| $state.id = $one.place);
        IF array::len($one.rows) <= $left { RETURN { rows: array::concat($acc.rows, $one.rows), reached: array::append($acc.reached, { id: $one.place, seq: $state.seq }), open: true }; };
        LET $sorted = (SELECT * FROM $one.rows ORDER BY seq);
        LET $first = $sorted[$left].seq;
        LET $kept = $sorted.filter(|$row| $row.seq < $first);
        RETURN { rows: array::concat($acc.rows, $kept), reached: IF array::is_empty($kept) { $acc.reached } ELSE { array::append($acc.reached, { id: $one.place, seq: array::last($kept).seq }) }, open: false };
    });
    RETURN { rows: $cut.rows, reached: $cut.reached, more: true };
} COMMENT "Interne : lignes changées de ces agendas ($states : [{ id, seq, since, base, mine (la personne en est propriétaire) }]), $limit au plus, sans les événements secrets d'un autre : { rows (fn::calendar_changes_expand, et ce qui est parti), reached : [{ id, seq }], more }. Rien de lu ni d'atteint, et more : un seul objet dépasse la page";

DEFINE FUNCTION OVERWRITE fn::calendar_changes_personal($person: object, $places: array, $since: int, $limit: int) -> object {
    LET $identity = $person.identity;
    LET $tenant = $person.tenant;
    LET $room = $limit + 1;
    LET $rows = (SELECT object, collection, seq FROM calendar_personal WITH INDEX calendar_personal_seq WHERE identity = $identity AND tenant = $tenant AND seq > $since LIMIT $room);
    LET $objects = array::slice($rows, 0, $limit).filter(|$row| $row.collection IN $places).object;
    LET $forms = fn::calendar_changes_expand((SELECT id, seq, create_seq, instances FROM $objects WHERE component = "VEVENT" AND privacy != "secret"), 0);
    LET $more = array::len($rows) > $limit;
    RETURN { rows: $forms, seq: IF $more { $rows[$limit - 1].seq } ELSE { NONE }, more: $more };
} COMMENT "Interne : événements de ces agendas ($places) où les valeurs personnelles de $person ont changé après $since, $limit lignes au plus : { rows, seq (numéro atteint ; absent : le dernier), more }";

DEFINE FUNCTION OVERWRITE fn::calendar_account_changes($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        calendars: { checks: [|$v: any| fn::validation_array_length($v, 0, 1000), |$v: any| fn::validation_array_objects($v, false),
            |$v: any| object::extend(fn::validation_array_of_records($v.id, "calendar_collection", false), { value: $v }),
            |$v: any| object::extend(fn::validation_array_integers($v.since, 0, 9007199254740991), { value: $v }),
            |$v: any| object::extend(fn::validation_array_integers($v.base, 0, 9007199254740991), { value: $v })], default: [] },
        initial: { checks: [|$v: any| fn::validation_array_length($v, 0, 1000), |$v: any| fn::validation_array_of_records($v, "calendar_collection", false)], default: [] },
        personal: { checks: [|$v: any| fn::validation_integer($v, 0, 9007199254740991)] },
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
        RETURN { id: $collection.id, mine: $collection.level = "owner", seq: $collection.seq, floor: $collection.floor, since: $one.since, base: $one.base, had: IF $one.base > 0 { $one.base } ELSE { $one.since } };
    });
    LET $identity = $person.identity;
    LET $tenant = $person.tenant;
    LET $personal_seq = IF $p.personal IS NONE { 0 } ELSE { (SELECT VALUE personal_seq FROM ONLY calendar_inbox WHERE identity = $identity AND tenant = $tenant LIMIT 1) ?? 0 };
    -- Suppressions oubliées depuis ce que le client avait, ou numéro inconnu
    IF $states.any(|$one| $one.base > $one.since OR $one.since > $one.seq OR ($one.had > 0 AND $one.had < $one.floor)) OR ($p.personal ?? 0) > $personal_seq { RETURN fn::error_result("CALENDAR_SYNC_TOKEN_EXPIRED", $p.language, {}); };
    LET $page = fn::calendar_changes_read($states, $p.limit);
    IF $page.more AND array::is_empty($page.reached) { RETURN fn::error_result("CALENDAR_SYNC_TOKEN_EXPIRED", $p.language, {}); };
    -- Valeurs personnelles : une fois les agendas finis, dans la place qui reste
    LET $room = $p.limit - array::len($page.rows);
    LET $behind = $p.personal IS NOT NONE AND $p.personal < $personal_seq;
    LET $mine = IF $page.more OR !$behind OR $room = 0 { { rows: [], seq: $p.personal, more: $behind } } ELSE { fn::calendar_changes_personal($person, $states.filter(|$one| !$one.mine).id, $p.personal, $room) };
    LET $present = $page.rows.filter(|$row| !$row.gone);
    LET $gone = $page.rows.filter(|$row| $row.gone);
    LET $arrived = $present.filter(|$row| $row.arrived).key;
    -- Encore un événement d'un agenda du compte : dit de ce côté-là
    LET $objects = array::distinct($gone.id);
    LET $own = $states.filter(|$one| $one.mine).id;
    LET $there = fn::calendar_changes_expand((SELECT id, seq, create_seq, instances FROM $objects WHERE collection IN $ids AND component = "VEVENT" AND (privacy != "secret" OR collection IN $own)), 0);
    LET $absent = array::complement(array::distinct($gone.key), $there.key);
    -- Ce que le client avait se lit sur toutes les pierres tombales de l'objet, pas seulement celles de cette page
    LET $asked = array::distinct(array::concat($gone.id, IF $states.any(|$one| $one.base > 0) { $present.filter(|$row| $row.arrived).id } ELSE { [] }));
    LET $stones = $asked.map(|$id| (SELECT IF instance IS NONE { object } ELSE { [object, instance] } AS key, collection, seq, create_seq, secret FROM calendar_tombstone WHERE object = $id)).flatten();
    LET $places = array::distinct($stones.collection);
    LET $marks = $states.filter(|$one| $one.id IN $places).map(|$one| {
        LET $rows = (SELECT key, create_seq FROM $stones WHERE collection = $one.id AND seq > $one.base AND create_seq <= $one.since AND ($one.mine OR !secret));
        RETURN { received: $rows.key, known: (SELECT VALUE key FROM $rows WHERE create_seq <= $one.base) };
    });
    LET $known = array::flatten($marks.known);
    LET $received = array::flatten($marks.received);
    LET $created = array::complement($arrived, $known);
    LET $updated = array::concat($present.filter(|$row| !$row.arrived).key, array::intersect($arrived, $known));
    RETURN fn::result_ok({
        created: fn::calendar_changes_names($created), updated: fn::calendar_changes_names(array::concat($updated, array::complement($mine.rows.key, array::concat($created, $updated)))),
        destroyed: fn::calendar_changes_names(array::intersect($absent, $received)), reached: $page.reached, personal: $mine.seq ?? $personal_seq, more: $page.more OR $mine.more
    });
} COMMENT "Changements des événements d'un compte ({ calendars : [{ id, since (numéro reçu), base (numéro du début : celui de l'état d'où est partie une suite de pages, 0 pour un agenda neuf) }] (1 000 au plus), initial : agendas dont le client n'a rien, personal : numéro reçu des valeurs personnelles de la personne (absent : non demandées), limit (500 ; 5 000 au plus) }) : { created, updated, destroyed ([{ id, instance (date reçue sans sa série) }]), reached : [{ id, seq }] (agendas qui ont avancé : leur prochain since), personal (numéro atteint), more (rappeler avec les mêmes base ; à la fin, base = since) }. calendars et initial donnent tous les agendas du compte : un objet déplacé de l'un à l'autre est modifié. Les tâches et les notes ne sont jamais dites, ni les événements secrets d'un autre ; ce qui change de nature est supprimé, puis créé. Une page peut être vide. CALENDAR_NOT_FOUND : un agenda n'est plus lisible ; CALENDAR_SYNC_TOKEN_EXPIRED : suppressions oubliées depuis, numéro inconnu, ou un objet à lui seul plus grand que la page. Droit : écrire dans chaque agenda, ou session système au nom de person ({ identity, tenant })";

DEFINE FUNCTION OVERWRITE fn::calendar_changes_names($keys: array) -> array {
    RETURN $keys.map(|$key| IF type::is_record($key) { { id: $key, instance: NONE } } ELSE { { id: $key[0], instance: $key[1] } });
} COMMENT "Interne : événements que désignent ces clés (fn::calendar_changes_expand) : [{ id, instance }]";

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
    LET $collections = (SELECT id, level, epoch, IF !$p.content OR owner IS NONE OR level = "owner" { [] } ELSE { fn::calendar_addresses({ identity: owner, tenant: $person.tenant }) } AS addresses FROM fn::calendar_readable($person, $places, IF $p.person IS NONE { "write" } ELSE { "read" }));
    LET $open = $collections.id;
    LET $own = $collections.filter(|$one| $one.level = "owner").id;
    LET $writable = $collections.filter(|$one| fn::calendar_level_allows($one.level, "write")).id;
    -- Un objet inconnu, interdit ou secret garde sa place, avec son seul identifiant
    -- Un SELECT par étape : une fermeture par ligne recopie toute la page
    LET $asked = (SELECT VALUE (SELECT * FROM ONLY $parent.id WHERE collection IN $open AND (privacy != "secret" OR collection IN $own)) ?? { id: id } FROM $given.map(|$id| { id: $id }));
    LET $rows = (SELECT object AS id, IF name != NONE { object.collection } AS collection, IF name != NONE { $this } AS object
        FROM fn::calendar_objects_project($asked));
    IF !$p.content { RETURN fn::result_ok({ calendars: $collections, items: $rows }); };
    LET $identity = $person.identity;
    -- Ce que pèse chaque objet avec ses textes : au-delà de max_bytes, l'objet suivant est rendu sans le sien et clôt la réponse.
    -- Un SELECT dans une fermeture lit toute la fiche : les valeurs de la personne ne sont lues que jusque-là, une à une, chacune
    -- demandée par son propre paramètre ($parent dans un WHERE n'emploie aucun index). Leurs textes, pour les seuls objets gardés
    LET $most = $p.max_bytes;
    LET $sizes = (SELECT id, (object.size ?? 0) + (object.announced ?? 0) AS size, object != NONE AND collection NOT IN $own AS shared FROM $rows);
    LET $fit = array::fold($sizes, { count: 0, bytes: 0, open: true, mine: [] }, |$acc, $one| {
        IF !$acc.open { RETURN $acc; };
        LET $id = $one.id;
        LET $personal = IF $one.shared { (SELECT id, size FROM ONLY calendar_personal WITH INDEX calendar_personal_object WHERE object = $id AND identity = $identity LIMIT 1) } ELSE { NONE };
        LET $bytes = $acc.bytes + $one.size + ($personal.size ?? 0);
        IF $most != NONE AND $bytes > $most { RETURN object::extend($acc, { open: false }); };
        RETURN { count: $acc.count + 1, bytes: $bytes, open: true, mine: IF $personal = NONE { $acc.mine } ELSE { array::append($acc.mine, [<string> $id, $personal.id]) } };
    });
    LET $kept = $fit.count;
    LET $mine = object::from_entries($fit.mine);
    LET $read = (SELECT id, collection, object,
            IF object != NONE { type::record("calendar_body", record::id(id)).{ content, sealed_key } } AS body,
            IF object.announced > 0 AND collection IN $writable { type::record("calendar_announced", record::id(id)).{ content, sealed_key } } AS announced,
            $mine[<string> id].{ id, seq, content, sealed_key } AS personal
        FROM array::slice($rows, 0, $kept));
    LET $items = array::concat(
        (SELECT id, collection, object, body.content AS content, body.sealed_key AS sealed_key, announced, personal FROM $read),
        (SELECT id, collection, object, true AS too_long FROM array::slice($rows, $kept, $kept + 1))
    );
    RETURN fn::result_ok({ calendars: $collections, items: $items });
} COMMENT "Lit des objets par leur identifiant ({ objects (1 à 500), content (texte chiffré et clé scellée compris), max_bytes (octets de texte en tout, valeurs de la personne comprises) }) : { calendars : [{ id, level, epoch, addresses (avec les textes : celles du propriétaire de l'agenda d'un autre) }] (agendas lus), items : [{ id, collection, object, content, sealed_key, announced (version que les invités ont, si elle diffère et si la personne écrit dans l'agenda : { content, sealed_key }), personal (ses valeurs sur l'événement d'un autre : { id, seq, content, sealed_key }), too_long }] }, dans l'ordre demandé ; inconnu, interdit ou secret d'un autre : id seul ; le premier texte qui dépasserait max_bytes n'est pas lu (too_long) et clôt la réponse. Droit : écrire dans l'agenda de chacun, ou session système au nom de person ({ identity, tenant })";

DEFINE FUNCTION OVERWRITE fn::calendar_objects_light($rows: array) -> array {
    -- Un seul SELECT pour la page : une fonction ou une fermeture par ligne coûte cinq fois plus
    RETURN (SELECT id, collection, uid, starts_at, ends_at, recurring, exact, instances.key AS instances, privacy, event_created, event_updated, size, clear_bytes, seq FROM $rows);
} COMMENT "Interne : événements légers rendus par fn::calendar_object_scan, dans l'ordre de $rows";

DEFINE FUNCTION OVERWRITE fn::calendar_objects_page($calendars: array, $rows: array, $next: any, $most: int) -> object {
    IF math::sum($rows.clear_bytes) <= $most { RETURN { items: $rows, next: $next }; };
    -- Coupée : dans l'ordre des agendas puis des numéros, pour reprendre après le dernier rendu
    LET $sorted = (SELECT *, array::find_index($calendars, collection) AS rank FROM $rows ORDER BY rank, seq);
    LET $count = array::fold($sorted.clear_bytes, { count: 0, bytes: 0 }, |$acc, $bytes| {
        LET $sum = $acc.bytes + $bytes;
        RETURN { count: IF $acc.count = 0 OR $sum <= $most { $acc.count + 1 } ELSE { $acc.count }, bytes: $sum };
    }).count;
    LET $items = (SELECT * OMIT rank FROM array::slice($sorted, 0, $count));
    LET $last = array::last($items);
    RETURN { items: $items, next: IF $count = array::len($sorted) { $next } ELSE { { calendar: $last.collection, seq: $last.seq } } };
} COMMENT "Interne : page d'événements légers ($rows) ramenée à $most octets en clair (clear_bytes), un événement au moins ; $next : suite de la page entière ; $calendars : ordre des agendas";

DEFINE FUNCTION OVERWRITE fn::calendar_object_scan($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        calendars: { checks: [|$v: any| fn::validation_array_length($v, 1, 1000), |$v: any| fn::validation_array_of_records($v, "calendar_collection", false)], required: true },
        from: { checks: [|$v: any| fn::validation_datetime($v, NONE, NONE)] },
        until: { checks: [|$v: any| fn::validation_datetime($v, NONE, NONE)] },
        uid: { checks: [|$v: any| fn::validation_required_string($v, 1, 1024)] },
        after: { checks: [|$v: any| fn::validation_fields_execute($v, {
            calendar: { checks: [|$x: any| object::extend(fn::validation_array_of_records([$x], "calendar_collection", false), { value: $x })], required: true }, seq: { checks: [|$x: any| fn::validation_integer($x, 0, 9007199254740991)], required: true }
        }, "reject")] },
        limit: { checks: [|$v: any| fn::validation_integer($v, 1, 5000)], default: 5000 },
        max_bytes: { checks: [|$v: any| fn::validation_integer($v, 1, 2097152)], default: 2097152 },
        person: { checks: [|$v: any| fn::calendar_person_check($v)] },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::error_result("CALENDAR_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field }); };
    LET $p = $report.value;
    LET $ids = $p.calendars;
    IF array::len(array::distinct($ids)) != array::len($ids) { RETURN fn::error_result("CALENDAR_INVALID_PARAMETERS", $p.language, { fields: { calendars: ["duplicate"] } }); };
    IF $p.after IS NOT NONE AND $p.after.calendar NOT IN $ids { RETURN fn::error_result("CALENDAR_INVALID_PARAMETERS", $p.language, { fields: { after: ["unknown"] } }); };
    LET $person = fn::calendar_person({ person: $p.person });
    IF $person == NONE { RETURN fn::error_result("CALENDAR_PERMISSION_DENIED", $p.language, {}); };
    LET $found = fn::calendar_readable($person, $ids, IF $p.person IS NONE { "write" } ELSE { "read" });
    IF array::len($found) != array::len($ids) { RETURN fn::error_result("CALENDAR_NOT_FOUND", $p.language, {}); };
    LET $from_index = IF $p.after IS NONE { 0 } ELSE { array::find_index($ids, $p.after.calendar) };
    LET $since = $p.after.seq ?? 0;
    LET $own = $found.filter(|$one| $one.level = "owner").id;
    IF $p.uid IS NOT NONE {
        LET $uid = $p.uid;
        LET $holders = array::flatten(array::slice($ids, $from_index).map(|$place| (SELECT * FROM calendar_object WHERE collection = $place AND uid = $uid AND component = "VEVENT" AND (privacy != "secret" OR $place IN $own) LIMIT 1)));
        LET $rest = $holders.filter(|$one| $one.collection != $p.after.calendar OR $one.seq > $since);
        RETURN fn::result_ok(fn::calendar_objects_page($ids, fn::calendar_objects_light($rest), NONE, $p.max_bytes));
    };
    LET $order = array::slice($ids, $from_index).map(|$id| {
        LET $one = $found.find(|$one| $one.id = $id);
        LET $start = IF $id = $p.after.calendar { $since } ELSE { 0 };
        RETURN { id: $id, seen: fn::calendar_privacies($id IN $own), since: $start, most: math::min([$one.object_count, $one.seq - $start]) };
    });
    LET $room = $p.limit + 1;
    IF $p.from IS NOT NONE OR $p.until IS NOT NONE {
        LET $from = $p.from ?? d"0001-01-01T00:00:00Z";
        LET $until = $p.until ?? d"9999-12-31T23:59:59Z";
        -- Index des fins imposé : une période récente ne relit pas les années passées
        LET $rows = array::flatten($order.filter(|$one| $one.most > 0).map(|$one| (SELECT * FROM calendar_object WITH INDEX calendar_object_ends
            WHERE collection = $one.id AND ends_at >= $from AND starts_at <= $until AND component = "VEVENT" AND seq > $one.since AND privacy IN $one.seen ORDER BY seq LIMIT $room)));
        LET $page = array::slice($rows, 0, $p.limit);
        LET $last = array::last($page);
        LET $next = IF array::len($rows) > $p.limit { { calendar: $last.collection, seq: $last.seq } } ELSE { NONE };
        RETURN fn::result_ok(fn::calendar_objects_page($ids, fn::calendar_objects_light($page), $next, $p.max_bytes));
    };
    -- Agendas qui tiennent entiers dans la page, puis le premier qui déborde, lu à part et borné : dans une fermeture, ou avec
    -- ORDER BY, LIMIT ne borne pas la lecture ; l'index rend les numéros dans l'ordre
    LET $fit = array::fold($order, { left: $p.limit, count: 0, open: true }, |$acc, $one| {
        LET $left = $acc.left - $one.most;
        RETURN IF $acc.open AND $left >= 0 { { left: $left, count: $acc.count + 1, open: true } } ELSE { object::extend($acc, { open: false }) };
    });
    LET $whole = array::flatten(array::slice($order, 0, $fit.count).filter(|$one| $one.most > 0).map(|$one| (SELECT * FROM calendar_object WHERE collection = $one.id AND component = "VEVENT" AND seq > $one.since AND privacy IN $one.seen)));
    LET $large = $order[$fit.count];
    IF $large == NONE { RETURN fn::result_ok(fn::calendar_objects_page($ids, fn::calendar_objects_light($whole), NONE, $p.max_bytes)); };
    LET $place = $large.id;
    LET $start = $large.since;
    LET $seen = $large.seen;
    LET $left = $fit.left;
    LET $rows = (SELECT * FROM calendar_object WITH INDEX calendar_object_seq WHERE collection = $place AND component = "VEVENT" AND seq > $start AND privacy IN $seen LIMIT $left);
    -- Moins que la place : l'agenda est fini, le suivant reprend au début
    LET $following = $order[$fit.count + 1];
    LET $next = IF array::len($rows) = $left { { calendar: $place, seq: array::last($rows).seq ?? $start } } ELSE IF $following == NONE { NONE } ELSE { { calendar: $following.id, seq: 0 } };
    RETURN fn::result_ok(fn::calendar_objects_page($ids, fn::calendar_objects_light(array::concat($whole, $rows)), $next, $p.max_bytes));
} COMMENT "Événements légers d'agendas, pour filtrer et trier sans ouvrir de texte ({ calendars (1 à 1 000), from et until (chacun facultatif : ceux qui peuvent toucher cette période), uid (seulement ceux qui le portent), after (le next de la page d'avant, mêmes calendars), limit (5 000 au plus), max_bytes (texte en clair d'une page, 2 Mio au plus : elle s'arrête avant, après un événement au moins), person }) : { items : [{ id, collection, uid, starts_at, ends_at, recurring, exact (les dates disent tout), instances (dates reçues sans leur série), privacy, event_created, event_updated, size, clear_bytes, seq }], next (absent : fini) }. Un événement secret n'est rendu qu'au propriétaire ; les tâches et les notes, jamais. Un événement modifié entre deux pages peut revenir, avec un seq plus grand ; aucun n'est oublié tant qu'il reste dans son agenda. CALENDAR_NOT_FOUND : un agenda n'est pas lisible. Droit : écrire dans chaque agenda, ou session système au nom de person ({ identity, tenant }) qui les lit";
