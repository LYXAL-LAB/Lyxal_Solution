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
    LET $next = {
        tenant: $collection.tenant, collection: $collection.id, name: $p.name, uid: $p.uid, component: $p.component, seq: $seq,
        create_seq: IF $previous.component = $p.component { $previous.create_seq } ELSE { $seq },
        schedule_seq: IF !$p.scheduling { NONE } ELSE IF $p.answers == true { $previous.schedule_seq ?? $seq } ELSE { $seq },
        size: $p.size, starts_at: $p.starts_at, ends_at: $p.ends_at, recurring: $p.recurring, alarm: $p.alarm
    };
    LET $refusal = fn::calendar_object_refusal($previous, $next);
    IF $refusal IS NOT NONE { RETURN { code: $refusal, details: {} }; };
    LET $body = type::record("calendar_body", record::id($p.object));
    LET $content = { tenant: $collection.tenant, object: $p.object, collection: $collection.id, content: $p.content, sealed_key: $p.sealed_key };
    LET $saved = IF $previous == NONE { (CREATE ONLY $p.object CONTENT $next) } ELSE { (UPDATE ONLY $p.object MERGE $next) };
    IF $saved == NONE { RETURN { code: "CALENDAR_WRITE_FORBIDDEN", details: { table: "calendar_object" } }; };
    LET $stored = IF $previous == NONE { (CREATE ONLY $body CONTENT $content) } ELSE { (UPDATE ONLY $body MERGE $content) };
    IF $stored == NONE { THROW "CALENDAR_WRITE_FORBIDDEN"; };
    RETURN { seq: $saved.seq, schedule_seq: $saved.schedule_seq };
} COMMENT "Interne : écrit la fiche et le texte d'un objet ($collection, $previous : la fiche remplacée ou NONE, $p : { object, name, uid, component, size, starts_at, ends_at, recurring, alarm, content, sealed_key, scheduling (réunion), answers (rien que des réponses d'invités) }) : { seq, schedule_seq }, ou { code, details }";

DEFINE FUNCTION OVERWRITE fn::calendar_object_put($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        calendar: { checks: [|$v: any| fn::validation_path_segment($v, 255)], required: true },
        name: { checks: [|$v: any| fn::validation_path_segment($v, 255)], required: true },
        object: { checks: [|$v: any| fn::validation_record($v, "calendar_object")], required: true },
        uid: { checks: [|$v: any| fn::validation_required_string($v, 1, 1024)], required: true },
        component: { checks: [|$v: any| fn::validation_enum($v, ["VEVENT", "VTODO", "VJOURNAL"], true)], required: true },
        size: { checks: [|$v: any| fn::validation_integer($v, 1, 1073741824)], required: true },
        starts_at: { checks: [|$v: any| fn::validation_datetime($v, NONE, NONE)], required: true },
        ends_at: { checks: [|$v: any| fn::validation_datetime($v, NONE, NONE)], required: true },
        recurring: { checks: [|$v: any| fn::validation_boolean($v)], required: true },
        alarm: { checks: [|$v: any| fn::validation_boolean($v)], default: false },
        content: { checks: [|$v: any| fn::validation_bytes($v, 1, 1114112)], required: true },
        sealed_key: { checks: [|$v: any| fn::validation_required_string($v, 8, 1024), |$v: any| fn::validation_starts_with($v, ["enc:v2:"], true, false)], required: true },
        expected: { checks: [|$v: any| fn::validation_array_objects($v, false), |$v: any| fn::validation_array_length($v, 0, 128)], default: [] },
        messages: { checks: [|$v: any| fn::validation_array_length($v, 0, 200), |$v: any| $v.map(|$one| fn::calendar_message_check($one))], default: [] },
        scheduling: { checks: [|$v: any| fn::validation_boolean($v)], default: false },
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
    LET $collection = $found.collection;
    LET $home = $collection.id;
    LET $name = $p.name;
    LET $uid = $p.uid;
    LET $previous = (SELECT * FROM ONLY calendar_object WHERE collection = $home AND name = $name LIMIT 1);
    -- La clé du texte est liée à l'objet : l'identifiant annoncé est celui de la fiche, ou un nouveau
    IF (IF $previous == NONE { record::exists($p.object) } ELSE { $previous.id != $p.object }) { RETURN fn::error_result("CALENDAR_CHANGED", $p.language, {}); };
    LET $holder = IF $previous == NONE { (SELECT VALUE name FROM ONLY calendar_object WHERE collection = $home AND uid = $uid LIMIT 1) }
        ELSE IF $previous.uid != $p.uid { $previous.name } ELSE { NONE };
    IF $holder IS NOT NONE { RETURN fn::error_result("CALENDAR_UID_CONFLICT", $p.language, { name: $holder }); };
    LET $elsewhere = IF $p.scheduling { fn::calendar_uid_elsewhere($collection, $uid) } ELSE { NONE };
    IF $elsewhere != NONE {
        LET $place = $elsewhere.collection;
        LET $key = (SELECT VALUE key FROM ONLY calendar_view WHERE collection = $place AND identity = $person.identity LIMIT 1);
        RETURN fn::error_result("CALENDAR_SCHEDULE_CONFLICT", $p.language, IF $key IS NONE { {} } ELSE { { calendar: $key, name: $elsewhere.name } });
    };
    LET $refused = fn::calendar_messages_refusal($person, $p.messages);
    IF $refused IS NOT NONE { RETURN fn::error_result($refused, $p.language, {}); };
    LET $stored = fn::calendar_object_store($collection, $previous, $p);
    IF $stored.code IS NOT NONE { RETURN fn::error_result($stored.code, $p.language, $stored.details); };
    FOR $one IN $p.settles { fn::calendar_proposals_close($p.object, $one.senders, $one.instances); };
    fn::calendar_messages_insert($person, $p.messages, $p.object, $collection.owner);
    RETURN fn::result_ok({ created: $previous == NONE, epoch: $collection.epoch, seq: $stored.seq, schedule_seq: $stored.schedule_seq });
} COMMENT "Écrit un objet ({ calendar, name, object (identifiant lié à la clé du texte : celui de la fiche, ou un nouveau), uid, component, size (avant chiffrement), starts_at, ends_at, recurring, alarm (porte un VALARM), content (texte chiffré), sealed_key, expected, scheduling (réunion : son UID ne sert qu'une fois chez son propriétaire), messages (invitations écrites avec lui, fn::calendar_message_check ; session système), settles (fn::calendar_settle_check : invités prévenus d'une nouvelle date ou d'une annulation, et occurrences touchées ; leurs contre-propositions pour elles sont retirées), person (session système) }) : { created, epoch, seq (ETag), schedule_seq (Schedule-Tag, d'une réunion) }. CALENDAR_CHANGED si un état attendu ne vaut plus ; CALENDAR_UID_CONFLICT ({ name } : l'objet qui porte l'UID, ou l'objet remplacé s'il en porte un autre, RFC 4791 §5.3.2.1) ; CALENDAR_SCHEDULE_CONFLICT ({ calendar, name }) ; CALENDAR_MESSAGE_LIMIT ; CALENDAR_COMPONENT_NOT_SUPPORTED, CALENDAR_OBJECT_TOO_LARGE, CALENDAR_OBJECT_LIMIT, CALENDAR_QUOTA_EXCEEDED. Droit : écrire dans l'agenda";

DEFINE FUNCTION OVERWRITE fn::calendar_object_delete($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        calendar: { checks: [|$v: any| fn::validation_path_segment($v, 255)], required: true },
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
} COMMENT "Supprime un objet et son texte ({ calendar, name, expected, messages (comme fn::calendar_object_put), person (session système) }) ; une pierre tombale en garde le nom pour la synchronisation, et ses contre-propositions quittent la boîte d'arrivée. Droit : écrire dans l'agenda";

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
    LET $moved = (UPDATE ONLY $object.id SET collection = $to.collection.id, name = $p.to_name, seq = $count, schedule_seq = $tag, create_seq = IF $home = $away { $object.create_seq } ELSE { $count });
    IF $moved == NONE { THROW "CALENDAR_WRITE_FORBIDDEN"; };
    UPDATE type::record("calendar_body", record::id($object.id)) SET collection = $to.collection.id;
    RETURN fn::result_ok({ created: $target IS NONE, epoch: $to.collection.epoch, seq: $moved.seq, schedule_seq: $moved.schedule_seq });
} COMMENT "Déplace ou renomme un objet ({ calendar, name, to_calendar, to_name, overwrite, expected }), sans toucher à son texte : { created, epoch, seq, schedule_seq }. Une pierre tombale reste à l'ancienne adresse. CALENDAR_NAME_EXISTS sans overwrite, CALENDAR_UID_CONFLICT, et les refus d'une écriture. Droit : écrire dans l'agenda des deux agendas";
