-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- FONCTIONS : valeurs personnelles d'un lecteur sur l'événement d'un autre
-- MODULE    : lyxal_calendar
-- ============================================================================
-- Chiffrées, une fiche par personne et par événement. Comptées dans le volume de qui les écrit ; effacées dès que la
-- personne ne lit plus l'agenda : un partage rendu plus tard ne les fait pas revenir.

DEFINE FUNCTION OVERWRITE fn::calendar_volume($tenant: record<auth_organization>, $identity: record<auth_identity>) -> int {
    RETURN math::sum(SELECT VALUE total_size FROM calendar_collection WHERE owner = $identity AND state = "active" AND tenant = $tenant)
        + ((SELECT VALUE personal_size FROM ONLY calendar_inbox WHERE identity = $identity AND tenant = $tenant LIMIT 1) ?? 0);
} COMMENT "Interne : volume d'une personne dans une organisation, comparé à quota_bytes : ses agendas, versions envoyées gardées comprises, et ses valeurs personnelles";

DEFINE FUNCTION OVERWRITE fn::calendar_personal_refusal($previous: any, $next: any) -> option<string> {
    LET $object = (SELECT tenant, collection, component, privacy FROM ONLY $next.object);
    IF $object == NONE OR $object.collection != $next.collection OR $object.tenant != $next.tenant { RETURN "CALENDAR_WRITE_FORBIDDEN"; };
    -- L'événement a changé d'agenda, ou la clé a été rescellée : rien de neuf
    IF $previous != NONE AND $previous.seq = $next.seq { RETURN IF $previous.content = $next.content AND $previous.size = $next.size { NONE } ELSE { "CALENDAR_CHANGED" }; };
    LET $person = { identity: $next.identity, tenant: $next.tenant };
    LET $collection = (SELECT id, tenant, owner, state FROM ONLY $next.collection);
    IF $collection.state != "active" OR $collection.owner = $next.identity OR $object.component != "VEVENT" OR $object.privacy != "public"
        OR !fn::calendar_level_allows(fn::calendar_level($person, $collection), "read") { RETURN "CALENDAR_WRITE_FORBIDDEN"; };
    LET $identity = $next.identity;
    LET $tenant = $next.tenant;
    IF $next.seq != ((SELECT VALUE personal_seq FROM ONLY calendar_inbox WHERE identity = $identity AND tenant = $tenant LIMIT 1) ?? 0) + 1 { RETURN "CALENDAR_CHANGED"; };
    LET $added = $next.size - ($previous.size ?? 0);
    RETURN IF $added > 0 AND fn::calendar_volume($tenant, $identity) + $added > fn::calendar_settings_effective({ tenant: $tenant }).quota_bytes { "CALENDAR_QUOTA_EXCEEDED" } ELSE { NONE };
} COMMENT "Interne : code du refus d'une écriture de valeurs personnelles ($previous, $next), ou NONE : événement public d'un autre, dans un agenda que la personne lit, numéro suivant chez elle, volume de la personne";

DEFINE FUNCTION OVERWRITE fn::calendar_personal_apply($previous: any, $next: any) -> none {
    LET $row = $next ?? $previous;
    LET $identity = $row.identity;
    LET $tenant = $row.tenant;
    LET $added = ($next.size ?? 0) - ($previous.size ?? 0);
    LET $inbox = (SELECT VALUE id FROM ONLY calendar_inbox WHERE identity = $identity AND tenant = $tenant LIMIT 1);
    IF $inbox IS NOT NONE { UPDATE $inbox SET personal_seq = math::max([personal_seq, $next.seq ?? 0]), personal_size += $added RETURN NONE; }
    ELSE IF $next != NONE { CREATE calendar_inbox CONTENT { tenant: $tenant, identity: $identity, personal_seq: $next.seq, personal_size: $added } RETURN NONE; };
    RETURN NONE;
} COMMENT "Interne : suites d'une écriture de valeurs personnelles ($previous, $next) : numéro et volume sur la fiche de la personne";

DEFINE FUNCTION OVERWRITE fn::calendar_personal_reads($collection: any, $identity: record<auth_identity>) -> bool {
    LET $place = $collection.id;
    IF $collection == NONE OR $collection.state != "active" OR $collection.owner = $identity { RETURN false; };
    LET $grantees = (SELECT VALUE in FROM calendar_access WHERE out = $place AND level != "freebusy");
    IF $identity IN $grantees OR $collection.tenant IN $grantees { RETURN true; };
    IF !$grantees.any(|$one| record::tb($one) = "auth_role") { RETURN false; };
    RETURN array::len(array::intersect(fn::calendar_grantees({ identity: $identity, tenant: $collection.tenant }), $grantees)) > 0;
} COMMENT "Interne : une personne garde-t-elle ses valeurs dans un agenda ($collection : { id, tenant, owner, state }) : elle le lit encore, sans en être propriétaire. Faux si l'appelant n'a pas le droit de lire les rôles de la personne : dans le doute, elles sont effacées";

DEFINE FUNCTION OVERWRITE fn::calendar_personal_prune($place: record<calendar_collection>, $only: option<record<auth_identity>>) -> none {
    LET $collection = (SELECT id, tenant, owner, state FROM ONLY $place);
    LET $people = IF $only IS NONE { array::distinct(SELECT VALUE identity FROM calendar_personal WHERE collection = $place) } ELSE { [$only] };
    FOR $identity IN $people.filter(|$one| !fn::calendar_personal_reads($collection, $one)) {
        DELETE calendar_personal WHERE collection = $place AND identity = $identity;
    };
    RETURN NONE;
} COMMENT "Interne : efface d'un agenda ($place) les valeurs de qui ne le lit plus, ou de cette seule personne ($only)";

DEFINE FUNCTION OVERWRITE fn::calendar_personal_follow($object: record<calendar_object>, $place: record<calendar_collection>) -> none {
    LET $collection = (SELECT id, tenant, owner, state FROM ONLY $place);
    FOR $row IN (SELECT id, identity FROM calendar_personal WHERE object = $object) {
        IF fn::calendar_personal_reads($collection, $row.identity) { UPDATE $row.id SET collection = $place RETURN NONE; } ELSE { DELETE $row.id; };
    };
    RETURN NONE;
} COMMENT "Interne : un événement passe dans un autre agenda ($place) : les valeurs de qui le lit le suivent, les autres sont effacées";

DEFINE FUNCTION OVERWRITE fn::calendar_personal_sweep($person: object) -> int {
    LET $identity = $person.identity;
    LET $tenant = $person.tenant;
    LET $roles = fn::auth_organization_member_roles({ organization: <string> $tenant, identity: <string> $identity });
    -- Adhésion suspendue : la personne peut revenir
    IF !$roles.ok OR !$roles.data.member { RETURN 0; };
    LET $places = array::distinct(SELECT VALUE collection FROM calendar_personal WHERE identity = $identity AND tenant = $tenant);
    LET $readable = fn::calendar_readable($person, $places, "read");
    LET $left = array::complement($places, $readable.id);
    FOR $place IN $left { DELETE calendar_personal WHERE collection = $place AND identity = $identity; };
    RETURN array::len($left);
} COMMENT "Interne : efface les valeurs d'une personne ($person : { identity, tenant }) dans les agendas qu'elle ne lit plus, un rôle perdu par exemple : nombre d'agendas. Droit de lire ses rôles ; jamais dans une fermeture (« IN » sur un index composé)";

DEFINE FUNCTION OVERWRITE fn::calendar_values_check($v: any) -> object {
    RETURN fn::validation_fields_execute($v, {
        personal: { checks: [|$x: any| fn::validation_record($x, "calendar_personal")], required: true },
        expected: { checks: [|$x: any| fn::validation_integer($x, 1, 9007199254740991)] },
        size: { checks: [|$x: any| fn::validation_integer($x, 1, 65536)], required: true },
        content: { checks: [|$x: any| fn::validation_bytes($x, 1, 131072)], required: true },
        sealed_key: { checks: [|$x: any| fn::validation_required_string($x, 8, 1024), |$x: any| fn::validation_starts_with($x, ["enc:v2:"], true, false)], required: true }
    }, "reject");
} COMMENT "Interne : contrôle de ce qu'une personne pose pour elle seule sur un événement ({ personal (identifiant lié à la clé du texte : sa fiche rendue par fn::calendar_object_find, ou une nouvelle), expected (numéro lu ; absent : elle n'avait rien), size (avant chiffrement, 64 Kio au plus), content (texte chiffré), sealed_key })";

DEFINE FUNCTION OVERWRITE fn::calendar_personal_next($person: object, $object: object, $level: string, $values: object) -> object {
    -- Celles du propriétaire sont dans le texte ; l'événement privé d'un autre ne se modifie en rien
    IF $level = "owner" { RETURN { code: "CALENDAR_INVALID_PARAMETERS", details: { fields: { object: ["owner"] } } }; };
    IF $object.privacy != "public" { RETURN { code: "CALENDAR_ACCESS_DENIED", details: {} }; };
    LET $identity = $person.identity;
    LET $tenant = $person.tenant;
    LET $target = $object.id;
    LET $previous = (SELECT * FROM ONLY calendar_personal WHERE object = $target AND identity = $identity LIMIT 1);
    -- La clé du texte est liée à la fiche : celle qui est là, ou une nouvelle
    IF $previous.seq != $values.expected OR (IF $previous == NONE { record::exists($values.personal) } ELSE { $previous.id != $values.personal }) { RETURN { code: "CALENDAR_CHANGED", details: {} }; };
    LET $next = {
        tenant: $tenant, identity: $identity, object: $target, collection: $object.collection, size: $values.size, content: $values.content, sealed_key: $values.sealed_key,
        seq: ((SELECT VALUE personal_seq FROM ONLY calendar_inbox WHERE identity = $identity AND tenant = $tenant LIMIT 1) ?? 0) + 1
    };
    LET $refusal = fn::calendar_personal_refusal($previous, $next);
    RETURN IF $refusal IS NONE { { id: $values.personal, created: $previous == NONE, next: $next } } ELSE { { code: $refusal, details: {} } };
} COMMENT "Interne : valeurs que $person (niveau $level dans l'agenda) pose sur $object ({ id, collection, privacy }), prêtes à écrire ($values : fn::calendar_values_check) : { id, created, next }, ou { code, details }";

DEFINE FUNCTION OVERWRITE fn::calendar_personal_save($ready: object, $collection: record<calendar_collection>) -> option<object> {
    LET $next = object::extend($ready.next, { collection: $collection });
    RETURN IF $ready.created { (CREATE ONLY $ready.id CONTENT $next) } ELSE { (UPDATE ONLY $ready.id MERGE $next) };
} COMMENT "Interne : écrit ce qu'a préparé fn::calendar_personal_next ($ready), l'événement étant maintenant dans $collection : la fiche, ou NONE";

DEFINE FUNCTION OVERWRITE fn::calendar_personal_set($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        object: { checks: [|$v: any| fn::validation_record($v, "calendar_object")], required: true },
        values: { checks: [|$v: any| fn::calendar_values_check($v)], required: true },
        person: { checks: [|$v: any| fn::calendar_person_check($v)] },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::error_result("CALENDAR_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field }); };
    LET $p = $report.value;
    LET $person = fn::calendar_person({ person: $p.person });
    IF $person == NONE { RETURN fn::error_result("CALENDAR_PERMISSION_DENIED", $p.language, {}); };
    LET $object = (SELECT id, collection, component, privacy FROM ONLY $p.object);
    LET $collection = IF $object == NONE { NONE } ELSE { fn::calendar_readable($person, [$object.collection], IF $p.person IS NONE { "write" } ELSE { "read" })[0] };
    IF $collection == NONE OR $object.component != "VEVENT" OR ($object.privacy = "secret" AND $collection.level != "owner") { RETURN fn::error_result("CALENDAR_OBJECT_NOT_FOUND", $p.language, {}); };
    LET $ready = fn::calendar_personal_next($person, $object, $collection.level, $p.values);
    IF $ready.code IS NOT NONE { RETURN fn::error_result($ready.code, $p.language, $ready.details); };
    LET $saved = fn::calendar_personal_save($ready, $object.collection);
    IF $saved == NONE { RETURN fn::error_result("CALENDAR_WRITE_FORBIDDEN", $p.language, { table: "calendar_personal" }); };
    RETURN fn::result_ok({ personal: $saved.id, seq: $saved.seq });
} COMMENT "Écrit ce qu'une personne pose pour elle seule sur l'événement public d'un autre ({ object, values (fn::calendar_values_check) }) : { personal, seq }. Compté dans son volume, pas dans celui du propriétaire. CALENDAR_CHANGED : écrit entre-temps ; CALENDAR_OBJECT_NOT_FOUND : inconnu, illisible ou secret ; CALENDAR_ACCESS_DENIED : événement privé ; CALENDAR_QUOTA_EXCEEDED. Droit : écrire dans l'agenda, ou session système au nom de person ({ identity, tenant }) qui le lit";
