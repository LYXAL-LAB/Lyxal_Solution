-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- FONCTIONS : boîte d'arrivée des invitations (RFC 6638 §2.2)
-- MODULE    : lyxal_calendar
-- ============================================================================
-- Messages déjà appliqués à l'agenda, pour les logiciels qui les signalent puis les effacent.

DEFINE FUNCTION OVERWRITE fn::calendar_inbox_list($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        after: { checks: [|$v: any| fn::validation_path_segment($v, 255)] },
        limit: { checks: [|$v: any| fn::validation_integer($v, 1, 1000)], default: 500 },
        person: { checks: [|$v: any| fn::calendar_person_check($v)] },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::error_result("CALENDAR_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field }); };
    LET $p = $report.value;
    LET $person = fn::calendar_person({ person: $p.person });
    IF $person == NONE { RETURN fn::error_result("CALENDAR_PERMISSION_DENIED", $p.language, {}); };
    LET $recipient = $person.identity;
    LET $tenant = $person.tenant;
    LET $rows = (SELECT string::concat(<string> record::id(id), ".ics") AS name, size, method, created_at FROM calendar_message WHERE recipient = $recipient AND state = "delivered" AND tenant = $tenant);
    LET $left = (SELECT * FROM $rows WHERE $p.after IS NONE OR name > $p.after ORDER BY name LIMIT $p.limit + 1);
    RETURN fn::result_ok({ items: array::slice($left, 0, $p.limit), more: array::len($left) > $p.limit });
} COMMENT "Boîte d'arrivée de la personne ({ after (dernier nom), limit, person (session système) }), par nom : { items : [{ name, size, method, created_at }], more }. Droit : calendar.access";

DEFINE FUNCTION OVERWRITE fn::calendar_inbox_get($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        names: { checks: [|$v: any| fn::validation_array_length($v, 0, 1000), |$v: any| $v.map(|$name| fn::validation_path_segment($name, 255))], required: true },
        max_bytes: { checks: [|$v: any| fn::validation_integer($v, 0, 134217728)], default: 0 },
        person: { checks: [|$v: any| fn::calendar_person_check($v)] },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::error_result("CALENDAR_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field }); };
    LET $p = $report.value;
    LET $person = fn::calendar_person({ person: $p.person });
    IF $person == NONE { RETURN fn::error_result("CALENDAR_PERMISSION_DENIED", $p.language, {}); };
    LET $found = $p.names.map(|$name| {
        LET $row = (SELECT id, recipient, tenant, state, size, method, created_at FROM ONLY fn::calendar_inbox_record($name));
        RETURN IF $row == NONE OR $row.state != "delivered" OR $row.recipient != $person.identity OR $row.tenant != $person.tenant { NONE }
            ELSE { { message: $row.id, name: $name, size: $row.size, method: $row.method, created_at: $row.created_at } };
    }).filter(|$one| $one != NONE);
    -- Les tailles d'abord : aucun texte n'est lu au-delà de ce que l'appelant peut tenir
    IF math::sum($found.size) > $p.max_bytes { RETURN fn::result_ok($found); };
    RETURN fn::result_ok($found.map(|$one| object::extend($one, (SELECT content, sealed_key FROM ONLY $one.message))));
} COMMENT "Messages de la boîte d'arrivée par leur nom ({ names (1 000 au plus), max_bytes (0), person (session système) }) : [{ message, name, size, method, created_at, content (texte chiffré), sealed_key }], sans les absents ; content et sealed_key seulement si la somme des tailles tient dans max_bytes. Droit : calendar.access";

DEFINE FUNCTION OVERWRITE fn::calendar_inbox_delete($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        name: { checks: [|$v: any| fn::validation_path_segment($v, 255)], required: true },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::error_result("CALENDAR_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field }); };
    LET $p = $report.value;
    LET $person = fn::calendar_person({});
    IF $person == NONE { RETURN fn::error_result("CALENDAR_PERMISSION_DENIED", $p.language, {}); };
    LET $row = (SELECT id, recipient, tenant, state FROM ONLY fn::calendar_inbox_record($p.name));
    IF $row == NONE OR $row.state != "delivered" OR $row.recipient != $person.identity OR $row.tenant != $person.tenant { RETURN fn::error_result("CALENDAR_MESSAGE_NOT_FOUND", $p.language, {}); };
    LET $removed = (DELETE ONLY $row.id RETURN BEFORE);
    IF $removed == NONE { RETURN fn::error_result("CALENDAR_WRITE_FORBIDDEN", $p.language, { table: "calendar_message" }); };
    RETURN fn::result_ok({ deleted: true });
} COMMENT "Efface un message de la boîte d'arrivée de la personne ({ name }), sans toucher à l'agenda. CALENDAR_MESSAGE_NOT_FOUND. Droit : calendar.access";

DEFINE FUNCTION OVERWRITE fn::calendar_inbox_record($name: string) -> record {
    RETURN type::record("calendar_message", IF string::len($name) > 4 AND string::ends_with($name, ".ics") { string::slice($name, 0, string::len($name) - 4) } ELSE { "-" });
} COMMENT "Interne : message d'un nom de la boîte d'arrivée ; un autre nom ne désigne aucun message";
