-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- FONCTIONS : temps occupé d'un collègue
-- MODULE    : lyxal_calendar
-- ============================================================================
-- L'hôte lit les textes et n'en rend que des périodes (lyxal_dav). Ici : qui se laisse interroger, et par
-- quels agendas. Session système.

DEFINE FUNCTION OVERWRITE fn::calendar_busy_people($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        person: { checks: [|$v: any| fn::calendar_person_check($v)], required: true },
        addresses: { checks: [|$v: any| fn::validation_array_of_strings($v, false, NONE, NONE), |$v: any| fn::validation_array_length($v, 1, 200)], required: true },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::error_result("CALENDAR_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field }); };
    LET $p = $report.value;
    LET $person = fn::calendar_person({ person: $p.person });
    IF $person == NONE { RETURN fn::error_result("CALENDAR_PERMISSION_DENIED", $p.language, {}); };
    LET $found = fn::calendar_schedule_people({ tenant: <string> $person.tenant, addresses: $p.addresses });
    IF !$found.ok { RETURN $found; };
    LET $open = fn::calendar_settings_effective({ tenant: $person.tenant }).freebusy_open;
    LET $grantees = IF $open { [] } ELSE { fn::calendar_grantees($person) };
    LET $people = array::distinct($found.data.identity).map(|$identity| {
        LET $known = fn::calendar_busy_calendars($person, $identity, $open, $grantees);
        LET $hours = (SELECT VALUE id FROM ONLY calendar_inbox WHERE identity = $identity AND tenant = $person.tenant AND size IS NOT NONE LIMIT 1);
        RETURN IF $known IS NONE { NONE } ELSE { { identity: $identity, addresses: fn::calendar_addresses({ identity: $identity, tenant: $person.tenant }), calendars: $known, availability: $hours } };
    }).filter(|$one| $one != NONE);
    RETURN fn::result_ok({
        people: $people,
        addresses: $found.data.filter(|$one| $one.identity IN $people.identity)
    });
} COMMENT "Collègues dont une personne peut connaître le temps occupé, parmi des adresses ({ person ({ identity, tenant }), addresses (1 à 200) }) : { addresses : [{ address (telle que donnée), identity }], people : [{ identity, addresses (toutes les siennes), calendars : [{ calendar, timezone, attending (seules comptent les réunions que la personne a acceptées, même à titre provisoire) }], availability (fiche de ses heures de travail, si elle en a) }] } ; inconnus et refusés sont omis. Session système";

DEFINE FUNCTION OVERWRITE fn::calendar_busy_calendars($person: object, $identity: record<auth_identity>, $open: bool, $grantees: array) -> option<array> {
    LET $tenant = $person.tenant;
    LET $all = (SELECT id, timezone FROM calendar_collection WHERE owner = $identity AND state = "active" AND tenant = $tenant AND components CONTAINS "VEVENT" ORDER BY id);
    LET $seen = IF $open OR $identity = $person.identity { $all }
        ELSE { $all.filter(|$one| {
            LET $id = $one.id;
            RETURN array::len(SELECT VALUE id FROM calendar_access WHERE out = $id AND in IN $grantees) > 0;
        }) };
    -- Rien de partagé : ne pas laisser croire que la personne est libre
    IF !$open AND $identity != $person.identity AND array::is_empty($seen) { RETURN NONE; };
    LET $rules = (SELECT collection, availability FROM calendar_view WHERE identity = $identity AND tenant = $tenant AND availability != "all");
    LET $ignored = $rules.filter(|$one| $one.availability = "none").collection;
    LET $attending = $rules.filter(|$one| $one.availability = "attending").collection;
    RETURN $seen.filter(|$one| $one.id NOT IN $ignored).map(|$one| { calendar: $one.id, timezone: $one.timezone, attending: $one.id IN $attending });
} COMMENT "Interne : agendas d'un collègue ($identity) qui disent à une personne ($person) s'il est occupé : tous si l'organisation l'ouvre ($open) ou s'il s'agit d'elle-même, sinon ceux partagés avec elle ($grantees), à partir du niveau freebusy ; sans ceux que leur propriétaire a mis hors de ses disponibilités. NONE : il ne lui dit rien";

DEFINE FUNCTION OVERWRITE fn::calendar_busy_availability($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        availability: { checks: [|$v: any| fn::validation_record($v, "calendar_inbox")], required: true },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::error_result("CALENDAR_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field }); };
    LET $p = $report.value;
    -- Un texte entier : jamais à une session de personne
    IF !fn::auth_session_valid({}).system { RETURN fn::error_result("CALENDAR_PERMISSION_DENIED", $p.language, {}); };
    LET $row = (SELECT id, content, sealed_key FROM ONLY $p.availability);
    RETURN fn::result_ok({ inbox: $row.id, content: $row.content, sealed_key: $row.sealed_key });
} COMMENT "Heures de travail d'une personne rendue par fn::calendar_busy_people ({ availability }) : { inbox (sa fiche), content (texte chiffré), sealed_key }, absents si elle les a retirées depuis. Session système";

DEFINE FUNCTION OVERWRITE fn::calendar_busy_texts($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        calendar: { checks: [|$v: any| fn::validation_record($v, "calendar_collection")], required: true },
        from: { checks: [|$v: any| fn::validation_datetime($v, NONE, NONE)], required: true },
        until: { checks: [|$v: any| fn::validation_datetime($v, NONE, NONE)], required: true },
        after: { checks: [|$v: any| fn::validation_path_segment($v, 255)] },
        max_bytes: { checks: [|$v: any| fn::validation_integer($v, 1048576, 134217728)], required: true },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::error_result("CALENDAR_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field }); };
    LET $p = $report.value;
    -- Des textes entiers : jamais à une session de personne
    IF !fn::auth_session_valid({}).system { RETURN fn::error_result("CALENDAR_PERMISSION_DENIED", $p.language, {}); };
    LET $id = $p.calendar;
    LET $from = $p.from;
    LET $until = $p.until;
    LET $previous_name = $p.after ?? "";
    LET $rows = (SELECT id, name, size FROM calendar_object WITH INDEX calendar_object_ends WHERE collection = $id AND ends_at >= $from AND starts_at <= $until AND name > $previous_name AND component = "VEVENT" ORDER BY name LIMIT 201);
    LET $kept = array::fold($rows, { count: 0, bytes: 0 }, |$acc, $one| {
        LET $bytes = $acc.bytes + $one.size;
        RETURN IF $bytes > $p.max_bytes { { count: $acc.count, bytes: $bytes } } ELSE { { count: $acc.count + 1, bytes: $bytes } };
    }).count;
    LET $page = array::slice($rows, 0, math::min([$kept, 200]));
    RETURN fn::result_ok({
        items: (SELECT object, body.content AS content, body.sealed_key AS sealed_key FROM (SELECT id AS object, type::record("calendar_body", record::id(id)).{ content, sealed_key } AS body FROM $page)),
        next: IF array::len($rows) > array::len($page) { array::last($page).name } ELSE { NONE }
    });
} COMMENT "Textes chiffrés d'un agenda rendu par fn::calendar_busy_people qui peuvent toucher une période ({ calendar, from, until, after (next de la page précédente), max_bytes (1 Mio au moins : un objet y tient toujours) }) : { items : [{ object, content, sealed_key }] (200 au plus), next (absent : fin) }. Session système";
