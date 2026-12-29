-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- FONCTIONS : partages d'un agenda, agendas partagés avec la personne
-- MODULE    : lyxal_calendar
-- ============================================================================
-- Partagés par le propriétaire, ou par qui a le niveau manage. Un partage à quelqu'un d'une autre
-- organisation ne donne rien : l'adhésion et les rôles sont relus à chaque appel (fn::calendar_level).

DEFINE FUNCTION OVERWRITE fn::calendar_access_refusal($previous: any, $next: any) -> option<string> {
    LET $collection = (SELECT id, tenant, owner, state FROM ONLY $next.out);
    IF $collection == NONE OR $collection.state != "active" OR $collection.tenant != $next.tenant { RETURN "CALENDAR_WRITE_FORBIDDEN"; };
    IF $previous != NONE { RETURN IF $previous.in != $next.in OR $previous.out != $next.out { "CALENDAR_WRITE_FORBIDDEN" } ELSE { NONE }; };
    IF $next.in = $collection.owner OR (record::tb($next.in) = "auth_organization" AND $next.in != $next.tenant) { RETURN "CALENDAR_GRANTEE_INVALID"; };
    LET $id = $collection.id;
    LET $grantee = $next.in;
    RETURN IF array::len(SELECT VALUE id FROM calendar_access WHERE out = $id AND in != $grantee) >= 200 { "CALENDAR_ACCESS_LIMIT" } ELSE { NONE };
} COMMENT "Interne : code du refus d'un partage ($previous, $next : { tenant, in, out }), ou NONE : agenda actif de la même organisation, ni son propriétaire ni une autre organisation, 200 partages au plus";

DEFINE FUNCTION OVERWRITE fn::calendar_grantee_check($v: any) -> object {
    LET $reports = ["auth_identity", "auth_role", "auth_organization"].map(|$table| fn::validation_record($v, $table));
    RETURN $reports.find(|$one| $one.valid) ?? $reports[0];
} COMMENT "Interne : rapport du Core sur un bénéficiaire : identifiant d'une personne, d'un rôle ou d'une organisation";

DEFINE FUNCTION OVERWRITE fn::calendar_access_grant($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        calendar: { checks: [|$v: any| fn::validation_path_segment($v, 255)], required: true },
        grantee: { checks: [|$v: any| fn::calendar_grantee_check($v)], required: true },
        level: { checks: [|$v: any| fn::validation_enum($v, ["freebusy", "read", "respond", "write", "manage"], true)], required: true },
        name: { checks: [|$v: any| fn::validation_required_string($v, 1, 255), |$v: any| { valid: true, value: fn::sanitize_remove_control_chars($v, false) }, |$v: any| fn::validation_required_string($v, 1, 255)] },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::error_result("CALENDAR_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field }); };
    LET $p = $report.value;
    LET $person = fn::calendar_person({});
    IF $person == NONE { RETURN fn::error_result("CALENDAR_PERMISSION_DENIED", $p.language, {}); };
    LET $found = fn::calendar_resolve($person, $p.calendar);
    IF $found == NONE { RETURN fn::error_result("CALENDAR_NOT_FOUND", $p.language, {}); };
    IF !fn::calendar_level_allows($found.level, "share") { RETURN fn::error_result("CALENDAR_ACCESS_DENIED", $p.language, {}); };
    LET $target = $found.collection.id;
    LET $grantee = $p.grantee;
    LET $draft = { tenant: $found.collection.tenant, in: $grantee, out: $target };
    LET $previous = (SELECT * FROM ONLY calendar_access WHERE in = $grantee AND out = $target LIMIT 1);
    LET $refusal = fn::calendar_access_refusal($previous, $draft);
    IF $refusal IS NOT NONE { RETURN fn::error_result($refusal, $p.language, {}); };
    -- Qui peut lire les membres apprend tout de suite une erreur ; sinon le partage reste sans effet
    LET $member = IF record::tb($grantee) = "auth_identity" { fn::auth_organization_member_check({ organization: <string> $draft.tenant, identity: <string> $grantee }) } ELSE { NONE };
    IF $member.ok == true AND $member.data.state IS NONE { RETURN fn::error_result("CALENDAR_GRANTEE_INVALID", $p.language, {}); };
    LET $saved = IF $previous == NONE {
        (RELATE ONLY $grantee->calendar_access->$target CONTENT { tenant: $draft.tenant, level: $p.level, name: $p.name ?? $found.view.name, granted_by: $person.identity })
    } ELSE { (UPDATE ONLY $previous.id MERGE { level: $p.level, name: $p.name ?? $previous.name }) };
    IF $saved == NONE { RETURN fn::error_result("CALENDAR_WRITE_FORBIDDEN", $p.language, { table: "calendar_access" }); };
    RETURN fn::result_ok({ created: $previous == NONE, access: $saved.{ grantee: in, level, name, granted_by, created_at, updated_at } });
} COMMENT "Partage un agenda, ou change un partage ({ calendar, grantee (auth_identity, auth_role ou auth_organization), level (freebusy, read, respond, write, manage), name (proposé au bénéficiaire ; celui de l'agenda par défaut) }) : { created, access }. Droit : propriétaire, ou niveau manage";

DEFINE FUNCTION OVERWRITE fn::calendar_access_revoke($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        calendar: { checks: [|$v: any| fn::validation_path_segment($v, 255)], required: true },
        grantee: { checks: [|$v: any| fn::calendar_grantee_check($v)], required: true },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::error_result("CALENDAR_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field }); };
    LET $p = $report.value;
    LET $person = fn::calendar_person({});
    IF $person == NONE { RETURN fn::error_result("CALENDAR_PERMISSION_DENIED", $p.language, {}); };
    LET $found = fn::calendar_resolve($person, $p.calendar);
    IF $found == NONE { RETURN fn::error_result("CALENDAR_NOT_FOUND", $p.language, {}); };
    IF !fn::calendar_level_allows($found.level, "share") { RETURN fn::error_result("CALENDAR_ACCESS_DENIED", $p.language, {}); };
    LET $target = $found.collection.id;
    LET $grantee = $p.grantee;
    LET $share = (SELECT VALUE id FROM ONLY calendar_access WHERE in = $grantee AND out = $target LIMIT 1);
    IF $share IS NONE { RETURN fn::result_ok({ removed: false }); };
    LET $removed = (DELETE ONLY $share RETURN BEFORE);
    IF $removed == NONE { RETURN fn::error_result("CALENDAR_WRITE_FORBIDDEN", $p.language, { table: "calendar_access" }); };
    RETURN fn::result_ok({ removed: true });
} COMMENT "Retire un partage ({ calendar, grantee }) : { removed (faux s'il n'existait pas) } ; effet immédiat. Droit : propriétaire, ou niveau manage";

DEFINE FUNCTION OVERWRITE fn::calendar_access_list($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        calendar: { checks: [|$v: any| fn::validation_path_segment($v, 255)], required: true },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::error_result("CALENDAR_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field }); };
    LET $p = $report.value;
    LET $person = fn::calendar_person({});
    IF $person == NONE { RETURN fn::error_result("CALENDAR_PERMISSION_DENIED", $p.language, {}); };
    LET $found = fn::calendar_resolve($person, $p.calendar);
    IF $found == NONE { RETURN fn::error_result("CALENDAR_NOT_FOUND", $p.language, {}); };
    IF !fn::calendar_level_allows($found.level, "share") { RETURN fn::error_result("CALENDAR_ACCESS_DENIED", $p.language, {}); };
    LET $target = $found.collection.id;
    RETURN fn::result_ok(SELECT in AS grantee, level, name, granted_by, created_at, updated_at FROM calendar_access WHERE out = $target ORDER BY created_at, grantee);
} COMMENT "Partages d'un agenda ({ calendar }), du plus ancien au plus récent : { grantee, level, name, granted_by, created_at, updated_at }. Droit : propriétaire, ou niveau manage";

DEFINE FUNCTION OVERWRITE fn::calendar_shared($person: object) -> array {
    LET $grantees = fn::calendar_grantees($person);
    LET $where = $person.tenant;
    LET $rows = (SELECT out, level, name, created_at FROM calendar_access WHERE in IN $grantees AND tenant = $where ORDER BY created_at);
    RETURN array::distinct($rows.out).map(|$id| {
        LET $collection = (SELECT * FROM ONLY $id);
        LET $mine = (SELECT * FROM ONLY calendar_view WHERE collection = $id AND identity = $person.identity LIMIT 1);
        LET $level = fn::calendar_best_level($rows.filter(|$row| $row.out = $id).level);
        RETURN { id: $id, collection: $collection, view: $mine, level: $level, name: $rows.find(|$row| $row.out = $id).name };
    }).filter(|$one| $one.level = "freebusy" OR ($one.collection != NONE AND $one.collection.state = "active" AND $one.collection.owner != $person.identity));
} COMMENT "Interne : agendas partagés avec une personne ($person : { identity, tenant }) par elle-même, ses rôles ou son organisation : { id, collection (NONE au niveau freebusy, qui n'en lit rien), view (NONE : jamais ouvert), level, name (proposé) }";

DEFINE FUNCTION OVERWRITE fn::calendar_shared_list($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::error_result("CALENDAR_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field }); };
    LET $p = $report.value;
    LET $person = fn::calendar_person({});
    IF $person == NONE { RETURN fn::error_result("CALENDAR_PERMISSION_DENIED", $p.language, {}); };
    RETURN fn::result_ok(SELECT id AS collection, level, collection.owner AS owner, view.key AS calendar, view.name ?? name AS name, view.hidden ?? false AS hidden FROM fn::calendar_shared($person));
} COMMENT "Agendas que d'autres partagent avec la personne ({}), masqués compris : { collection, level, owner (absent au niveau freebusy), calendar (son adresse ; absente s'il n'a jamais été ouvert), name, hidden }. Droit : calendar.access";

DEFINE FUNCTION OVERWRITE fn::calendar_shared_set($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        collection: { checks: [|$v: any| fn::validation_record($v, "calendar_collection")], required: true },
        hidden: { checks: [|$v: any| fn::validation_boolean($v)], required: true },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::error_result("CALENDAR_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field }); };
    LET $p = $report.value;
    LET $person = fn::calendar_person({});
    IF $person == NONE { RETURN fn::error_result("CALENDAR_PERMISSION_DENIED", $p.language, {}); };
    LET $shared = fn::calendar_shared($person).find(|$one| $one.id = $p.collection AND $one.view != NONE);
    IF $shared == NONE { RETURN fn::error_result("CALENDAR_NOT_FOUND", $p.language, {}); };
    LET $saved = (UPDATE ONLY $shared.view.id SET hidden = $p.hidden);
    IF $saved == NONE { RETURN fn::error_result("CALENDAR_WRITE_FORBIDDEN", $p.language, { table: "calendar_view" }); };
    RETURN fn::result_ok({ collection: $p.collection, hidden: $saved.hidden });
} COMMENT "Masque ou remontre chez soi un agenda partagé ({ collection, hidden }), sans toucher à celui du propriétaire. Droit : calendar.access, et un partage en cours";
