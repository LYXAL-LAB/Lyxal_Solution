-- ============================================================================
-- FONCTIONS : déclencheurs par interrogation (abonnements, réservation, passes)
-- MODULE    : lyxal_connect
-- ============================================================================
-- Plan §9.2, décision L21. Une personne abonne une connexion à un déclencheur polling de son
-- connecteur (fn::connect_trigger_subscribe, droit connect.webhook.manage et usage de la
-- connexion). La tâche connect.poll (handler Rust de l'hôte) réserve les abonnements dus sous
-- bail à génération (fn::connect_poll_claim), appelle l'opération de liste du déclencheur par
-- ConnectClient (au nom de l'auteur de l'abonnement, curseur remis en entrée cursor, une page
-- à la fois), puis remet chaque page à fn::connect_poll_commit : déduplication déclarée (clé ou
-- horodatage comparé au repère fixé au début de la passe, plus grand horodatage de la passe
-- promu à sa fin ; clés déjà vues dans connect_poll_seen), nouveautés rangées dans la boîte d'arrivée et
-- signalées par connect.trigger.items, curseur gardé à la fin de la passe, garde de génération.
-- Premier passage : curseur pris sans rien signaler. Curseur refusé par le fournisseur : repris
-- neuf (événement connect.trigger.cursor_reset).

-- ----------------------------------------------------------------------------
-- fn::connect_poll_view (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_poll_view($row: object) -> object {
    RETURN {
        id: $row.id,
        tenant: $row.tenant,
        connection: $row.connection,
        connector: $row.connector,
        major: $row.major,
        trigger: $row.trigger,
        config: $row.config ?? {},
        dedup: $row.dedup,
        interval_seconds: $row.interval_seconds,
        primed: $row.primed_at IS NOT NONE,
        primed_at: $row.primed_at,
        next_run_at: $row.next_run_at,
        last_run_at: $row.last_run_at,
        last_success_at: $row.last_success_at,
        last_error_code: $row.last_error_code,
        failures: $row.failures,
        items_total: $row.items_total,
        cursor_resets: $row.cursor_resets,
        subscriber: $row.subscriber,
        created_by: $row.created_by,
        created_at: $row.created_at,
        updated_at: $row.updated_at
    };
} COMMENT "Interne : vue d'un abonnement d'interrogation (sans le curseur du fournisseur, ni la page en cours)";

-- ----------------------------------------------------------------------------
-- fn::connect_poll_trigger (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_poll_trigger($definition: option<object>, $trigger: string) -> option<object> {
    IF $definition IS NONE { RETURN NONE; };
    LET $found = array::find($definition.data.triggers ?? [], |$t| $t.id = $trigger AND $t.kind = "polling");
    LET $operation = IF $found IS NONE { NONE } ELSE { (SELECT * FROM ONLY type::record("connect_operation", [$definition.connector, $definition.version, $found.operation])) };
    IF $operation IS NONE OR $operation.declaration IS NONE { RETURN NONE; };
    RETURN {
        trigger: $found,
        operation: fn::connect_operation_view($operation),
        reference: $definition.connector + "@" + <string> $definition.major + "/" + $operation.operation
    };
} COMMENT "Interne : déclencheur polling ($trigger) de la version en service ($definition) et son opération de liste : { trigger, operation, reference (<connecteur>@<majeure>/<opération>) } ; NONE si la version, le déclencheur ou l'opération manque";

-- ----------------------------------------------------------------------------
-- fn::connect_trigger_subscribe
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_trigger_subscribe($params: object) {
    LET $report = fn::validation_object_execute($params, {
        fields: {
            tenant: { pipeline: [{ rule: "record", options: { expected_table: "auth_organization" } }], required: true },
            connection: { pipeline: [{ rule: "record", options: { expected_table: "connect_connection" } }], required: true },
            trigger: { pipeline: [{ rule: "snake_case_name", options: { min_length: 1, max_length: 64 } }], required: true },
            config: { pipeline: [{ rule: "is_object" }, { rule: "max_serialized_length", options: { max_length: 4096 } }], default: {} },
            interval_seconds: { pipeline: [{ rule: "integer", options: { min_value: 60, max_value: 86400 } }] },
            subscriber: { pipeline: [{ rule: "is_object" }, { rule: "object", options: { schema: { fields: {
                module: { pipeline: [{ rule: "snake_case_name", options: { min_length: 1, max_length: 64 } }], required: true },
                ref: { pipeline: [{ rule: "optional_string", options: { min_length: 1, max_length: 256 } }] }
            }, unknown_keys: "reject" } } }] },
            language: { pipeline: [{ rule: "language_code", options: { allow_alpha3: false } }], default: "fr" }
        },
        unknown_keys: "reject"
    }, 30);
    IF !$report.valid { RETURN fn::connect_invalid($params, $report.by_field); };
    LET $p = $report.value;
    IF !fn::connect_can({ action: "webhook_manage", tenant: $p.tenant }) { RETURN fn::error_result("CONNECT_PERMISSION_DENIED", $p.language, {}); };
    -- Au nom d'une personne : l'opération de liste est appelée en son nom à chaque passe
    LET $caller = fn::connect_caller();
    IF $caller.identity IS NONE { RETURN fn::error_result("CONNECT_PERMISSION_DENIED", $p.language, {}); };
    LET $row = (SELECT * FROM ONLY $p.connection);
    IF $row == NONE OR $row.tenant != $p.tenant { RETURN fn::error_result("CONNECT_CONNECTION_NOT_FOUND", $p.language, {}); };
    IF $row.state != "active" { RETURN fn::error_result("CONNECT_CONNECTION_STATE_INVALID", $p.language, { state: $row.state }); };
    IF !fn::connect_operation_rights($row, $caller.identity, false, false) { RETURN fn::error_result("CONNECT_CONNECTION_NOT_USABLE", $p.language, {}); };
    IF !fn::connect_enabled(fn::connect_settings_effective({ tenant: $p.tenant }), $row.connector) {
        RETURN fn::error_result("CONNECT_DEFINITION_DISABLED", $p.language, { connector: $row.connector });
    };
    LET $polling = fn::connect_poll_trigger(fn::connect_definition_current($row.connector, $row.major), $p.trigger);
    IF $polling IS NONE { RETURN fn::error_result("CONNECT_TRIGGER_NOT_FOUND", $p.language, { trigger: $p.trigger }); };
    -- Portées du déclencheur et de son opération, pour une connexion OAuth (autorisation progressive)
    LET $missing = array::union(
        fn::connect_scopes_missing($row, $polling.trigger.scopes, NONE),
        fn::connect_scopes_missing($row, $polling.operation.scopes, $polling.operation.declaration.scopes_any)
    );
    IF array::len($missing) > 0 { RETURN fn::error_result("CONNECT_SCOPE_MISSING", $p.language, { missing: $missing }); };
    LET $checked = fn::connect_input_check($p.config, $polling.trigger.config ?? { fields: {}, unknown_keys: "reject" });
    IF !$checked.valid { RETURN fn::error_result("CONNECT_INPUT_INVALID", $p.language, { fields: $checked.by_field }); };
    LET $config_key = fn::security_hash_object($checked.value, "sha256").hash;
    LET $existing = (SELECT VALUE id FROM connect_poll_state WHERE connection = $row.id AND trigger = $p.trigger AND config_key = $config_key LIMIT 1)[0];
    IF $existing IS NOT NONE { RETURN fn::error_result("CONNECT_TRIGGER_EXISTS", $p.language, { poll: $existing }); };
    LET $created = (CREATE ONLY type::record("connect_poll_state", fn::connect_new_key()) CONTENT {
        tenant: $p.tenant,
        connection: $row.id,
        connector: $row.connector,
        major: $row.major,
        trigger: $p.trigger,
        config: $checked.value,
        config_key: $config_key,
        dedup: $polling.trigger.dedup,
        interval_seconds: $p.interval_seconds ?? $polling.trigger.interval_seconds ?? 300,
        next_run_at: time::now(),
        subscriber: $p.subscriber,
        created_by: $caller.actor
    });
    IF $created == NONE { RETURN fn::error_result("CONNECT_WRITE_FORBIDDEN", $p.language, { table: "connect_poll_state" }); };
    RETURN fn::result_ok(fn::connect_poll_view($created));
} COMMENT "Abonne une connexion à un déclencheur polling de son connecteur ({ tenant, connection, trigger, config (configuration du déclencheur, validée par son schéma config : CONNECT_INPUT_INVALID), interval_seconds (60 à 86 400 ; défaut : celui du déclencheur, sinon 300), subscriber ({ module, ref }) }), au nom de l'appelant : droit connect.webhook.manage, personne qui peut utiliser la connexion (CONNECT_CONNECTION_NOT_USABLE), connexion active, connecteur permis, portées du déclencheur et de son opération accordées (CONNECT_SCOPE_MISSING), un seul abonnement par connexion, déclencheur et configuration (CONNECT_TRIGGER_EXISTS). Première passe due aussitôt (sans rien signaler : l'existant est ignoré) ; l'hôte la lance tout de suite par fn::scheduler_run_enqueue (tâche connect.poll). Rend l'abonnement";

-- ----------------------------------------------------------------------------
-- fn::connect_trigger_unsubscribe
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_trigger_unsubscribe($params: object) {
    LET $report = fn::validation_object_execute($params, {
        fields: {
            poll: { pipeline: [{ rule: "record", options: { expected_table: "connect_poll_state" } }], required: true },
            language: { pipeline: [{ rule: "language_code", options: { allow_alpha3: false } }], default: "fr" }
        },
        unknown_keys: "reject"
    }, 10);
    IF !$report.valid { RETURN fn::connect_invalid($params, $report.by_field); };
    LET $p = $report.value;
    LET $row = (SELECT * FROM ONLY $p.poll);
    IF $row == NONE { RETURN fn::error_result("CONNECT_POLL_NOT_FOUND", $p.language, {}); };
    IF !fn::connect_can({ action: "webhook_manage", tenant: $row.tenant }) { RETURN fn::error_result("CONNECT_PERMISSION_DENIED", $p.language, {}); };
    LET $deleted = (DELETE ONLY $row.id RETURN BEFORE);
    IF $deleted == NONE { RETURN fn::error_result("CONNECT_WRITE_FORBIDDEN", $p.language, { table: "connect_poll_state" }); };
    RETURN fn::result_ok(fn::connect_poll_view($deleted));
} COMMENT "Désabonne ({ poll }) : l'abonnement d'interrogation est supprimé (une passe en cours ne peut plus rien écrire : CONNECT_POLL_NOT_FOUND) ; les éléments déjà rangés restent dans la boîte d'arrivée jusqu'à leur purge. Droit connect.webhook.manage ; rend l'abonnement tel qu'il était";

-- ----------------------------------------------------------------------------
-- fn::connect_trigger_update
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_trigger_update($params: object) {
    LET $report = fn::validation_object_execute($params, {
        fields: {
            poll: { pipeline: [{ rule: "record", options: { expected_table: "connect_poll_state" } }], required: true },
            interval_seconds: { pipeline: [{ rule: "integer", options: { min_value: 60, max_value: 86400 } }], required: true },
            language: { pipeline: [{ rule: "language_code", options: { allow_alpha3: false } }], default: "fr" }
        },
        unknown_keys: "reject"
    }, 10);
    IF !$report.valid { RETURN fn::connect_invalid($params, $report.by_field); };
    LET $p = $report.value;
    LET $row = (SELECT * FROM ONLY $p.poll);
    IF $row == NONE { RETURN fn::error_result("CONNECT_POLL_NOT_FOUND", $p.language, {}); };
    IF !fn::connect_can({ action: "webhook_manage", tenant: $row.tenant }) { RETURN fn::error_result("CONNECT_PERMISSION_DENIED", $p.language, {}); };
    -- Prochaine passe recalculée depuis la dernière passe réussie ; inchangée pendant un premier
    -- passage, une passe inachevée (page gardée) ou après des échecs (recul en cours)
    LET $now = time::now();
    LET $planned = IF $row.last_success_at IS NONE { NONE } ELSE { $row.last_success_at + duration::from_secs($p.interval_seconds) };
    LET $next = IF $planned IS NONE OR $row.failures > 0 OR $row.page IS NOT NONE { $row.next_run_at } ELSE IF $planned < $now { $now } ELSE { $planned };
    LET $updated = (UPDATE ONLY $row.id SET interval_seconds = $p.interval_seconds, next_run_at = $next RETURN AFTER);
    IF $updated == NONE { RETURN fn::error_result("CONNECT_WRITE_FORBIDDEN", $p.language, { table: "connect_poll_state" }); };
    RETURN fn::result_ok(fn::connect_poll_view($updated));
} COMMENT "Modifie l'intervalle d'un abonnement d'interrogation existant ({ poll, interval_seconds (60 à 86 400) }) : prochaine passe recalculée depuis la dernière passe réussie (tout de suite si elle est déjà due), inchangée avant le premier passage, pendant une passe inachevée ou après des échecs (recul en cours). Droit connect.webhook.manage de l'organisation de l'abonnement ; journal trigger.update. Rend l'abonnement";

-- ----------------------------------------------------------------------------
-- fn::connect_trigger_list
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_trigger_list($params: object) {
    LET $report = fn::validation_object_execute($params, {
        fields: {
            tenant: { pipeline: [{ rule: "record", options: { expected_table: "auth_organization" } }], required: true },
            connection: { pipeline: [{ rule: "record", options: { expected_table: "connect_connection" } }] },
            limit: { pipeline: [{ rule: "integer", options: { min_value: 1, max_value: 500 } }], default: 100 },
            start: { pipeline: [{ rule: "integer", options: { min_value: 0 } }], default: 0 },
            language: { pipeline: [{ rule: "language_code", options: { allow_alpha3: false } }], default: "fr" }
        },
        unknown_keys: "reject"
    }, 20);
    IF !$report.valid { RETURN fn::connect_invalid($params, $report.by_field); };
    LET $p = $report.value;
    IF !fn::connect_can({ action: "webhook_manage", tenant: $p.tenant }) { RETURN fn::error_result("CONNECT_PERMISSION_DENIED", $p.language, {}); };
    LET $rows = (SELECT * FROM connect_poll_state
        WHERE tenant = $p.tenant AND ($p.connection IS NONE OR connection = $p.connection)
        ORDER BY created_at DESC, id DESC);
    RETURN fn::result_ok({ items: array::map(array::slice($rows, $p.start, $p.start + $p.limit), |$r| fn::connect_poll_view($r)), total: array::len($rows) });
} COMMENT "Abonnements d'interrogation d'une organisation ({ tenant, connection, limit, start }), les plus récents d'abord, sans curseur ni clés vues : { items, total }. Droit connect.webhook.manage";

-- ----------------------------------------------------------------------------
-- fn::connect_poll_claim
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_poll_claim($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        poll: { checks: [|$v: any| fn::validation_record($v, "connect_poll_state")] },
        node: { checks: [|$v: any| fn::validation_required_string($v, 1, 128)], required: true },
        limit: { checks: [|$v: any| fn::validation_integer($v, 1, 100)], default: 20 },
        lease: { checks: [|$v: any| fn::validation_duration($v, 30s, 30m)], default: 5m },
        since: { checks: [|$v: any| fn::validation_datetime($v, NONE, NONE)] },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::connect_invalid($params, $report.by_field); };
    LET $p = $report.value;
    IF !fn::connect_caller().system { RETURN fn::error_result("CONNECT_PERMISSION_DENIED", $p.language, {}); };
    LET $now = time::now();
    -- Abonnement désigné (passe lancée tout de suite) : réservé même s'il n'est pas encore dû
    LET $one = IF $p.poll IS NONE { NONE } ELSE { (SELECT * FROM ONLY $p.poll) };
    IF $p.poll IS NOT NONE AND $one == NONE { RETURN fn::error_result("CONNECT_POLL_NOT_FOUND", $p.language, {}); };
    IF $one != NONE AND $one.claim_until IS NOT NONE AND $one.claim_until > $now { RETURN fn::error_result("CONNECT_POLL_IN_PROGRESS", $p.language, {}); };
    -- Connexion inutilisable (à réautoriser, en erreur, révoquée) : l'abonnement attend, sans échec compté
    LET $candidates = IF $p.poll IS NOT NONE {
        array::filter([$one], |$c| $c.connection.state = "active")
    } ELSE {
        (SELECT * FROM connect_poll_state
            WHERE next_run_at <= $now AND (claim_until IS NONE OR claim_until <= $now) AND connection.state = "active"
                -- Exécution en cours de la tâche : un abonnement déjà réservé depuis son début
                -- (passe reprise au plafond de pages) attend l'exécution suivante
                AND ($p.since IS NONE OR last_run_at IS NONE OR last_run_at < $p.since)
            ORDER BY next_run_at ASC, id ASC LIMIT $p.limit)
    };
    -- Réservation à génération croissante, gardée par l'échéance de la précédente
    LET $claimed = array::filter(array::map($candidates, |$c| (UPDATE ONLY $c.id SET
            claim_generation = claim_generation + 1,
            claim_node = $p.node,
            claim_until = $now + $p.lease,
            last_run_at = $now
        WHERE claim_until IS NONE OR claim_until <= $now
        RETURN AFTER)), |$r| $r IS NOT NONE);
    RETURN fn::result_ok({ at: $now, items: array::map($claimed, |$r| {
        LET $polling = fn::connect_poll_trigger(fn::connect_definition_current($r.connector, $r.major), $r.trigger);
        RETURN {
            poll: $r.id,
            generation: $r.claim_generation,
            claim_until: $r.claim_until,
            tenant: $r.tenant,
            connection: $r.connection,
            connector: $r.connector,
            major: $r.major,
            trigger: $r.trigger,
            operation: $polling.reference,
            dedup: $r.dedup,
            config: $r.config ?? {},
            cursor: $r.cursor,
            page: $r.page,
            primed: $r.primed_at IS NOT NONE,
            actor: $r.created_by
        };
    }) });
} COMMENT "Session système (tâche connect.poll) : réserve sous bail à génération ({ node, lease (5 min par défaut, de 30 s à 30 min), poll (abonnement désigné, réservé même s'il n'est pas dû : CONNECT_POLL_NOT_FOUND, CONNECT_POLL_IN_PROGRESS s'il est déjà réservé), limit (20 par défaut, 100 au plus), since (début de l'exécution en cours de la tâche, at de sa première réservation : abonnements réservés depuis écartés) }) les abonnements d'interrogation dus dont la connexion est active (les autres attendent sans échec compté), les plus en retard d'abord. La tâche réserve un abonnement à la fois, juste avant sa passe : aucune réservation n'échoit en attendant son tour. { at (instant de la réservation), items ({ poll, generation, claim_until, tenant, connection, connector, major, trigger, operation (<connecteur>@<majeure>/<opération> ; NONE : déclencheur absent de la version en service), dedup, config, cursor, page, primed, actor (auteur, au nom de qui appeler l'opération) }) }";

-- ----------------------------------------------------------------------------
-- fn::connect_poll_items (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_poll_items($row: object, $items: array, $known: array) -> object {
    -- Doublons d'un même lot : la première occurrence d'une clé seulement
    LET $keys = array::map($items, |$i| $i.key);
    LET $unique = array::filter(array::map($items, |$i, $n| IF array::find_index($keys, $i.key) = $n { $i } ELSE { NONE }), |$i| $i IS NOT NONE);
    LET $timestamp = $row.dedup = "timestamp";
    LET $unknown = array::filter($unique, |$i| $i.key NOT IN $known);
    LET $fresh = array::filter($unknown, |$i| !$timestamp OR $row.high_water IS NONE OR ($i.at IS NOT NONE AND <datetime> $i.at >= $row.high_water));
    LET $stamps = array::filter(array::map($unique, |$i| IF $i.at IS NONE { NONE } ELSE { <datetime> $i.at }), |$d| $d IS NOT NONE);
    -- Plus grand horodatage de la passe : accumulé à part, le repère high_water reste fixe
    -- jusqu'à la fin de la passe (une page plus ancienne d'une réponse triée des plus récents
    -- aux plus anciens n'est pas écartée par le maximum de la page précédente)
    LET $pass_stamps = array::filter(array::concat($stamps, [$row.pass_high_water]), |$d| $d IS NOT NONE);
    RETURN {
        fresh: $fresh,
        unknown: array::map($unknown, |$i| $i.key),
        pass_high_water: IF array::len($pass_stamps) = 0 { NONE } ELSE { array::max($pass_stamps) }
    };
} COMMENT "Interne (fn::connect_poll_commit) : déduplication déclarée d'un lot ($items de { key, at, type, data }) pour un abonnement ($row), $known étant les clés du lot déjà vues (connect_poll_seen) : première occurrence d'une clé dans le lot ; clé jamais vue ; en mode timestamp, horodatage au moins égal au repère high_water (fixé au début de la passe). { fresh, unknown (clés à noter comme vues), pass_high_water (plus grand horodatage de la passe en cours, ce lot compris) }";

-- ----------------------------------------------------------------------------
-- fn::connect_poll_commit
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_poll_commit($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        poll: { checks: [|$v: any| fn::validation_record($v, "connect_poll_state")], required: true },
        generation: { checks: [|$v: any| fn::validation_integer($v, 1, NONE)], required: true },
        items: { checks: [|$v: any| fn::validation_array_objects($v, false), |$v: any| fn::validation_array_length($v, 0, 500)], default: [] },
        cursor: { checks: [|$v: any| fn::validation_optional_string($v, 1, 4096)] },
        page: { checks: [|$v: any| fn::validation_object($v), |$v: any| fn::validation_max_serialized_length($v, 4096)] },
        done: { checks: [|$v: any| fn::validation_boolean($v)], default: true },
        reset: { checks: [|$v: any| fn::validation_boolean($v)], default: false },
        error: { checks: [|$v: any| fn::validation_optional_string($v, 1, 128)] },
        lease: { checks: [|$v: any| fn::validation_duration($v, 30s, 30m)], default: 5m },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::connect_invalid($params, $report.by_field); };
    LET $p = $report.value;
    IF !fn::connect_caller().system { RETURN fn::error_result("CONNECT_PERMISSION_DENIED", $p.language, {}); };
    LET $row = (SELECT * FROM ONLY $p.poll);
    IF $row == NONE { RETURN fn::error_result("CONNECT_POLL_NOT_FOUND", $p.language, {}); };
    LET $now = time::now();
    -- Garde de génération : réservation reprise par un autre nœud, ou échue
    IF $row.claim_generation != $p.generation OR $row.claim_until IS NONE OR $row.claim_until <= $now {
        RETURN fn::error_result("CONNECT_POLL_FENCED", $p.language, { poll: $row.id });
    };
    -- Passe en échec : compté, prochaine passe repoussée (intervalle doublé à chaque échec, 6 h au plus)
    IF $p.error IS NOT NONE {
        LET $failures = $row.failures + 1;
        LET $delay = math::min([$row.interval_seconds * math::pow(2, math::min([$failures - 1, 8])), 21600]);
        LET $failed = (UPDATE ONLY $row.id SET failures = $failures, last_error_code = $p.error,
            next_run_at = $now + duration::from_secs(<int> $delay), claim_until = NONE, claim_node = NONE
            WHERE claim_generation = $p.generation RETURN AFTER);
        IF $failed == NONE { RETURN fn::error_result("CONNECT_POLL_FENCED", $p.language, { poll: $row.id }); };
        RETURN fn::result_ok({ poll: $row.id, emitted: 0, inbox: [], duplicates: 0, primed: $failed.primed_at IS NOT NONE, failures: $failures, next_run_at: $failed.next_run_at });
    };
    -- Curseur refusé par le fournisseur : repris neuf, premier passage refait sans rien signaler
    IF $p.reset {
        LET $reset = (UPDATE ONLY $row.id SET cursor = NONE, page = NONE, pass_high_water = NONE, primed_at = NONE, cursor_resets = cursor_resets + 1, claim_until = $now + $p.lease
            WHERE claim_generation = $p.generation RETURN AFTER);
        IF $reset == NONE { RETURN fn::error_result("CONNECT_POLL_FENCED", $p.language, { poll: $row.id }); };
        RETURN fn::result_ok({ poll: $row.id, emitted: 0, inbox: [], duplicates: 0, primed: false, failures: $row.failures, next_run_at: $reset.next_run_at });
    };
    -- Éléments rendus par la fonction de réponse : contrôlés un à un par le moteur de lyxal_core
    LET $checks = array::map($p.items, |$i| fn::validation_fields_execute($i, {
        key: { checks: [|$v: any| fn::validation_required_string($v, 1, 256)], required: true },
        at: { checks: [|$v: any| fn::validation_iso8601($v, true)] },
        type: { checks: [|$v: any| fn::validation_optional_string($v, 1, 128)] },
        data: { checks: [|$v: any| fn::validation_object($v), |$v: any| fn::validation_max_serialized_length($v, 65536)], default: {} }
    }, "reject"));
    LET $refused = array::filter(array::map($checks, |$c, $n| IF $c.valid { NONE } ELSE { { index: $n, fields: $c.by_field } }), |$c| $c IS NOT NONE);
    IF array::len($refused) > 0 { RETURN fn::connect_invalid($params, { items: $refused }); };
    LET $items = array::map($checks, |$c| $c.value);
    IF $row.dedup = "timestamp" AND array::any($items, |$i| $i.at IS NONE) { RETURN fn::connect_invalid($params, { items: ["CONNECT_POLL_TIMESTAMP_REQUIRED"] }); };
    -- Éléments du lot déjà vus par l'abonnement (connect_poll_seen, lecture par identifiant)
    LET $poll_key = record::id($row.id);
    LET $known = (SELECT id, seen_at FROM array::map(array::distinct($items.key), |$key| type::record("connect_poll_seen", [$poll_key, $key])));
    LET $outcome = fn::connect_poll_items($row, $items, array::map($known, |$k| record::id($k.id)[1]));
    -- Premier passage : rien n'est signalé (L21) ; ensuite, éléments encore dans la boîte
    -- d'arrivée écartés (index unique)
    LET $primed = $row.primed_at IS NOT NONE;
    LET $candidates = IF $primed { $outcome.fresh } ELSE { [] };
    LET $stored = IF array::len($candidates) = 0 { [] } ELSE {
        (SELECT VALUE provider_event_id FROM connect_inbox WHERE source = $row.id AND provider_event_id IN array::map($candidates, |$i| $i.key))
    };
    LET $emit = array::filter($candidates, |$i| $i.key NOT IN $stored);
    LET $ids = array::map($emit, |$i| type::record("connect_inbox", fn::connect_new_key()));
    LET $seq = $row.batch_seq + IF array::len($emit) > 0 { 1 } ELSE { 0 };
    LET $finished = $p.done AND $p.page IS NONE;
    -- Premier passage en deux lectures : la première donne le curseur, la seconde relit depuis ce
    -- curseur, toujours sans rien signaler ; un service dont le curseur est inclusif, ou relu un
    -- jour en arrière, rend alors une fois tout l'existant qu'il rendrait à la passe suivante
    LET $baseline = $finished AND !$primed AND $row.cursor IS NONE AND $p.cursor IS NOT NONE;
    LET $ended = $p.done AND !$baseline;
    LET $updated = (UPDATE ONLY $row.id SET
        -- Repère promu à la fin de la passe complète seulement
        high_water = IF $finished AND $outcome.pass_high_water IS NOT NONE AND (high_water IS NONE OR $outcome.pass_high_water > high_water) { $outcome.pass_high_water } ELSE { high_water },
        pass_high_water = IF $finished { NONE } ELSE { $outcome.pass_high_water },
        page = $p.page,
        cursor = IF $finished AND $p.cursor IS NOT NONE { $p.cursor } ELSE { cursor },
        primed_at = IF !$primed AND $finished AND !$baseline { $now } ELSE { primed_at },
        items_total = items_total + array::len($emit),
        batch_seq = $seq,
        batch = IF array::len($emit) > 0 { { seq: $seq, count: array::len($emit), inbox: array::map($ids, |$id| <string> $id) } } ELSE { batch },
        failures = IF $ended { 0 } ELSE { failures },
        last_error_code = IF $ended { NONE } ELSE { last_error_code },
        last_success_at = IF $ended { $now } ELSE { last_success_at },
        -- Passe inachevée (page suivante gardée) : reprise à la prochaine exécution de la tâche
        next_run_at = IF !$ended { next_run_at } ELSE IF $p.page IS NOT NONE { $now } ELSE { $now + duration::from_secs($row.interval_seconds) },
        claim_until = IF $ended { NONE } ELSE { $now + $p.lease },
        claim_node = IF $ended { NONE } ELSE { claim_node }
        WHERE claim_generation = $p.generation
        RETURN AFTER);
    IF $updated == NONE { RETURN fn::error_result("CONNECT_POLL_FENCED", $p.language, { poll: $row.id }); };
    IF array::len($outcome.unknown) > 0 {
        INSERT INTO connect_poll_seen array::map($outcome.unknown, |$key| { id: type::record("connect_poll_seen", [$poll_key, $key]), poll: $row.id, seen_at: $now });
    };
    LET $stale = array::map(array::filter($known, |$k| $k.seen_at < $now - 1d), |$k| $k.id);
    IF array::len($stale) > 0 { UPDATE $stale SET seen_at = $now; };
    IF array::len($emit) > 0 {
        INSERT INTO connect_inbox array::map($emit, |$i, $n| {
            id: $ids[$n],
            tenant: $row.tenant,
            poll: $row.id,
            source: $row.id,
            connection: $row.connection,
            provider_event_id: $i.key,
            event_type: $i.type,
            body_hash: fn::security_hash_object($i.data, "sha256").hash,
            body: $i.data,
            state: "received"
        });
    };
    RETURN fn::result_ok({
        poll: $row.id,
        emitted: array::len($emit),
        inbox: $ids,
        duplicates: array::len($items) - array::len($emit),
        primed: $updated.primed_at IS NOT NONE,
        failures: $updated.failures,
        next_run_at: $updated.next_run_at
    });
} COMMENT "Session système (tâche connect.poll) : enregistre une page d'une passe réservée ({ poll, generation (garde : réservation reprise ou échue, CONNECT_POLL_FENCED), items (500 au plus : { key, at (ISO 8601, exigé en déduplication timestamp), type, data (objet, 64 Kio au plus) }), cursor (curseur du fournisseur, gardé à la fin de la passe), page (page suivante : passe à reprendre), done (fin de la passe : réservation libérée, prochaine passe fixée), reset (curseur refusé par le fournisseur : curseur et premier passage remis à zéro, événement connect.trigger.cursor_reset), error (code de la passe en échec : compté, prochaine passe repoussée), lease }). Déduplication déclarée par le déclencheur (fn::connect_poll_items ; en mode timestamp, repère high_water fixe pendant la passe, plus grand horodatage de ses pages promu à sa fin) ; éléments déjà vus lus et notés dans connect_poll_seen, sans plafond ; premier passage : rien n'est signalé, et quand il rend un curseur, la réservation est gardée (primed faux) pour une seconde lecture depuis ce curseur, muette elle aussi (existant rendu par un curseur inclusif) ; ensuite, nouveautés rangées dans la boîte d'arrivée (source : l'abonnement) et signalées en un lot par l'événement connect.trigger.items. { poll, emitted, inbox, duplicates, primed, failures, next_run_at }";

-- ----------------------------------------------------------------------------
-- fn::connect_poll_write_allowed (interne, garde de la table)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_poll_write_allowed($old_row: option<object>, $new_row: object) -> bool {
    -- Modification de l'intervalle (fn::connect_trigger_update) : intervalle et prochaine passe
    -- seulement, prochaine passe inchangée ou recalculée depuis la dernière passe réussie
    IF $old_row IS NOT NONE {
        LET $changed = fn::connect_changed_fields($old_row, $new_row);
        LET $planned = IF $old_row.last_success_at IS NONE { NONE } ELSE { $old_row.last_success_at + duration::from_secs($new_row.interval_seconds) };
        RETURN array::len(array::complement($changed, ["interval_seconds", "next_run_at"])) = 0
            AND ($new_row.next_run_at = $old_row.next_run_at OR (
                $planned IS NOT NONE AND $old_row.failures = 0 AND $old_row.page IS NONE
                AND $new_row.next_run_at >= $planned - 1s AND $new_row.next_run_at <= (IF $planned > time::now() { $planned } ELSE { time::now() }) + 1s
            ));
    };
    LET $connection = (SELECT tenant FROM ONLY $new_row.connection);
    RETURN $connection != NONE AND $connection.tenant == $new_row.tenant
        AND $new_row.created_by = fn::connect_caller().actor
        AND $new_row.cursor IS NONE AND $new_row.page IS NONE AND $new_row.primed_at IS NONE
        AND $new_row.high_water IS NONE AND $new_row.pass_high_water IS NONE
        AND $new_row.claim_node IS NONE AND $new_row.claim_until IS NONE AND $new_row.claim_generation = 0
        AND $new_row.failures = 0 AND $new_row.items_total = 0 AND $new_row.batch IS NONE AND $new_row.batch_seq = 0
        AND $new_row.cursor_resets = 0 AND $new_row.last_run_at IS NONE AND $new_row.last_success_at IS NONE
        AND $new_row.next_run_at <= time::now() + 1m;
} COMMENT "Interne (garde de connect_poll_state, hors session système et connect.worker) : vrai si l'écriture directe ($old_row NONE : création) suit les fonctions publiques : création par fn::connect_trigger_subscribe (connexion de la même organisation, auteur = appelant, sans curseur, page, réservation, compteur ni lot, première passe due tout de suite) ; modification par fn::connect_trigger_update (intervalle et prochaine passe seulement, prochaine passe inchangée ou recalculée depuis la dernière passe réussie)";
