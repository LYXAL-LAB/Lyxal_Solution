-- ============================================================================
-- FONCTIONS : appui du code Rust de l'hôte (autorisation, révocation, sonde)
-- MODULE    : lyxal_connect
-- ============================================================================
-- Fonctions de la session système (ou du compte de service connect.worker) appelées par le
-- Rust de lyxal_connect hébergé par lyxal-server : moyen d'authentification d'une version en
-- service (adresses de jeton, de révocation et de déconnexion, sans secret), issue d'une révocation chez le
-- fournisseur notée au journal, résumé de la sonde de santé. Jamais de secret.

-- ----------------------------------------------------------------------------
-- fn::connect_definition_auth
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_definition_auth($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        connector: { checks: [|$v: any| fn::validation_snake_case_name($v, 1, 64)], required: true },
        major: { checks: [|$v: any| fn::validation_integer($v, 0, 9999)], required: true },
        kind: { checks: [|$v: any| fn::validation_enum($v, ["oauth2_code", "oauth2_client_credentials", "oauth2_jwt_bearer", "session"], true)], required: true },
        whoami: { checks: [|$v: any| fn::validation_boolean($v)], default: false },
        connection: { checks: [|$v: any| fn::validation_record($v, "connect_connection")] },
        app: { checks: [|$v: any| fn::validation_record($v, "connect_app")] },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::connect_invalid($params, $report.by_field); };
    LET $p = $report.value;
    IF !fn::connect_can({ action: "worker" }) { RETURN fn::error_result("CONNECT_PERMISSION_DENIED", $p.language, {}); };
    LET $definition = fn::connect_definition_current($p.connector, $p.major);
    IF $definition IS NONE { RETURN fn::connect_definition_missing($p.connector, $p.major, $p.language); };
    LET $declared = array::find($definition.data.auth ?? [], |$a| $a.kind = $p.kind);
    IF $declared IS NONE { RETURN fn::connect_invalid($params, { kind: ["CONNECT_AUTH_MODE_UNSUPPORTED"] }); };
    -- Application : celle de la connexion, sinon celle désignée (échange du code d'une nouvelle
    -- connexion) ; ses réglages donnent les étiquettes app et, pour un connecteur à adresse
    -- choisie, les adresses saisies (fn::connect_oauth_entry)
    LET $row = IF $p.connection IS NONE { NONE } ELSE { (SELECT address, app FROM ONLY $p.connection) };
    LET $app_ref = $row.app ?? $p.app;
    LET $app = IF $app_ref IS NONE { NONE } ELSE { (SELECT * FROM ONLY $app_ref) };
    LET $entry = fn::connect_oauth_entry($definition, $declared, $app);
    IF $entry.code IS NOT NONE { RETURN fn::error_result($entry.code, $p.language, $entry.details); };
    LET $mode = $entry.auth;
    -- Opération « qui suis-je » lue seulement si elle est demandée (retour OAuth) : jamais sur le
    -- chemin du renouvellement ni de la révocation
    LET $whoami_operation = $mode.whoami.operation ?? $definition.data.whoami.operation;
    LET $call = IF !$p.whoami OR $whoami_operation IS NONE { NONE } ELSE { fn::connect_operation_call($definition, $whoami_operation, false) };
    LET $whoami = IF $call IS NONE { NONE } ELSE {
        { operation: $call.operation, request_function: $call.request_function, response_function: $call.response_function, declaration: $call.declaration }
    };
    -- Valeurs des étiquettes d'adresse d'une connexion (renouvellement, révocation)
    LET $app_settings = $app.settings;
    RETURN fn::result_ok({
        connector: $definition.connector,
        version: $definition.version,
        major: $definition.major,
        fingerprint: $definition.fingerprint,
        destination: $definition.data.destination ?? "declared",
        hosts: $definition.data.hosts,
        base_url: $definition.data.base_url,
        auth: $mode,
        whoami: $whoami,
        address: fn::connect_address_values($definition.data, $row.address, $app_settings)
    });
} COMMENT "Session système ou connect.worker : moyen d'authentification ({ connector, major, kind : oauth2_code, oauth2_client_credentials, oauth2_jwt_bearer, session (déconnexion d'une connexion révoquée ou supprimée), whoami : vrai pour lire aussi l'opération « qui suis-je », faux par défaut, connection : connexion dont les valeurs des étiquettes d'adresse sont rendues (address), app : application d'une connexion pas encore créée (échange du code) }) de la version en service, tel que ses données le déclarent (adresses d'autorisation, de jeton et de révocation, PKCE, séparateur des portées, authentification du client, champs du compte extérieur, émetteur) ; connecteur à adresse choisie : complété par les réglages de l'application propre de la connexion (fn::connect_oauth_entry : CONNECT_APP_NOT_FOUND, CONNECT_DESTINATION_FORBIDDEN). { connector, version, major, fingerprint, destination (declared ou user_chosen), hosts, base_url, auth, whoami (NONE sans whoami : vrai ; { operation, request_function, response_function, declaration } de l'opération « qui suis-je », qui lit le compte extérieur quand la réponse du point de jeton ne le porte pas) }. Aucun secret : les données d'un connecteur n'en portent jamais";

-- ----------------------------------------------------------------------------
-- fn::connect_connection_remote_revoke_record
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_connection_remote_revoke_record($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        connection: { checks: [|$v: any| fn::validation_record($v, "connect_connection")], required: true },
        outcome: { checks: [|$v: any| fn::validation_enum($v, ["revoked", "failed", "unsupported"], true)], required: true },
        code: { checks: [|$v: any| fn::validation_optional_string($v, 1, 128)] },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::connect_invalid($params, $report.by_field); };
    LET $p = $report.value;
    -- Journal écrit par la fonction elle-même : session système seulement (les tables du journal
    -- n'acceptent aucune écriture d'un utilisateur)
    IF !fn::connect_caller().system { RETURN fn::error_result("CONNECT_PERMISSION_DENIED", $p.language, {}); };
    LET $row = (SELECT id, tenant, connector FROM ONLY $p.connection);
    IF $row == NONE { RETURN fn::error_result("CONNECT_CONNECTION_NOT_FOUND", $p.language, {}); };
    LET $entry = fn::connect_audit_write({
        tenant: $row.tenant,
        action: "connection.remote_revoke",
        outcome: IF $p.outcome = "failed" { "failure" } ELSE { "success" },
        target: <string> $row.id,
        details: { connector: $row.connector, outcome: $p.outcome, code: $p.code }
    });
    RETURN fn::result_ok({ connection: $row.id, seq: $entry.seq });
} COMMENT "Session système : note au journal l'issue de la révocation d'une connexion chez le fournisseur ({ connection, outcome : revoked, failed (au mieux : n'empêche ni la révocation ni la suppression ici), unsupported (aucun point de révocation déclaré), code (code d'erreur, sans détail sensible) }) ; { connection, seq }";

-- ----------------------------------------------------------------------------
-- fn::connect_health
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_health($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::connect_invalid($params, $report.by_field); };
    LET $p = $report.value;
    IF !fn::connect_can({ action: "worker" }) { RETURN fn::error_result("CONNECT_PERMISSION_DENIED", $p.language, {}); };
    LET $now = time::now();
    LET $announced = (SELECT reduced, announced_at FROM ONLY connect_catalog:current);
    LET $progress = fn::connect_catalog_progress();
    RETURN fn::result_ok({
        catalog: IF $progress IS NONE { NONE } ELSE {
            object::extend($progress, {
                reduced: $announced.reduced,
                overdue: $progress.state = "registering" AND $announced.announced_at < $now - 30m
            })
        },
        connections_active: count(SELECT id FROM connect_connection WHERE state = "active"),
        refresh_exhausted: count(SELECT id FROM connect_connection WHERE refresh_exhausted = true AND state != "deleted"),
        reauth_required: count(SELECT id FROM connect_connection WHERE state = "reauth_required"),
        in_error: count(SELECT id FROM connect_connection WHERE state = "error"),
        refresh_overdue: count(SELECT id FROM connect_connection WHERE state = "active" AND auth_mode = "oauth2_code"
            AND token_expires_at IS NOT NONE AND token_expires_at < $now - 1h AND refresh_failing_since IS NOT NONE),
        published_versions: count(SELECT id FROM connect_definition WHERE state = "in_service" AND origin = "publication"),
        inbox_pending: count(SELECT id FROM connect_inbox WHERE state = "received" AND received_at < $now - 1h),
        -- Abonnements que la tâche connect.webhook_renew aurait dû renouveler : échéance dans
        -- moins d'une heure (elle les prend 24 h avant), ou demande du fournisseur vieille d'une heure
        webhooks_overdue: count(SELECT id FROM connect_webhook WHERE state = "active" AND kind = "webhook_subscription"
            AND ((expires_at IS NOT NONE AND expires_at < $now + 1h) OR (renew_requested_at IS NOT NONE AND renew_requested_at < $now - 1h))),
        polls_active: count(SELECT id FROM connect_poll_state WHERE connection.state = "active"),
        -- Abonnements d'interrogation que la tâche connect.poll (chaque minute) aurait dû passer :
        -- dus depuis plus de 15 minutes, connexion active, sans réservation en cours
        polls_overdue: count(SELECT id FROM connect_poll_state WHERE connection.state = "active" AND next_run_at < $now - 15m
            AND (claim_until IS NONE OR claim_until <= $now)),
        -- En échec répété : 5 passes de suite au moins, connexion active (une connexion à
        -- réautoriser est déjà comptée à part et suspend ses abonnements)
        polls_failing: count(SELECT id FROM connect_poll_state WHERE connection.state = "active" AND failures >= 5),
        -- Suppressions chez le fournisseur à reprendre (plan §5.5) ; en retard : dues depuis plus
        -- de 2 heures (la tâche connect.purge passe toutes les heures), jeton encore là, sans
        -- réservation en cours
        remote_cleanups_pending: count(SELECT id FROM connect_remote_cleanup WHERE state = "pending"),
        remote_cleanups_overdue: count(SELECT id FROM connect_remote_cleanup WHERE state = "pending" AND next_attempt_at < $now - 2h
            AND deadline > $now AND (claim_until IS NONE OR claim_until <= $now)
            AND connection.secret_destroyed_at IS NONE AND connection.state IN ["active", "error", "deleted"])
    });
} COMMENT "Session système ou connect.worker : résumé de la sonde de santé ({}) : catalogue de la release (catalog : avancement, reduced : réduit par connect.packages, overdue : enregistrement en cours depuis plus de 30 minutes), connexions actives, connexions abandonnées (refresh_exhausted), à réautoriser, en erreur, dont le renouvellement échoue depuis plus d'une heure après l'échéance du jeton, versions en service publiées à chaud (pas dans le binaire), messages reçus non pris en compte depuis plus d'une heure, abonnements de webhooks en retard de renouvellement (échéance à moins d'une heure, ou demande du fournisseur de plus d'une heure), abonnements d'interrogation d'une connexion active (polls_active), en retard (dus depuis plus de 15 minutes, sans réservation en cours : polls_overdue) ou en échec répété (5 passes de suite au moins : polls_failing), suppressions chez le fournisseur à reprendre (remote_cleanups_pending) et en retard (dues depuis plus de 2 heures, jeton encore là, sans réservation en cours : remote_cleanups_overdue). Des nombres seulement, jamais d'organisation, de compte ni de secret";
