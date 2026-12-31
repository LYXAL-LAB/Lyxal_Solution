-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- FONCTIONS : adresses .ics secrètes
-- MODULE    : lyxal_calendar
-- ============================================================================
-- L'hôte tire le jeton et n'en donne que l'empreinte. Une lecture anonyme arrive par sa session : tous les droits
-- sont relus par fn::calendar_feed_live, à l'ouverture et à chaque page. Une adresse inconnue et une adresse
-- qui ne vaut plus rendent la même erreur.

DEFINE FUNCTION OVERWRITE fn::calendar_feed_level_allows($allowed: string, $level: string) -> bool {
    RETURN $allowed = "details" OR ($allowed = "busy" AND $level = "busy");
} COMMENT "Interne : vrai si l'organisation, qui laisse sortir $allowed (none, busy, details), permet une adresse de niveau $level";

DEFINE FUNCTION OVERWRITE fn::calendar_feed_live($feed: any) -> option<object> {
    IF $feed == NONE OR $feed.revoked_at IS NOT NONE OR ($feed.expires_at IS NOT NONE AND $feed.expires_at <= time::now()) { RETURN NONE; };
    LET $tenant = $feed.tenant;
    LET $collection = (SELECT id, tenant, owner, state, epoch, seq FROM ONLY $feed.collection);
    IF $collection == NONE OR $collection.state != "active" OR $collection.owner IS NONE OR $collection.tenant != $tenant { RETURN NONE; };
    LET $organization = fn::auth_organization_get({ organization: <string> $tenant });
    IF !$organization.ok {
        IF $organization.error.code == "AUTH_ORGANIZATION_NOT_FOUND" { RETURN NONE; };
        THROW $organization.error.code;
    };
    IF $organization.data.state != "active" { RETURN NONE; };
    IF !fn::calendar_feed_level_allows(fn::calendar_settings_effective({ tenant: $tenant }).feed_level, $feed.level) { RETURN NONE; };
    LET $people = array::distinct([$collection.owner, $feed.created_by]);
    LET $able = fn::auth_members_permitted({ organization: <string> $tenant, permission: "calendar.access", identities: $people.map(|$one| <string> $one) });
    IF !$able.ok { THROW $able.error.code; };
    IF array::len($able.data) != array::len($people) { RETURN NONE; };
    RETURN IF fn::calendar_level_allows(fn::calendar_level({ identity: $feed.created_by, tenant: $tenant }, $collection), "share") { $collection } ELSE { NONE };
} COMMENT "Interne : l'agenda d'une adresse ($feed) si elle vaut encore, sinon NONE : ni révoquée ni échue, agenda et organisation actifs, niveau permis, propriétaire et créateur membres actifs qui ont des agendas, créateur qui peut toujours le partager. Session système";

DEFINE FUNCTION OVERWRITE fn::calendar_feed_create($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        calendar: { checks: [|$v: any| fn::validation_path_segment($v, 255)], required: true },
        label: { checks: [|$v: any| fn::validation_required_string($v, 1, 64), |$v: any| { valid: true, value: fn::sanitize_remove_control_chars($v, false) }, |$v: any| fn::validation_required_string($v, 1, 64)], required: true },
        level: { checks: [|$v: any| fn::validation_enum($v, ["busy", "details"], true)], required: true },
        digest: { checks: [|$v: any| fn::validation_hexadecimal($v, 64, 64, false)], required: true },
        expires_at: { checks: [|$v: any| fn::validation_datetime($v, time::now(), NONE)] },
        person: { checks: [|$v: any| fn::calendar_person_check($v)], required: true },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::error_result("CALENDAR_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field }); };
    LET $p = $report.value;
    LET $person = fn::calendar_person({ person: $p.person });
    IF $person == NONE { RETURN fn::error_result("CALENDAR_PERMISSION_DENIED", $p.language, {}); };
    LET $found = fn::calendar_resolve($person, $p.calendar);
    IF $found == NONE { RETURN fn::error_result("CALENDAR_NOT_FOUND", $p.language, {}); };
    IF !fn::calendar_level_allows($found.level, "share") { RETURN fn::error_result("CALENDAR_ACCESS_DENIED", $p.language, {}); };
    IF !fn::calendar_feed_level_allows(fn::calendar_settings_effective({ tenant: $person.tenant }).feed_level, $p.level) { RETURN fn::error_result("CALENDAR_FEED_LEVEL_FORBIDDEN", $p.language, { level: $p.level }); };
    LET $home = $found.collection.id;
    LET $draft = { tenant: $person.tenant, collection: $home, created_by: $person.identity, label: $p.label, digest: $p.digest, level: $p.level, expires_at: $p.expires_at };
    IF fn::calendar_feed_live($draft) == NONE { RETURN fn::error_result("CALENDAR_PERMISSION_DENIED", $p.language, {}); };
    -- Avant de compter : une création simultanée est rejouée après celle-ci
    fn::calendar_turn_take($person.tenant, $home);
    LET $now = time::now();
    LET $kept = array::len(SELECT VALUE id FROM calendar_feed WHERE collection = $home AND revoked_at IS NONE AND (expires_at IS NONE OR expires_at > $now));
    IF $kept >= 10 { RETURN fn::error_result("CALENDAR_FEED_LIMIT", $p.language, { limit: 10 }); };
    LET $made = (CREATE ONLY calendar_feed CONTENT $draft);
    IF $made == NONE { RETURN fn::error_result("CALENDAR_WRITE_FORBIDDEN", $p.language, { table: "calendar_feed" }); };
    RETURN fn::result_ok($made.{ feed: id, label, level, expires_at });
} COMMENT "Crée une adresse .ics secrète ({ calendar, label (1 à 64 caractères), level (busy : occupé ou libre ; details : titre, lieu, description), digest (empreinte BLAKE3 du jeton, tiré par l'hôte), expires_at (facultatif), person }) : { feed, label, level, expires_at }. CALENDAR_FEED_LEVEL_FORBIDDEN si l'organisation ne laisse pas sortir ce niveau, CALENDAR_FEED_LIMIT au-delà de 10 en cours. Session système, au nom du propriétaire ou d'une personne au niveau manage";

DEFINE FUNCTION OVERWRITE fn::calendar_feed_list($params: object) {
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
    LET $home = $found.collection.id;
    LET $now = time::now();
    RETURN fn::result_ok({ items: (SELECT id AS feed, label, level, expires_at, last_read_on, created_at FROM calendar_feed WHERE collection = $home AND revoked_at IS NONE AND (expires_at IS NONE OR expires_at > $now) ORDER BY created_at) });
} COMMENT "Adresses .ics en cours d'un agenda ({ calendar }) : { items: [{ feed, label, level, expires_at, last_read_on (jour), created_at }] }, jamais l'adresse. Droit : propriétaire, ou niveau manage";

DEFINE FUNCTION OVERWRITE fn::calendar_feed_revoke($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        feed: { checks: [|$v: any| fn::validation_record($v, "calendar_feed")], required: true },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::error_result("CALENDAR_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field }); };
    LET $p = $report.value;
    -- Invisible de qui ne peut pas la révoquer
    LET $feed = (SELECT id, revoked_at FROM ONLY $p.feed);
    IF $feed == NONE { RETURN fn::error_result("CALENDAR_FEED_NOT_FOUND", $p.language, {}); };
    IF $feed.revoked_at IS NOT NONE { RETURN fn::result_ok({ revoked: true }); };
    LET $cut = (UPDATE ONLY $feed.id SET revoked_at = time::now());
    IF $cut == NONE { RETURN fn::error_result("CALENDAR_WRITE_FORBIDDEN", $p.language, { table: "calendar_feed" }); };
    RETURN fn::result_ok({ revoked: true });
} COMMENT "Coupe aussitôt une adresse .ics, sans retour ({ feed }) : { revoked: true } ; rejouable. Droit : propriétaire de l'agenda, niveau manage, ou calendar.manage dans l'organisation";

DEFINE FUNCTION OVERWRITE fn::calendar_feed_audit($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        tenant: { checks: [|$v: any| fn::validation_record($v, "auth_organization")], required: true },
        limit: { checks: [|$v: any| fn::validation_integer($v, 1, 200)], default: 50 },
        after: { checks: [|$v: any| fn::validation_record($v, "calendar_feed")] },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::error_result("CALENDAR_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field }); };
    LET $p = $report.value;
    IF !fn::calendar_can({ action: "manage", tenant: $p.tenant }) { RETURN fn::error_result("CALENDAR_PERMISSION_DENIED", $p.language, {}); };
    LET $tenant = $p.tenant;
    LET $now = time::now();
    LET $rows = (SELECT id, collection, collection.owner AS owner, created_by, level, expires_at, last_read_on, created_at FROM calendar_feed
        WHERE tenant = $tenant AND revoked_at IS NONE AND (expires_at IS NONE OR expires_at > $now) AND ($p.after IS NONE OR id > $p.after) ORDER BY id LIMIT $p.limit + 1);
    LET $page = array::slice($rows, 0, $p.limit);
    RETURN fn::result_ok({
        items: $page.map(|$row| $row.{ feed: id, collection, owner, created_by, level, expires_at, last_read_on, created_at }),
        after: IF array::len($rows) > $p.limit { array::last($page).id } ELSE { NONE }
    });
} COMMENT "Adresses .ics en cours d'une organisation, pour l'administrateur ({ tenant, limit (50), after }) : { items: [{ feed, collection, owner, created_by, level, expires_at, last_read_on, created_at }], after (absent : fin) } ; ni l'adresse, ni son libellé, ni un contenu. Droit : calendar.manage";

DEFINE FUNCTION OVERWRITE fn::calendar_feed_open($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        digest: { checks: [|$v: any| fn::validation_hexadecimal($v, 64, 64, false)], required: true },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::error_result("CALENDAR_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field }); };
    LET $p = $report.value;
    IF !fn::auth_session_valid({}).system { RETURN fn::error_result("CALENDAR_PERMISSION_DENIED", $p.language, {}); };
    LET $digest = $p.digest;
    LET $feed = (SELECT * FROM ONLY calendar_feed WHERE digest = $digest LIMIT 1);
    LET $collection = fn::calendar_feed_live($feed);
    IF $collection == NONE { RETURN fn::error_result("CALENDAR_FEED_NOT_FOUND", $p.language, {}); };
    LET $day = time::floor(time::now(), 1d);
    IF $feed.last_read_on != $day { UPDATE $feed.id SET last_read_on = $day RETURN NONE; };
    LET $home = $collection.id;
    LET $author = $feed.created_by;
    LET $name = IF $feed.level = "details" { (SELECT VALUE name FROM ONLY calendar_view WHERE identity = $author AND collection = $home LIMIT 1) } ELSE { NONE };
    RETURN fn::result_ok({ feed: $feed.id, tenant: $feed.tenant, level: $feed.level, name: $name, epoch: $collection.epoch, seq: $collection.seq, day: $day });
} COMMENT "Ouvre une adresse .ics ({ digest }) : { feed, tenant, level, name (de l'agenda, au niveau details seulement), epoch, seq, day (jour UTC : la fenêtre en dépend) }, et note le jour de lecture. CALENDAR_FEED_NOT_FOUND, quelle qu'en soit la raison (fn::calendar_feed_live). Session système";

DEFINE FUNCTION OVERWRITE fn::calendar_feed_window($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        feed: { checks: [|$v: any| fn::validation_record($v, "calendar_feed")], required: true },
        limit: { checks: [|$v: any| fn::validation_integer($v, 1, 5000)], default: 5000 },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::error_result("CALENDAR_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field }); };
    LET $p = $report.value;
    IF !fn::auth_session_valid({}).system { RETURN fn::error_result("CALENDAR_PERMISSION_DENIED", $p.language, {}); };
    LET $collection = fn::calendar_feed_live((SELECT * FROM ONLY $p.feed));
    IF $collection == NONE { RETURN fn::error_result("CALENDAR_FEED_NOT_FOUND", $p.language, {}); };
    LET $home = $collection.id;
    LET $day = time::floor(time::now(), 1d);
    LET $from = $day - 90d;
    LET $until = $day + 400d;
    LET $rows = (SELECT id, starts_at FROM calendar_object WITH INDEX calendar_object_ends WHERE collection = $home AND ends_at >= $from AND starts_at < $until AND component = "VEVENT" ORDER BY starts_at, id LIMIT $p.limit + 1);
    RETURN fn::result_ok({
        objects: array::slice($rows, 0, $p.limit).id,
        addresses: fn::calendar_addresses({ identity: $collection.owner, tenant: $collection.tenant }),
        more: array::len($rows) > $p.limit
    });
} COMMENT "Événements qu'une adresse .ics montre ({ feed, limit (5 000) }) : { objects (du plus tôt au plus tard : ce qui touche les 90 derniers jours et les 400 prochains), addresses (du propriétaire, pour savoir ce qu'il a refusé), more (il en manque) }. Session système";

DEFINE FUNCTION OVERWRITE fn::calendar_feed_texts($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        feed: { checks: [|$v: any| fn::validation_record($v, "calendar_feed")], required: true },
        objects: { checks: [|$v: any| fn::validation_array_length($v, 1, 200), |$v: any| $v.map(|$one| fn::validation_record($one, "calendar_object"))], required: true },
        max_bytes: { checks: [|$v: any| fn::validation_integer($v, 1048576, 134217728)], required: true },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::error_result("CALENDAR_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field }); };
    LET $p = $report.value;
    -- Des textes entiers : jamais à une session de personne
    IF !fn::auth_session_valid({}).system { RETURN fn::error_result("CALENDAR_PERMISSION_DENIED", $p.language, {}); };
    LET $collection = fn::calendar_feed_live((SELECT * FROM ONLY $p.feed));
    IF $collection == NONE { RETURN fn::error_result("CALENDAR_FEED_NOT_FOUND", $p.language, {}); };
    LET $home = $collection.id;
    LET $sizes = $p.objects.map(|$id| (SELECT VALUE size FROM ONLY $id) ?? 0);
    LET $taken = array::fold($sizes, { count: 0, bytes: 0 }, |$acc, $size| {
        LET $bytes = $acc.bytes + $size;
        RETURN IF $bytes > $p.max_bytes { { count: $acc.count, bytes: $bytes } } ELSE { { count: $acc.count + 1, bytes: $bytes } };
    }).count;
    LET $page = array::slice($p.objects, 0, $taken);
    -- Effacé ou déplacé depuis la fenêtre : absent
    RETURN fn::result_ok({
        items: (SELECT object, body.content AS content, body.sealed_key AS sealed_key FROM (SELECT id AS object, type::record("calendar_body", record::id(id)).{ content, sealed_key } AS body FROM $page WHERE collection = $home)),
        taken: $taken
    });
} COMMENT "Textes chiffrés d'une partie de la fenêtre d'une adresse .ics ({ feed, objects (1 à 200), max_bytes (1 Mio au moins : un objet y tient toujours) }) : { items: [{ object, content, sealed_key }], taken (objets de tête traités : demander la suite) } ; droits relus. Session système";

DEFINE FUNCTION OVERWRITE fn::calendar_feed_cut($collection: record<calendar_collection>) -> none {
    UPDATE calendar_feed SET revoked_at = time::now() WHERE collection = $collection AND revoked_at IS NONE RETURN NONE;
    RETURN NONE;
} COMMENT "Interne : coupe toutes les adresses .ics d'un agenda transféré ou supprimé";
