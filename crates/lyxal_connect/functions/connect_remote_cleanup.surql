-- ============================================================================
-- FONCTIONS : reprise des suppressions chez le fournisseur restées en échec
-- MODULE    : lyxal_connect
-- ============================================================================
-- Plan §5.5 (PR A5), §15 point 4. Une suppression d'abonnement chez le fournisseur en échec au
-- retrait d'un point d'arrivée ou à la suppression d'une connexion ouvre une reprise
-- (connect_remote_cleanup, fn::connect_remote_cleanup_open, appelée par
-- fn::connect_webhook_remote_delete_record et fn::connect_webhook_previous_removed) avant la
-- destruction des secrets. La tâche connect.purge (handler Rust) réserve les reprises dues sous
-- bail à génération, une à la fois juste avant son appel (fn::connect_remote_cleanup_claim),
-- supprime l'abonnement en Rust avec le jeton de la connexion, puis note l'issue
-- (fn::connect_remote_cleanup_record) : réussite, ligne supprimée ; échec, recul exponentiel
-- (5 minutes doublées, 24 heures au plus) ; échéance de 7 jours dépassée, abandon (événement
-- connect.webhook.remote_cleanup_failed, fn::connect_remote_cleanup_due). Le jeton d'une
-- connexion supprimée qui a des reprises est gardé (fn::connect_connection_cleanup_hold :
-- cleanup_until, 7 jours au plus après la suppression), puis la connexion est rendue à l'hôte
-- (released de fn::connect_remote_cleanup_due) qui révoque le jeton et détruit les secrets.

-- ----------------------------------------------------------------------------
-- fn::connect_remote_cleanup_open (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_remote_cleanup_open($hook: object, $subscription_id: string, $resource: option<string>, $previous: bool, $code: option<string>) -> option<record<connect_remote_cleanup>> {
    IF $hook.connection IS NONE OR $hook.tenant IS NONE { RETURN NONE; };
    LET $existing = (SELECT VALUE id FROM connect_remote_cleanup WHERE webhook = $hook.id AND subscription_id = $subscription_id LIMIT 1)[0];
    IF $existing IS NOT NONE { RETURN $existing; };
    -- Données du déclencheur gardées : un déclencheur retiré d'une version suivante se supprime
    -- encore avec le schéma et les options de l'abonnement créé
    LET $definition = fn::connect_definition_current($hook.connector, $hook.major);
    LET $trigger = array::find($definition.data.triggers ?? [], |$t| $t.id = $hook.trigger);
    IF $trigger IS NONE OR $trigger.subscription IS NONE { RETURN NONE; };
    LET $now = time::now();
    LET $created = (CREATE ONLY type::record("connect_remote_cleanup", fn::connect_new_key()) CONTENT {
        tenant: $hook.tenant,
        connection: $hook.connection,
        webhook: $hook.id,
        connector: $hook.connector,
        major: $hook.major,
        trigger: $hook.trigger,
        subscription: $trigger.subscription,
        trigger_data: { id: $trigger.id, subscription: $trigger.subscription, subscription_options: $trigger.subscription_options ?? {} },
        config: $hook.config ?? {},
        subscription_id: $subscription_id,
        subscription_resource: $resource,
        previous: $previous,
        attempts: 1,
        next_attempt_at: $now + fn::connect_remote_cleanup_delay(1),
        deadline: $now + 7d,
        last_code: $code,
        state: "pending"
    });
    RETURN $created.id;
} COMMENT "Interne (session système, fn::connect_webhook_remote_delete_record et fn::connect_webhook_previous_removed) : ouvre la reprise d'une suppression chez le fournisseur restée en échec pour le point d'arrivée $hook (abonnement $subscription_id, ressource $resource, ancien abonnement d'une rotation $previous, code du premier échec $code) : données du déclencheur et configuration du point gardées (sans secret), premier essai compté, prochain dans 5 minutes, échéance dans 7 jours. Déjà ouverte : la même. NONE si le point n'a pas de connexion ou si le déclencheur n'a plus de schéma d'abonnement";

-- ----------------------------------------------------------------------------
-- fn::connect_remote_cleanup_delay (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_remote_cleanup_delay($attempts: int) -> duration {
    RETURN duration::from_secs(<int> math::min([300 * math::pow(2, math::min([math::max([$attempts - 1, 0]), 16])), 86400]));
} COMMENT "Interne : attente avant l'essai suivant après $attempts essais en échec (5 minutes, doublées à chaque échec, 24 heures au plus)";

-- ----------------------------------------------------------------------------
-- fn::connect_remote_cleanup_abandon (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_remote_cleanup_abandon($cleanup: object, $code: option<string>, $attempts: option<int>) -> bool {
    -- L'abandon est noté (événement de la table : journal et connect.webhook.remote_cleanup_failed)
    -- puis la ligne est retirée dans la même transaction
    LET $marked = (UPDATE ONLY $cleanup.id SET state = "abandoned", last_code = $code ?? last_code, attempts = $attempts ?? attempts, claim_node = NONE, claim_until = NONE
        WHERE state = "pending" RETURN AFTER);
    IF $marked == NONE { RETURN false; };
    LET $removed = (DELETE ONLY $cleanup.id RETURN BEFORE);
    RETURN $removed != NONE;
} COMMENT "Interne (session système) : abandonne une reprise ($cleanup, dernier code $code, essais en échec $attempts s'ils changent) : état abandoned (journal webhook.remote_cleanup_abandon et événement connect.webhook.remote_cleanup_failed, code CONNECT_CLEANUP_EXHAUSTED), puis ligne supprimée. Vrai si l'abandon est écrit";

-- ----------------------------------------------------------------------------
-- fn::connect_remote_cleanup_item (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_remote_cleanup_item($cleanup: object) -> object {
    LET $row = (SELECT * FROM ONLY $cleanup.connection);
    LET $definition = fn::connect_definition_current($cleanup.connector, $cleanup.major);
    LET $destination = IF $row == NONE OR $definition IS NONE { NONE } ELSE { fn::connect_operation_destination($definition, $row, fn::connect_settings_effective({ tenant: $cleanup.tenant })) };
    LET $code = IF $row == NONE { "CONNECT_CONNECTION_NOT_FOUND" } ELSE IF $definition IS NONE { "CONNECT_DEFINITION_NOT_FOUND" } ELSE { $destination.code };
    RETURN {
        cleanup: $cleanup.id,
        generation: $cleanup.claim_generation,
        webhook: $cleanup.webhook,
        connection: $cleanup.connection,
        connector: $cleanup.connector,
        trigger: $cleanup.trigger_data,
        config: $cleanup.config ?? {},
        subscription_id: $cleanup.subscription_id,
        subscription_resource: $cleanup.subscription_resource,
        previous: $cleanup.previous,
        attempts: $cleanup.attempts,
        code: $code,
        -- Même forme que le contexte d'une suppression à la suppression d'une connexion : la
        -- suppression a été autorisée au retrait, sans nouveau contrôle des droits de l'auteur
        call: IF $code IS NOT NONE { NONE } ELSE {
            fn::connect_call_context($row, $definition, $destination, {
                operation: "subscription." + $cleanup.trigger,
                effect: "write",
                scopes: [],
                request_function: "",
                response_function: "",
                input: {},
                idempotency_header: NONE,
                idempotency_key: NONE,
                max_pages: 1
            })
        }
    };
} COMMENT "Interne (fn::connect_remote_cleanup_claim) : reprise réservée remise à l'hôte : { cleanup, generation, webhook, connection, connector, trigger (données gardées du déclencheur), config, subscription_id, subscription_resource, previous, attempts, code (connexion ou version introuvable, destination refusée ; NONE sinon), call (contexte de l'appel avec la connexion, même forme que fn::connect_webhook_call_prepare ; NONE si code) }";

-- ----------------------------------------------------------------------------
-- fn::connect_remote_cleanup_due
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_remote_cleanup_due($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        limit: { checks: [|$v: any| fn::validation_integer($v, 1, 100)], default: 20 },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::connect_invalid($params, $report.by_field); };
    LET $p = $report.value;
    IF !fn::connect_caller().system { RETURN fn::error_result("CONNECT_PERMISSION_DENIED", $p.language, {}); };
    LET $now = time::now();
    -- Échéance passée (tâche arrêtée longtemps, connexion inutilisable jusqu'au bout) : abandon
    LET $expired = (SELECT * FROM connect_remote_cleanup
        WHERE deadline <= $now AND state = "pending" AND (claim_until IS NONE OR claim_until <= $now)
        ORDER BY deadline ASC, id ASC LIMIT $p.limit);
    LET $abandoned = array::len(array::filter(array::map($expired, |$c| fn::connect_remote_cleanup_abandon($c, $c.last_code, NONE)), |$done| $done));
    -- Connexions supprimées dont le jeton était gardé : reprises finies, ou garde échue
    LET $held = (SELECT id, cleanup_until FROM connect_connection
        WHERE state = "deleted" AND secret_destroyed_at IS NONE AND cleanup_until IS NOT NONE
        ORDER BY cleanup_until ASC, id ASC LIMIT $p.limit);
    LET $released = array::filter(array::map($held, |$h|
        IF $h.cleanup_until <= $now OR array::len((SELECT VALUE id FROM connect_remote_cleanup WHERE connection = $h.id LIMIT 1)) = 0 { $h.id } ELSE { NONE }
    ), |$id| $id IS NOT NONE);
    RETURN fn::result_ok({ at: $now, released: $released, abandoned: $abandoned });
} COMMENT "Session système (tâche connect.purge), avant les essais ({ limit (20 par défaut, 100 au plus) }) : abandonne les reprises dont l'échéance (7 jours) est passée (événement connect.webhook.remote_cleanup_failed) ; rend les connexions supprimées au jeton gardé dont les reprises sont finies ou la garde échue, à révoquer puis détruire par l'hôte. Les reprises dues sont réservées une à une par fn::connect_remote_cleanup_claim. { at, released (connexions), abandoned (nombre) }";

-- ----------------------------------------------------------------------------
-- fn::connect_remote_cleanup_claim
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_remote_cleanup_claim($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        node: { checks: [|$v: any| fn::validation_required_string($v, 1, 128)], required: true },
        lease: { checks: [|$v: any| fn::validation_duration($v, 30s, 30m)], default: 5m },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::connect_invalid($params, $report.by_field); };
    LET $p = $report.value;
    IF !fn::connect_caller().system { RETURN fn::error_result("CONNECT_PERMISSION_DENIED", $p.language, {}); };
    LET $now = time::now();
    -- Tant que le jeton existe : connexion active, en erreur de renouvellement (jeton encore
    -- utilisable), ou supprimée dont le jeton est gardé ; à réautoriser ou révoquée : attente
    -- jusqu'à l'échéance
    LET $candidate = (SELECT * FROM connect_remote_cleanup
        WHERE next_attempt_at <= $now AND deadline > $now AND state = "pending" AND (claim_until IS NONE OR claim_until <= $now)
            AND connection.secret_destroyed_at IS NONE AND connection.state IN ["active", "error", "deleted"]
        ORDER BY next_attempt_at ASC, id ASC LIMIT 1)[0];
    IF $candidate IS NONE { RETURN fn::result_ok({ at: $now, item: NONE }); };
    -- Réservation à génération croissante, gardée par l'échéance de la précédente (prise par un
    -- autre nœud entre la lecture et l'écriture : NONE, l'autre nœud la traite)
    LET $claimed = (UPDATE ONLY $candidate.id SET
            claim_generation = claim_generation + 1,
            claim_node = $p.node,
            claim_until = $now + $p.lease
        WHERE state = "pending" AND (claim_until IS NONE OR claim_until <= $now)
        RETURN AFTER);
    RETURN fn::result_ok({ at: $now, item: IF $claimed == NONE { NONE } ELSE { fn::connect_remote_cleanup_item($claimed) } });
} COMMENT "Session système (tâche connect.purge) : réserve sous bail à génération ({ node, lease (5 min par défaut, de 30 s à 30 min) }) une seule reprise, la due la plus ancienne dont la connexion a encore son jeton (active, en erreur de renouvellement, ou supprimée au jeton gardé ; à réautoriser ou révoquée : attente jusqu'à l'échéance). La tâche réserve une reprise à la fois, juste avant son appel chez le fournisseur : aucune réservation n'échoit en attendant son tour. { at, item (fn::connect_remote_cleanup_item ; NONE : rien de dû, ou reprise prise par un autre nœud entre la lecture et l'écriture) }";

-- ----------------------------------------------------------------------------
-- fn::connect_remote_cleanup_record
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_remote_cleanup_record($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        cleanup: { checks: [|$v: any| fn::validation_record($v, "connect_remote_cleanup")], required: true },
        generation: { checks: [|$v: any| fn::validation_integer($v, 1, NONE)], required: true },
        outcome: { checks: [|$v: any| fn::validation_enum($v, ["removed", "failed"], true)], required: true },
        code: { checks: [|$v: any| fn::validation_optional_string($v, 1, 128)] },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::connect_invalid($params, $report.by_field); };
    LET $p = $report.value;
    -- Journal écrit par la fonction elle-même : session système seulement
    IF !fn::connect_caller().system { RETURN fn::error_result("CONNECT_PERMISSION_DENIED", $p.language, {}); };
    LET $now = time::now();
    LET $row = (SELECT * FROM ONLY $p.cleanup);
    -- Garde de génération : reprise abandonnée ou finie entre-temps, réservation reprise ou échue
    IF $row == NONE OR $row.state != "pending" OR $row.claim_generation != $p.generation OR $row.claim_until IS NONE OR $row.claim_until <= $now {
        RETURN fn::error_result("CONNECT_CLEANUP_FENCED", $p.language, { cleanup: $p.cleanup });
    };
    LET $attempts = $row.attempts + (IF $p.outcome = "failed" { 1 } ELSE { 0 });
    LET $next = $now + fn::connect_remote_cleanup_delay($attempts);
    LET $outcome = IF $p.outcome = "removed" { "removed" } ELSE IF $next >= $row.deadline { "abandoned" } ELSE { "failed" };
    LET $written = IF $outcome = "removed" {
        (DELETE ONLY $row.id WHERE claim_generation = $p.generation RETURN BEFORE) != NONE
    } ELSE IF $outcome = "abandoned" {
        fn::connect_remote_cleanup_abandon($row, $p.code, $attempts)
    } ELSE {
        (UPDATE ONLY $row.id SET attempts = $attempts, next_attempt_at = $next, last_code = $p.code, claim_node = NONE, claim_until = NONE
            WHERE claim_generation = $p.generation RETURN AFTER) != NONE
    };
    IF !$written { RETURN fn::error_result("CONNECT_WRITE_FORBIDDEN", $p.language, { table: "connect_remote_cleanup" }); };
    -- Essai journalisé (l'abandon l'est par l'événement de la table)
    IF $outcome != "abandoned" {
        fn::connect_audit_write({
            tenant: $row.tenant,
            action: "webhook.remote_delete",
            outcome: IF $outcome = "failed" { "failure" } ELSE { "success" },
            target: <string> $row.webhook,
            details: {
                connector: $row.connector,
                trigger: $row.trigger,
                connection: <string> $row.connection,
                previous: $row.previous,
                retry: true,
                outcome: $outcome,
                attempts: $attempts,
                code: $p.code
            }
        });
    };
    LET $connection = (SELECT state, secret_destroyed_at, cleanup_until FROM ONLY $row.connection);
    LET $released = $outcome != "failed" AND $connection.state = "deleted" AND $connection.secret_destroyed_at IS NONE
        AND $connection.cleanup_until IS NOT NONE
        AND array::len((SELECT VALUE id FROM connect_remote_cleanup WHERE connection = $row.connection LIMIT 1)) = 0;
    RETURN fn::result_ok({
        cleanup: $row.id,
        connection: $row.connection,
        outcome: $outcome,
        attempts: $attempts,
        next_attempt_at: IF $outcome = "failed" { $next } ELSE { NONE },
        released: $released
    });
} COMMENT "Session système (tâche connect.purge) : note l'issue d'une reprise réservée ({ cleanup, generation (garde : reprise finie, abandonnée, reprise par un autre nœud ou échue : CONNECT_CLEANUP_FENCED), outcome : removed (supprimé ou déjà absent chez le fournisseur) ou failed, code (code de l'échec, sans détail sensible) }). removed : ligne supprimée ; failed : essai compté, prochain après un recul exponentiel (5 minutes doublées, 24 heures au plus), abandon si l'essai suivant dépasse l'échéance (événement connect.webhook.remote_cleanup_failed). Journal webhook.remote_delete (retry, outcome, attempts, code ; jamais d'adresse ni de secret). { cleanup, connection, outcome (removed, failed, abandoned), attempts, next_attempt_at, released (connexion supprimée au jeton gardé sans autre reprise : à révoquer puis détruire) }";

-- ----------------------------------------------------------------------------
-- fn::connect_connection_hold_set (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_connection_hold_set($row: object) -> object {
    IF $row.state != "deleted" OR $row.secret_destroyed_at IS NOT NONE { RETURN { held: false, code: NONE, row: $row }; };
    LET $pending = array::len((SELECT VALUE id FROM connect_remote_cleanup WHERE connection = $row.id AND state = "pending" LIMIT 1)) > 0;
    LET $until = $row.cleanup_until ?? (($row.deleted_at ?? time::now()) + 7d);
    IF !$pending OR $until <= time::now() { RETURN { held: false, code: NONE, row: $row }; };
    IF $row.cleanup_until IS NOT NONE { RETURN { held: true, code: NONE, row: $row }; };
    LET $marked = (UPDATE ONLY $row.id SET cleanup_until = $until RETURN AFTER);
    IF $marked == NONE { RETURN { held: false, code: "CONNECT_WRITE_FORBIDDEN", row: $row }; };
    RETURN { held: true, code: NONE, row: $marked };
} COMMENT "Interne (session système) : garde le jeton d'une connexion supprimée ($row) qui a des reprises de suppression en attente : cleanup_until posé une fois (suppression + 7 jours) ; garde échue ou aucune reprise : rien. { held, code (écriture refusée), row }";

-- ----------------------------------------------------------------------------
-- fn::connect_connection_cleanup_hold
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_connection_cleanup_hold($params: object) {
    LET $loaded = fn::connect_connection_load($params, "system");
    IF $loaded.error IS NOT NONE { RETURN $loaded.error; };
    LET $row = $loaded.row;
    IF $row.state != "deleted" { RETURN fn::error_result("CONNECT_CONNECTION_STATE_INVALID", $loaded.language, { state: $row.state }); };
    LET $hold = fn::connect_connection_hold_set($row);
    IF $hold.code IS NOT NONE { RETURN fn::error_result($hold.code, $loaded.language, { table: "connect_connection" }); };
    IF !$hold.held { RETURN fn::result_ok(fn::connect_connection_view($hold.row)); };
    -- Jeton gardé : points d'arrivée retirés et leurs secrets de signature détruits aussitôt
    -- (inutiles à la suppression chez le fournisseur) ; abonnements d'interrogation supprimés
    UPDATE connect_webhook SET state = "deleted" WHERE connection = $row.id AND state = "active";
    DELETE connect_poll_state WHERE connection = $row.id;
    LET $hooks = (SELECT * FROM connect_webhook WHERE connection = $row.id AND secret_destroyed_at IS NONE);
    LET $left = array::filter(array::map($hooks, |$h| fn::connect_webhook_secret_cleanup($h)), |$c| !$c.done);
    IF array::len($left) > 0 { RETURN fn::error_result("CONNECT_SECRET_UNAVAILABLE", $loaded.language, { cause: $left[0].code }); };
    RETURN fn::result_ok(fn::connect_connection_view($hold.row));
} COMMENT "Session système, à la suppression d'une connexion après la suppression au mieux des abonnements de ses points d'arrivée chez le fournisseur ({ connection }) : si des suppressions restent à reprendre (connect_remote_cleanup), le jeton est gardé (cleanup_until : suppression + 7 jours ; ni révocation ni destruction), les secrets de signature de ses points d'arrivée sont détruits aussitôt ; sinon rien. Rend la connexion (cleanup_until posé : jeton gardé, l'hôte ne révoque ni ne détruit ; la tâche connect.purge le fera à la fin des reprises). Connexion non supprimée : CONNECT_CONNECTION_STATE_INVALID ; refus du coffre-fort : CONNECT_SECRET_UNAVAILABLE";
