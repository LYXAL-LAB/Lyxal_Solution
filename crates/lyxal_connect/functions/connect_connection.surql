-- ============================================================================
-- FONCTIONS : connexions
-- MODULE    : lyxal_connect
-- ============================================================================
-- Une connexion lie une organisation à un compte extérieur. Connexions par clé, Basic, Bearer
-- ou compte de service (oauth2_jwt_bearer) : créées pending par fn::connect_connection_create,
-- la valeur (clé saisie, clé privée du compte de service) est écrite par l'hôte dans
-- lyxal_secrets puis l'opération d'essai réussie les active (fn::connect_connection_activate,
-- session système). Connexions OAuth par code : créées par fn::connect_oauth_complete. Jamais de
-- secret ici.

-- ----------------------------------------------------------------------------
-- fn::connect_connection_view (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_connection_view($row: object) -> object {
    RETURN {
        id: $row.id,
        tenant: $row.tenant,
        connector: $row.connector,
        major: $row.major,
        auth_mode: $row.auth_mode,
        app: $row.app,
        owner: $row.owner,
        visibility: $row.visibility,
        roles: $row.roles,
        label: $row.label,
        account_id: $row.account_id,
        account_label: $row.account_label,
        config: $row.config,
        address: $row.address,
        service_account: $row.service_account,
        app_installation: $row.app_installation,
        scopes: $row.scopes,
        secret_path: $row.secret_path,
        state: $row.state,
        token_expires_at: $row.token_expires_at,
        refresh: {
            last_success: $row.last_refresh_success,
            last_failure: $row.last_refresh_failure,
            attempts: $row.refresh_attempts,
            exhausted: $row.refresh_exhausted
        },
        last_error_code: $row.last_error_code,
        last_test_at: $row.last_test_at,
        last_test_ok: $row.last_test_ok,
        last_used_at: $row.last_used_at,
        created_at: $row.created_at,
        updated_at: $row.updated_at,
        revoked_at: $row.revoked_at,
        deleted_at: $row.deleted_at,
        cleanup_until: $row.cleanup_until,
        secret_destroyed_at: $row.secret_destroyed_at
    };
} COMMENT "Interne : vue d'une connexion (sans secret ; chemin du secret pour l'hôte)";

-- ----------------------------------------------------------------------------
-- fn::connect_connection_load (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_connection_load($params: object, $need: string) -> object {
    LET $report = fn::validation_object_execute($params, {
        fields: {
            connection: { pipeline: [{ rule: "record", options: { expected_table: "connect_connection" } }], required: true },
            language: { pipeline: [{ rule: "language_code", options: { allow_alpha3: false } }], default: "fr" }
        },
        unknown_keys: "reject"
    }, 10);
    IF !$report.valid { RETURN { error: fn::connect_invalid($params, $report.by_field) }; };
    LET $p = $report.value;
    -- Ligne invisible (autre organisation, connexion privée d'autrui) ou absente : même réponse
    LET $row = (SELECT * FROM ONLY $p.connection);
    IF $row == NONE { RETURN { error: fn::error_result("CONNECT_CONNECTION_NOT_FOUND", $p.language, {}) }; };
    LET $caller = fn::connect_caller();
    LET $manage = fn::connect_can({ action: "connection_manage", tenant: $row.tenant });
    LET $allowed = IF $need = "system" { $caller.system }
        ELSE IF $need = "owner" { $manage OR ($row.owner IS NOT NONE AND $row.owner = $caller.identity AND fn::connect_can({ action: "connection_read", tenant: $row.tenant })) }
        ELSE { $manage OR fn::connect_can({ action: "connection_read", tenant: $row.tenant }) OR fn::connect_can({ action: "worker" }) };
    IF !$allowed { RETURN { error: fn::error_result("CONNECT_PERMISSION_DENIED", $p.language, {}) }; };
    RETURN { row: $row, language: $p.language };
} COMMENT "Interne : connexion désignée ({ connection }) lue avec les droits de l'appelant ; $need : read (lecture), owner (propriétaire ou connect.connection.manage), system (session système). { row, language } ou { error }";

-- ----------------------------------------------------------------------------
-- fn::connect_connection_create
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_connection_create($params: object) {
    LET $report = fn::validation_object_execute($params, {
        fields: {
            tenant: { pipeline: [{ rule: "record", options: { expected_table: "auth_organization" } }], required: true },
            connector: { pipeline: [{ rule: "snake_case_name", options: { min_length: 1, max_length: 64 } }], required: true },
            major: { pipeline: [{ rule: "integer", options: { min_value: 0, max_value: 9999 } }] },
            auth_mode: { pipeline: [{ rule: "enum", options: { allowed: ["none", "api_key_header", "api_key_query", "basic", "bearer", "oauth2_client_credentials", "oauth2_jwt_bearer", "github_app_installation", "composite_key", "body_key", "aws_sigv4", "session"], case_sensitive: true } }], required: true },
            label: { pipeline: [{ rule: "required_string", options: { min_length: 1, max_length: 120 } }], required: true },
            visibility: { pipeline: [{ rule: "enum", options: { allowed: ["private", "organization", "roles"], case_sensitive: true } }], default: "private" },
            roles: { pipeline: [{ rule: "array_of_strings", options: { allow_empty: true } }, { rule: "array_length", options: { max_length: 20 } }, { rule: "array_unique" }, { rule: "each", options: { pipeline: [{ rule: "snake_case_name", options: { min_length: 1, max_length: 64 } }] } }], default: [] },
            config: { pipeline: [{ rule: "is_object" }, { rule: "max_serialized_length", options: { max_length: 4096 } }], default: {} },
            app: { pipeline: [{ rule: "record", options: { expected_table: "connect_app" } }] },
            service_account: { pipeline: [{ rule: "is_object" }, { rule: "max_serialized_length", options: { max_length: 1024 } }] },
            subject: { pipeline: [{ rule: "email", options: { max_length: 254 } }] },
            scopes: { pipeline: [{ rule: "array_of_strings", options: { allow_empty: true } }, { rule: "array_length", options: { max_length: 100 } }, { rule: "array_unique" }, { rule: "each", options: { pipeline: [{ rule: "regex", options: { pattern: "^[\\x21\\x23-\\x5B\\x5D-\\x7E]{1,256}$" } }] } }] },
            app_installation: { pipeline: [{ rule: "is_object" }, { rule: "max_serialized_length", options: { max_length: 256 } }] },
            credential_parts: { pipeline: [{ rule: "array_of_strings", options: { allow_empty: false } }, { rule: "array_length", options: { max_length: 4 } }, { rule: "array_unique" }] },
            language: { pipeline: [{ rule: "language_code", options: { allow_alpha3: false } }], default: "fr" }
        },
        unknown_keys: "reject"
    }, 40);
    IF !$report.valid { RETURN fn::connect_invalid($params, $report.by_field); };
    LET $p = $report.value;
    IF $p.visibility = "roles" AND array::len($p.roles) = 0 { RETURN fn::connect_invalid($params, { roles: ["CORE_VALIDATION_REQUIRED"] }); };
    LET $settings = fn::connect_settings_effective({ tenant: $p.tenant });
    -- Connecteur HTTP générique et réglage admins : administrateurs d'organisation seulement
    LET $manage = fn::connect_can({ action: "connection_manage", tenant: $p.tenant });
    LET $may_create = $manage OR ($settings.connection_creation = "members" AND $p.connector != "http" AND fn::connect_can({ action: "connection_create", tenant: $p.tenant }));
    IF !$may_create { RETURN fn::error_result("CONNECT_PERMISSION_DENIED", $p.language, {}); };
    LET $definition = fn::connect_definition_current($p.connector, $p.major);
    IF $definition IS NONE { RETURN fn::connect_definition_missing($p.connector, $p.major, $p.language); };
    IF !fn::connect_enabled($settings, $p.connector) { RETURN fn::error_result("CONNECT_DEFINITION_DISABLED", $p.language, { connector: $p.connector }); };
    IF $p.auth_mode NOT IN $definition.data.auth.kind { RETURN fn::connect_invalid($params, { auth_mode: ["CONNECT_AUTH_MODE_UNSUPPORTED"] }); };
    -- Application : client_credentials seulement, de l'organisation ou de l'installation
    IF ($p.auth_mode = "oauth2_client_credentials") != ($p.app IS NOT NONE) { RETURN fn::connect_invalid($params, { app: ["CORE_VALIDATION_REQUIRED"] }); };
    LET $app = IF $p.app IS NONE { NONE } ELSE { (SELECT * FROM ONLY $p.app) };
    IF $p.app IS NOT NONE {
        IF $app == NONE OR $app.connector != $p.connector OR ($app.tenant IS NOT NONE AND $app.tenant != $p.tenant) { RETURN fn::error_result("CONNECT_APP_NOT_FOUND", $p.language, {}); };
        IF $app.state != "active" { RETURN fn::error_result("CONNECT_APP_DISABLED", $p.language, {}); };
        -- Application propre à une connexion (connecteur à adresse choisie) : une seule connexion
        IF $app.dedicated AND array::len(SELECT VALUE id FROM connect_connection WHERE app = $app.id AND state != "deleted" LIMIT 1) > 0 { RETURN fn::error_result("CONNECT_APP_IN_USE", $p.language, {}); };
    };
    LET $mode = array::find($definition.data.auth, |$a| $a.kind = $p.auth_mode);
    -- Compte de service : adresse et clé vérifiées par le Core, portées connues du connecteur ;
    -- délégation à l'échelle du domaine : administrateurs d'organisation seulement
    LET $service = fn::connect_service_account_check($p, $mode, $definition, $manage, $params);
    IF $service.error IS NOT NONE { RETURN $service.error; };
    -- Application GitHub et clé composée (PR A7) : identifiant et parties vérifiés par le Core
    LET $catalog = fn::connect_catalog_auth_check($p, $mode, $manage, $params);
    IF $catalog.error IS NOT NONE { RETURN $catalog.error; };
    -- Connecteur à adresse choisie : application propre exigée, adresses saisies permises
    IF $p.app IS NOT NONE {
        LET $entry = fn::connect_oauth_entry($definition, $mode, $app);
        IF $entry.code IS NOT NONE { RETURN fn::error_result($entry.code, $p.language, $entry.details); };
    };
    LET $key_header = fn::connect_key_header_check($mode, $p.config);
    IF !$key_header.valid { RETURN fn::connect_invalid($params, $key_header.by_field); };
    -- Étiquettes d'adresse (décision L42) : vérifiées par le Core, gardées à part
    LET $address = fn::connect_address_prepare($definition.data, $mode, $p.config, $app.settings, $p.language);
    IF $address.error IS NOT NONE { RETURN $address.error; };
    LET $caller = fn::connect_caller();
    LET $key = fn::connect_new_key();
    LET $row = (CREATE ONLY type::record("connect_connection", $key) CONTENT {
        tenant: $p.tenant,
        connector: $p.connector,
        major: $definition.major,
        auth_mode: $p.auth_mode,
        app: $p.app,
        -- Application propre : une seule connexion non supprimée (index unique, écritures simultanées)
        app_dedicated: $app.dedicated ?? false,
        owner: $caller.identity,
        visibility: $p.visibility,
        roles: $p.roles,
        label: $p.label,
        config: $address.config,
        address: $address.address,
        service_account: $service.service_account,
        app_installation: $catalog.app_installation,
        scopes: $service.scopes,
        secret_path: "connect/connections/" + $key + "/credentials",
        state: "pending",
        created_by: $caller.actor
    });
    IF $row == NONE { RETURN fn::error_result("CONNECT_WRITE_FORBIDDEN", $p.language, { table: "connect_connection" }); };
    RETURN fn::result_ok(fn::connect_connection_view($row));
} COMMENT "Crée une connexion par clé, Basic, Bearer, client_credentials, compte de service, installation d'application GitHub, clé composée, clé d'accès AWS, jeton de session ou sans authentification ({ tenant, connector, major (la plus haute en service si absent), auth_mode (moyen des données du connecteur), label, visibility (private, organization, roles), roles, config (non secrète ; les valeurs des étiquettes d'adresse config y sont saisies, vérifiées par les règles du connecteur et gardées à part dans address : CONNECT_ADDRESS_LABEL_INVALID ; nom de l'en-tête de la clé quand le moyen déclare header_config), app (client_credentials ; étiquettes app de ses réglages : CONNECT_TENANT_REQUIRED ; connecteur à adresse choisie : application propre de l'organisation, ne servant aucune autre connexion, CONNECT_APP_IN_USE, adresses saisies permises, CONNECT_DESTINATION_FORBIDDEN), service_account, subject et scopes (oauth2_jwt_bearer seulement : { client_email, key_id } lus par l'hôte dans la clé du compte de service, CONNECT_SERVICE_ACCOUNT_INVALID ; subject : utilisateur incarné, adresse ; scopes : portées demandées parmi celles du connecteur, CONNECT_SCOPE_UNKNOWN, ajoutées aux portées par défaut du moyen ; droit connect.connection.manage), app_installation (github_app_installation seulement : { app_id } lu par l'hôte avec la clé de l'application, identifiant numérique ou client Iv… ; l'installation est une étiquette d'adresse config ; droit connect.connection.manage), credential_parts (composite_key, session et moyen oauth2_client_credentials qui déclare des parties jointes à son jeton : noms des parties saisies, exactement celles du moyen, exigés ; refusés aux autres moyens ; valeurs gardées par l'hôte) }) dans l'état pending ; l'hôte écrit la valeur dans lyxal_secrets (secret_path) puis l'active après l'opération d'essai. Droit connect.connection.create (ou connect.connection.manage ; seul ce dernier pour le connecteur HTTP générique ou si le réglage connection_creation vaut admins)";

-- ----------------------------------------------------------------------------
-- fn::connect_key_header_check (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_key_header_check($mode: any, $config: any) -> object {
    IF $mode.header_config IS NONE OR !type::is_object($config) OR $config[$mode.header_config] IS NONE { RETURN { valid: true, by_field: {} }; };
    LET $report = fn::validation_object_execute($config, {
        fields: object::from_entries([[$mode.header_config, { pipeline: [{ rule: "regex", options: { pattern: "^[a-z0-9][a-z0-9-]{0,63}$" } }] }]]),
        unknown_keys: "keep"
    }, 10);
    RETURN { valid: $report.valid, by_field: object::from_entries(array::map(object::entries($report.by_field), |$e| ["config." + $e[0], $e[1]])) };
} COMMENT "Interne : nom de l'en-tête de la clé choisi par une connexion (champ de configuration déclaré par header_config du moyen $mode) : nom d'en-tête en minuscules (1 à 64 caractères, regex du Core) ; les en-têtes réservés sont refusés par Rust au moment de l'appel. { valid, by_field (config.<champ>) }";

-- ----------------------------------------------------------------------------
-- fn::connect_service_account_check (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_service_account_check($p: object, $mode: any, $definition: object, $manage: bool, $params: object) -> object {
    IF $p.auth_mode != "oauth2_jwt_bearer" {
        LET $extra = array::filter(["service_account", "subject", "scopes"], |$k| $p[$k] IS NOT NONE);
        IF array::len($extra) > 0 { RETURN { error: fn::connect_invalid($params, object::from_entries(array::map($extra, |$k| [$k, ["CORE_VALIDATION_NOT_ALLOWED"]]))) }; };
        RETURN { service_account: NONE, scopes: [] };
    };
    -- Une clé de compte de service peut incarner tout utilisateur du domaine qui l'a déléguée
    IF !$manage { RETURN { error: fn::error_result("CONNECT_PERMISSION_DENIED", $p.language, {}) }; };
    IF $p.service_account IS NONE { RETURN { error: fn::connect_invalid($params, { service_account: ["CORE_VALIDATION_REQUIRED"] }) }; };
    LET $report = fn::validation_object_execute($p.service_account, {
        fields: {
            client_email: { pipeline: [{ rule: "email", options: { max_length: 254 } }], required: true },
            key_id: { pipeline: [{ rule: "regex", options: { pattern: "^[A-Za-z0-9_-]{1,128}$" } }] }
        },
        unknown_keys: "reject"
    }, 10);
    IF !$report.valid { RETURN { error: fn::error_result("CONNECT_SERVICE_ACCOUNT_INVALID", $p.language, { fields: $report.by_field }) }; };
    LET $requested = $p.scopes ?? [];
    LET $unknown = array::complement($requested, array::union(array::union($mode.default_scopes ?? [], $mode.offered_scopes ?? []), $definition.scopes ?? []));
    IF array::len($unknown) > 0 { RETURN { error: fn::connect_invalid($params, { scopes: ["CONNECT_SCOPE_UNKNOWN"] }) }; };
    RETURN {
        service_account: { client_email: $report.value.client_email, key_id: $report.value.key_id, subject: $p.subject },
        scopes: array::union($mode.default_scopes ?? [], $requested)
    };
} COMMENT "Interne : compte de service d'une nouvelle connexion ($p : paramètres validés de fn::connect_connection_create ; $mode : moyen des données ; $manage : droit connect.connection.manage). Moyen oauth2_jwt_bearer : droit connect.connection.manage exigé, service_account ({ client_email : adresse, key_id : identifiant de la clé }, lus par l'hôte dans la clé) vérifié par le moteur du Core (CONNECT_SERVICE_ACCOUNT_INVALID), portées demandées parmi les portées par défaut et offertes (offered_scopes) du moyen et celles des opérations du connecteur (CONNECT_SCOPE_UNKNOWN), puis réunies aux portées par défaut ; autre moyen : service_account, subject et scopes refusés. { service_account, scopes } ou { error }";

-- ----------------------------------------------------------------------------
-- fn::connect_catalog_auth_check (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_catalog_auth_check($p: object, $mode: any, $manage: bool, $params: object) -> object {
    -- Parties saisies : clé composée, champs du corps, jeton de session, et tout moyen à jeton qui déclare des
    -- parties jointes à son jeton (décision L49 : oauth2_client_credentials). Compte de service
    -- (lot F6) : facultatives, l'en-tête joint ne servant qu'à certains hôtes du connecteur ;
    -- clé composée : une partie que nomment les seuls en-têtes réservés à certains hôtes (jeton
    -- d'un environnement de test) est facultative aussi
    LET $declared = $mode.parts ?? [];
    LET $general = array::filter($mode.headers ?? [], |$h| $h.hosts IS NONE).template;
    LET $needed = IF $p.auth_mode = "composite_key" { array::filter($declared, |$part| array::any($general, |$template| string::contains($template, "{" + $part + "}"))) } ELSE { $declared };
    LET $accepts_parts = $p.auth_mode IN ["composite_key", "body_key", "session"] OR array::len($declared) > 0;
    LET $with_parts = $accepts_parts AND ($p.auth_mode != "oauth2_jwt_bearer" OR $p.credential_parts IS NOT NONE);
    LET $extra = array::filter([
        IF $p.app_installation IS NOT NONE AND $p.auth_mode != "github_app_installation" { "app_installation" } ELSE { NONE },
        IF $p.credential_parts IS NOT NONE AND !$accepts_parts { "credential_parts" } ELSE { NONE }
    ], |$k| $k IS NOT NONE);
    IF array::len($extra) > 0 { RETURN { error: fn::connect_invalid($params, object::from_entries(array::map($extra, |$k| [$k, ["CORE_VALIDATION_NOT_ALLOWED"]]))) }; };
    IF $with_parts {
        LET $report = fn::validation_object_execute({ credential_parts: $p.credential_parts }, {
            fields: {
                credential_parts: { pipeline: [{ rule: "array_length", options: { min_length: array::len($needed), max_length: array::len($declared) } }, { rule: "each", options: { pipeline: [{ rule: "enum", options: { allowed: $declared, case_sensitive: true } }] } }], required: true }
            },
            unknown_keys: "reject"
        }, 10);
        IF !$report.valid { RETURN { error: fn::connect_invalid($params, $report.by_field) }; };
        IF array::len(array::complement($needed, $report.value.credential_parts)) > 0 { RETURN { error: fn::connect_invalid($params, { credential_parts: ["CORE_VALIDATION_REQUIRED"] }) }; };
        RETURN { app_installation: NONE };
    };
    IF $p.auth_mode != "github_app_installation" { RETURN { app_installation: NONE }; };
    -- La clé d'une application signe pour toutes ses installations : administrateurs seulement
    IF !$manage { RETURN { error: fn::error_result("CONNECT_PERMISSION_DENIED", $p.language, {}) }; };
    IF $p.app_installation IS NONE { RETURN { error: fn::connect_invalid($params, { app_installation: ["CORE_VALIDATION_REQUIRED"] }) }; };
    LET $report = fn::validation_object_execute($p.app_installation, {
        fields: {
            app_id: { pipeline: [{ rule: "regex", options: { pattern: "^(?:[1-9][0-9]{0,19}|Iv[0-9A-Za-z.]{1,64})$" } }], required: true }
        },
        unknown_keys: "reject"
    }, 10);
    IF !$report.valid { RETURN { error: fn::error_result("CONNECT_APP_KEY_INVALID", $p.language, { fields: $report.by_field }) }; };
    RETURN { app_installation: { app_id: $report.value.app_id } };
} COMMENT "Interne : authentifications du catalogue d'une nouvelle connexion ($p : paramètres validés de fn::connect_connection_create ; $mode : moyen des données ; $manage : droit connect.connection.manage). github_app_installation : droit connect.connection.manage exigé, app_installation ({ app_id } : numéro de l'application ou identifiant client Iv…, regex du Core ; CONNECT_APP_KEY_INVALID) ; composite_key, body_key, session et tout moyen qui déclare des parties jointes à son jeton (parts d'un moyen oauth2_client_credentials, décision L49 ; facultatives d'un compte de service oauth2_jwt_bearer, lot F6 : toutes ou aucune) : credential_parts exactement les parties déclarées par le moyen, sauf celles d'une clé composée que nomment les seuls en-têtes réservés à certains hôtes, facultatives (Core : longueur, liste fermée ; doublons refusés par array_unique) ; autre moyen : app_installation et credential_parts refusés. { app_installation } ou { error }";

-- ----------------------------------------------------------------------------
-- fn::connect_connection_activate
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_connection_activate($params: object) {
    LET $report = fn::validation_object_execute($params, {
        fields: {
            connection: { pipeline: [{ rule: "record", options: { expected_table: "connect_connection" } }], required: true },
            account_id: { pipeline: [{ rule: "optional_string", options: { min_length: 1, max_length: 256 } }] },
            account_label: { pipeline: [{ rule: "optional_string", options: { min_length: 1, max_length: 256 } }] },
            language: { pipeline: [{ rule: "language_code", options: { allow_alpha3: false } }], default: "fr" }
        },
        unknown_keys: "reject"
    }, 20);
    IF !$report.valid { RETURN fn::connect_invalid($params, $report.by_field); };
    LET $p = $report.value;
    LET $loaded = fn::connect_connection_load({ connection: <string> $p.connection, language: $p.language }, "system");
    IF $loaded.error IS NOT NONE { RETURN $loaded.error; };
    LET $row = $loaded.row;
    IF $row.state NOT IN ["pending", "error", "reauth_required"] { RETURN fn::error_result("CONNECT_CONNECTION_STATE_INVALID", $p.language, { state: $row.state }); };
    LET $account_key = IF $p.account_id IS NONE { NONE } ELSE { fn::connect_account_key($row.tenant, $row.connector, $p.account_id, $row.address) };
    IF $account_key IS NOT NONE AND array::len(SELECT VALUE id FROM connect_connection WHERE account_key = $account_key AND id != $row.id) > 0 {
        RETURN fn::error_result("CONNECT_CONNECTION_EXISTS", $p.language, {});
    };
    LET $updated = (UPDATE ONLY $row.id SET
        state = "active",
        account_id = $p.account_id ?? account_id,
        account_label = $p.account_label ?? account_label,
        account_key = $account_key ?? account_key,
        last_error_code = NONE,
        refresh_attempts = 0,
        refresh_failing_since = NONE,
        refresh_exhausted = false
        RETURN AFTER);
    IF $updated == NONE { RETURN fn::error_result("CONNECT_WRITE_FORBIDDEN", $p.language, { table: "connect_connection" }); };
    RETURN fn::result_ok(fn::connect_connection_view($updated));
} COMMENT "Session système, après une opération d'essai réussie : active une connexion pending, error ou reauth_required ({ connection, account_id, account_label (compte extérieur, jamais dans un événement) }) ; un compte extérieur déjà relié, à la même adresse, à une autre connexion de l'organisation : CONNECT_CONNECTION_EXISTS";

-- ----------------------------------------------------------------------------
-- fn::connect_connection_get
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_connection_get($params: object) {
    LET $loaded = fn::connect_connection_load($params, "read");
    IF $loaded.error IS NOT NONE { RETURN $loaded.error; };
    RETURN fn::result_ok(fn::connect_connection_view($loaded.row));
} COMMENT "Connexion ({ connection }) visible de l'appelant, sans secret. Droit connect.connection.read (connexion visible) ou connect.connection.manage";

-- ----------------------------------------------------------------------------
-- fn::connect_connection_list
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_connection_list($params: object) {
    LET $report = fn::validation_object_execute($params, {
        fields: {
            tenant: { pipeline: [{ rule: "record", options: { expected_table: "auth_organization" } }], required: true },
            connector: { pipeline: [{ rule: "snake_case_name", options: { min_length: 1, max_length: 64 } }] },
            state: { pipeline: [{ rule: "enum", options: { allowed: ["pending", "active", "reauth_required", "error", "revoked", "deleted"], case_sensitive: true } }] },
            limit: { pipeline: [{ rule: "integer", options: { min_value: 1, max_value: 500 } }], default: 100 },
            start: { pipeline: [{ rule: "integer", options: { min_value: 0 } }], default: 0 },
            language: { pipeline: [{ rule: "language_code", options: { allow_alpha3: false } }], default: "fr" }
        },
        unknown_keys: "reject"
    }, 20);
    IF !$report.valid { RETURN fn::connect_invalid($params, $report.by_field); };
    LET $p = $report.value;
    IF !fn::connect_can({ action: "connection_read", tenant: $p.tenant }) AND !fn::connect_can({ action: "connection_manage", tenant: $p.tenant }) {
        RETURN fn::error_result("CONNECT_PERMISSION_DENIED", $p.language, {});
    };
    -- Visibilité appliquée par les permissions de la table ; supprimées montrées sur demande seulement
    LET $rows = (SELECT * FROM connect_connection
        WHERE tenant = $p.tenant
            AND ($p.connector IS NONE OR connector = $p.connector)
            AND (($p.state IS NONE AND state != "deleted") OR state = $p.state)
        ORDER BY created_at DESC, id DESC);
    RETURN fn::result_ok({ items: array::map(array::slice($rows, $p.start, $p.start + $p.limit), |$r| fn::connect_connection_view($r)), total: array::len($rows) });
} COMMENT "Connexions visibles d'une organisation ({ tenant, connector, state (sans état : toutes sauf deleted), limit, start }), les plus récentes d'abord : { items, total }. Droit connect.connection.read (connexions visibles) ou connect.connection.manage (toutes)";

-- ----------------------------------------------------------------------------
-- fn::connect_connection_update
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_connection_update($params: object) {
    LET $report = fn::validation_object_execute($params, {
        fields: {
            connection: { pipeline: [{ rule: "record", options: { expected_table: "connect_connection" } }], required: true },
            label: { pipeline: [{ rule: "required_string", options: { min_length: 1, max_length: 120 } }] },
            visibility: { pipeline: [{ rule: "enum", options: { allowed: ["private", "organization", "roles"], case_sensitive: true } }] },
            roles: { pipeline: [{ rule: "array_of_strings", options: { allow_empty: true } }, { rule: "array_length", options: { max_length: 20 } }, { rule: "array_unique" }, { rule: "each", options: { pipeline: [{ rule: "snake_case_name", options: { min_length: 1, max_length: 64 } }] } }] },
            config: { pipeline: [{ rule: "is_object" }, { rule: "max_serialized_length", options: { max_length: 4096 } }] },
            language: { pipeline: [{ rule: "language_code", options: { allow_alpha3: false } }], default: "fr" }
        },
        unknown_keys: "reject"
    }, 20);
    IF !$report.valid { RETURN fn::connect_invalid($params, $report.by_field); };
    LET $p = $report.value;
    LET $loaded = fn::connect_connection_load({ connection: <string> $p.connection, language: $p.language }, "owner");
    IF $loaded.error IS NOT NONE { RETURN $loaded.error; };
    LET $row = $loaded.row;
    IF $row.state = "deleted" { RETURN fn::error_result("CONNECT_CONNECTION_STATE_INVALID", $p.language, { state: $row.state }); };
    IF ($p.visibility ?? $row.visibility) = "roles" AND array::len($p.roles ?? $row.roles) = 0 { RETURN fn::connect_invalid($params, { roles: ["CORE_VALIDATION_REQUIRED"] }); };
    IF $p.config IS NOT NONE {
        LET $definition = fn::connect_definition_current($row.connector, $row.major);
        LET $key_header = fn::connect_key_header_check(array::find($definition.data.auth ?? [], |$a| $a.kind = $row.auth_mode), $p.config);
        IF !$key_header.valid { RETURN fn::connect_invalid($params, $key_header.by_field); };
        -- Étiquettes d'adresse : fixées à la création (une autre valeur enverrait les identifiants ailleurs)
        LET $fixed = array::filter(object::keys($p.config), |$k| $k IN object::keys($definition.data.address_labels ?? {}));
        IF array::len($fixed) > 0 {
            RETURN fn::error_result("CONNECT_ADDRESS_LABEL_INVALID", $p.language, { fields: object::from_entries(array::map($fixed, |$k| [$k, ["CORE_VALIDATION_NOT_ALLOWED"]])) });
        };
    };
    LET $updated = (UPDATE ONLY $row.id SET
        label = $p.label ?? label,
        visibility = $p.visibility ?? visibility,
        roles = $p.roles ?? roles,
        config = $p.config ?? config
        RETURN AFTER);
    IF $updated == NONE { RETURN fn::error_result("CONNECT_WRITE_FORBIDDEN", $p.language, { table: "connect_connection" }); };
    RETURN fn::result_ok(fn::connect_connection_view($updated));
} COMMENT "Modifie une connexion ({ connection, label, visibility, roles, config }) ; un champ absent est conservé ; les étiquettes d'adresse sont fixées à la création (CONNECT_ADDRESS_LABEL_INVALID) ; un partage (visibilité, rôles) est journalisé. Propriétaire ou connect.connection.manage";

-- ----------------------------------------------------------------------------
-- fn::connect_connection_revoke
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_connection_revoke($params: object) {
    LET $loaded = fn::connect_connection_load($params, "owner");
    IF $loaded.error IS NOT NONE { RETURN $loaded.error; };
    LET $row = $loaded.row;
    IF $row.state IN ["revoked", "deleted"] { RETURN fn::error_result("CONNECT_CONNECTION_STATE_INVALID", $loaded.language, { state: $row.state }); };
    LET $updated = (UPDATE ONLY $row.id SET state = "revoked", revoked_at = time::now(), claim_until = NONE, claim_node = NONE RETURN AFTER);
    IF $updated == NONE { RETURN fn::error_result("CONNECT_WRITE_FORBIDDEN", $loaded.language, { table: "connect_connection" }); };
    RETURN fn::result_ok(fn::connect_connection_view($updated));
} COMMENT "Révoque une connexion ({ connection }) : état revoked, plus utilisable ; l'hôte révoque au mieux chez le fournisseur (point de révocation des données du connecteur). Propriétaire ou connect.connection.manage";

-- ----------------------------------------------------------------------------
-- fn::connect_connection_delete
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_connection_delete($params: object) {
    LET $loaded = fn::connect_connection_load($params, "owner");
    IF $loaded.error IS NOT NONE { RETURN $loaded.error; };
    LET $row = $loaded.row;
    -- Suppression rejouable tant que le secret n'est pas détruit (nettoyage restant de l'hôte)
    IF $row.state = "deleted" AND $row.secret_destroyed_at IS NONE { RETURN fn::result_ok(fn::connect_connection_view($row)); };
    IF $row.state = "deleted" { RETURN fn::error_result("CONNECT_CONNECTION_STATE_INVALID", $loaded.language, { state: $row.state }); };
    LET $updated = (UPDATE ONLY $row.id SET state = "deleted", deleted_at = time::now(), account_key = NONE, claim_until = NONE, claim_node = NONE RETURN AFTER);
    IF $updated == NONE { RETURN fn::error_result("CONNECT_WRITE_FORBIDDEN", $loaded.language, { table: "connect_connection" }); };
    -- Points d'arrivée et abonnements d'interrogation de la connexion retirés avec elle (sans
    -- connect.webhook.manage, la table les laisse : fn::connect_connection_secret_cleanup les
    -- retire par la session système)
    UPDATE connect_webhook SET state = "deleted" WHERE connection = $row.id AND state != "deleted";
    DELETE connect_poll_state WHERE connection = $row.id;
    RETURN fn::result_ok(fn::connect_connection_view($updated));
} COMMENT "Supprime une connexion ({ connection }) : état deleted, compte extérieur libéré, points d'arrivée retirés, abonnements d'interrogation supprimés ; l'hôte supprime au mieux les abonnements de ses points d'arrivée chez le fournisseur (décision du CTO), puis révoque au mieux le jeton chez le fournisseur, puis détruit les secrets (fn::connect_connection_secret_destroy). Rejouable sur une connexion déjà supprimée dont le secret n'est pas détruit (rend la connexion telle quelle) ; secret détruit : CONNECT_CONNECTION_STATE_INVALID. Propriétaire ou connect.connection.manage";

-- ----------------------------------------------------------------------------
-- fn::connect_connection_secret_cleanup (interne)
-- ----------------------------------------------------------------------------
-- Session système seulement : sous un autre appelant, la fiche du secret peut être invisible et
-- passerait pour absente (destruction notée à tort).

DEFINE FUNCTION OVERWRITE fn::connect_connection_secret_cleanup($row: object) -> object {
    IF $row.secret_destroyed_at IS NOT NONE { RETURN { done: true, held: false, code: NONE, row: $row }; };
    IF $row.state != "deleted" { RETURN { done: false, held: false, code: "CONNECT_CONNECTION_STATE_INVALID", row: $row }; };
    IF !fn::connect_caller().system { RETURN { done: false, held: false, code: "CONNECT_PERMISSION_DENIED", row: $row }; };
    -- Suppressions chez le fournisseur à reprendre (plan §5.5) : jeton gardé jusqu'à leur fin,
    -- 7 jours au plus ; au-delà, les reprises restantes sont abandonnées puis tout est détruit
    LET $hold = fn::connect_connection_hold_set($row);
    IF $hold.held OR $hold.code IS NOT NONE { RETURN { done: false, held: $hold.held, code: $hold.code ?? "CONNECT_CONNECTION_STATE_INVALID", row: $hold.row }; };
    LET $leftover = (SELECT * FROM connect_remote_cleanup WHERE connection = $row.id AND state = "pending");
    LET $abandoned = array::map($leftover, |$c| fn::connect_remote_cleanup_abandon($c, $c.last_code, NONE));
    -- Points d'arrivée de la connexion : retirés avec elle, secrets de signature détruits d'abord ;
    -- abonnements d'interrogation supprimés
    UPDATE connect_webhook SET state = "deleted" WHERE connection = $row.id AND state = "active";
    DELETE connect_poll_state WHERE connection = $row.id;
    LET $hooks = (SELECT * FROM connect_webhook WHERE connection = $row.id AND secret_destroyed_at IS NONE);
    LET $left = array::filter(array::map($hooks, |$h| fn::connect_webhook_secret_cleanup($h)), |$c| !$c.done);
    IF array::len($left) > 0 { RETURN { done: false, held: false, code: $left[0].code, row: $row }; };
    -- Contrats publics de lyxal_secrets ; fiche absente : rien à détruire
    LET $fiche = fn::secrets_secret_get({ tenant: <string> $row.tenant, path: $row.secret_path });
    IF !$fiche.ok AND $fiche.error.code != "SECRETS_SECRET_NOT_FOUND" { RETURN { done: false, held: false, code: $fiche.error.code, row: $row }; };
    -- Destruction immédiate (décision du CTO) : managed_token (jetons OAuth) et secret
    -- ordinaire (clé d'API, mot de passe) purgés aussitôt, sans protection contre la purge
    LET $destroyed = IF !$fiche.ok { { ok: true } }
        ELSE IF $fiche.data.kind = "managed_token" { fn::secrets_managed_token_delete({ secret: <string> $fiche.data.id, consumer: "lyxal_connect" }) }
        ELSE { fn::secrets_consumer_secret_destroy({ secret: <string> $fiche.data.id, consumer: "lyxal_connect" }) };
    IF !$destroyed.ok { RETURN { done: false, held: false, code: $destroyed.error.code, row: $row }; };
    -- Application propre à la connexion (connecteur à adresse choisie) : supprimée avec elle,
    -- secret client détruit
    LET $app = IF $row.app IS NONE { NONE } ELSE { (SELECT * FROM ONLY $row.app) };
    LET $app_cleanup = IF $app == NONE OR !$app.dedicated { { done: true, code: NONE } } ELSE { fn::connect_app_cleanup($app) };
    IF !$app_cleanup.done { RETURN { done: false, held: false, code: $app_cleanup.code, row: $row }; };
    LET $marked = (UPDATE ONLY $row.id SET secret_destroyed_at = time::now(), cleanup_until = NONE RETURN AFTER);
    IF $marked == NONE { RETURN { done: false, held: false, code: "CONNECT_WRITE_FORBIDDEN", row: $row }; };
    RETURN { done: true, held: false, code: NONE, row: $marked };
} COMMENT "Interne : détruit aussitôt les secrets d'une connexion supprimée ($row) par les contrats publics de lyxal_secrets (décision du CTO), sauf si des suppressions chez le fournisseur restent à reprendre (connect_remote_cleanup, plan §5.5) : jeton gardé (fn::connect_connection_hold_set, cleanup_until : suppression + 7 jours), rien de détruit, held vrai ; garde échue : reprises restantes abandonnées. Sinon supprime ses abonnements d'interrogation, puis détruit d'abord les secrets de signature de ses points d'arrivée (retirés avec elle), puis son propre secret (managed_token et secret ordinaire purgés sans protection contre la purge ; fiche absente : rien à faire), puis son application propre (connecteur à adresse choisie : secret client détruit, ligne supprimée), puis note secret_destroyed_at ; déjà détruit : rien. Session système seulement. { done, held (jeton gardé pour les reprises), code (refus, code de lyxal_secrets ou CONNECT_*), row }";

-- ----------------------------------------------------------------------------
-- fn::connect_connection_secret_destroy
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_connection_secret_destroy($params: object) {
    LET $loaded = fn::connect_connection_load($params, "system");
    IF $loaded.error IS NOT NONE { RETURN $loaded.error; };
    IF $loaded.row.state != "deleted" { RETURN fn::error_result("CONNECT_CONNECTION_STATE_INVALID", $loaded.language, { state: $loaded.row.state }); };
    LET $cleanup = fn::connect_connection_secret_cleanup($loaded.row);
    IF $cleanup.code = "CONNECT_WRITE_FORBIDDEN" { RETURN fn::error_result("CONNECT_WRITE_FORBIDDEN", $loaded.language, { table: "connect_connection" }); };
    -- Jeton gardé pour les reprises de suppression chez le fournisseur : rien de détruit
    IF $cleanup.held { RETURN fn::result_ok(fn::connect_connection_view($cleanup.row)); };
    IF !$cleanup.done { RETURN fn::error_result("CONNECT_SECRET_UNAVAILABLE", $loaded.language, { cause: $cleanup.code }); };
    RETURN fn::result_ok(fn::connect_connection_view($cleanup.row));
} COMMENT "Session système : détruit aussitôt les secrets d'une connexion supprimée ({ connection }) après la révocation au mieux chez le fournisseur (jeton gardé tant que des suppressions chez le fournisseur restent à reprendre, 7 jours au plus : rien de détruit, connexion rendue avec cleanup_until) : secrets de signature de ses points d'arrivée, puis le sien, managed_token (point 5) ou secret ordinaire (décision du CTO), sans protection contre la purge ; fiche absente : rien à faire ; puis secret_destroyed_at noté. Rejouable (déjà détruit : connexion rendue telle quelle). Refus du coffre-fort : CONNECT_SECRET_UNAVAILABLE (details.cause), connexion laissée à nettoyer : la tâche connect.purge reprend. Connexion non supprimée : CONNECT_CONNECTION_STATE_INVALID";

-- ----------------------------------------------------------------------------
-- fn::connect_connection_test_record
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_connection_test_record($params: object) {
    LET $report = fn::validation_object_execute($params, {
        fields: {
            connection: { pipeline: [{ rule: "record", options: { expected_table: "connect_connection" } }], required: true },
            ok: { pipeline: [{ rule: "boolean" }], required: true },
            code: { pipeline: [{ rule: "optional_string", options: { min_length: 1, max_length: 128 } }] },
            language: { pipeline: [{ rule: "language_code", options: { allow_alpha3: false } }], default: "fr" }
        },
        unknown_keys: "reject"
    }, 20);
    IF !$report.valid { RETURN fn::connect_invalid($params, $report.by_field); };
    LET $p = $report.value;
    LET $loaded = fn::connect_connection_load({ connection: <string> $p.connection, language: $p.language }, "system");
    IF $loaded.error IS NOT NONE { RETURN $loaded.error; };
    IF $loaded.row.state = "deleted" { RETURN fn::error_result("CONNECT_CONNECTION_STATE_INVALID", $p.language, { state: "deleted" }); };
    LET $updated = (UPDATE ONLY $loaded.row.id SET
        last_test_at = time::now(),
        last_test_ok = $p.ok,
        last_error_code = IF $p.ok { NONE } ELSE { $p.code ?? "CONNECT_REMOTE_REJECTED" }
        RETURN AFTER);
    IF $updated == NONE { RETURN fn::error_result("CONNECT_WRITE_FORBIDDEN", $p.language, { table: "connect_connection" }); };
    RETURN fn::result_ok(fn::connect_connection_view($updated));
} COMMENT "Session système : note le résultat d'une opération d'essai ({ connection, ok, code (code d'erreur, sans détail sensible) }) ; l'activation reste à fn::connect_connection_activate";

-- ----------------------------------------------------------------------------
-- fn::connect_actor_can (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_actor_can($identity: record<auth_identity>, $tenant: record<auth_organization>, $permissions: array<string>) -> bool {
    LET $rights = fn::auth_identity_permissions({ identity: <string> $identity, organization: <string> $tenant });
    RETURN $rights.ok AND array::len(array::intersect($rights.data.permissions, $permissions)) > 0;
} COMMENT "Interne (session système) : vrai si l'identité détient, dans l'organisation (adhésion active), l'une des permissions (contrat public fn::auth_identity_permissions)";

-- ----------------------------------------------------------------------------
-- fn::connect_connection_usable_list
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_connection_usable_list($params: object) {
    LET $report = fn::validation_object_execute($params, {
        fields: {
            tenant: { pipeline: [{ rule: "record", options: { expected_table: "auth_organization" } }], required: true },
            connector: { pipeline: [{ rule: "snake_case_name", options: { min_length: 1, max_length: 64 } }] },
            major: { pipeline: [{ rule: "integer", options: { min_value: 0, max_value: 9999 } }] },
            actor: { pipeline: [{ rule: "record", options: { expected_table: "auth_identity" } }] },
            language: { pipeline: [{ rule: "language_code", options: { allow_alpha3: false } }], default: "fr" }
        },
        unknown_keys: "reject"
    }, 20);
    IF !$report.valid { RETURN fn::connect_invalid($params, $report.by_field); };
    LET $p = $report.value;
    LET $caller = fn::connect_caller();
    -- Session système : au nom d'un acteur désigné ; sinon l'appelant lui-même
    IF $caller.system AND $p.actor IS NONE { RETURN fn::connect_invalid($params, { actor: ["CORE_VALIDATION_REQUIRED"] }); };
    IF !$caller.system AND $p.actor IS NOT NONE AND $p.actor != $caller.identity { RETURN fn::error_result("CONNECT_PERMISSION_DENIED", $p.language, {}); };
    LET $actor = $p.actor ?? $caller.identity;
    LET $manage = IF $caller.system { fn::connect_actor_can($actor, $p.tenant, ["connect.connection.manage"]) } ELSE { fn::connect_can({ action: "connection_manage", tenant: $p.tenant }) };
    LET $use = $manage OR (IF $caller.system { fn::connect_actor_can($actor, $p.tenant, ["connect.connection.use"]) } ELSE { fn::connect_can({ action: "connection_use", tenant: $p.tenant }) });
    IF !$use { RETURN fn::error_result("CONNECT_PERMISSION_DENIED", $p.language, {}); };
    LET $settings = fn::connect_settings_effective({ tenant: $p.tenant });
    LET $rows = (SELECT * FROM connect_connection
        WHERE tenant = $p.tenant AND state = "active"
            AND ($p.connector IS NONE OR connector = $p.connector)
            AND ($p.major IS NONE OR major = $p.major)
        ORDER BY label ASC, id ASC);
    LET $usable = array::filter($rows, |$r| fn::connect_enabled($settings, $r.connector)
        AND ($manage OR fn::connect_visible({ owner: $r.owner, visibility: $r.visibility, roles: $r.roles, tenant: $r.tenant, identity: $actor })));
    RETURN fn::result_ok({ items: array::map($usable, |$r| fn::connect_connection_view($r)) });
} COMMENT "Connexions actives qu'un acteur peut utiliser ({ tenant, connector, major, actor (session système : obligatoire ; sinon l'appelant) }), par libellé : connecteur permis, connect.connection.use et connexion visible de l'acteur (toutes avec connect.connection.manage). { items }";

-- ----------------------------------------------------------------------------
-- fn::connect_connection_write_allowed (interne, garde de la table)
-- ----------------------------------------------------------------------------
-- Hors session système et connect.worker, une écriture directe ne touche que les champs que les
-- fonctions publiques de l'appelant écrivent : création pending sans champ du runtime ;
-- libellé, visibilité, rôles et configuration ; révocation et suppression (état, horodatage,
-- réservation libérée, compte libéré) ; application retirée d'une connexion supprimée
-- (référence de connect_connection.app). État, portées, compte extérieur, renouvellement, réservation,
-- essais et dernier usage restent aux fonctions de la session système et du worker.

DEFINE FUNCTION OVERWRITE fn::connect_connection_write_allowed($old_row: option<object>, $new_row: object) -> bool {
    LET $caller = fn::connect_caller();
    IF $old_row IS NONE {
        -- Compte de service : portées demandées à la création, sinon aucune portée
        LET $service = $new_row.auth_mode = "oauth2_jwt_bearer";
        LET $fresh = {
            account_id: NONE, account_label: NONE, account_key: NONE, state: "pending",
            token_expires_at: NONE, last_refresh_success: NONE, last_refresh_failure: NONE, refresh_failing_since: NONE,
            refresh_attempts: 0, refresh_exhausted: false, last_error_code: NONE,
            claim_node: NONE, claim_until: NONE, claim_generation: 0,
            last_test_at: NONE, last_test_ok: NONE, last_used_at: NONE, revoked_at: NONE, deleted_at: NONE, cleanup_until: NONE, secret_destroyed_at: NONE
        };
        RETURN array::all(object::keys($fresh), |$k| $new_row[$k] == $fresh[$k])
            AND (IF $service { array::len($new_row.scopes) <= 120 } ELSE { array::len($new_row.scopes) = 0 })
            -- Compte de service : présent pour ce seul moyen, adresses vérifiées par le Core
            AND (IF $service {
                $new_row.service_account IS NOT NONE
                    AND fn::validation_email($new_row.service_account.client_email, 254).valid
                    AND ($new_row.service_account.subject IS NONE OR fn::validation_email($new_row.service_account.subject, 254).valid)
            } ELSE { $new_row.service_account IS NONE })
            -- Application GitHub : présente pour ce seul moyen, identifiant vérifié par le Core
            AND (IF $new_row.auth_mode = "github_app_installation" {
                $new_row.app_installation IS NOT NONE
                    AND fn::validation_regex($new_row.app_installation.app_id, "^(?:[1-9][0-9]{0,19}|Iv[0-9A-Za-z.]{1,64})$").valid
            } ELSE { $new_row.app_installation IS NONE })
            AND $new_row.owner == $caller.identity
            AND $new_row.created_by = $caller.actor
            AND $new_row.secret_path = "connect/connections/" + <string> record::id($new_row.id) + "/credentials"
            -- Application propre déclarée comme telle : la connexion la réserve (index unique)
            AND ($new_row.app_dedicated ?? false) == ($new_row.app IS NOT NONE AND ((SELECT VALUE dedicated FROM ONLY $new_row.app) ?? false))
            -- Étiquettes d'adresse : textes bornés ; leur forme et l'hôte obtenu sont contrôlés par Rust
            AND array::len(object::keys($new_row.address ?? {})) <= 16
            AND array::all(object::values($new_row.address ?? {}), |$v| type::is_string($v) AND string::len($v) <= 255);
    };
    LET $released = $new_row.claim_node IS NONE AND $new_row.claim_until IS NONE;
    LET $lifecycle = IF $new_row.state = "revoked" AND $old_row.state NOT IN ["revoked", "deleted"] AND $released AND $new_row.revoked_at IS NOT NONE {
        ["state", "revoked_at", "claim_node", "claim_until"]
    } ELSE IF $new_row.state = "deleted" AND $old_row.state != "deleted" AND $released AND $new_row.deleted_at IS NOT NONE AND $new_row.account_key IS NONE {
        ["state", "deleted_at", "account_key", "dedicated_app", "claim_node", "claim_until"]
    } ELSE { [] };
    LET $unset_app = IF $old_row.state = "deleted" AND $new_row.app IS NONE { ["app"] } ELSE { [] };
    LET $allowed = array::concat(["label", "visibility", "roles", "config"], $lifecycle, $unset_app);
    RETURN array::len(array::complement(fn::connect_changed_fields($old_row, $new_row), $allowed)) = 0;
} COMMENT "Interne (garde de connect_connection, hors session système et connect.worker) : vrai si l'écriture directe ($old_row NONE : création) ne touche que les champs des fonctions publiques de l'appelant : création pending sans champ du runtime (portées : celles d'un compte de service seulement ; compte de service présent pour ce seul moyen, adresses vérifiées par le Core ; application GitHub présente pour ce seul moyen, identifiant vérifié par le Core), propriétaire et auteur = appelant, chemin du secret de la connexion elle-même, app_dedicated conforme à l'application ; libellé, visibilité, rôles, configuration ; révocation ; suppression ; application retirée d'une connexion supprimée";
