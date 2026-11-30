-- ============================================================================
-- FONCTIONS : préparation d'un appel d'opération
-- MODULE    : lyxal_connect
-- ============================================================================
-- Premier temps d'un appel (préparer, appeler hors transaction, lire) : droits, état, portées
-- et entrées contrôlés ici ; la requête est ensuite construite par la fonction de requête du
-- connecteur (ConnectorRunner, identité sans droits), envoyée par lyxal_outbound, et la réponse
-- lue par sa fonction de réponse. Fonctions appelées à chaque appel : entrées par
-- fn::validation_fields_execute (§5.7.8).

-- ----------------------------------------------------------------------------
-- fn::connect_input_check (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_input_check($input: any, $schema: object) -> object {
    -- Opération sans entrée : le moteur refuse un schéma sans champ ; seules les clés sont contrôlées
    IF object::is_empty($schema.fields ?? {}) {
        LET $keys = fn::validation_unknown_keys_policy($input, [], IF $schema.unknown_keys = "keep" { "allow" } ELSE { $schema.unknown_keys ?? "reject" });
        RETURN { valid: $keys.valid, value: $keys.value, by_field: IF $keys.valid { {} } ELSE { { "$": [$keys.code] } } };
    };
    RETURN fn::validation_object_execute($input, $schema, 40);
} COMMENT "Interne : valide les entrées d'une opération par son schéma (format de règles de lyxal_core, moteur unique) ; schéma sans champ : clés inconnues refusées (ou retirées, gardées) par fn::validation_unknown_keys_policy. { valid, value, by_field } ; un schéma invalide est refusé par lyxal_core (CORE_INVALID_ARGUMENT)";

-- ----------------------------------------------------------------------------
-- fn::connect_operation_prepare
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_operation_prepare($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        tenant: { checks: [|$v: any| fn::validation_record($v, "auth_organization")], required: true },
        connection: { checks: [|$v: any| fn::validation_record($v, "connect_connection")], required: true },
        operation: { checks: [|$v: any| fn::validation_required_string($v, 5, 140)], required: true },
        input: { checks: [|$v: any| fn::validation_object($v)], default: {} },
        actor: { checks: [|$v: any| fn::validation_record($v, "auth_identity")] },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::connect_invalid($params, $report.by_field); };
    LET $p = $report.value;
    LET $ref = fn::connect_operation_ref($p.operation);
    IF $ref IS NONE { RETURN fn::connect_invalid($params, { operation: ["CONNECT_OPERATION_REF_INVALID"] }); };
    LET $caller = fn::connect_caller();
    -- Session système (module appelant) : au nom d'un acteur désigné ; sinon l'appelant lui-même
    IF $caller.system AND $p.actor IS NONE { RETURN fn::connect_invalid($params, { actor: ["CORE_VALIDATION_REQUIRED"] }); };
    IF !$caller.system AND $p.actor IS NOT NONE AND $p.actor != $caller.identity { RETURN fn::error_result("CONNECT_PERMISSION_DENIED", $p.language, {}); };
    LET $actor = $p.actor ?? $caller.identity;
    LET $row = (SELECT * FROM ONLY $p.connection);
    IF $row == NONE OR $row.tenant != $p.tenant { RETURN fn::error_result("CONNECT_CONNECTION_NOT_FOUND", $p.language, {}); };
    LET $manage = IF $caller.system { fn::connect_actor_can($actor, $p.tenant, ["connect.connection.manage"]) } ELSE { fn::connect_can({ action: "connection_manage", tenant: $p.tenant }) };
    LET $use = $manage OR (IF $caller.system { fn::connect_actor_can($actor, $p.tenant, ["connect.connection.use"]) } ELSE { fn::connect_can({ action: "connection_use", tenant: $p.tenant }) });
    IF !$use OR (!$manage AND !fn::connect_visible({ owner: $row.owner, visibility: $row.visibility, roles: $row.roles, tenant: $row.tenant, identity: $actor })) {
        RETURN fn::error_result("CONNECT_CONNECTION_NOT_USABLE", $p.language, {});
    };
    IF $row.connector != $ref.connector OR $row.major != $ref.major { RETURN fn::error_result("CONNECT_OPERATION_NOT_FOUND", $p.language, { operation: $p.operation }); };
    IF $row.state = "reauth_required" { RETURN fn::error_result("CONNECT_REAUTH_REQUIRED", $p.language, { connection: $row.id }); };
    IF $row.state != "active" { RETURN fn::error_result("CONNECT_CONNECTION_STATE_INVALID", $p.language, { state: $row.state }); };
    IF !fn::connect_enabled(fn::connect_settings_effective({ tenant: $p.tenant }), $row.connector) {
        RETURN fn::error_result("CONNECT_DEFINITION_DISABLED", $p.language, { connector: $row.connector });
    };
    LET $definition = fn::connect_definition_current($ref.connector, $ref.major);
    IF $definition IS NONE { RETURN fn::error_result("CONNECT_DEFINITION_NOT_FOUND", $p.language, { connector: $ref.connector, major: $ref.major }); };
    LET $operation = array::find($definition.data.operations, |$o| $o.id = $ref.operation);
    IF $operation IS NONE { RETURN fn::error_result("CONNECT_OPERATION_NOT_FOUND", $p.language, { operation: $p.operation }); };
    -- Portées exigées par l'opération, pour une connexion OAuth (autorisation progressive)
    LET $missing = IF string::starts_with($row.auth_mode, "oauth2_") { array::complement($operation.scopes ?? [], $row.scopes) } ELSE { [] };
    IF array::len($missing) > 0 { RETURN fn::error_result("CONNECT_SCOPE_MISSING", $p.language, { missing: $missing }); };
    -- Entrées : schéma de l'opération (format de règles de lyxal_core), validé par le moteur unique
    LET $checked = fn::connect_input_check($p.input, $operation.input);
    IF !$checked.valid { RETURN fn::error_result("CONNECT_INPUT_INVALID", $p.language, { fields: $checked.by_field }); };
    LET $auth_entry = array::find($definition.data.auth, |$a| $a.kind = $row.auth_mode);
    LET $prefix = "connect_op_" + $ref.connector + "_v" + <string> $ref.major + "_" + $ref.operation;
    RETURN fn::result_ok({
        connection: $row.id,
        tenant: $row.tenant,
        connector: $ref.connector,
        major: $ref.major,
        version: $definition.version,
        fingerprint: $definition.fingerprint,
        operation: $ref.operation,
        effect: $operation.effect,
        scopes: $operation.scopes ?? [],
        request_function: $prefix + "_request",
        response_function: $prefix + "_response",
        auth_mode: $row.auth_mode,
        apply: $auth_entry.apply ?? IF string::starts_with($row.auth_mode, "oauth2_") { "bearer" } ELSE { $row.auth_mode },
        auth: $auth_entry,
        app: $row.app,
        secret_path: $row.secret_path,
        token_expires_at: $row.token_expires_at,
        config: $row.config,
        account: { id: $row.account_id, label: $row.account_label },
        input: $checked.value,
        idempotency_header: $operation.idempotency_header,
        max_pages: $operation.max_pages ?? 1,
        destination: $definition.data.destination,
        base_url: $definition.data.base_url,
        hosts: $definition.data.hosts,
        rate_limit: $definition.data.rate_limit
    });
} COMMENT "Prépare l'appel d'une opération ({ tenant, connection, operation : \"<connecteur>@<majeure>/<opération>\", input, actor (session système : obligatoire, au nom de qui l'appel est fait ; sinon l'appelant) }) : droit connect.connection.use et connexion visible de l'acteur (ou connect.connection.manage), connexion active (CONNECT_REAUTH_REQUIRED, CONNECT_CONNECTION_STATE_INVALID), connecteur permis, opération de la version en service, portées accordées (CONNECT_SCOPE_MISSING avec missing), entrées validées par le schéma de l'opération (CONNECT_INPUT_INVALID avec fields). Rend la version en service et son empreinte, les noms des deux fonctions de l'opération, l'effet, le moyen d'authentification et sa façon de s'appliquer, l'application, le chemin du secret, la configuration, le compte, les entrées validées, l'en-tête d'idempotence, le plafond de pages, l'adresse de base et les hôtes déclarés";

-- ----------------------------------------------------------------------------
-- fn::connect_usage_touch
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_usage_touch($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        connection: { checks: [|$v: any| fn::validation_record($v, "connect_connection")], required: true },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::connect_invalid($params, $report.by_field); };
    LET $p = $report.value;
    IF !fn::connect_caller().system AND !fn::connect_can({ action: "worker" }) { RETURN fn::error_result("CONNECT_PERMISSION_DENIED", $p.language, {}); };
    LET $row = (SELECT id, last_used_at FROM ONLY $p.connection);
    IF $row == NONE { RETURN fn::error_result("CONNECT_CONNECTION_NOT_FOUND", $p.language, {}); };
    -- Au plus une écriture par minute et par connexion
    IF $row.last_used_at IS NOT NONE AND $row.last_used_at > time::now() - 1m { RETURN fn::result_ok({ touched: false }); };
    LET $updated = (UPDATE ONLY $row.id SET last_used_at = time::now() RETURN AFTER);
    IF $updated == NONE { RETURN fn::error_result("CONNECT_WRITE_FORBIDDEN", $p.language, { table: "connect_connection" }); };
    RETURN fn::result_ok({ touched: true });
} COMMENT "Session système ou connect.worker : note le dernier usage d'une connexion ({ connection }), au plus une fois par minute ; { touched }";
