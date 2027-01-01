-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- FONCTIONS : maintenance
-- MODULE    : lyxal_calendar
-- ============================================================================
-- Étapes bornées, appelées par le compte de service jusqu'à more = false.

DEFINE FUNCTION OVERWRITE fn::calendar_purge($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        step: { checks: [|$v: any| fn::validation_enum($v, ["deleting", "tombstones", "messages", "departed", "settings", "personal", "imports", "reminders", "feeds"], true)], required: true },
        after: { checks: [|$v: any| fn::validation_record($v, IF $params.step IN ["settings", "personal"] { "calendar_inbox" } ELSE { "calendar_collection" })] },
        limit: { checks: [|$v: any| fn::validation_integer($v, 1, 1000)], default: 500 },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::error_result("CALENDAR_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field }); };
    LET $p = $report.value;
    IF !fn::calendar_can({ action: "worker" }) { RETURN fn::error_result("CALENDAR_PERMISSION_DENIED", $p.language, {}); };
    LET $settings = fn::calendar_settings_effective({});
    IF $p.step = "deleting" {
        LET $collection = (SELECT VALUE id FROM ONLY calendar_collection WHERE state = "deleting" LIMIT 1);
        IF $collection IS NONE { RETURN fn::result_ok({ done: 0, after: NONE, more: false }); };
        LET $objects = (SELECT VALUE id FROM calendar_object WHERE collection = $collection LIMIT $p.limit);
        IF array::len($objects) > 0 { DELETE $objects; RETURN fn::result_ok({ done: array::len($objects), after: NONE, more: true }); };
        LET $stones = (SELECT VALUE id FROM calendar_tombstone WHERE collection = $collection LIMIT $p.limit);
        IF array::len($stones) > 0 { DELETE $stones; } ELSE { DELETE $collection; };
        RETURN fn::result_ok({ done: 1, after: NONE, more: true });
    };
    IF $p.step = "tombstones" {
        LET $limit_at = time::now() - duration::from_days($settings.tombstone_retention_days);
        LET $old = (SELECT id, collection, seq, created_at FROM calendar_tombstone WHERE created_at < $limit_at ORDER BY created_at LIMIT $p.limit);
        FOR $group IN (SELECT collection, math::max(seq) AS seq FROM $old GROUP BY collection) {
            UPDATE $group.collection SET floor = math::max([floor, $group.seq]);
        };
        DELETE $old.id;
        RETURN fn::result_ok({ done: array::len($old), after: NONE, more: array::len($old) = $p.limit });
    };
    IF $p.step = "messages" {
        LET $old_before = time::now() - 30d;
        LET $old = (SELECT VALUE id FROM calendar_message WHERE created_at < $old_before LIMIT $p.limit);
        DELETE $old;
        DELETE (SELECT VALUE id FROM calendar_message_day WHERE created_at < $old_before LIMIT $p.limit);
        IF array::len($old) = $p.limit { RETURN fn::result_ok({ done: array::len($old), after: NONE, more: true }); };
        -- Les reçus après les messages : un message n'est jamais là sans le sien
        LET $receipts = (SELECT VALUE id FROM calendar_message_receipt WHERE created_at < $old_before LIMIT $p.limit);
        DELETE $receipts;
        RETURN fn::result_ok({ done: array::len($old), after: NONE, more: array::len($receipts) = $p.limit });
    };
    IF $p.step = "reminders" {
        LET $old_before = time::now() - 2d;
        LET $old = (SELECT VALUE id FROM calendar_reminder_count WHERE created_at < $old_before LIMIT $p.limit);
        DELETE $old;
        RETURN fn::result_ok({ done: array::len($old), after: NONE, more: array::len($old) = $p.limit });
    };
    IF $p.step = "feeds" {
        LET $old_before = time::now() - 90d;
        -- NONE est plus petit que toute date
        LET $old = (SELECT VALUE id FROM calendar_feed WHERE (revoked_at IS NOT NONE AND revoked_at < $old_before) OR (expires_at IS NOT NONE AND expires_at < $old_before) LIMIT $p.limit);
        DELETE $old;
        RETURN fn::result_ok({ done: array::len($old), after: NONE, more: array::len($old) = $p.limit });
    };
    IF $p.step = "imports" {
        LET $silent_before = time::now() - 2m;
        LET $lost = (SELECT VALUE id FROM calendar_import WHERE state = "running" AND heartbeat_at < $silent_before LIMIT $p.limit);
        UPDATE $lost SET state = "interrupted";
        LET $old_before = time::now() - 30d;
        LET $old = (SELECT VALUE id FROM calendar_import WHERE created_at < $old_before LIMIT $p.limit);
        DELETE $old;
        RETURN fn::result_ok({ done: array::len($lost) + array::len($old), after: NONE, more: array::len($old) = $p.limit OR array::len($lost) = $p.limit });
    };
    -- Personnes parties : date notée au premier constat, retirée si la personne revient, agenda ou réglages supprimés après le délai
    LET $closed_before = time::now() - duration::from_days($settings.departed_retention_days);
    IF $p.step = "settings" {
        LET $rows = (SELECT id, tenant, identity AS owner, departed_at FROM calendar_inbox WHERE $p.after IS NONE OR id > $p.after ORDER BY id LIMIT $p.limit);
        LET $changed = $rows.map(|$row| {
            LET $present = fn::calendar_owner_present($row);
            IF $present IS NONE OR ($present AND $row.departed_at IS NONE) { RETURN 0; };
            IF $present { UPDATE $row.id SET departed_at = NONE; RETURN 1; };
            IF $row.departed_at IS NONE { UPDATE $row.id SET departed_at = time::now(); RETURN 1; };
            IF $row.departed_at > $closed_before { RETURN 0; };
            LET $identity = $row.owner;
            LET $where = $row.tenant;
            DELETE calendar_personal WHERE identity = $identity AND tenant = $where;
            DELETE $row.id;
            RETURN 1;
        });
        RETURN fn::result_ok({ done: math::sum($changed), after: array::last($rows).id, more: array::len($rows) = $p.limit });
    };
    IF $p.step = "personal" {
        LET $rows = (SELECT id, tenant, identity, personal_size FROM calendar_inbox WHERE $p.after IS NONE OR id > $p.after ORDER BY id LIMIT $p.limit);
        LET $held = $rows.filter(|$row| $row.personal_size > 0);
        -- Une boucle, pas une fermeture : SurrealDB 3.3.4 y rend vide un « IN » servi par un index composé (partages d'une personne)
        FOR $row IN $held { fn::calendar_personal_sweep($row.{ identity, tenant }); };
        RETURN fn::result_ok({ done: array::len($held.filter(|$row| $row.personal_size != $row.id.personal_size)), after: array::last($rows).id, more: array::len($rows) = $p.limit });
    };
    LET $page = (SELECT id, tenant, owner, state, departed_at FROM calendar_collection WHERE $p.after IS NONE OR id > $p.after ORDER BY id LIMIT $p.limit);
    LET $done = $page.map(|$collection| {
        LET $present = IF $collection.state != "active" { NONE } ELSE { fn::calendar_owner_present($collection) };
        IF $present IS NONE OR ($present AND $collection.departed_at IS NONE) { RETURN 0; };
        IF $present { UPDATE $collection.id SET departed_at = NONE; RETURN 1; };
        IF $collection.departed_at IS NONE { UPDATE $collection.id SET departed_at = time::now(); RETURN 1; };
        IF $collection.departed_at > $closed_before { RETURN 0; };
        UPDATE $collection.id SET state = "deleting";
        DELETE calendar_view WHERE collection = $collection.id;
        RETURN 1;
    });
    RETURN fn::result_ok({ done: math::sum($done), after: array::last($page).id, more: array::len($page) = $p.limit });
} COMMENT "Une étape de maintenance ({ step, after, limit }) : deleting (objets d'un agenda supprimé, puis l'agenda), tombstones (suppressions plus vieilles que leur conservation ; un jeton plus ancien est ensuite refusé), messages (invitations, comptes d'envoi et reçus de plus de 30 jours ; done : les invitations), departed (agendas dont le propriétaire n'est plus dans l'organisation : date notée, puis suppression après le délai ; after : dernier agenda vu), settings (de même pour les réglages d'invitation, avec ou sans agenda, et les valeurs personnelles ; after : dernière fiche vue), personal (valeurs personnelles dans un agenda que la personne ne lit plus, un rôle perdu par exemple ; done : les personnes concernées ; after : dernière fiche vue), imports (suivis d'import sans signe de vie depuis 2 minutes dits interrompus, suivis de plus de 30 jours effacés), reminders (comptes de rappels de plus de deux jours), feeds (adresses .ics coupées ou échues depuis 90 jours). { done, after, more }. Droit : calendar.worker (et auth.organization.manage pour departed, settings et personal)";

DEFINE FUNCTION OVERWRITE fn::calendar_sync_reset($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        after: { checks: [|$v: any| fn::validation_record($v, "calendar_collection")] },
        limit: { checks: [|$v: any| fn::validation_integer($v, 1, 1000)], default: 500 },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::error_result("CALENDAR_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field }); };
    LET $p = $report.value;
    IF !fn::calendar_can({ action: "worker" }) { RETURN fn::error_result("CALENDAR_PERMISSION_DENIED", $p.language, {}); };
    LET $page = (SELECT VALUE id FROM calendar_collection WHERE $p.after IS NONE OR id > $p.after ORDER BY id LIMIT $p.limit);
    FOR $collection IN $page { UPDATE $collection SET epoch = rand::string(12); };
    RETURN fn::result_ok({ done: array::len($page), after: array::last($page), more: array::len($page) = $p.limit });
} COMMENT "Après une restauration de la base, hôte arrêté ({ after, limit }) : nouvelle époque de chaque agenda ; les ETag et les jetons d'avant ne valent plus, chaque logiciel refait une synchronisation complète. { done, after, more }. Droit : calendar.worker";
