-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- FONCTIONS : droits, réglages effectifs, agenda d'une adresse, états attendus
-- MODULE    : lyxal_calendar
-- ============================================================================
-- Contrôle unique des droits (fn::calendar_can), appelé par les permissions des tables et une fois par
-- fonction publique. La règle allégée des tables ne lit pas le niveau d'assurance : seule
-- fn::calendar_can le contrôle.

DEFINE FUNCTION OVERWRITE fn::calendar_can($params: object) -> bool {
    IF fn::auth_session_valid({}).system { RETURN true; };
    IF $params.action = "worker" { RETURN fn::auth_has_permission({ permission: "calendar.worker" }); };
    IF $params.action = "manage" {
        RETURN IF $params.tenant IS NONE { fn::auth_has_permission({ permission: "calendar.installation.manage" }) }
            ELSE { fn::auth_has_permission({ permission: "calendar.manage", tenant: $params.tenant }) };
    };
    IF $params.action = "settings" {
        RETURN $params.tenant IS NONE OR ["calendar.access", "calendar.manage"].any(|$permission| fn::auth_has_permission({ permission: $permission, tenant: $params.tenant }))
            OR fn::auth_has_permission({ permission: "calendar.worker" });
    };
    IF $params.action = "access" {
        RETURN $params.tenant IS NOT NONE AND $params.owner IS NOT NONE AND $auth IS NOT NONE AND $params.owner = $auth.identity
            AND fn::auth_has_permission({ permission: "calendar.access", tenant: $params.tenant });
    };
    IF $params.action = "shared" {
        LET $person = fn::calendar_person({});
        RETURN $person != NONE AND $person.tenant = $params.tenant AND ($params.grantee = $person.identity OR $params.grantee IN fn::calendar_grantees($person));
    };
    IF $params.action IN ["read", "write", "share"] {
        LET $person = fn::calendar_person({});
        IF $person == NONE { RETURN false; };
        LET $collection = (SELECT id, tenant, owner, state FROM ONLY $params.collection);
        RETURN $collection != NONE AND $collection.state = "active" AND fn::calendar_level_allows(fn::calendar_level($person, $collection), $params.action);
    };
    RETURN false;
} COMMENT "Interne : vrai si l'appelant peut effectuer l'action ({ action, tenant, owner, collection, grantee }) : session système → toujours ; access → la personne elle-même, avec calendar.access dans l'organisation ; manage → calendar.manage dans l'organisation (calendar.installation.manage sans tenant), jamais un contenu ; settings → lecture des limites ; worker → calendar.worker ; read, write, share → son niveau sur l'agenda collection ; shared → le partage au bénéficiaire grantee le concerne. Jamais d'erreur";

DEFINE FUNCTION OVERWRITE fn::calendar_settings_effective($params: object) -> object {
    LET $base = (SELECT * FROM ONLY calendar_settings WHERE scope_key = "installation" LIMIT 1) ?? {};
    LET $own = IF $params.tenant IS NONE { {} } ELSE { (SELECT * FROM ONLY calendar_settings WHERE scope_key = <string> record::id($params.tenant) LIMIT 1) ?? {} };
    -- Limite de l'organisation, plafonnée par celle de l'installation, ou par défaut
    LET $limit = |$name: string, $default: int| math::min([$own[$name] ?? $base[$name] ?? $default, $base[$name] ?? $default]);
    LET $exposed = ["none", "busy", "details"];
    LET $rank = |$name: string| array::find_index($exposed, $name);
    RETURN {
        max_object_bytes: $limit("max_object_bytes", 1048576),
        max_objects: $limit("max_objects", 20000),
        max_calendars: $limit("max_calendars", 100),
        quota_bytes: $limit("quota_bytes", 1073741824),
        tombstone_retention_days: $base.tombstone_retention_days ?? 90,
        departed_retention_days: $base.departed_retention_days ?? 30,
        freebusy_open: $own.freebusy_open ?? $base.freebusy_open ?? true,
        reminders_allowed: $own.reminders_allowed ?? $base.reminders_allowed ?? true,
        feed_level: $exposed[math::min([$rank($own.feed_level ?? $base.feed_level ?? "busy"), $rank($base.feed_level ?? "details")])]
    };
} COMMENT "Interne : limites effectives ({ tenant }) : celle de l'organisation, plafonnée par celle de l'installation (1 Mio par objet, 20 000 objets par agenda, 100 agendas et 1 Gio par personne sans réglage) ; conservation des suppressions (90 jours) et des agendas d'une personne partie (30 jours), de l'installation seulement ; freebusy_open : temps occupé visible des collègues, reminders_allowed : rappels permis (oui sans réglage) ; feed_level : ce que laissent sortir les adresses .ics (busy sans réglage, plafonné par l'installation)";

DEFINE FUNCTION OVERWRITE fn::calendar_person_check($v: any) -> object {
    RETURN fn::validation_fields_execute($v, {
        identity: { checks: [|$x: any| fn::validation_record($x, "auth_identity")], required: true },
        tenant: { checks: [|$x: any| fn::validation_record($x, "auth_organization")], required: true }
    }, "reject");
} COMMENT "Interne : contrôle du paramètre person des fonctions appelées par la session de l'hôte ({ identity, tenant })";

DEFINE FUNCTION OVERWRITE fn::calendar_person($params: object) -> option<object> {
    -- Session de l'hôte : le droit d'avoir des agendas a été contrôlé avant, au nom de la personne
    IF $params.person IS NOT NONE { RETURN IF fn::auth_session_valid({}).system { $params.person } ELSE { NONE }; };
    LET $context = fn::auth_context({});
    IF !$context.ok OR $context.data.identity IS NONE OR $context.data.organization IS NONE { RETURN NONE; };
    LET $person = { identity: $context.data.identity, tenant: $context.data.organization };
    RETURN IF fn::calendar_can({ action: "access", tenant: $person.tenant, owner: $person.identity }) { $person } ELSE { NONE };
} COMMENT "Interne : personne de la session ({}) : { identity, tenant (organisation active) } si elle peut se servir de ses agendas, sinon NONE ; { person } : cette personne, pour la session système seule";

DEFINE FUNCTION OVERWRITE fn::calendar_grantees($person: object) -> array {
    LET $roles = fn::auth_organization_member_roles({ organization: <string> $person.tenant, identity: <string> $person.identity });
    RETURN IF $roles.ok AND $roles.data.member { array::concat([$person.identity, $person.tenant], $roles.data.roles.map(|$key| type::record("auth_role", $key))) } ELSE { [] };
} COMMENT "Interne : ce au nom de quoi une personne ($person : { identity, tenant }) reçoit un partage : elle-même, son organisation, les rôles de son adhésion ; [] sans adhésion active";

DEFINE FUNCTION OVERWRITE fn::calendar_best_level($levels: array) -> option<string> {
    RETURN array::last(["freebusy", "read", "respond", "write", "manage", "owner"].filter(|$level| $level IN $levels));
} COMMENT "Interne : le plus fort des niveaux donnés, ou NONE";

DEFINE FUNCTION OVERWRITE fn::calendar_level($person: object, $collection: object) -> option<string> {
    IF $collection.tenant != $person.tenant { RETURN NONE; };
    IF $collection.owner = $person.identity { RETURN "owner"; };
    LET $id = $collection.id;
    LET $shares = (SELECT in, level FROM calendar_access WHERE out = $id);
    IF array::is_empty($shares) { RETURN NONE; };
    LET $grantees = fn::calendar_grantees($person);
    RETURN fn::calendar_best_level($shares.filter(|$share| $share.in IN $grantees).level);
} COMMENT "Interne : niveau d'une personne ($person) sur un agenda ($collection : { id, tenant, owner }) : owner, sinon le plus fort de ses partages ; NONE sans partage";

DEFINE FUNCTION OVERWRITE fn::calendar_level_allows($level: option<string>, $action: string) -> bool {
    RETURN $level IS NOT NONE AND $level IN (IF $action = "read" { ["read", "respond", "write", "manage", "owner"] } ELSE IF $action = "write" { ["write", "manage", "owner"] } ELSE { ["manage", "owner"] });
} COMMENT "Interne : vrai si un niveau permet de lire (read), d'écrire (write) ou de partager (share)";

DEFINE FUNCTION OVERWRITE fn::calendar_resolve($person: object, $key: any) -> option<object> {
    IF type::is_record($key) { RETURN fn::calendar_collection_open($person, $key); };
    LET $view = (SELECT * FROM ONLY calendar_view WHERE identity = $person.identity AND tenant = $person.tenant AND key = $key LIMIT 1);
    IF $view == NONE OR $view.hidden { RETURN NONE; };
    LET $collection = (SELECT * FROM ONLY $view.collection);
    IF $collection == NONE OR $collection.state != "active" { RETURN NONE; };
    LET $level = fn::calendar_level($person, $collection);
    RETURN IF fn::calendar_level_allows($level, "read") { { view: $view, collection: $collection, level: $level } } ELSE { NONE };
} COMMENT "Interne : agenda que la personne ($person : { identity, tenant }) lit à cette adresse ($key), le sien ou partagé : { view, collection, level }, ou NONE. Par son identifiant : fn::calendar_collection_open";

DEFINE FUNCTION OVERWRITE fn::calendar_place_check($v: any) -> object {
    RETURN IF type::is_record($v) { fn::validation_record(<string> $v, "calendar_collection") } ELSE { fn::validation_path_segment($v, 255) };
} COMMENT "Interne : contrôle d'un agenda, nommé par le segment de son adresse chez la personne ou par son identifiant (calendar_collection:…)";

DEFINE FUNCTION OVERWRITE fn::calendar_project($view: object, $collection: object, $level: string) -> object {
    RETURN {
        collection: $collection.id, owner: $collection.owner, level: $level, calendar: $view.key, name: $view.name, description: $view.description, color: $view.color, sort_order: $view.sort_order,
        availability: $view.availability, visible: $view.visible, own_timezone: $view.timezone, reminders: $view.reminders = "on", properties: $view.properties, components: $collection.components, timezone: $collection.timezone,
        epoch: $collection.epoch, seq: $collection.seq, object_count: $collection.object_count, total_size: $collection.total_size,
        created_at: $collection.created_at, modified_at: time::max([$view.updated_at, $collection.updated_at])
    };
} COMMENT "Interne : agenda rendu à une personne : sa vue ($view), l'état de l'agenda ($collection) et son niveau ($level)";

DEFINE FUNCTION OVERWRITE fn::calendar_expected_holds($person: object, $expected: array) -> bool {
    RETURN array::all($expected, |$state| {
        LET $found = fn::calendar_resolve($person, $state.calendar);
        LET $home = $found.collection.id;
        LET $name = $state.name;
        LET $object = IF $found == NONE OR $name IS NONE { NONE } ELSE {
            (SELECT seq, schedule_seq, updated_at FROM ONLY calendar_object WHERE collection = $home AND name = $name LIMIT 1)
        };
        LET $present = IF $state.name IS NONE { $found != NONE } ELSE { $object != NONE };
        IF !$present { RETURN $state.absent == true; };
        IF $state.absent == true { RETURN false; };
        LET $seq = $object.seq ?? $found.collection.seq;
        LET $modified = $object.updated_at ?? time::max([$found.view.updated_at, $found.collection.updated_at]);
        RETURN ($state.seq IS NONE OR $state.seq = $seq) AND ($state.schedule_seq IS NONE OR $state.schedule_seq = $object.schedule_seq) AND ($state.epoch IS NONE OR $state.epoch = $found.collection.epoch) AND ($state.modified_at IS NONE OR $state.modified_at = $modified);
    });
} COMMENT "Interne : vrai si chaque état lu par l'appelant vaut encore, dans la transaction de l'écriture ($expected : { calendar, name (absent : l'agenda lui-même), absent, seq, schedule_seq (réunion), epoch, modified_at }, chacun facultatif). Une ressource invisible compte comme absente";
