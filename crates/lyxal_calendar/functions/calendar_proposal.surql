-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- FONCTIONS : contre-propositions
-- MODULE    : lyxal_calendar
-- ============================================================================
-- Une contre-proposition est un message COUNTER remis dans la boîte d'arrivée de l'organisateur : elle ne
-- change jamais la réunion. Ici : envoi, refus, retrait. Textes composés en Rust (lyxal_dav::itip).

DEFINE FUNCTION OVERWRITE fn::calendar_uid_open($person: object, $uid: string) -> option<object> {
    LET $object = fn::calendar_uid_elsewhere({ id: NONE, owner: $person.identity, tenant: $person.tenant }, $uid);
    IF $object == NONE { RETURN NONE; };
    LET $row = (SELECT id AS object, seq FROM ONLY $object.id);
    LET $body = (SELECT content, sealed_key FROM ONLY type::record("calendar_body", record::id($object.id)));
    LET $collection = (SELECT id, timezone FROM ONLY $object.collection);
    RETURN { collection: $collection.id, timezone: $collection.timezone, found: object::extend($row, $body) };
} COMMENT "Interne : objet de cet UID dans un agenda de $person ({ identity, tenant }), avec son texte chiffré : { collection, timezone, found : { object, seq, content, sealed_key } }, ou NONE";

DEFINE FUNCTION OVERWRITE fn::calendar_proposals_close($object: record<calendar_object>, $senders: option<array<string>>, $instance: option<object>) -> none {
    LET $open = (SELECT id, sender, instance FROM calendar_message WHERE object = $object AND method = "COUNTER" AND state = "delivered");
    LET $closed = $open.filter(|$one| ($senders IS NONE OR $one.sender IN $senders) AND ($instance IS NONE OR $one.instance = $instance.at));
    IF !array::is_empty($closed) { DELETE $closed.id; };
    RETURN NONE;
} COMMENT "Interne : retire de la boîte d'arrivée les contre-propositions reçues pour $object ; $senders : celles de ces adresses seulement ; $instance ({ at }) : celles de cette occurrence seulement (at NONE : la réunion entière)";

DEFINE FUNCTION OVERWRITE fn::calendar_proposal_open($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        person: { checks: [|$v: any| fn::calendar_person_check($v)], required: true },
        uid: { checks: [|$v: any| fn::validation_required_string($v, 1, 1024)], required: true },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::error_result("CALENDAR_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field }); };
    LET $p = $report.value;
    LET $person = fn::calendar_person({ person: $p.person });
    IF $person == NONE { RETURN fn::error_result("CALENDAR_PERMISSION_DENIED", $p.language, {}); };
    LET $target = fn::calendar_uid_open($person, $p.uid);
    IF $target == NONE { RETURN fn::error_result("CALENDAR_OBJECT_NOT_FOUND", $p.language, {}); };
    RETURN fn::result_ok(object::extend({ addresses: fn::calendar_addresses($person) }, $target));
} COMMENT "Réunion dont une personne propose de changer la date, ou refuse qu'on la change ({ person, uid }) : { addresses (les siennes), collection, timezone, found : { object, seq, content, sealed_key } }, dans ses propres agendas. CALENDAR_OBJECT_NOT_FOUND sinon. Session système";

DEFINE FUNCTION OVERWRITE fn::calendar_proposal_send($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        person: { checks: [|$v: any| fn::calendar_person_check($v)], required: true },
        object: { checks: [|$v: any| fn::validation_record($v, "calendar_object")], required: true },
        seq: { checks: [|$v: any| fn::validation_integer($v, 1, NONE)], required: true },
        message: { checks: [|$v: any| fn::calendar_message_check($v)], required: true },
        declined: { checks: [|$v: any| fn::validation_required_string($v, 1, 1024)] },
        instance: { checks: [|$v: any| fn::validation_datetime($v, NONE, NONE)] },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::error_result("CALENDAR_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field }); };
    LET $p = $report.value;
    IF $p.message.method != (IF $p.declined IS NONE { "COUNTER" } ELSE { "DECLINECOUNTER" }) { RETURN fn::error_result("CALENDAR_INVALID_PARAMETERS", $p.language, { fields: { message: ["method_mismatch"] } }); };
    LET $person = fn::calendar_person({ person: $p.person });
    IF $person == NONE { RETURN fn::error_result("CALENDAR_PERMISSION_DENIED", $p.language, {}); };
    LET $object = (SELECT id, seq, collection.owner AS owner, collection.tenant AS tenant, collection.state AS state FROM ONLY $p.object);
    IF $object == NONE OR $object.owner != $person.identity OR $object.tenant != $person.tenant OR $object.state != "active" { RETURN fn::error_result("CALENDAR_OBJECT_NOT_FOUND", $p.language, {}); };
    IF $object.seq != $p.seq { RETURN fn::error_result("CALENDAR_CHANGED", $p.language, {}); };
    LET $refused = fn::calendar_messages_refusal($person, [$p.message]);
    IF $refused IS NOT NONE { RETURN fn::error_result($refused, $p.language, {}); };
    IF $p.declined IS NOT NONE { fn::calendar_proposals_close($object.id, [$p.declined], { at: $p.instance }); };
    fn::calendar_messages_insert($person, [$p.message], $object.id, $person.identity);
    RETURN fn::result_ok({ queued: true });
} COMMENT "Met en file la contre-proposition d'un invité, ou le refus de l'organisateur, sans écrire la réunion ({ person, object, seq (numéro lu), message (fn::calendar_message_check), declined (refus : adresse de l'invité), instance (occurrence) }) : { queued }. Un refus retire la contre-proposition dans la même transaction. CALENDAR_CHANGED : relire et recommencer ; CALENDAR_MESSAGE_LIMIT. Session système";
