-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- FONCTIONS : rappels
-- MODULE    : lyxal_calendar
-- ============================================================================
-- Les alarmes sont lues en Rust, dans le texte déchiffré. Ici : quand le relire, qui reçoit, et l'envoi :
-- calendar.alarm.due est publié dans la transaction qui avance la ligne, une fois quel que soit le
-- nombre de nœuds. Qui consomme cet événement n'est pas connu ici.

DEFINE FUNCTION OVERWRITE fn::calendar_reminders_set($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        calendar: { checks: [|$v: any| fn::validation_path_segment($v, 255)], required: true },
        enabled: { checks: [|$v: any| fn::validation_boolean($v)], required: true },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::error_result("CALENDAR_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field }); };
    LET $p = $report.value;
    LET $person = fn::calendar_person({});
    IF $person == NONE { RETURN fn::error_result("CALENDAR_PERMISSION_DENIED", $p.language, {}); };
    LET $found = fn::calendar_resolve($person, $p.calendar);
    IF $found == NONE { RETURN fn::error_result("CALENDAR_NOT_FOUND", $p.language, {}); };
    IF $p.enabled AND !fn::calendar_settings_effective({ tenant: $person.tenant }).reminders_allowed { RETURN fn::error_result("CALENDAR_REMINDERS_DISABLED", $p.language, {}); };
    LET $saved = (UPDATE ONLY $found.view.id SET reminders = IF $p.enabled { "on" } ELSE { "none" });
    IF $saved == NONE { RETURN fn::error_result("CALENDAR_WRITE_FORBIDDEN", $p.language, { table: "calendar_view" }); };
    RETURN fn::result_ok({ calendar: $p.calendar, enabled: $saved.reminders = "on" });
} COMMENT "Allume ou éteint les rappels d'un agenda pour la personne ({ calendar, enabled }) : { calendar, enabled } ; éteints par défaut. Une alarme passée n'est pas rattrapée. CALENDAR_REMINDERS_DISABLED si l'organisation ne les permet pas. Droit : lire les titres de l'agenda";

DEFINE FUNCTION OVERWRITE fn::calendar_alarm_follow($previous: any, $next: any) -> none {
    IF $next == NONE { RETURN NONE; };
    LET $row = type::record("calendar_alarm", record::id($next.id));
    IF !$next.alarm {
        IF $previous.alarm == true { DELETE $row; };
        RETURN NONE;
    };
    LET $now = time::now();
    UPSERT $row SET tenant = $next.tenant, object = $next.id, collection = $next.collection, since = time::min([since ?? $now, $now]), due_at = $now, generation = (generation ?? 0) + 1, attempts = 0 RETURN NONE;
    RETURN NONE;
} COMMENT "Interne : suites d'une écriture d'objet ($previous, $next) pour ses rappels : à examiner tout de suite, ou plus d'alarme. La ligne d'un objet supprimé part avec lui";

DEFINE FUNCTION OVERWRITE fn::calendar_alarm_wake($collection: record<calendar_collection>, $asleep: bool) -> none {
    LET $now = time::now();
    LET $rows = (SELECT id, due_at FROM calendar_alarm WHERE collection = $collection);
    UPDATE $rows.filter(|$row| ($row.due_at >= d"9999-01-01T00:00:00Z") = $asleep).id
        SET since = IF $asleep { $now } ELSE { time::min([since, $now]) }, due_at = $now, generation += 1 RETURN NONE;
    RETURN NONE;
} COMMENT "Interne : à examiner tout de suite, les lignes endormies d'un agenda ($asleep : quelqu'un vient d'allumer ses rappels), ou les autres (son fuseau a changé)";

DEFINE FUNCTION OVERWRITE fn::calendar_alarm_people($home: record<calendar_collection>, $among: option<array>) -> option<array> {
    LET $views = (SELECT identity, hidden FROM calendar_view WHERE collection = $home AND reminders = "on" LIMIT 1000);
    LET $collection = (SELECT id, tenant, owner, state FROM ONLY $home);
    IF array::is_empty($views) OR $collection == NONE OR $collection.state != "active" { RETURN NONE; };
    LET $tenant = $collection.tenant;
    IF !fn::calendar_settings_effective({ tenant: $tenant }).reminders_allowed { RETURN []; };
    LET $wanted = $views.filter(|$view| !$view.hidden AND ($among IS NONE OR $view.identity IN $among)).identity;
    LET $allowed = array::flatten(array::clump($wanted, 200).map(|$some| {
        LET $kept = fn::auth_members_permitted({ organization: <string> $tenant, permission: "calendar.access", identities: $some.map(|$one| <string> $one) });
        IF !$kept.ok { THROW $kept.error.code; };
        RETURN $kept.data;
    }));
    RETURN $allowed.map(|$one| { identity: $one, level: fn::calendar_level({ identity: $one, tenant: $tenant }, $collection) })
        .filter(|$one| fn::calendar_level_allows($one.level, "read"));
} COMMENT "Interne : à qui rappeler les événements d'un agenda ($home ; $among : parmi ces personnes seulement) : [{ identity, level }], qui ont allumé ses rappels, le gardent chez elles et en lisent les titres aujourd'hui ; [] si personne ne le peut, NONE si personne ne les a allumés";

DEFINE FUNCTION OVERWRITE fn::calendar_alarm_claim($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        limit: { checks: [|$v: any| fn::validation_integer($v, 1, 100)], default: 20 },
        lease_seconds: { checks: [|$v: any| fn::validation_integer($v, 10, 600)], default: 120 },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::error_result("CALENDAR_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field }); };
    LET $p = $report.value;
    IF !fn::calendar_can({ action: "worker" }) { RETURN fn::error_result("CALENDAR_PERMISSION_DENIED", $p.language, {}); };
    LET $now = time::now();
    LET $due = (SELECT id, collection, due_at FROM calendar_alarm WHERE due_at <= $now ORDER BY due_at LIMIT $p.limit);
    LET $until = $now + duration::from_secs($p.lease_seconds);
    LET $items = array::flatten(array::distinct($due.collection).map(|$home| {
        LET $rows = $due.filter(|$row| $row.collection = $home).id;
        LET $people = fn::calendar_alarm_people($home, NONE);
        IF $people IS NONE OR array::is_empty($people) {
            LET $next = IF $people IS NONE { d"9999-12-31T00:00:00Z" } ELSE { $now + 1h };
            UPDATE $rows SET since = $next, due_at = $next, generation += 1, attempts = 0 RETURN NONE;
            RETURN [];
        };
        LET $collection = (SELECT tenant, owner, timezone FROM ONLY $home);
        LET $addresses = IF $collection.owner IS NONE { [] } ELSE { fn::calendar_addresses({ identity: $collection.owner, tenant: $collection.tenant }) };
        RETURN $rows.map(|$row| fn::calendar_alarm_item($row, $until, { calendar: $home, tenant: $collection.tenant, timezone: $collection.timezone, addresses: $addresses, people: $people }));
    }));
    LET $next_at = (SELECT VALUE due_at FROM calendar_alarm WHERE due_at > $now ORDER BY due_at LIMIT 1)[0];
    RETURN fn::result_ok({ items: $items.filter(|$one| $one != NONE), waiting: array::len($due), next_at: $next_at });
} COMMENT "Réserve les objets dont une alarme sonne, du plus ancien au plus récent ({ limit (20), lease_seconds (120) }) : { items: [{ object, calendar, tenant, generation, since, content, sealed_key, timezone, addresses (du propriétaire), people: [{ identity, level }] }], waiting (lignes vues), next_at (prochaine échéance connue) }. Personne n'a allumé les rappels de l'agenda : la ligne s'endort ; personne ne peut les recevoir : nouvel examen dans une heure. Sans conclusion avant la fin du bail, un objet est repris. Droit : calendar.worker (session système)";

DEFINE FUNCTION OVERWRITE fn::calendar_alarm_item($row: record<calendar_alarm>, $until: datetime, $shared: object) -> option<object> {
    LET $held = (UPDATE ONLY $row SET due_at = $until, generation += 1 RETURN object, generation, since);
    LET $body = (SELECT content, sealed_key FROM ONLY type::record("calendar_body", record::id($row)));
    RETURN IF $held == NONE OR $body == NONE { NONE } ELSE { object::extend(object::extend($shared, $held), $body) };
} COMMENT "Interne : réserve une ligne ($row, $until : fin du bail) et y joint le texte de l'objet et ce que partagent ceux de son agenda ($shared)";

DEFINE FUNCTION OVERWRITE fn::calendar_alarm_fired_check($v: any) -> object {
    RETURN fn::validation_fields_execute($v, {
        event_id: { checks: [|$x: any| fn::validation_uuid($x)], required: true },
        identity: { checks: [|$x: any| fn::validation_record($x, "auth_identity")], required: true },
        private: { checks: [|$x: any| fn::validation_boolean($x)], required: true },
        alarm_id: { checks: [|$x: any| fn::validation_required_string($x, 1, 64)], required: true },
        occurrence: { checks: [|$x: any| fn::validation_datetime($x, NONE, NONE)] },
        trigger_at: { checks: [|$x: any| fn::validation_datetime($x, NONE, NONE)], required: true },
        starts_at: { checks: [|$x: any| fn::validation_datetime($x, NONE, NONE)] },
        all_day: { checks: [|$x: any| fn::validation_boolean($x)], default: false },
        timezone: { checks: [|$x: any| fn::validation_max_length($x, 64)] },
        expires_at: { checks: [|$x: any| fn::validation_datetime($x, NONE, NONE)], required: true },
        secret: { checks: [|$x: any| fn::validation_required_string($x, 8, 4096), |$x: any| fn::validation_starts_with($x, ["enc:v2:"], true, false)], required: true }
    }, "reject");
} COMMENT "Interne : contrôle d'un rappel d'une personne ({ event_id (auquel le secret est lié), identity, private (événement privé : les lecteurs seuls ne l'ont pas), alarm_id, occurrence (date d'origine), trigger_at, starts_at, all_day, timezone, expires_at, secret (enc:v2) })";

DEFINE FUNCTION OVERWRITE fn::calendar_reminder_take($identity: record<auth_identity>) -> bool {
    LET $now = time::now();
    LET $day = time::format($now, "%Y-%m-%d");
    LET $hour = time::hour($now);
    LET $counts = (SELECT record::id(id)[2] AS hour, sent FROM calendar_reminder_count:[$identity, $day, 0]..=[$identity, $day, 23]);
    IF math::sum($counts.sent) >= 300 OR ($counts.find(|$one| $one.hour = $hour).sent ?? 0) >= 60 { RETURN false; };
    UPSERT type::record("calendar_reminder_count", [$identity, $day, $hour]) SET identity = $identity, sent = (sent ?? 0) + 1 RETURN NONE;
    RETURN true;
} COMMENT "Interne : compte un rappel de plus pour une personne, ou faux au-delà de 60 dans l'heure ou de 300 dans le jour (UTC)";

DEFINE FUNCTION OVERWRITE fn::calendar_alarm_publish($row: object, $one: object) -> none {
    LET $published = fn::event_publish({
        event_id: $one.event_id,
        event_type: "calendar.alarm.due",
        producer: "lyxal_calendar",
        source: $row.object,
        payload: {
            alarm_id: $one.alarm_id, identity: <string> $one.identity, tenant: <string> record::id($row.tenant), calendar_id: <string> $row.collection, object_id: <string> $row.object,
            occurrence: $one.occurrence, trigger_at: $one.trigger_at, starts_at: $one.starts_at, all_day: $one.all_day, timezone: $one.timezone, expires_at: $one.expires_at, secret: $one.secret
        },
        metadata: {}
    });
    IF !$published.ok { THROW $published.error.code; };
    RETURN NONE;
} COMMENT "Interne : publie calendar.alarm.due pour une personne ($row : la ligne de l'objet, $one : fn::calendar_alarm_fired_check) : identifiants et dates, titre et lieu scellés ; un refus annule la conclusion";

DEFINE FUNCTION OVERWRITE fn::calendar_alarm_commit($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        object: { checks: [|$v: any| fn::validation_record($v, "calendar_object")], required: true },
        generation: { checks: [|$v: any| fn::validation_integer($v, 1, NONE)], required: true },
        until: { checks: [|$v: any| fn::validation_datetime($v, NONE, NONE)] },
        next_at: { checks: [|$v: any| fn::validation_datetime($v, NONE, NONE)] },
        fired: { checks: [|$v: any| fn::validation_array_length($v, 0, 100), |$v: any| $v.map(|$one| fn::calendar_alarm_fired_check($one))], default: [] },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::error_result("CALENDAR_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field }); };
    LET $p = $report.value;
    IF !fn::calendar_can({ action: "worker" }) { RETURN fn::error_result("CALENDAR_PERMISSION_DENIED", $p.language, {}); };
    LET $row = (SELECT * FROM ONLY type::record("calendar_alarm", record::id($p.object)));
    IF $row == NONE OR $row.generation != $p.generation { RETURN fn::error_result("CALENDAR_ALARM_STALE", $p.language, {}); };
    LET $fired = $p.fired;
    LET $people = IF array::is_empty($fired) { [] } ELSE { fn::calendar_alarm_people($row.collection, array::distinct($fired.identity)) ?? [] };
    LET $outcomes = $fired.map(|$one| {
        LET $level = $people.find(|$person| $person.identity = $one.identity).level;
        IF $level IS NONE OR ($one.private AND !fn::calendar_level_allows($level, "write")) { RETURN "dropped"; };
        IF !fn::calendar_reminder_take($one.identity) { RETURN "limited"; };
        fn::calendar_alarm_publish($row, $one);
        RETURN "published";
    });
    LET $until = $p.until;
    IF $until IS NOT NONE {
        IF $p.next_at IS NONE { DELETE $row.id; }
        ELSE {
            -- Jusqu'à 29 s d'avance, au hasard : les alarmes d'une heure pile ne partent pas ensemble
            LET $next = time::max([$until, $p.next_at - duration::from_secs(rand::int(0, 29))]);
            UPDATE $row.id SET since = $next, due_at = $next, attempts = 0 RETURN NONE;
        };
    };
    LET $count = |$name: string| array::len($outcomes.filter(|$one| $one = $name));
    RETURN fn::result_ok({ published: $count("published"), limited: $count("limited"), dropped: $count("dropped") });
} COMMENT "Conclut l'examen d'un objet réservé ({ object, generation, until (les alarmes d'avant sont traitées ; absent : la ligne n'avance pas, d'autres rappels suivent), next_at (prochaine alarme, ou nouvel examen ; absent : plus rien ne sonnera), fired (fn::calendar_alarm_fired_check, 100 au plus) }) : publication et avance dans la même transaction, droits relus. { published, limited (bornes de la personne), dropped (droit retiré) }. CALENDAR_ALARM_STALE : bail repris ou objet changé, rien n'est publié. Droit : calendar.worker (session système)";

DEFINE FUNCTION OVERWRITE fn::calendar_alarm_fail($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        object: { checks: [|$v: any| fn::validation_record($v, "calendar_object")], required: true },
        generation: { checks: [|$v: any| fn::validation_integer($v, 1, NONE)], required: true },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::error_result("CALENDAR_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field }); };
    LET $p = $report.value;
    IF !fn::calendar_can({ action: "worker" }) { RETURN fn::error_result("CALENDAR_PERMISSION_DENIED", $p.language, {}); };
    LET $row = (SELECT id, generation, attempts FROM ONLY type::record("calendar_alarm", record::id($p.object)));
    IF $row == NONE OR $row.generation != $p.generation { RETURN fn::error_result("CALENDAR_ALARM_STALE", $p.language, {}); };
    LET $saved = (UPDATE ONLY $row.id SET attempts += 1, due_at = time::now() + fn::calendar_retry_delay($row.attempts + 1));
    RETURN fn::result_ok({ attempts: $saved.attempts, next_try: $saved.due_at });
} COMMENT "Note l'échec de l'examen d'un objet réservé ({ object, generation }) : { attempts, next_try } ; repris après 10 s, 20 s… une heure au plus. Droit : calendar.worker";
