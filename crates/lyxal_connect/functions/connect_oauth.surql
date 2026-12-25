-- ============================================================================
-- FONCTIONS : parcours d'autorisation OAuth
-- MODULE    : lyxal_connect
-- ============================================================================
-- L'hôte tire state, vérificateur PKCE et témoin de navigateur (OsRng) et ne remet ici que les
-- empreintes SHA-256 du state et du témoin, et le vérificateur (rangé illisible, 10 min).
-- fn::connect_oauth_begin (session de l'utilisateur) → retour du fournisseur →
-- fn::connect_oauth_consume (session système, usage unique) → échange du code par l'hôte →
-- fn::connect_oauth_complete ou fn::connect_oauth_fail (session système).

-- ----------------------------------------------------------------------------
-- fn::connect_oauth_begin
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_oauth_begin($params: object) {
    LET $hash = { pipeline: [{ rule: "hexadecimal", options: { min_length: 64, max_length: 64, allow_prefix: false } }], required: true };
    LET $report = fn::validation_object_execute($params, {
        fields: {
            tenant: { pipeline: [{ rule: "record", options: { expected_table: "auth_organization" } }], required: true },
            connector: { pipeline: [{ rule: "snake_case_name", options: { min_length: 1, max_length: 64 } }], required: true },
            major: { pipeline: [{ rule: "integer", options: { min_value: 0, max_value: 9999 } }] },
            state_hash: $hash,
            browser_hash: $hash,
            code_verifier: { pipeline: [{ rule: "regex", options: { pattern: "^[A-Za-z0-9._~-]{43,128}$" } }] },
            scopes: { pipeline: [{ rule: "array_of_strings", options: { allow_empty: true } }, { rule: "array_length", options: { max_length: 100 } }, { rule: "array_unique" }, { rule: "each", options: { pipeline: [{ rule: "regex", options: { pattern: "^[\\x21\\x23-\\x5B\\x5D-\\x7E]{1,256}$" } }] } }], default: [] },
            return_to: { pipeline: [{ rule: "required_string", options: { min_length: 1, max_length: 512 } }], default: "/" },
            label: { pipeline: [{ rule: "optional_string", options: { min_length: 1, max_length: 120 } }] },
            connection: { pipeline: [{ rule: "record", options: { expected_table: "connect_connection" } }] },
            config: { pipeline: [{ rule: "is_object" }, { rule: "max_serialized_length", options: { max_length: 4096 } }], default: {} },
            app: { pipeline: [{ rule: "record", options: { expected_table: "connect_app" } }] },
            language: { pipeline: [{ rule: "language_code", options: { allow_alpha3: false } }], default: "fr" }
        },
        unknown_keys: "reject"
    }, 40);
    IF !$report.valid { RETURN fn::connect_invalid($params, $report.by_field); };
    LET $p = $report.value;
    LET $caller = fn::connect_caller();
    -- Parcours d'une personne : une session d'identité dans l'organisation
    IF $caller.identity IS NONE OR $caller.session IS NONE OR $caller.organization != $p.tenant { RETURN fn::error_result("CONNECT_PERMISSION_DENIED", $p.language, {}); };
    LET $settings = fn::connect_settings_effective({ tenant: $p.tenant });
    LET $manage = fn::connect_can({ action: "connection_manage", tenant: $p.tenant });
    -- Réautorisation : propriétaire de la connexion ou connect.connection.manage
    LET $existing = IF $p.connection IS NONE { NONE } ELSE { (SELECT * FROM ONLY $p.connection) };
    IF $p.connection IS NOT NONE AND ($existing == NONE OR $existing.tenant != $p.tenant OR $existing.connector != $p.connector OR $existing.state IN ["revoked", "deleted"]) {
        RETURN fn::error_result("CONNECT_CONNECTION_NOT_FOUND", $p.language, {});
    };
    LET $allowed = IF $existing IS NOT NONE { $manage OR $existing.owner = $caller.identity } ELSE {
        $manage OR ($settings.connection_creation = "members" AND $p.connector != "http" AND fn::connect_can({ action: "connection_create", tenant: $p.tenant }))
    };
    IF !$allowed { RETURN fn::error_result("CONNECT_PERMISSION_DENIED", $p.language, {}); };
    LET $definition = fn::connect_definition_current($p.connector, $existing.major ?? $p.major);
    IF $definition IS NONE { RETURN fn::connect_definition_missing($p.connector, $existing.major ?? $p.major, $p.language); };
    IF !fn::connect_enabled($settings, $p.connector) { RETURN fn::error_result("CONNECT_DEFINITION_DISABLED", $p.language, { connector: $p.connector }); };
    LET $declared = array::find($definition.data.auth, |$a| $a.kind = "oauth2_code");
    IF $declared IS NONE { RETURN fn::connect_invalid($params, { connector: ["CONNECT_AUTH_MODE_UNSUPPORTED"] }); };
    -- Application : connecteur à adresse choisie, celle propre à la connexion (désignée, ou celle
    -- de la connexion réautorisée), servant au plus cette connexion ; sinon la première active
    -- de l'organisation, puis de l'installation
    LET $chosen = $definition.data.destination = "user_chosen";
    IF !$chosen AND $p.app IS NOT NONE { RETURN fn::connect_invalid($params, { app: ["CORE_VALIDATION_NOT_ALLOWED"] }); };
    LET $wanted = IF $existing IS NOT NONE { $existing.app } ELSE { $p.app };
    IF $chosen AND $wanted IS NONE { RETURN fn::connect_invalid($params, { app: ["CORE_VALIDATION_REQUIRED"] }); };
    IF $chosen AND $existing IS NOT NONE AND $p.app IS NOT NONE AND $p.app != $existing.app { RETURN fn::connect_invalid($params, { app: ["CORE_VALIDATION_NOT_ALLOWED"] }); };
    LET $own = IF $chosen { (SELECT * FROM ONLY $wanted) } ELSE { NONE };
    LET $app = IF !$chosen { fn::connect_app_choose($p.tenant, $p.connector) }
        ELSE IF $own == NONE OR !$own.dedicated OR $own.connector != $p.connector OR $own.tenant != $p.tenant { { code: "CONNECT_APP_NOT_FOUND", app: NONE } }
        ELSE IF $own.state != "active" { { code: "CONNECT_APP_DISABLED", app: NONE } }
        ELSE IF array::len(SELECT VALUE id FROM connect_connection WHERE app = $own.id AND state != "deleted" AND id != $existing.id LIMIT 1) > 0 { { code: "CONNECT_APP_IN_USE", app: NONE } }
        ELSE { { code: NONE, app: $own } };
    IF $app.code IS NOT NONE { RETURN fn::error_result($app.code, $p.language, { connector: $p.connector }); };
    LET $entry = fn::connect_oauth_entry($definition, $declared, $app.app);
    IF $entry.code IS NOT NONE { RETURN fn::error_result($entry.code, $p.language, $entry.details); };
    LET $oauth = $entry.auth;
    IF ($oauth.pkce ?? "S256") = "S256" AND $p.code_verifier IS NONE { RETURN fn::connect_invalid($params, { code_verifier: ["CORE_VALIDATION_REQUIRED"] }); };
    -- Portées : au plus celles du connecteur (par défaut, offertes par le moyen et des opérations) ; l'union avec les portées déjà accordées
    LET $known = array::union(array::union($oauth.default_scopes ?? [], $oauth.offered_scopes ?? []), $definition.scopes);
    LET $unknown = array::complement($p.scopes, $known);
    IF array::len($unknown) > 0 { RETURN fn::connect_invalid($params, { scopes: ["CONNECT_SCOPE_UNKNOWN"] }); };
    LET $scopes = array::union(array::union($oauth.default_scopes ?? [], $existing.scopes ?? []), $p.scopes);
    -- Étiquettes d'adresse (décision L42) et configuration d'une nouvelle connexion (adresse de
    -- base du connecteur HTTP générique) : saisies au début, vérifiées comme à la création d'une
    -- connexion (fn::connect_connection_create) ; réautorisation : la connexion garde les siennes
    LET $key_header = IF $existing IS NOT NONE { { valid: true, by_field: {} } } ELSE { fn::connect_key_header_check($oauth, $p.config) };
    IF !$key_header.valid { RETURN fn::connect_invalid($params, $key_header.by_field); };
    LET $address = fn::connect_address_prepare($definition.data, $oauth, IF $existing IS NOT NONE { $existing.address } ELSE { $p.config }, $app.app.settings, $p.language);
    IF $address.error IS NOT NONE { RETURN $address.error; };
    LET $flow = (CREATE ONLY connect_oauth_session CONTENT {
        tenant: $p.tenant,
        identity: $caller.identity,
        session: $caller.session,
        connector: $p.connector,
        major: $definition.major,
        app: $app.app.id,
        connection: $p.connection,
        connection_key: IF $existing IS NOT NONE { <string> record::id($existing.id) } ELSE { fn::connect_new_key() },
        scopes: $scopes,
        return_to: fn::sanitize_safe_redirect($p.return_to, "/"),
        label: $p.label,
        address: $address.address,
        config: IF $existing IS NOT NONE { {} } ELSE { $address.config },
        state_hash: string::lowercase($p.state_hash),
        code_verifier: IF ($oauth.pkce ?? "S256") = "S256" { $p.code_verifier } ELSE { NONE },
        browser_hash: string::lowercase($p.browser_hash),
        expires_at: time::now() + 10m
    });
    IF $flow == NONE { RETURN fn::error_result("CONNECT_WRITE_FORBIDDEN", $p.language, { table: "connect_oauth_session" }); };
    RETURN fn::result_ok({
        session: $flow.id,
        expires_at: $flow.expires_at,
        authorize: {
            authorize_url: $oauth.authorize_url,
            client_id: $app.app.client_id,
            scopes: $scopes,
            scope_separator: $oauth.scope_separator ?? " ",
            pkce: $oauth.pkce ?? "S256",
            extra: $oauth.authorize_params ?? {},
            destination: $definition.data.destination,
            hosts: $definition.data.hosts,
            address: fn::connect_address_values($definition.data, $address.address, $app.app.settings)
        }
    });
} COMMENT "Session de l'utilisateur : ouvre un parcours d'autorisation ({ tenant (organisation active), connector, major, state_hash et browser_hash (SHA-256 hexadécimal du state et du témoin tirés par l'hôte), code_verifier (PKCE, sauf pkce = none), scopes (au plus celles du connecteur : par défaut et offertes (offered_scopes) du moyen, et des opérations), return_to (chemin relatif de la console, sinon /), label, connection (réautorisation, même compte exigé au retour ; la connexion garde sa configuration et ses adresses), config (configuration non secrète de la nouvelle connexion, vérifiée comme à sa création et recopiée par elle au retour : adresse de base base_url du connecteur HTTP générique ; valeurs des étiquettes d'adresse config : CONNECT_ADDRESS_LABEL_INVALID ; étiquettes app des réglages de l'application : CONNECT_TENANT_REQUIRED), app (connecteur à adresse choisie seulement, exigée pour une nouvelle connexion : application propre de l'organisation, active, ne servant aucune autre connexion : CONNECT_APP_NOT_FOUND, CONNECT_APP_DISABLED, CONNECT_APP_IN_USE ; adresses saisies relues contre les hôtes permis : CONNECT_DESTINATION_FORBIDDEN) }) ; 10 minutes, usage unique. Rend { session, expires_at, authorize ({ authorize_url (gabarit, ou adresse saisie), client_id, scopes, scope_separator, pkce, extra, destination (declared ou user_chosen), hosts, address (valeurs des étiquettes) }) } pour fabriquer l'adresse chez le fournisseur. Droit connect.connection.create (propriétaire ou connect.connection.manage pour une réautorisation)";

-- ----------------------------------------------------------------------------
-- fn::connect_oauth_consume
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_oauth_consume($params: object) {
    LET $hash = { pipeline: [{ rule: "hexadecimal", options: { min_length: 64, max_length: 64, allow_prefix: false } }] };
    LET $report = fn::validation_object_execute($params, {
        fields: {
            state_hash: object::extend($hash, { required: true }),
            browser_hash: $hash,
            error: { pipeline: [{ rule: "optional_string", options: { min_length: 1, max_length: 128 } }] },
            language: { pipeline: [{ rule: "language_code", options: { allow_alpha3: false } }], default: "fr" }
        },
        unknown_keys: "reject"
    }, 20);
    IF !$report.valid { RETURN fn::connect_invalid($params, $report.by_field); };
    LET $p = $report.value;
    IF !fn::connect_caller().system { RETURN fn::error_result("CONNECT_PERMISSION_DENIED", $p.language, {}); };
    LET $flow = (SELECT * FROM ONLY connect_oauth_session WHERE state_hash = string::lowercase($p.state_hash) LIMIT 1);
    IF $flow == NONE OR $flow.consumed_at IS NOT NONE { RETURN fn::error_result("CONNECT_OAUTH_STATE_INVALID", $p.language, {}); };
    -- Usage unique : la session est consommée même si le retour est refusé
    LET $consumed = (UPDATE ONLY $flow.id SET consumed_at = time::now() WHERE consumed_at IS NONE RETURN AFTER);
    IF $consumed == NONE { RETURN fn::error_result("CONNECT_OAUTH_STATE_INVALID", $p.language, {}); };
    IF $flow.expires_at <= time::now() {
        UPDATE $flow.id SET outcome = "CONNECT_OAUTH_STATE_EXPIRED";
        RETURN fn::error_result("CONNECT_OAUTH_STATE_EXPIRED", $p.language, {});
    };
    -- Témoin du navigateur : empêche de faire atterrir le compte d'un tiers chez la victime
    IF $p.browser_hash IS NONE OR string::lowercase($p.browser_hash) != $flow.browser_hash {
        UPDATE $flow.id SET outcome = "CONNECT_OAUTH_STATE_INVALID";
        RETURN fn::error_result("CONNECT_OAUTH_STATE_INVALID", $p.language, {});
    };
    -- Nouvelle connexion : sa clé ne désigne aucune connexion existante (sinon le jeton reçu
    -- écraserait le secret d'une autre, au chemin dérivé de la clé)
    IF $flow.connection IS NONE AND record::exists(type::record("connect_connection", $flow.connection_key)) {
        UPDATE $flow.id SET outcome = "CONNECT_OAUTH_STATE_INVALID";
        RETURN fn::error_result("CONNECT_OAUTH_STATE_INVALID", $p.language, {});
    };
    IF $p.error IS NOT NONE {
        UPDATE $flow.id SET outcome = "CONNECT_OAUTH_DENIED";
        RETURN fn::error_result("CONNECT_OAUTH_DENIED", $p.language, { return_to: $flow.return_to });
    };
    LET $app = (SELECT client_id, secret_path, settings, tenant, state FROM ONLY $flow.app);
    -- Application désactivée (ou fermée avant la destruction de ses secrets) depuis le début du
    -- parcours : refus avant tout échange du code
    IF $app == NONE OR $app.state != "active" {
        UPDATE $flow.id SET outcome = "CONNECT_APP_DISABLED";
        RETURN fn::error_result("CONNECT_APP_DISABLED", $p.language, { return_to: $flow.return_to });
    };
    -- Étiquettes d'adresse : valeurs connues (config, app) et étiquettes token à lire au retour
    LET $definition = fn::connect_definition_current($flow.connector, $flow.major);
    LET $data = $definition.data ?? {};
    LET $needed = fn::connect_address_needed($data, array::find($data.auth ?? [], |$a| $a.kind = "oauth2_code"));
    RETURN fn::result_ok({
        session: $flow.id,
        tenant: $flow.tenant,
        identity: $flow.identity,
        connector: $flow.connector,
        major: $flow.major,
        destination: $data.destination ?? "declared",
        app: $flow.app,
        app_client_id: $app.client_id,
        app_secret_path: $app.secret_path,
        app_secret_tenant: $app.tenant,
        app_settings: $app.settings,
        connection: $flow.connection,
        secret_path: "connect/connections/" + $flow.connection_key + "/credentials",
        scopes: $flow.scopes,
        return_to: $flow.return_to,
        code_verifier: $flow.code_verifier,
        hosts: $data.hosts,
        address: fn::connect_address_values($data, $flow.address, $app.settings),
        token_labels: array::map(array::filter($needed, |$name| $data.address_labels[$name].source = "token"), |$name| { name: $name, pointer: $data.address_labels[$name].pointer })
    });
} COMMENT "Session système, au retour du fournisseur : consomme la session d'autorisation désignée par l'empreinte du state ({ state_hash, browser_hash (empreinte du témoin du cookie), error (erreur rendue par le fournisseur) }) ; usage unique, 10 minutes (CONNECT_OAUTH_STATE_EXPIRED), témoin obligatoire et identique (CONNECT_OAUTH_STATE_INVALID), refus de l'utilisateur (CONNECT_OAUTH_DENIED), application désactivée ou supprimée depuis le début du parcours (CONNECT_APP_DISABLED, avant tout échange du code). Rend le contexte de l'échange : organisation, identité, connecteur, destination (declared ou user_chosen), application (identifiant client, chemin et portée du secret client), connexion à réautoriser, chemin du secret de la connexion, portées, adresse de retour, vérificateur PKCE, hôtes déclarés, valeurs des étiquettes d'adresse connues (address) et étiquettes token à lire dans la réponse du point de jeton (token_labels : { name, pointer })";

-- ----------------------------------------------------------------------------
-- fn::connect_oauth_address_check
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_oauth_address_check($params: object) {
    LET $report = fn::validation_object_execute($params, {
        fields: {
            session: { pipeline: [{ rule: "record", options: { expected_table: "connect_oauth_session" } }], required: true },
            address: { pipeline: [{ rule: "is_object" }, { rule: "max_serialized_length", options: { max_length: 4096 } }], default: {} },
            language: { pipeline: [{ rule: "language_code", options: { allow_alpha3: false } }], default: "fr" }
        },
        unknown_keys: "reject"
    }, 10);
    IF !$report.valid { RETURN fn::connect_invalid($params, $report.by_field); };
    LET $p = $report.value;
    IF !fn::connect_caller().system { RETURN fn::error_result("CONNECT_PERMISSION_DENIED", $p.language, {}); };
    LET $flow = (SELECT * FROM ONLY $p.session);
    IF $flow == NONE OR $flow.consumed_at IS NONE OR $flow.outcome IS NOT NONE OR $flow.expires_at + 5m <= time::now() {
        RETURN fn::error_result("CONNECT_OAUTH_STATE_INVALID", $p.language, {});
    };
    LET $data = (fn::connect_definition_current($flow.connector, $flow.major)).data ?? {};
    LET $from_token = fn::connect_address_check($data, fn::connect_address_needed($data, array::find($data.auth ?? [], |$a| $a.kind = "oauth2_code")), "token", $p.address);
    IF !$from_token.valid {
        RETURN fn::error_result("CONNECT_ADDRESS_LABEL_INVALID", $p.language, { fields: $from_token.by_field });
    };
    RETURN fn::result_ok({ address: $from_token.value });
} COMMENT "Session système, après l'échange du code et avant tout usage des jetons : contrôle par les règles du connecteur des étiquettes token lues dans la réponse du point de jeton ({ session, address }) ; rien n'est écrit. CONNECT_ADDRESS_LABEL_INVALID si une valeur est refusée : l'hôte ne remplace alors pas les jetons rangés d'une connexion réautorisée";

-- ----------------------------------------------------------------------------
-- fn::connect_oauth_complete
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_oauth_complete($params: object) {
    LET $report = fn::validation_object_execute($params, {
        fields: {
            session: { pipeline: [{ rule: "record", options: { expected_table: "connect_oauth_session" } }], required: true },
            account_id: { pipeline: [{ rule: "required_string", options: { min_length: 1, max_length: 256 } }], required: true },
            account_label: { pipeline: [{ rule: "optional_string", options: { min_length: 1, max_length: 256 } }] },
            scopes: { pipeline: [{ rule: "array_of_strings", options: { allow_empty: true } }, { rule: "array_length", options: { max_length: 200 } }, { rule: "array_unique" }], default: [] },
            token_expires_at: { pipeline: [{ rule: "datetime" }] },
            address: { pipeline: [{ rule: "is_object" }, { rule: "max_serialized_length", options: { max_length: 4096 } }], default: {} },
            language: { pipeline: [{ rule: "language_code", options: { allow_alpha3: false } }], default: "fr" }
        },
        unknown_keys: "reject"
    }, 20);
    IF !$report.valid { RETURN fn::connect_invalid($params, $report.by_field); };
    LET $p = $report.value;
    IF !fn::connect_caller().system { RETURN fn::error_result("CONNECT_PERMISSION_DENIED", $p.language, {}); };
    LET $flow = (SELECT * FROM ONLY $p.session);
    -- Consommée par fn::connect_oauth_consume, pas encore conclue, dans le délai (échange compris)
    IF $flow == NONE OR $flow.consumed_at IS NONE OR $flow.outcome IS NOT NONE OR $flow.expires_at + 5m <= time::now() {
        RETURN fn::error_result("CONNECT_OAUTH_STATE_INVALID", $p.language, {});
    };
    -- Étiquettes token lues par l'hôte dans la réponse du point de jeton : règles du connecteur
    LET $data = (fn::connect_definition_current($flow.connector, $flow.major)).data ?? {};
    LET $from_token = fn::connect_address_check($data, fn::connect_address_needed($data, array::find($data.auth ?? [], |$a| $a.kind = "oauth2_code")), "token", $p.address);
    IF !$from_token.valid {
        UPDATE $flow.id SET outcome = "CONNECT_ADDRESS_LABEL_INVALID";
        RETURN fn::error_result("CONNECT_ADDRESS_LABEL_INVALID", $p.language, { fields: $from_token.by_field });
    };
    LET $address = object::extend($flow.address ?? {}, $from_token.value);
    LET $account_key = fn::connect_account_key($flow.tenant, $flow.connector, $p.account_id, $address);
    LET $key = $flow.connection_key;
    LET $existing = IF $flow.connection IS NONE { NONE } ELSE { (SELECT * FROM ONLY $flow.connection) };
    IF $flow.connection IS NOT NONE AND ($existing == NONE OR $existing.state IN ["revoked", "deleted"]) {
        UPDATE $flow.id SET outcome = "CONNECT_CONNECTION_NOT_FOUND";
        RETURN fn::error_result("CONNECT_CONNECTION_NOT_FOUND", $p.language, {});
    };
    -- Réautorisation : même compte extérieur
    IF $existing IS NOT NONE AND $existing.account_id IS NOT NONE AND $existing.account_id != $p.account_id {
        UPDATE $flow.id SET outcome = "CONNECT_OAUTH_ACCOUNT_MISMATCH";
        RETURN fn::error_result("CONNECT_OAUTH_ACCOUNT_MISMATCH", $p.language, {});
    };
    IF array::len(SELECT VALUE id FROM connect_connection WHERE account_key = $account_key AND id != $existing.id) > 0 {
        UPDATE $flow.id SET outcome = "CONNECT_CONNECTION_EXISTS";
        RETURN fn::error_result("CONNECT_CONNECTION_EXISTS", $p.language, {});
    };
    -- Application propre à une connexion : contrôlée au début, puis ici (deux parcours ouverts
    -- avec la même application libre) ; deux conclusions simultanées sont départagées par l'index
    -- unique connect_connection_dedicated_app
    LET $flow_app = (SELECT dedicated, state FROM ONLY $flow.app);
    -- Application désactivée ou fermée pendant l'échange : aucune connexion ne s'y rattache (la
    -- garde connect_connection_app_guard départage une fermeture simultanée)
    IF $flow_app == NONE OR $flow_app.state != "active" {
        UPDATE $flow.id SET outcome = "CONNECT_APP_DISABLED";
        RETURN fn::error_result("CONNECT_APP_DISABLED", $p.language, { connector: $flow.connector });
    };
    LET $dedicated = $flow_app.dedicated ?? false;
    IF $dedicated AND array::len(SELECT VALUE id FROM connect_connection WHERE app = $flow.app AND state != "deleted" AND id != $existing.id LIMIT 1) > 0 {
        UPDATE $flow.id SET outcome = "CONNECT_APP_IN_USE";
        RETURN fn::error_result("CONNECT_APP_IN_USE", $p.language, { connector: $flow.connector });
    };
    LET $row = IF $existing IS NOT NONE {
        (UPDATE ONLY $existing.id SET
            state = "active", app = $flow.app, scopes = $p.scopes, account_id = $p.account_id, address = $address,
            account_label = $p.account_label ?? account_label, account_key = $account_key,
            token_expires_at = $p.token_expires_at, last_refresh_success = time::now(), refresh_attempts = 0,
            refresh_failing_since = NONE, refresh_exhausted = false, last_error_code = NONE
            RETURN AFTER)
    } ELSE {
        (CREATE ONLY type::record("connect_connection", $key) CONTENT {
            tenant: $flow.tenant,
            connector: $flow.connector,
            major: $flow.major,
            auth_mode: "oauth2_code",
            app: $flow.app,
            app_dedicated: $dedicated,
            owner: $flow.identity,
            visibility: "private",
            roles: [],
            label: $flow.label ?? $p.account_label ?? $flow.connector,
            account_id: $p.account_id,
            account_label: $p.account_label,
            account_key: $account_key,
            config: $flow.config ?? {},
            address: $address,
            scopes: $p.scopes,
            secret_path: "connect/connections/" + $key + "/credentials",
            token_expires_at: $p.token_expires_at,
            last_refresh_success: time::now(),
            state: "active",
            created_by: <string> $flow.identity
        })
    };
    IF $row == NONE { RETURN fn::error_result("CONNECT_WRITE_FORBIDDEN", $p.language, { table: "connect_connection" }); };
    UPDATE $flow.id SET outcome = "completed";
    RETURN fn::result_ok({ connection: fn::connect_connection_view($row), return_to: $flow.return_to });
} COMMENT "Session système, après l'échange du code et l'écriture du secret : conclut un parcours ({ session, account_id, account_label (compte extérieur), scopes (portées réellement accordées), token_expires_at, address (valeurs des étiquettes token lues dans la réponse du point de jeton, vérifiées par les règles du connecteur : CONNECT_ADDRESS_LABEL_INVALID) }) : nouvelle connexion active (propriétaire : l'identité du parcours, visibilité private, configuration saisie au début) ou connexion réautorisée (même compte exigé : CONNECT_OAUTH_ACCOUNT_MISMATCH ; configuration gardée) ; un compte déjà relié, à la même adresse, à une autre connexion : CONNECT_CONNECTION_EXISTS ; application propre déjà servie par une autre connexion (autorisation concurrente) : CONNECT_APP_IN_USE, application désactivée ou fermée depuis le retour (suppression en cours) : CONNECT_APP_DISABLED, issue notée, et l'hôte détruit les jetons rangés pour la connexion refusée. { connection, return_to }";

-- ----------------------------------------------------------------------------
-- fn::connect_oauth_fail
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_oauth_fail($params: object) {
    LET $report = fn::validation_object_execute($params, {
        fields: {
            session: { pipeline: [{ rule: "record", options: { expected_table: "connect_oauth_session" } }], required: true },
            code: { pipeline: [{ rule: "required_string", options: { min_length: 1, max_length: 128 } }], required: true },
            language: { pipeline: [{ rule: "language_code", options: { allow_alpha3: false } }], default: "fr" }
        },
        unknown_keys: "reject"
    }, 20);
    IF !$report.valid { RETURN fn::connect_invalid($params, $report.by_field); };
    LET $p = $report.value;
    IF !fn::connect_caller().system { RETURN fn::error_result("CONNECT_PERMISSION_DENIED", $p.language, {}); };
    LET $flow = (SELECT * FROM ONLY $p.session);
    IF $flow == NONE { RETURN fn::error_result("CONNECT_OAUTH_STATE_INVALID", $p.language, {}); };
    UPDATE $flow.id SET consumed_at = consumed_at ?? time::now(), outcome = $p.code;
    LET $entry = fn::connect_audit_write({
        tenant: $flow.tenant,
        action: "connection.authorize",
        outcome: "failure",
        actor: <string> $flow.identity,
        target: IF $flow.connection IS NONE { $flow.connector } ELSE { <string> $flow.connection },
        details: { code: $p.code, connector: $flow.connector }
    });
    RETURN fn::result_ok({ session: $flow.id, return_to: $flow.return_to, seq: $entry.seq });
} COMMENT "Session système : conclut en échec un parcours d'autorisation ({ session, code (CONNECT_OAUTH_EXCHANGE_FAILED…) }) ; journalisé sans détail sensible. Rend l'adresse de retour de la console";

-- ----------------------------------------------------------------------------
-- fn::connect_oauth_write_allowed (interne, garde de la table)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_oauth_write_allowed($new_row: object) -> bool {
    LET $caller = fn::connect_caller();
    LET $connection = IF $new_row.connection IS NONE { NONE } ELSE { (SELECT tenant, owner FROM ONLY $new_row.connection) };
    LET $app = (SELECT tenant FROM ONLY $new_row.app);
    RETURN $new_row.identity == $caller.identity AND $new_row.session == $caller.session
        AND $new_row.consumed_at IS NONE AND $new_row.outcome IS NONE
        AND $new_row.expires_at <= time::now() + 10m
        AND $app != NONE AND ($app.tenant IS NONE OR $app.tenant == $new_row.tenant)
        AND ($new_row.connection IS NONE OR (
            $connection != NONE AND $connection.tenant == $new_row.tenant
            AND $new_row.connection_key = <string> record::id($new_row.connection)
            AND ($connection.owner == $caller.identity OR fn::connect_can({ action: "connection_manage", tenant: $new_row.tenant }))
        ));
} COMMENT "Interne (garde de connect_oauth_session, création hors session système) : vrai si le parcours est celui de l'appelant (identité, session), neuf (ni consommé ni conclu, 10 minutes au plus), sur une application visible de la même portée, et, pour une réautorisation, sur une connexion de la même organisation dont l'appelant est propriétaire (ou connect.connection.manage), à sa propre clé";
