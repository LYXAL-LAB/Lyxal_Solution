-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- FONCTIONS : limites
-- MODULE    : lyxal_contacts
-- ============================================================================

DEFINE FUNCTION OVERWRITE fn::contacts_settings_get($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        tenant: { checks: [|$v: any| fn::validation_record($v, "auth_organization")] },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::error_result("CONTACTS_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field }); };
    LET $p = $report.value;
    IF !fn::contacts_can({ action: "settings", tenant: $p.tenant }) { RETURN fn::error_result("CONTACTS_PERMISSION_DENIED", $p.language, {}); };
    LET $scope = IF $p.tenant IS NONE { "installation" } ELSE { <string> record::id($p.tenant) };
    RETURN fn::result_ok({
        own: (SELECT * FROM ONLY contacts_settings WHERE scope_key = $scope LIMIT 1),
        effective: fn::contacts_settings_effective({ tenant: $p.tenant })
    });
} COMMENT "Limites d'une portée ({ tenant }, absent : installation) : { own, effective }. Droit : gestion, ou usage des carnets dans l'organisation";

DEFINE FUNCTION OVERWRITE fn::contacts_settings_set($params: object) {
    LET $integer = |$low: int, $high: int| { checks: [|$v: any| fn::validation_integer($v, $low, $high)] };
    LET $limits = {
        max_card_bytes: $integer(10240, 1048576), max_cards: $integer(100, 100000), max_books: $integer(1, 1000), quota_bytes: $integer(1048576, 1099511627776),
        tombstone_retention_days: $integer(7, 400), departed_retention_days: $integer(1, 400)
    };
    LET $names = array::append(object::keys($limits), "directory");
    LET $report = fn::validation_fields_execute($params, object::extend($limits, {
        tenant: { checks: [|$v: any| fn::validation_record($v, "auth_organization")] },
        directory: { checks: [|$v: any| fn::validation_boolean($v)] },
        clear: { checks: [|$v: any| fn::validation_array_of_strings($v, true, NONE, NONE), |$v: any| $v.map(|$name| fn::validation_enum($name, $names, true))], default: [] },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }), "reject");
    IF !$report.valid { RETURN fn::error_result("CONTACTS_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field }); };
    LET $p = $report.value;
    LET $misplaced = IF $p.tenant IS NONE { [] } ELSE { ["tombstone_retention_days", "departed_retention_days"].filter(|$name| $p[$name] IS NOT NONE) };
    IF array::len($misplaced) > 0 { RETURN fn::error_result("CONTACTS_INVALID_PARAMETERS", $p.language, { fields: object::from_entries($misplaced.map(|$name| [$name, ["installation_only"]])) }); };
    IF $p.tenant IS NONE AND $p.directory IS NOT NONE { RETURN fn::error_result("CONTACTS_INVALID_PARAMETERS", $p.language, { fields: { directory: ["organization_only"] } }); };
    IF !fn::contacts_can({ action: "manage", tenant: $p.tenant }) { RETURN fn::error_result("CONTACTS_PERMISSION_DENIED", $p.language, {}); };
    LET $scope = IF $p.tenant IS NONE { "installation" } ELSE { <string> record::id($p.tenant) };
    LET $changes = object::from_entries($names.filter(|$name| $p[$name] IS NOT NONE OR $name IN $p.clear).map(|$name| [$name, IF $name IN $p.clear { NONE } ELSE { $p[$name] }]));
    LET $id = type::record("contacts_settings", $scope);
    LET $saved = IF record::exists($id) { (UPDATE ONLY $id MERGE $changes) } ELSE { (CREATE ONLY $id CONTENT object::extend($changes, { tenant: $p.tenant })) };
    IF $saved == NONE { RETURN fn::error_result("CONTACTS_WRITE_FORBIDDEN", $p.language, { table: "contacts_settings" }); };
    RETURN fn::result_ok({ own: $saved, effective: fn::contacts_settings_effective({ tenant: $p.tenant }) });
} COMMENT "Règle les limites d'une portée ({ tenant (absent : installation), max_card_bytes, max_cards, max_books, quota_bytes, tombstone_retention_days et departed_retention_days (installation seulement), directory (organisation seulement : personnes de l'organisation proposées par la complétion), clear : réglages remises par défaut }) ; un champ absent est gardé. Droit : contacts.manage, ou contacts.installation.manage";
