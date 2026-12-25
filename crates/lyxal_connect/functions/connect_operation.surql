-- ============================================================================
-- FONCTIONS : préparation d'un appel d'opération
-- MODULE    : lyxal_connect
-- ============================================================================
-- Premier temps d'un appel (préparer, appeler hors transaction, lire) : droits, état, portées
-- et entrées contrôlés ici ; la requête est ensuite construite par la fonction déclarée du
-- module (fn::connect_declared_request) ou la fonction de requête propre du connecteur
-- (ConnectorRunner, identité sans droits), envoyée par lyxal_outbound, et la réponse lue par
-- fn::connect_declared_response ou la fonction de réponse propre. Fonctions appelées à chaque
-- appel : entrées par fn::validation_fields_execute (§5.7.8).

-- ----------------------------------------------------------------------------
-- fn::connect_input_fields (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_input_fields($input: any, $schema: object) -> object {
    IF $schema.requires IS NONE AND $schema.zoned IS NONE { RETURN $schema.fields; };
    -- Champs qu'exigent ceux que l'appelant donne (fin d'une période avec son début) ; fuseau
    -- qu'exige une date et heure sans décalage (ni Z ni ±hh:mm)
    LET $needed = array::flatten(array::map(object::entries($schema.requires ?? {}), |$e| IF ($input[$e[0]] ?? NONE) IS NONE { [] } ELSE { $e[1] }));
    LET $floating = array::any($schema.zoned.fields ?? [], |$name| type::is_string($input[$name]) AND !fn::validation_regex($input[$name], "^.+(Z|[+-][0-9]{2}:[0-9]{2})$").valid);
    LET $names = array::distinct(IF $floating { array::append($needed, $schema.zoned.zone) } ELSE { $needed });
    RETURN object::extend($schema.fields, object::from_entries(array::map($names, |$name| [$name, object::extend($schema.fields[$name], { required: true, nullable: false })])));
} COMMENT "Interne : champs du schéma d'une opération remis au moteur de lyxal_core pour les entrées $input : un champ devient obligatoire quand un champ donné l'exige (requires : { <champ> : champs exigés avec lui }) ou, pour le fuseau, quand une date et heure est donnée sans décalage (zoned : { fields, zone }). Le contrôle et le rapport restent ceux du Core";

-- ----------------------------------------------------------------------------
-- fn::connect_input_check (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_input_check($input: any, $schema: object) -> object {
    -- Opération sans entrée : le moteur refuse un schéma sans champ ; seules les clés sont contrôlées
    IF object::is_empty($schema.fields ?? {}) {
        LET $keys = fn::validation_unknown_keys_policy($input, [], IF $schema.unknown_keys = "keep" { "allow" } ELSE { $schema.unknown_keys ?? "reject" });
        RETURN { valid: $keys.valid, value: $keys.value, by_field: IF $keys.valid { {} } ELSE { { "$": [$keys.code] } } };
    };
    RETURN fn::validation_object_execute($input, { fields: fn::connect_input_fields($input, $schema), unknown_keys: $schema.unknown_keys ?? "reject" }, 100);
} COMMENT "Interne : valide les entrées d'une opération par son schéma (format de règles de lyxal_core, moteur unique), champs exigés par d'autres compris (fn::connect_input_fields) ; schéma sans champ : clés inconnues refusées (ou retirées, gardées) par fn::validation_unknown_keys_policy. { valid, value, by_field } ; un schéma invalide est refusé par lyxal_core (CORE_INVALID_ARGUMENT)";

-- ----------------------------------------------------------------------------
-- fn::connect_scopes_missing (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_scopes_missing($row: object, $scopes: any, $alternatives: any) -> array {
    -- Portées suivies pour une connexion OAuth ou un compte de service seulement
    IF $row.auth_mode NOT IN ["oauth2_code", "oauth2_jwt_bearer"] { RETURN []; };
    LET $granted = $row.scopes ?? [];
    -- Alternatives : une seule suffit, entière
    IF type::is_array($alternatives) AND array::any($alternatives, |$one| array::len(array::complement($one, $granted)) = 0) { RETURN []; };
    RETURN array::complement($scopes ?? [], $granted);
} COMMENT "Interne : portées qui manquent à une connexion ($row) pour une opération ou un déclencheur ($scopes : portées exigées ; $alternatives : liste d'ensembles de portées dont un seul, entier, suffit à la place de $scopes, scopes_any d'une opération). Moyens sans portées suivies : aucune";

-- ----------------------------------------------------------------------------
-- fn::connect_operation_rights (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_operation_rights($row: object, $actor: option<record<auth_identity>>, $system: bool, $test: bool) -> bool {
    LET $can = |$permission: string, $action: string| IF $system {
        $actor IS NOT NONE AND fn::connect_actor_can($actor, $row.tenant, [$permission])
    } ELSE {
        fn::connect_can({ action: $action, tenant: $row.tenant })
    };
    IF $can("connect.connection.manage", "connection_manage") { RETURN true; };
    LET $use = $can("connect.connection.use", "connection_use");
    LET $visible = $use AND fn::connect_visible({ owner: $row.owner, visibility: $row.visibility, roles: $row.roles, tenant: $row.tenant, identity: $actor });
    -- Essai : aussi le propriétaire qui vient de la créer (connect.connection.create)
    LET $owner = $test AND $row.owner IS NOT NONE AND $row.owner == $actor AND ($use OR $can("connect.connection.create", "connection_create"));
    RETURN $visible OR $owner;
} COMMENT "Interne : vrai si l'acteur peut faire appeler une opération avec la connexion ($row) : connect.connection.manage, ou connect.connection.use et connexion visible ; pour un essai ($test), aussi son propriétaire titulaire de connect.connection.create. Session système ($system) : droits de l'acteur désigné ; sinon ceux de l'appelant";

-- ----------------------------------------------------------------------------
-- fn::connect_operation_destination (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_operation_destination($definition: object, $row: object, $settings: object) -> object {
    IF $definition.data.destination != "user_chosen" {
        RETURN { base_url: $definition.data.base_url, hosts: $definition.data.hosts };
    };
    -- Moyen OAuth : adresses saisies de l'application propre de la connexion, relues contre les
    -- hôtes permis (jeton client_credentials, renouvellement)
    LET $declared = array::find($definition.data.auth, |$a| $a.kind = $row.auth_mode);
    LET $entry = IF string::starts_with($row.auth_mode ?? "", "oauth2_") {
        fn::connect_oauth_entry($definition, $declared, IF $row.app IS NONE { NONE } ELSE { (SELECT * FROM ONLY $row.app) })
    } ELSE { { auth: $declared } };
    IF $entry.code IS NOT NONE { RETURN { code: $entry.code }; };
    -- Connecteur à adresse choisie (HTTP générique) : adresse de base de la connexion, en HTTPS,
    -- d'un hôte permis par les réglages de l'installation et non refusé par ceux de l'organisation
    LET $base = $row.config.base_url;
    IF !fn::validation_http_url($base, false, true).valid { RETURN { code: "CONNECT_DESTINATION_FORBIDDEN" }; };
    IF !fn::connect_host_declared($base, $settings.http_allowed_hosts) OR fn::connect_host_declared($base, $settings.http_denied_hosts) {
        RETURN { code: "CONNECT_DESTINATION_FORBIDDEN" };
    };
    RETURN { base_url: $base, hosts: { exact: [string::lowercase(parse::url::host($base))], suffixes: [] }, auth: $entry.auth };
} COMMENT "Interne : adresse de base et hôtes permis d'un appel ({ base_url, hosts } ou { code }) : ceux des données pour un connecteur à hôtes déclarés ; pour un connecteur à adresse choisie (destination user_chosen), l'adresse config.base_url de la connexion (HTTPS, hôte dans http_allowed_hosts et hors http_denied_hosts des réglages effectifs, sinon CONNECT_DESTINATION_FORBIDDEN), son seul hôte permis, et le moyen effectif (auth : moyen OAuth complété par l'application propre de la connexion, fn::connect_oauth_entry)";

-- ----------------------------------------------------------------------------
-- fn::connect_call_context (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_call_context($row: object, $definition: object, $destination: object, $call: object) -> object {
    LET $declared = $destination.auth ?? array::find($definition.data.auth, |$a| $a.kind = $row.auth_mode);
    -- En-tête de la clé choisi par la connexion (header_config, connecteur à adresse choisie)
    LET $chosen = IF $declared.header_config IS NONE { NONE } ELSE { $row.config[$declared.header_config] };
    LET $auth_entry = IF type::is_string($chosen) { object::extend($declared, { header: $chosen }) } ELSE { $declared };
    -- Réglages de l'application lus seulement si une étiquette d'adresse vient d'elle
    LET $labels = $definition.data.address_labels ?? {};
    LET $app_settings = IF $row.app IS NONE OR !array::any(object::values($labels), |$l| $l.source = "app") { NONE } ELSE { (SELECT VALUE settings FROM ONLY $row.app) };
    RETURN object::extend({
        connection: $row.id,
        tenant: $row.tenant,
        state: $row.state,
        connector: $row.connector,
        major: $row.major,
        version: $definition.version,
        fingerprint: $definition.fingerprint,
        auth_mode: $row.auth_mode,
        apply: $auth_entry.apply ?? IF string::starts_with($row.auth_mode, "oauth2_") OR $row.auth_mode IN ["github_app_installation", "session"] { "bearer" } ELSE { $row.auth_mode },
        auth: $auth_entry,
        app: $row.app,
        secret_path: $row.secret_path,
        token_expires_at: $row.token_expires_at,
        config: $row.config,
        account: { id: $row.account_id, label: $row.account_label },
        service_account: $row.service_account,
        app_installation: $row.app_installation,
        granted_scopes: $row.scopes,
        destination: $definition.data.destination,
        base_url: $destination.base_url,
        hosts: $destination.hosts,
        address: fn::connect_address_values($definition.data, $row.address, $app_settings),
        rate_limit: $definition.data.rate_limit,
        test_operation: $declared.test.operation ?? $definition.data.test.operation,
        whoami_operation: $declared.whoami.operation ?? $definition.data.whoami.operation
    }, $call);
} COMMENT "Interne : contexte d'un appel avec une connexion ($row) et la version en service ($definition) : connexion, organisation, version et empreinte, moyen d'authentification et sa façon de s'appliquer (en-tête de la clé choisi par la connexion quand le moyen déclare header_config ; un jeton de session s'applique en bearer sauf apply déclaré), application, chemin du secret, configuration, compte extérieur, adresse de base (gabarit) et hôtes permis ($destination), valeurs des étiquettes d'adresse (address : réglages de l'application, puis valeurs gardées avec la connexion), compte de service (adresse, identifiant de la clé, utilisateur incarné ; jamais la clé), application GitHub (identifiant ; jamais la clé) et portées de la connexion (granted_scopes : celles que demande l'assertion d'un compte de service), débit, opérations d'essai et whoami (celles du moyen, sinon celles de l'en-tête) ; complété par ce que dit l'appel ($call : opération, effet, portées, fonctions, entrées, idempotence, pages). Même forme pour une opération (fn::connect_operation_prepare) et pour le cycle de vie d'un abonnement (fn::connect_webhook_call_prepare)";

-- ----------------------------------------------------------------------------
-- fn::connect_operation_prepare
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_operation_prepare($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        tenant: { checks: [|$v: any| fn::validation_record($v, "auth_organization")], required: true },
        connection: { checks: [|$v: any| fn::validation_record($v, "connect_connection")], required: true },
        operation: { checks: [|$v: any| fn::validation_required_string($v, 5, 140)] },
        input: { checks: [|$v: any| fn::validation_object($v)], default: {} },
        actor: { checks: [|$v: any| fn::validation_record($v, "auth_identity")] },
        test: { checks: [|$v: any| fn::validation_boolean($v)], default: false },
        idempotency_key: { checks: [|$v: any| fn::validation_idempotency_key($v, 8, 255)] },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid { RETURN fn::connect_invalid($params, $report.by_field); };
    LET $p = $report.value;
    IF !$p.test AND $p.operation IS NONE { RETURN fn::connect_invalid($params, { operation: ["CORE_VALIDATION_REQUIRED"] }); };
    LET $ref = IF $p.operation IS NONE { NONE } ELSE { fn::connect_operation_ref($p.operation) };
    IF $p.operation IS NOT NONE AND $ref IS NONE { RETURN fn::connect_invalid($params, { operation: ["CONNECT_OPERATION_REF_INVALID"] }); };
    LET $caller = fn::connect_caller();
    -- Session système (module appelant) : au nom d'un acteur désigné ; sinon l'appelant lui-même
    IF $caller.system AND $p.actor IS NONE { RETURN fn::connect_invalid($params, { actor: ["CORE_VALIDATION_REQUIRED"] }); };
    IF !$caller.system AND $p.actor IS NOT NONE AND $p.actor != $caller.identity { RETURN fn::error_result("CONNECT_PERMISSION_DENIED", $p.language, {}); };
    LET $actor = $p.actor ?? $caller.identity;
    LET $row = (SELECT * FROM ONLY $p.connection);
    IF $row == NONE OR $row.tenant != $p.tenant { RETURN fn::error_result("CONNECT_CONNECTION_NOT_FOUND", $p.language, {}); };
    IF !fn::connect_operation_rights($row, $actor, $caller.system, $p.test) { RETURN fn::error_result("CONNECT_CONNECTION_NOT_USABLE", $p.language, {}); };
    IF $ref IS NOT NONE AND ($row.connector != $ref.connector OR $row.major != $ref.major) { RETURN fn::error_result("CONNECT_OPERATION_NOT_FOUND", $p.language, { operation: $p.operation }); };
    IF $row.state = "reauth_required" { RETURN fn::error_result("CONNECT_REAUTH_REQUIRED", $p.language, { connection: $row.id }); };
    -- Un essai active une connexion en attente (ou en erreur) : seuls états permis en plus d'active
    IF $row.state != "active" AND !($p.test AND $row.state IN ["pending", "error"]) { RETURN fn::error_result("CONNECT_CONNECTION_STATE_INVALID", $p.language, { state: $row.state }); };
    LET $settings = fn::connect_settings_effective({ tenant: $p.tenant });
    IF !fn::connect_enabled($settings, $row.connector) {
        RETURN fn::error_result("CONNECT_DEFINITION_DISABLED", $p.language, { connector: $row.connector });
    };
    LET $definition = fn::connect_definition_current($row.connector, $row.major);
    IF $definition IS NONE { RETURN fn::connect_definition_missing($row.connector, $row.major, $p.language); };
    -- Essai : l'opération d'essai ou « qui suis-je » du moyen de la connexion, sinon des données,
    -- jamais une autre
    LET $mode = array::find($definition.data.auth, |$a| $a.kind = $row.auth_mode);
    LET $probes = array::filter([$mode.test.operation ?? $definition.data.test.operation, $mode.whoami.operation ?? $definition.data.whoami.operation], |$o| $o IS NOT NONE);
    LET $operation_id = IF $ref IS NOT NONE { $ref.operation } ELSE { $probes[0] };
    IF $operation_id IS NONE OR ($p.test AND $operation_id NOT IN $probes) { RETURN fn::error_result("CONNECT_OPERATION_NOT_FOUND", $p.language, { operation: $p.operation }); };
    -- Opération installée de la version en service (une ligne connect_operation, décision L33)
    LET $call = fn::connect_operation_call($definition, $operation_id, true);
    IF $call IS NONE { RETURN fn::error_result("CONNECT_OPERATION_NOT_FOUND", $p.language, { operation: $p.operation }); };
    -- Portées exigées par l'opération, pour une connexion OAuth (autorisation progressive) ou
    -- un compte de service (portées choisies à la création)
    LET $missing = fn::connect_scopes_missing($row, $call.scopes, $call.declaration.scopes_any);
    IF array::len($missing) > 0 { RETURN fn::error_result("CONNECT_SCOPE_MISSING", $p.language, { missing: $missing }); };
    -- Entrées : schéma de l'opération (format de règles de lyxal_core), validé par le moteur unique
    LET $checked = fn::connect_input_check($p.input, $call.input_schema ?? { fields: {}, unknown_keys: "reject" });
    IF !$checked.valid { RETURN fn::error_result("CONNECT_INPUT_INVALID", $p.language, { fields: $checked.by_field }); };
    LET $destination = fn::connect_operation_destination($definition, $row, $settings);
    IF $destination.code IS NOT NONE { RETURN fn::error_result($destination.code, $p.language, { connector: $row.connector }); };
    RETURN fn::result_ok(fn::connect_call_context($row, $definition, $destination, object::extend(object::remove($call, "input_schema"), {
        input: $checked.value,
        idempotency_key: $p.idempotency_key
    })));
} COMMENT "Prépare l'appel d'une opération ({ tenant, connection, operation : <connecteur>@<majeure>/<opération>, input, actor (session système : obligatoire, au nom de qui l'appel est fait ; sinon l'appelant), test (essai d'une connexion : opération d'essai ou whoami des données, operation facultative ; connexion pending ou error permise ; aussi son propriétaire), idempotency_key (clé de l'appelant pour une écriture à en-tête d'idempotence) }) : droit connect.connection.use et connexion visible de l'acteur (ou connect.connection.manage), connexion active (CONNECT_REAUTH_REQUIRED, CONNECT_CONNECTION_STATE_INVALID), connecteur permis et installé (CONNECT_DEFINITION_INSTALL_REQUIRED), opération installée de la version en service, portées accordées : celles de scopes, ou l'une des alternatives de scopes_any (CONNECT_SCOPE_MISSING avec missing), entrées validées par le schéma de l'opération (CONNECT_INPUT_INVALID avec fields), adresse choisie permise (connecteur HTTP générique : CONNECT_DESTINATION_FORBIDDEN). Rend la version en service et son empreinte, les fonctions à appeler (déclarées du module ou propres du connecteur) et la déclaration de l'opération, l'opération de suite (continue_operation), l'effet, le moyen d'authentification et sa façon de s'appliquer, l'application, le chemin du secret, la configuration, le compte, les entrées validées, l'en-tête et la clé d'idempotence, le plafond de pages, l'adresse de base et les hôtes permis, le débit, les opérations d'essai et whoami";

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
