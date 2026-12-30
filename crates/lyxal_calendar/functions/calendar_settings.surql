-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- FONCTIONS : limites
-- MODULE    : lyxal_calendar
-- ============================================================================

DEFINE FUNCTION OVERWRITE fn::calendar_settings_get($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        tenant: { checks: [|$v: any| fn::validation_record($v, "auth_organization")] },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::error_result("CALENDAR_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field }); };
    LET $p = $report.value;
    IF !fn::calendar_can({ action: "settings", tenant: $p.tenant }) { RETURN fn::error_result("CALENDAR_PERMISSION_DENIED", $p.language, {}); };
    LET $scope = IF $p.tenant IS NONE { "installation" } ELSE { <string> record::id($p.tenant) };
    RETURN fn::result_ok({
        own: (SELECT * FROM ONLY calendar_settings WHERE scope_key = $scope LIMIT 1),
        effective: fn::calendar_settings_effective({ tenant: $p.tenant })
    });
} COMMENT "Limites d'une portée ({ tenant }, absent : installation) : { own, effective }. Droit : gestion, ou usage des agendas dans l'organisation";

DEFINE FUNCTION OVERWRITE fn::calendar_settings_set($params: object) {
    LET $integer = |$low: int, $high: int| { checks: [|$v: any| fn::validation_integer($v, $low, $high)] };
    LET $limits = {
        max_object_bytes: $integer(10240, 1048576), max_objects: $integer(100, 100000), max_calendars: $integer(1, 1000), quota_bytes: $integer(1048576, 1099511627776),
        tombstone_retention_days: $integer(7, 400), departed_retention_days: $integer(1, 400),
        freebusy_open: { checks: [|$v: any| fn::validation_boolean($v)] }, reminders_allowed: { checks: [|$v: any| fn::validation_boolean($v)] },
        feed_level: { checks: [|$v: any| fn::validation_enum($v, ["none", "busy", "details"], true)] }
    };
    LET $names = object::keys($limits);
    LET $report = fn::validation_fields_execute($params, object::extend($limits, {
        tenant: { checks: [|$v: any| fn::validation_record($v, "auth_organization")] },
        clear: { checks: [|$v: any| fn::validation_array_of_strings($v, true, NONE, NONE), |$v: any| $v.map(|$name| fn::validation_enum($name, $names, true))], default: [] },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }), "reject");
    IF !$report.valid { RETURN fn::error_result("CALENDAR_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field }); };
    LET $p = $report.value;
    LET $misplaced = IF $p.tenant IS NONE { [] } ELSE { ["tombstone_retention_days", "departed_retention_days"].filter(|$name| $p[$name] IS NOT NONE) };
    IF array::len($misplaced) > 0 { RETURN fn::error_result("CALENDAR_INVALID_PARAMETERS", $p.language, { fields: object::from_entries($misplaced.map(|$name| [$name, ["installation_only"]])) }); };
    IF !fn::calendar_can({ action: "manage", tenant: $p.tenant }) { RETURN fn::error_result("CALENDAR_PERMISSION_DENIED", $p.language, {}); };
    LET $scope = IF $p.tenant IS NONE { "installation" } ELSE { <string> record::id($p.tenant) };
    LET $changes = object::from_entries($names.filter(|$name| $p[$name] IS NOT NONE OR $name IN $p.clear).map(|$name| [$name, IF $name IN $p.clear { NONE } ELSE { $p[$name] }]));
    LET $id = type::record("calendar_settings", $scope);
    LET $saved = IF record::exists($id) { (UPDATE ONLY $id MERGE $changes) } ELSE { (CREATE ONLY $id CONTENT object::extend($changes, { tenant: $p.tenant })) };
    IF $saved == NONE { RETURN fn::error_result("CALENDAR_WRITE_FORBIDDEN", $p.language, { table: "calendar_settings" }); };
    RETURN fn::result_ok({ own: $saved, effective: fn::calendar_settings_effective({ tenant: $p.tenant }) });
} COMMENT "Règle les limites d'une portée ({ tenant (absent : installation), max_object_bytes, max_objects, max_calendars, quota_bytes, tombstone_retention_days et departed_retention_days (installation seulement), freebusy_open (temps occupé visible des collègues sans partage), reminders_allowed (rappels permis), feed_level (ce que laissent sortir les adresses .ics : none, busy, details), clear : réglages remis par défaut }) ; un champ absent est gardé. Droit : calendar.manage, ou calendar.installation.manage";
