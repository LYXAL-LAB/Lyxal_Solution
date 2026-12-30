-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- FONCTIONS : maintenance
-- MODULE    : lyxal_contacts
-- ============================================================================
-- Étapes bornées, appelées par le compte de service jusqu'à more = false.

DEFINE FUNCTION OVERWRITE fn::contacts_purge($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        step: { checks: [|$v: any| fn::validation_enum($v, ["deleting", "tombstones", "departed", "imports"], true)], required: true },
        after: { checks: [|$v: any| fn::validation_record($v, "contacts_book")] },
        limit: { checks: [|$v: any| fn::validation_integer($v, 1, 1000)], default: 500 },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::error_result("CONTACTS_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field }); };
    LET $p = $report.value;
    IF !fn::contacts_can({ action: "worker" }) { RETURN fn::error_result("CONTACTS_PERMISSION_DENIED", $p.language, {}); };
    LET $settings = fn::contacts_settings_effective({});
    IF $p.step = "deleting" {
        LET $book = (SELECT VALUE id FROM ONLY contacts_book WHERE state = "deleting" LIMIT 1);
        IF $book IS NONE { RETURN fn::result_ok({ done: 0, after: NONE, more: false }); };
        LET $objects = (SELECT VALUE id FROM contacts_card WHERE book = $book LIMIT $p.limit);
        IF array::len($objects) > 0 { DELETE $objects; RETURN fn::result_ok({ done: array::len($objects), after: NONE, more: true }); };
        LET $stones = (SELECT VALUE id FROM contacts_tombstone WHERE book = $book LIMIT $p.limit);
        IF array::len($stones) > 0 { DELETE $stones; } ELSE { DELETE $book; };
        RETURN fn::result_ok({ done: 1, after: NONE, more: true });
    };
    IF $p.step = "tombstones" {
        LET $limit_at = time::now() - duration::from_days($settings.tombstone_retention_days);
        LET $old = (SELECT id, book, seq, created_at FROM contacts_tombstone WHERE created_at < $limit_at ORDER BY created_at LIMIT $p.limit);
        FOR $group IN (SELECT book, math::max(seq) AS seq FROM $old GROUP BY book) {
            UPDATE $group.book SET floor = math::max([floor, $group.seq]);
        };
        DELETE $old.id;
        RETURN fn::result_ok({ done: array::len($old), after: NONE, more: array::len($old) = $p.limit });
    };
    IF $p.step = "imports" {
        LET $silent_before = time::now() - 2m;
        LET $lost = (SELECT VALUE id FROM contacts_import WHERE state = "running" AND heartbeat_at < $silent_before LIMIT $p.limit);
        UPDATE $lost SET state = "interrupted";
        LET $old_before = time::now() - 30d;
        LET $old = (SELECT VALUE id FROM contacts_import WHERE created_at < $old_before LIMIT $p.limit);
        DELETE $old;
        RETURN fn::result_ok({ done: array::len($lost) + array::len($old), after: NONE, more: array::len($old) = $p.limit OR array::len($lost) = $p.limit });
    };
    -- Personnes parties : date notée au premier constat, retirée si la personne revient, carnet supprimé après le délai
    LET $page = (SELECT id, tenant, owner, state, departed_at FROM contacts_book WHERE $p.after IS NONE OR id > $p.after ORDER BY id LIMIT $p.limit);
    LET $closed_before = time::now() - duration::from_days($settings.departed_retention_days);
    LET $done = $page.map(|$book| {
        LET $present = IF $book.state != "active" { NONE } ELSE { fn::contacts_owner_present($book) };
        IF $present IS NONE OR ($present AND $book.departed_at IS NONE) { RETURN 0; };
        IF $present { UPDATE $book.id SET departed_at = NONE; RETURN 1; };
        IF $book.departed_at IS NONE { UPDATE $book.id SET departed_at = time::now(); RETURN 1; };
        IF $book.departed_at > $closed_before { RETURN 0; };
        UPDATE $book.id SET state = "deleting";
        DELETE contacts_view WHERE book = $book.id;
        RETURN 1;
    });
    RETURN fn::result_ok({ done: math::sum($done), after: array::last($page).id, more: array::len($page) = $p.limit });
} COMMENT "Une étape de maintenance ({ step, after, limit }) : deleting (contacts d'un carnet supprimé, puis le carnet), tombstones (suppressions plus vieilles que leur conservation ; un jeton plus ancien est ensuite refusé), departed (carnets dont le propriétaire n'est plus dans l'organisation : date notée, puis suppression après le délai ; after : dernier carnet vu), imports (suivis d'import sans signe de vie depuis 2 minutes dits interrompus, suivis de plus de 30 jours effacés). { done, after, more }. Droit : contacts.worker (et auth.organization.manage pour departed)";

DEFINE FUNCTION OVERWRITE fn::contacts_sync_reset($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        after: { checks: [|$v: any| fn::validation_record($v, "contacts_book")] },
        limit: { checks: [|$v: any| fn::validation_integer($v, 1, 1000)], default: 500 },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::error_result("CONTACTS_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field }); };
    LET $p = $report.value;
    IF !fn::contacts_can({ action: "worker" }) { RETURN fn::error_result("CONTACTS_PERMISSION_DENIED", $p.language, {}); };
    LET $page = (SELECT VALUE id FROM contacts_book WHERE $p.after IS NONE OR id > $p.after ORDER BY id LIMIT $p.limit);
    FOR $book IN $page { UPDATE $book SET epoch = rand::string(12); };
    RETURN fn::result_ok({ done: array::len($page), after: array::last($page), more: array::len($page) = $p.limit });
} COMMENT "Après une restauration de la base, hôte arrêté ({ after, limit }) : nouvelle époque de chaque carnet ; les ETag et les jetons d'avant ne valent plus, chaque logiciel refait une synchronisation complète. { done, after, more }. Droit : contacts.worker";
