-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- FONCTIONS : écritures d'objets
-- MODULE    : lyxal_calendar
-- ============================================================================
-- Tout tient dans la transaction de l'appel : états relus, droit, règles (fn::calendar_object_refusal),
-- fiche, texte, numéro, compteurs et pierre tombale (gardes). Deux écritures simultanées d'un agenda se
-- heurtent sur sa ligne : l'une est rejouée par l'appelant, donc rejugée.
-- Les clés d'une recherche par index sont mises dans des variables simples : SurrealDB 3.3.4 parcourt
-- tout l'agenda quand elles sont lues dans un objet qui porte des octets (0,4 s pour 10 000 objets).

DEFINE FUNCTION OVERWRITE fn::calendar_object_store($collection: object, $previous: any, $p: object) -> object {
    LET $seq = $collection.seq + 1;
    LET $facts = $p.facts;
    LET $arrival = fn::calendar_object_arrival($previous, {
        collection: $collection.id, component: $p.component, privacy: $facts.privacy, seq: $seq, instances: IF array::is_empty($facts.instances) { NONE } ELSE { $facts.instances.map(|$key| { key: $key }) }
    });
    LET $next = {
        tenant: $collection.tenant, collection: $collection.id, name: $p.name, uid: $p.uid, component: $p.component, seq: $seq,
        create_seq: $arrival.create_seq, instances: $arrival.instances, privacy: $facts.privacy, exact: IF array::is_empty($facts.exact) { NONE } ELSE { $facts.exact }, event_created: $facts.created, event_updated: $facts.updated,
        announced: IF $p.invitations = "sent" { NONE } ELSE IF $p.invitations = "held" { $previous.announced ?? $previous.size ?? 0 } ELSE { $previous.announced },
        draft: IF $p.invitations = "sent" { NONE } ELSE { $p.draft ?? $previous.draft },
        schedule_seq: IF !$p.scheduling { NONE } ELSE IF $p.answers == true { $previous.schedule_seq ?? $seq } ELSE { $seq },
        size: $p.size, starts_at: $p.starts_at, ends_at: $p.ends_at, recurring: $p.recurring, alarm: $p.alarm
    };
    LET $refusal = fn::calendar_object_refusal($previous, $next);
    IF $refusal IS NOT NONE { RETURN { code: $refusal, details: {} }; };
    LET $body = type::record("calendar_body", record::id($p.object));
    LET $content = { tenant: $collection.tenant, object: $p.object, collection: $collection.id, content: $p.content, sealed_key: $p.sealed_key };
    LET $kept = IF $next.announced IS NOT NONE AND $previous.announced IS NONE { (SELECT content, sealed_key FROM ONLY $body) ?? {} } ELSE { NONE };
    LET $saved = IF $previous == NONE { (CREATE ONLY $p.object CONTENT $next) } ELSE { (UPDATE ONLY $p.object MERGE $next) };
    IF $saved == NONE { RETURN { code: "CALENDAR_WRITE_FORBIDDEN", details: { table: "calendar_object" } }; };
    LET $stored = IF $previous == NONE { (CREATE ONLY $body CONTENT $content) } ELSE { (UPDATE ONLY $body MERGE $content) };
    IF $stored == NONE { THROW "CALENDAR_WRITE_FORBIDDEN"; };
    fn::calendar_announced_follow($previous, $saved, $kept);
    RETURN { seq: $saved.seq, schedule_seq: $saved.schedule_seq };
} COMMENT "Interne : écrit la fiche et le texte d'un objet ($collection, $previous : la fiche remplacée ou NONE, $p : { object, name, uid, component, size, starts_at, ends_at, recurring, alarm, facts (fn::calendar_facts_check), content, sealed_key, scheduling (réunion), answers (rien que des réponses d'invités), invitations (held, sent), draft }) : { seq, schedule_seq }, ou { code, details }";

DEFINE FUNCTION OVERWRITE fn::calendar_announced_follow($previous: any, $saved: object, $kept: any) -> none {
    LET $row = type::record("calendar_announced", record::id($saved.id));
    IF $kept != NONE {
        LET $held = (CREATE ONLY $row CONTENT { tenant: $saved.tenant, object: $saved.id, collection: $saved.collection, content: $kept.content, sealed_key: $kept.sealed_key });
        IF $held == NONE { THROW "CALENDAR_WRITE_FORBIDDEN"; };
        RETURN NONE;
    };
    IF $previous.announced IS NONE { RETURN NONE; };
    IF $saved.announced IS NONE { DELETE $row; } ELSE IF $previous.collection != $saved.collection { UPDATE $row SET collection = $saved.collection RETURN NONE; };
    RETURN NONE;
} COMMENT "Interne : version que les invités ont, après une écriture ou un déplacement ($previous, $saved : la fiche) : rangée ($kept : { content, sealed_key }, vide s'ils n'en ont aucune), effacée quand ils sont prévenus, ou suivie dans un autre agenda";

DEFINE FUNCTION OVERWRITE fn::calendar_facts_check($v: any) -> object {
    RETURN fn::validation_fields_execute($v, {
        privacy: { checks: [|$x: any| fn::validation_enum($x, ["public", "private", "secret"], true)], required: true },
        instances: { checks: [|$x: any| fn::validation_array_length($x, 0, 1000), |$x: any| fn::validation_array_of_strings($x, true, 15, 15), |$x: any| fn::validation_array_unique($x)], required: true },
        exact: { checks: [|$x: any| fn::validation_array($x), |$x: any| fn::validation_array_length($x, IF array::is_empty($x) { 0 } ELSE { 2 }, 2), |$x: any| $x.map(|$at| fn::validation_datetime($at, NONE, NONE))], required: true },
        created: { checks: [|$x: any| fn::validation_datetime($x, NONE, NONE)] },
        updated: { checks: [|$x: any| fn::validation_datetime($x, NONE, NONE)] }
    }, "reject");
} COMMENT "Interne : contrôle de ce que l'hôte a lu dans un texte ({ privacy (public, private, secret : la classe la plus restrictive), instances (dates reçues sans leur série, 20250305T090000 ; [] sinon), exact (début et fin de son unique occurrence, avec un fuseau ; [] sinon), created et updated (dates dites par l'événement) }). Les trois premiers sont obligatoires : un oubli est refusé, jamais « public »";

DEFINE FUNCTION OVERWRITE fn::calendar_uid_holder($person: object, $owner: option<record<auth_identity>>, $uid: string, $object: record<calendar_object>) -> option<record<calendar_object>> {
    LET $tenant = $person.tenant;
    LET $places = (SELECT VALUE id FROM calendar_collection WHERE owner = $owner AND state = "active" AND tenant = $tenant);
    -- Seulement ce que la personne voit : elle n'apprend rien du reste
    RETURN fn::calendar_readable($person, $places, "read").map(|$one| {
        LET $home = $one.id;
        LET $twin = (SELECT id, privacy FROM ONLY calendar_object WHERE collection = $home AND uid = $uid LIMIT 1);
        RETURN IF $twin.privacy = "secret" AND $one.level != "owner" { NONE } ELSE { $twin.id };
    }).find(|$one| $one IS NOT NONE AND $one != $object);
} COMMENT "Interne : objet autre que $object qui porte cet UID dans un des agendas de $owner que la personne ($person) lit, secret d'autrui excepté, ou NONE";

DEFINE FUNCTION OVERWRITE fn::calendar_object_put($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        calendar: { checks: [|$v: any| fn::calendar_place_check($v)], required: true },
        name: { checks: [|$v: any| fn::validation_path_segment($v, 255)], required: true },
        object: { checks: [|$v: any| fn::validation_record($v, "calendar_object")], required: true },
        uid: { checks: [|$v: any| fn::validation_required_string($v, 1, 1024)], required: true },
        component: { checks: [|$v: any| fn::validation_enum($v, ["VEVENT", "VTODO", "VJOURNAL"], true)], required: true },
        size: { checks: [|$v: any| fn::validation_integer($v, 1, 1073741824)], required: true },
        starts_at: { checks: [|$v: any| fn::validation_datetime($v, NONE, NONE)], required: true },
        ends_at: { checks: [|$v: any| fn::validation_datetime($v, NONE, NONE)], required: true },
        recurring: { checks: [|$v: any| fn::validation_boolean($v)], required: true },
        alarm: { checks: [|$v: any| fn::validation_boolean($v)], default: false },
        facts: { checks: [|$v: any| fn::calendar_facts_check($v)], required: true },
        content: { checks: [|$v: any| fn::validation_bytes($v, 1, 1114112)], required: true },
        sealed_key: { checks: [|$v: any| fn::validation_required_string($v, 8, 1024), |$v: any| fn::validation_starts_with($v, ["enc:v2:"], true, false)], required: true },
        expected: { checks: [|$v: any| fn::validation_array_objects($v, false), |$v: any| fn::validation_array_length($v, 0, 128)], default: [] },
        messages: { checks: [|$v: any| fn::validation_array_length($v, 0, 200), |$v: any| $v.map(|$one| fn::calendar_message_check($one))], default: [] },
        scheduling: { checks: [|$v: any| fn::validation_boolean($v)], default: false },
        invitations: { checks: [|$v: any| fn::validation_enum($v, ["held", "sent"], true)] },
        draft: { checks: [|$v: any| fn::validation_boolean($v)] },
        to_calendar: { checks: [|$v: any| fn::calendar_place_check($v)] },
        values: { checks: [|$v: any| fn::calendar_values_check($v)] },
        unique_uid: { checks: [|$v: any| fn::validation_boolean($v)], default: false },
        settles: { checks: [|$v: any| fn::validation_array_length($v, 0, 1000), |$v: any| $v.map(|$one| fn::calendar_settle_check($one))], default: [] },
        person: { checks: [|$v: any| fn::calendar_person_check($v)] },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::error_result("CALENDAR_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field }); };
    LET $p = $report.value;
    LET $order = fn::validation_compare($p.ends_at, $p.starts_at, "gte");
    IF !$order.valid { RETURN fn::error_result("CALENDAR_INVALID_PARAMETERS", $p.language, { fields: { ends_at: [$order.code] } }); };
    LET $person = fn::calendar_person({ person: $p.person });
    IF $person == NONE { RETURN fn::error_result("CALENDAR_PERMISSION_DENIED", $p.language, {}); };
    IF !fn::calendar_expected_holds($person, $p.expected) { RETURN fn::error_result("CALENDAR_CHANGED", $p.language, {}); };
    LET $found = fn::calendar_resolve($person, $p.calendar);
    IF $found == NONE { RETURN fn::error_result("CALENDAR_NOT_FOUND", $p.language, {}); };
    IF !fn::calendar_level_allows($found.level, "write") { RETURN fn::error_result("CALENDAR_ACCESS_DENIED", $p.language, {}); };
    LET $to = IF $p.to_calendar IS NONE OR $p.to_calendar = $p.calendar { $found } ELSE { fn::calendar_resolve($person, $p.to_calendar) };
    IF $to == NONE { RETURN fn::error_result("CALENDAR_NOT_FOUND", $p.language, { field: "to_calendar" }); };
    IF !fn::calendar_level_allows($to.level, "write") { RETURN fn::error_result("CALENDAR_ACCESS_DENIED", $p.language, { field: "to_calendar" }); };
    LET $collection = $to.collection;
    LET $home = $found.collection.id;
    LET $away = $collection.id;
    LET $moves = $home != $away;
    -- Chez un autre propriétaire, c'est une copie
    IF $found.collection.owner != $collection.owner { RETURN fn::error_result("CALENDAR_ACCESS_DENIED", $p.language, { field: "to_calendar" }); };
    LET $name = $p.name;
    LET $uid = $p.uid;
    LET $previous = (SELECT * FROM ONLY calendar_object WHERE collection = $home AND name = $name LIMIT 1);
    -- La clé du texte est liée à l'objet : l'identifiant annoncé est celui de la fiche, ou un nouveau
    IF (IF $previous == NONE { record::exists($p.object) } ELSE { $previous.id != $p.object }) { RETURN fn::error_result("CALENDAR_CHANGED", $p.language, {}); };
    IF $moves AND $previous == NONE { RETURN fn::error_result("CALENDAR_OBJECT_NOT_FOUND", $p.language, {}); };
    -- Seulement à l'arrivée chez ce propriétaire : un double déjà là n'empêche pas de modifier l'objet
    IF $p.unique_uid AND $previous == NONE {
        LET $twin = fn::calendar_uid_holder($person, $collection.owner, $uid, $p.object);
        IF $twin IS NOT NONE { RETURN fn::error_result("CALENDAR_UID_EXISTS", $p.language, { object: <string> $twin }); };
    };
    LET $holder = IF $previous != NONE AND $previous.uid != $p.uid { $previous.name }
        ELSE IF $previous == NONE OR $moves { (SELECT VALUE name FROM ONLY calendar_object WHERE collection = $away AND uid = $uid LIMIT 1) } ELSE { NONE };
    LET $elsewhere = IF $p.scheduling AND $holder IS NONE { fn::calendar_uid_elsewhere($collection, $uid) } ELSE { NONE };
    LET $taken = $holder IS NOT NONE OR ($elsewhere != NONE AND $elsewhere.id != $p.object);
    -- L'UID d'un événement que la personne ne doit pas connaître : le refus de n'importe quelle écriture, sans dire pourquoi
    IF $taken AND $p.unique_uid AND ($previous == NONE OR $previous.uid = $p.uid) {
        LET $twin = fn::calendar_uid_holder($person, $collection.owner, $uid, $p.object);
        RETURN IF $twin IS NONE { fn::error_result("CALENDAR_ACCESS_DENIED", $p.language, {}) } ELSE { fn::error_result("CALENDAR_UID_EXISTS", $p.language, { object: <string> $twin }) };
    };
    IF $holder IS NOT NONE { RETURN fn::error_result("CALENDAR_UID_CONFLICT", $p.language, { name: $holder }); };
    IF $taken {
        LET $place = $elsewhere.collection;
        LET $key = (SELECT VALUE key FROM ONLY calendar_view WHERE collection = $place AND identity = $person.identity LIMIT 1);
        RETURN fn::error_result("CALENDAR_SCHEDULE_CONFLICT", $p.language, IF $key IS NONE { {} } ELSE { { calendar: $key, name: $elsewhere.name } });
    };
    LET $refused = fn::calendar_messages_refusal($person, $p.messages);
    IF $refused IS NOT NONE { RETURN fn::error_result($refused, $p.language, {}); };
    -- Nom pris dans l'agenda d'arrivée : celui de l'identifiant, l'appelant n'en a pas à choisir
    LET $names = IF $moves { [$name, string::concat(record::id($p.object), ".ics")].filter(|$one| (SELECT VALUE id FROM ONLY calendar_object WHERE collection = $away AND name = $one LIMIT 1) IS NONE) } ELSE { [$name] };
    IF array::is_empty($names) { RETURN fn::error_result("CALENDAR_NAME_EXISTS", $p.language, {}); };
    LET $ready = IF $p.values IS NONE { NONE } ELSE IF $previous == NONE OR $p.facts.privacy != "public" { { code: "CALENDAR_ACCESS_DENIED", details: {} } } ELSE { fn::calendar_personal_next($person, $previous, $found.level, $p.values) };
    IF $ready.code IS NOT NONE { RETURN fn::error_result($ready.code, $p.language, $ready.details); };
    LET $stored = fn::calendar_object_store($collection, $previous, object::extend($p, { name: $names[0] }));
    IF $stored.code IS NOT NONE { RETURN fn::error_result($stored.code, $p.language, $stored.details); };
    IF $ready IS NOT NONE AND fn::calendar_personal_save($ready, $away) == NONE { THROW "CALENDAR_WRITE_FORBIDDEN"; };
    FOR $one IN $p.settles { fn::calendar_proposals_close($p.object, $one.senders, $one.instances); };
    fn::calendar_messages_insert($person, $p.messages, $p.object, $collection.owner);
    RETURN fn::result_ok({ created: $previous == NONE, epoch: $collection.epoch, seq: $stored.seq, schedule_seq: $stored.schedule_seq });
} COMMENT "Écrit un objet ({ calendar (fn::calendar_place_check), name, object (identifiant lié à la clé du texte : celui de la fiche, ou un nouveau), uid, component, size (avant chiffrement), starts_at, ends_at, recurring, alarm (porte un VALARM), facts (fn::calendar_facts_check, obligatoire), content (texte chiffré), sealed_key, expected, scheduling (réunion : son UID ne sert qu'une fois chez son propriétaire), invitations (held : écrit sans prévenir, la version que les invités ont est gardée dans calendar_announced ; sent : prévenus, elle est effacée ; absent : inchangée), draft (brouillon ; retiré par sent), to_calendar (le déplace aussi dans cet agenda du même propriétaire, sous le même nom, ou celui de son identifiant s'il y est pris), values (ce que la personne pose pour elle seule sur l'événement d'un autre, écrit avec lui : fn::calendar_values_check), unique_uid (à la création ou en changeant de propriétaire : un seul UID dans les agendas de ce propriétaire), messages (invitations écrites avec lui, fn::calendar_message_check ; session système), settles (fn::calendar_settle_check : invités prévenus d'une nouvelle date ou d'une annulation, et occurrences touchées ; leurs contre-propositions pour elles sont retirées), person (session système) }) : { created, epoch, seq (ETag, de l'agenda d'arrivée), schedule_seq (Schedule-Tag, d'une réunion) }. CALENDAR_CHANGED si un état attendu ne vaut plus ; CALENDAR_UID_CONFLICT ({ name } : l'objet qui porte l'UID, ou l'objet remplacé s'il en porte un autre, RFC 4791 §5.3.2.1) ; CALENDAR_UID_EXISTS ({ object }) avec unique_uid, si la personne a le droit de le voir, sinon CALENDAR_ACCESS_DENIED sans détail ; CALENDAR_SCHEDULE_CONFLICT ({ calendar, name }) ; CALENDAR_MESSAGE_LIMIT ; CALENDAR_COMPONENT_NOT_SUPPORTED, CALENDAR_OBJECT_TOO_LARGE, CALENDAR_OBJECT_LIMIT, CALENDAR_QUOTA_EXCEEDED. Droit : écrire dans l'agenda, et dans to_calendar";

DEFINE FUNCTION OVERWRITE fn::calendar_object_delete($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        calendar: { checks: [|$v: any| fn::calendar_place_check($v)], required: true },
        name: { checks: [|$v: any| fn::validation_path_segment($v, 255)], required: true },
        expected: { checks: [|$v: any| fn::validation_array_objects($v, false), |$v: any| fn::validation_array_length($v, 0, 128)], default: [] },
        messages: { checks: [|$v: any| fn::validation_array_length($v, 0, 200), |$v: any| $v.map(|$one| fn::calendar_message_check($one))], default: [] },
        person: { checks: [|$v: any| fn::calendar_person_check($v)] },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::error_result("CALENDAR_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field }); };
    LET $p = $report.value;
    LET $person = fn::calendar_person({ person: $p.person });
    IF $person == NONE { RETURN fn::error_result("CALENDAR_PERMISSION_DENIED", $p.language, {}); };
    IF !fn::calendar_expected_holds($person, $p.expected) { RETURN fn::error_result("CALENDAR_CHANGED", $p.language, {}); };
    LET $found = fn::calendar_resolve($person, $p.calendar);
    IF $found == NONE { RETURN fn::error_result("CALENDAR_NOT_FOUND", $p.language, {}); };
    IF !fn::calendar_level_allows($found.level, "write") { RETURN fn::error_result("CALENDAR_ACCESS_DENIED", $p.language, {}); };
    LET $home = $found.collection.id;
    LET $name = $p.name;
    LET $object = (SELECT VALUE id FROM ONLY calendar_object WHERE collection = $home AND name = $name LIMIT 1);
    IF $object IS NONE { RETURN fn::error_result("CALENDAR_OBJECT_NOT_FOUND", $p.language, {}); };
    LET $refused = fn::calendar_messages_refusal($person, $p.messages);
    IF $refused IS NOT NONE { RETURN fn::error_result($refused, $p.language, {}); };
    LET $removed = (DELETE ONLY $object RETURN BEFORE);
    IF $removed == NONE { RETURN fn::error_result("CALENDAR_WRITE_FORBIDDEN", $p.language, { table: "calendar_object" }); };
    fn::calendar_proposals_close($object, NONE, NONE);
    fn::calendar_messages_insert($person, $p.messages, $object, $found.collection.owner);
    RETURN fn::result_ok({ object: $object });
} COMMENT "Supprime un objet et son texte ({ calendar (fn::calendar_place_check), name, expected, messages (comme fn::calendar_object_put), person (session système) }) ; une pierre tombale en garde le nom pour la synchronisation, et ses contre-propositions quittent la boîte d'arrivée. Droit : écrire dans l'agenda";

DEFINE FUNCTION OVERWRITE fn::calendar_object_move($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        calendar: { checks: [|$v: any| fn::validation_path_segment($v, 255)], required: true },
        name: { checks: [|$v: any| fn::validation_path_segment($v, 255)], required: true },
        to_calendar: { checks: [|$v: any| fn::validation_path_segment($v, 255)], required: true },
        to_name: { checks: [|$v: any| fn::validation_path_segment($v, 255)], required: true },
        overwrite: { checks: [|$v: any| fn::validation_boolean($v)], default: false },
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
    IF !fn::calendar_level_allows($found.level, "write") { RETURN fn::error_result("CALENDAR_ACCESS_DENIED", $p.language, {}); };
    LET $to = IF $p.to_calendar = $p.calendar { $found } ELSE { fn::calendar_resolve($person, $p.to_calendar) };
    IF $to == NONE { RETURN fn::error_result("CALENDAR_NOT_FOUND", $p.language, { field: "to_calendar" }); };
    IF !fn::calendar_level_allows($to.level, "write") { RETURN fn::error_result("CALENDAR_ACCESS_DENIED", $p.language, { field: "to_calendar" }); };
    IF $p.to_calendar = $p.calendar AND $p.to_name = $p.name { RETURN fn::error_result("CALENDAR_INVALID_PARAMETERS", $p.language, { fields: { to_name: ["same"] } }); };
    LET $home = $found.collection.id;
    LET $away = $to.collection.id;
    LET $name = $p.name;
    LET $to_name = $p.to_name;
    LET $object = (SELECT * FROM ONLY calendar_object WHERE collection = $home AND name = $name LIMIT 1);
    IF $object == NONE { RETURN fn::error_result("CALENDAR_OBJECT_NOT_FOUND", $p.language, {}); };
    LET $target = (SELECT VALUE id FROM ONLY calendar_object WHERE collection = $away AND name = $to_name LIMIT 1);
    IF $target IS NOT NONE AND !$p.overwrite { RETURN fn::error_result("CALENDAR_NAME_EXISTS", $p.language, {}); };
    LET $uid = $object.uid;
    LET $holder = (SELECT id, name FROM ONLY calendar_object WHERE collection = $away AND uid = $uid LIMIT 1);
    IF $holder != NONE AND $holder.id != $object.id AND $holder.id != $target { RETURN fn::error_result("CALENDAR_UID_CONFLICT", $p.language, { name: $holder.name }); };
    LET $draft = object::extend($object, { collection: $to.collection.id, name: $p.to_name });
    LET $count = $to.collection.seq + IF $target IS NONE { 1 } ELSE { 2 };
    LET $tag = IF $object.schedule_seq IS NONE { NONE } ELSE { $count };
    -- Règles jugées avant d'effacer la destination : rien n'est écrit en cas de refus
    LET $early = $to.collection.seq + 1;
    LET $refusal = IF $target IS NOT NONE AND $object.component IN $to.collection.components { NONE } ELSE { fn::calendar_object_refusal($object, object::extend($draft, { seq: $early, schedule_seq: IF $tag IS NONE { NONE } ELSE { $early } })) };
    IF $refusal IS NOT NONE { RETURN fn::error_result($refusal, $p.language, {}); };
    IF $target IS NOT NONE { DELETE $target; };
    LET $arrival = fn::calendar_object_arrival($object, object::extend($draft, { seq: $count }));
    LET $moved = (UPDATE ONLY $object.id SET collection = $to.collection.id, name = $p.to_name, seq = $count, schedule_seq = $tag, create_seq = $arrival.create_seq, instances = $arrival.instances);
    IF $moved == NONE { THROW "CALENDAR_WRITE_FORBIDDEN"; };
    UPDATE type::record("calendar_body", record::id($object.id)) SET collection = $to.collection.id;
    fn::calendar_announced_follow($object, $moved, NONE);
    RETURN fn::result_ok({ created: $target IS NONE, epoch: $to.collection.epoch, seq: $moved.seq, schedule_seq: $moved.schedule_seq });
} COMMENT "Déplace ou renomme un objet ({ calendar, name, to_calendar, to_name, overwrite, expected }), sans toucher à son texte : { created, epoch, seq, schedule_seq }. Une pierre tombale reste à l'ancienne adresse. CALENDAR_NAME_EXISTS sans overwrite, CALENDAR_UID_CONFLICT, et les refus d'une écriture. Droit : écrire dans l'agenda des deux agendas";
