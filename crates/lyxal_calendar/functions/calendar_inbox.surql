-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- FONCTIONS : boîte d'arrivée des invitations (RFC 6638 §2.2) et ses réglages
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

-- Réglages : heures de travail (RFC 7953) et agenda par défaut (RFC 6638 §9.2)

DEFINE FUNCTION OVERWRITE fn::calendar_inbox_default($person: object, $component: string) -> option<object> {
    LET $owner = $person.identity;
    LET $tenant = $person.tenant;
    LET $chosen = (SELECT VALUE default_calendar FROM ONLY calendar_inbox WHERE identity = $owner AND tenant = $tenant LIMIT 1);
    LET $own = (SELECT id, timezone, created_at FROM calendar_collection WHERE owner = $owner AND state = "active" AND tenant = $tenant AND components CONTAINS $component ORDER BY created_at, id);
    RETURN $own.find(|$one| $one.id = $chosen) ?? $own[0];
} COMMENT "Interne : agenda qui reçoit les invitations d'une personne ($person : { identity, tenant }) pour un composant : celui qu'elle a choisi s'il est encore à elle, actif et l'accepte, sinon le premier créé ({ id, timezone }) ; NONE si elle n'en a aucun";

DEFINE FUNCTION OVERWRITE fn::calendar_inbox_settings($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        content: { checks: [|$v: any| fn::validation_boolean($v)], default: false },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::error_result("CALENDAR_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field }); };
    LET $p = $report.value;
    LET $person = fn::calendar_person({});
    IF $person == NONE { RETURN fn::error_result("CALENDAR_PERMISSION_DENIED", $p.language, {}); };
    LET $owner = $person.identity;
    LET $tenant = $person.tenant;
    LET $row = (SELECT id, size, content, sealed_key FROM ONLY calendar_inbox WHERE identity = $owner AND tenant = $tenant LIMIT 1);
    LET $place = fn::calendar_inbox_default($person, "VEVENT").id;
    LET $key = IF $place IS NONE { NONE } ELSE { (SELECT VALUE key FROM ONLY calendar_view WHERE collection = $place AND identity = $owner LIMIT 1) };
    LET $text = IF $p.content AND $row.size IS NOT NONE { { content: $row.content, sealed_key: $row.sealed_key } } ELSE { NONE };
    RETURN fn::result_ok({ inbox: $row.id, calendar: $key, availability: $text });
} COMMENT "Réglages de la boîte d'arrivée de la personne ({ content (heures de travail comprises, faux par défaut) }) : { inbox (sa fiche, absente si rien n'a été réglé), calendar (adresse de l'agenda qui reçoit ses invitations ; absente si elle n'en a aucun), availability : { content (texte chiffré), sealed_key } (absent : aucune heure) }. Droit : calendar.access";

DEFINE FUNCTION OVERWRITE fn::calendar_inbox_settings_set($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        calendar: { checks: [|$v: any| fn::validation_path_segment($v, 255)] },
        availability: { checks: [|$v: any| fn::validation_fields_execute($v, {
            inbox: { checks: [|$x: any| fn::validation_record($x, "calendar_inbox")], required: true },
            size: { checks: [|$x: any| fn::validation_integer($x, 1, 65536)], required: true },
            content: { checks: [|$x: any| fn::validation_bytes($x, 1, 131072)], required: true },
            sealed_key: { checks: [|$x: any| fn::validation_required_string($x, 8, 1024), |$x: any| fn::validation_starts_with($x, ["enc:v2:"], true, false)], required: true }
        }, "reject")] },
        clear: { checks: [|$v: any| fn::validation_array_of_strings($v, true, NONE, NONE), |$v: any| $v.map(|$name| fn::validation_enum($name, ["calendar", "availability"], true))], default: [] },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::error_result("CALENDAR_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field }); };
    LET $p = $report.value;
    LET $person = fn::calendar_person({});
    IF $person == NONE { RETURN fn::error_result("CALENDAR_PERMISSION_DENIED", $p.language, {}); };
    LET $found = IF $p.calendar IS NONE { NONE } ELSE { fn::calendar_resolve($person, $p.calendar) };
    IF $p.calendar IS NOT NONE {
        IF $found == NONE { RETURN fn::error_result("CALENDAR_NOT_FOUND", $p.language, {}); };
        IF $found.level != "owner" { RETURN fn::error_result("CALENDAR_ACCESS_DENIED", $p.language, {}); };
        IF "VEVENT" NOT IN $found.collection.components { RETURN fn::error_result("CALENDAR_COMPONENT_NOT_SUPPORTED", $p.language, {}); };
    };
    LET $owner = $person.identity;
    LET $tenant = $person.tenant;
    LET $row = (SELECT VALUE id FROM ONLY calendar_inbox WHERE identity = $owner AND tenant = $tenant LIMIT 1);
    LET $hours = $p.availability;
    -- La clé du texte est liée à la fiche : celle qui est là, ou une nouvelle
    IF $hours IS NOT NONE AND (IF $row IS NONE { record::exists($hours.inbox) } ELSE { $hours.inbox != $row }) { RETURN fn::error_result("CALENDAR_CHANGED", $p.language, {}); };
    LET $place = IF $found == NONE { NONE } ELSE { { default_calendar: $found.collection.id } };
    LET $changes = object::extend(
        $place ?? IF "calendar" IN $p.clear { { default_calendar: NONE } } ELSE { {} },
        IF $hours IS NOT NONE { { size: $hours.size, content: $hours.content, sealed_key: $hours.sealed_key } }
            ELSE IF "availability" IN $p.clear { { size: NONE, content: NONE, sealed_key: NONE } } ELSE { {} }
    );
    IF $row IS NONE AND $place IS NONE AND $hours IS NONE { RETURN fn::result_ok({ inbox: NONE }); };
    LET $saved = IF $row IS NONE { (CREATE ONLY ($hours.inbox ?? type::record("calendar_inbox", rand::string(20))) CONTENT object::extend($changes, { tenant: $tenant, identity: $owner })) }
        ELSE { (UPDATE ONLY $row MERGE $changes) };
    IF $saved == NONE { RETURN fn::error_result("CALENDAR_WRITE_FORBIDDEN", $p.language, { table: "calendar_inbox" }); };
    RETURN fn::result_ok({ inbox: $saved.id });
} COMMENT "Écrit ensemble les réglages de la boîte d'arrivée de la personne ({ calendar (adresse de l'agenda qui recevra ses invitations), availability : { inbox (identifiant lié à la clé du texte : sa fiche, ou une nouvelle), size (avant chiffrement), content (texte chiffré), sealed_key }, clear (calendar, availability) }) : { inbox }. Agenda à elle (CALENDAR_ACCESS_DENIED), visible (CALENDAR_NOT_FOUND) et d'événements (CALENDAR_COMPONENT_NOT_SUPPORTED) ; CALENDAR_CHANGED : fiche créée entre-temps, à relire. Droit : calendar.access";
