-- lyxal-test: assertions
-- Gabarits d'adresses (décision L42, lot A2) : étiquettes config (boutique de test_shop), app
-- (locataire de l'application Microsoft, connexion client_credentials) et token (rendue par le
-- point de jeton) ; valeurs vérifiées par les règles du connecteur (moteur de lyxal_core),
-- gardées à part (address), fixées après la création, rendues avec le contexte d'un appel et du
-- moyen d'authentification ; essai et « qui suis-je » propres au moyen ; nom de l'en-tête de la
-- clé choisi par une connexion HTTP générique ; aides internes appelées directement.
-- connecteurs: test_shop, microsoft, http
--
-- identité admin: { "id": "auth_session:admin", "pv": 1, "permissions": ["connect.catalog.read", "connect.connection.read", "connect.connection.create", "connect.connection.use", "connect.connection.manage", "connect.app.manage"] }
-- identité robot: { "id": "auth_session:robot", "pv": 1, "permissions": ["connect.worker"] }

-- préparation: organisation, identités, sessions ; connecteurs test_shop, microsoft et http installés (release)
{
    CREATE auth_organization:alpha CONTENT { slug: "alpha", name: "Alpha BTP" };
    CREATE auth_identity:admin CONTENT { schema: auth_identity_schema:default_v1, traits: { email: "admin@lyxal.test" } };
    RELATE auth_identity:admin->auth_member_of->auth_organization:alpha;
    CREATE auth_session:admin CONTENT { identity: auth_identity:admin, organization: auth_organization:alpha, idle_expires_at: time::now() + 1h, expires_at: time::now() + 1d };
    CREATE auth_identity:robot CONTENT { schema: auth_identity_schema:default_v1, traits: { email: "robot@lyxal.test" } };
    CREATE auth_session:robot CONTENT { identity: auth_identity:robot, idle_expires_at: time::now() + 1h, expires_at: time::now() + 1d };
    LET $schemes = { auth: ["none", "api_key_header", "api_key_query", "basic", "bearer", "oauth2_code", "oauth2_client_credentials", "oauth2_jwt_bearer"], verification: ["stripe_v1", "slack_v0", "hmac_sha256_hex", "shared_token"], handshake: ["slack_url_verification", "ms_graph_validation_token", "google_channel_sync"], encoder: ["mime_base64url", "multipart_related", "multipart_form_data"], subscription: ["google_watch", "ms_graph_subscription", "stripe_webhook_endpoint"] };
    FOR $pkg IN [fn::test_connector_test_shop(), fn::test_connector_microsoft(), fn::test_connector_http()] {
        LET $package = fn::connect_package_register({ connector: $pkg.connector, version: $pkg.version, fingerprint: $pkg.fingerprint, header: $pkg.header, operations: $pkg.summaries, bundle: "liasse", origin: "release" });
        LET $begin = fn::connect_definition_publish_begin({ connector: $pkg.connector, version: $pkg.version, fingerprint: $pkg.fingerprint, origin: "release" });
        LET $operations = IF array::len($pkg.operations) = 0 { { ok: true } } ELSE { fn::connect_operations_register({ token: $begin.data.token, connector: $pkg.connector, version: $pkg.version, fingerprint: $pkg.fingerprint, operations: $pkg.operations }) };
        LET $registered = fn::connect_definition_register({
            token: $begin.data.token, connector: $pkg.connector, version: $pkg.version, fingerprint: $pkg.fingerprint, bundle: "liasse",
            functions: $pkg.functions, data: $pkg.header, operations: $pkg.profiles, schemes: $schemes
        });
        IF !$package.ok OR !$operations.ok OR !$registered.ok { THROW "PREPARATION_REFUSEE"; };
    };
    UPSERT connect_settings:installation MERGE { http_allowed_hosts: { exact: ["api.crm.exemple.test"], suffixes: [] } };
    DEFINE TABLE OVERWRITE passe SCHEMALESS PERMISSIONS FULL;
};

-- test: aides : gabarit rempli d'un exemple, en-tête contrôlable, étiquettes nécessaires au moyen, valeurs rendues
{
    LET $data = (fn::connect_definition_current("test_shop", 0)).data;
    LET $key = array::find($data.auth, |$a| $a.kind = "api_key_header");
    LET $oauth = array::find($data.auth, |$a| $a.kind = "oauth2_code");
    RETURN fn::connect_address_sample("https://{shop}.shop.lyxal.test/a/{grant}/b") = "https://x.shop.lyxal.test/a/x/b"
        AND fn::connect_address_sample(NONE) IS NONE
        AND fn::connect_address_shape({ base_url: "https://{shop}.shop.lyxal.test", auth: [{ kind: "oauth2_code", token_url: "https://{shop}.shop.lyxal.test/t" }] })
            == { base_url: "https://x.shop.lyxal.test", auth: [{ kind: "oauth2_code", token_url: "https://x.shop.lyxal.test/t" }] }
        AND fn::connect_address_needed($data, $key) == ["shop"]
        AND array::sort(fn::connect_address_needed($data, $oauth)) == ["grant", "shop"]
        AND fn::connect_address_values($data, { shop: "boutique" }, { autre: "x" }) == { shop: "boutique" }
        AND $data.base_url = "https://{shop}.shop.lyxal.test/admin/api/2026-10"
        AND $oauth.revoke_url = "https://{shop}.shop.lyxal.test/admin/oauth/{grant}/revoke";
};

-- test: valeurs vérifiées par les règles du connecteur : absente, refusée, acceptée (clés en trop retirées)
{
    LET $data = (fn::connect_definition_current("test_shop", 0)).data;
    LET $absent = fn::connect_address_check($data, ["shop"], "config", {});
    LET $refused = fn::connect_address_check($data, ["shop"], "config", { shop: "Pas.Une-Boutique" });
    LET $accepted = fn::connect_address_check($data, ["shop", "grant"], "config", { shop: "boutique", region: "eu" });
    RETURN !$absent.valid AND $absent.missing AND $absent.by_field.shop == ["CORE_VALIDATION_REQUIRED"]
        AND !$refused.valid AND !$refused.missing
        AND $accepted.valid AND $accepted.value == { shop: "boutique" }
        AND fn::connect_address_check($data, ["grant"], "config", {}) == { valid: true, value: {}, by_field: {}, missing: false }
        AND fn::connect_address_prepare($data, array::find($data.auth, |$a| $a.kind = "api_key_header"), { shop: "boutique", note: "x" }, NONE, "fr")
            == { address: { shop: "boutique" }, config: { note: "x" }, token: [] };
};

-- test: connexion par clé à une boutique : valeur gardée à part (address), retirée de la configuration
-- en tant que: admin
{
    LET $created = fn::connect_connection_create({ tenant: "auth_organization:alpha", connector: "test_shop", auth_mode: "api_key_header", label: "Boutique", config: { shop: "boutique", note: "vitrine" } });
    UPSERT passe:c SET boutique = <string> $created.data.id;
    RETURN $created.ok AND $created.data.address == { shop: "boutique" } AND $created.data.config == { note: "vitrine" };
};

-- test: création refusée : boutique absente ou hors règle (jamais la valeur dans l'erreur)
-- en tant que: admin
{
    LET $absent = fn::connect_connection_create({ tenant: "auth_organization:alpha", connector: "test_shop", auth_mode: "api_key_header", label: "X" });
    LET $refused = fn::connect_connection_create({ tenant: "auth_organization:alpha", connector: "test_shop", auth_mode: "api_key_header", label: "X", config: { shop: "pirate.test" } });
    RETURN $absent.error.code = "CONNECT_ADDRESS_LABEL_INVALID" AND $absent.error.details.fields.shop == ["CORE_VALIDATION_REQUIRED"]
        AND $refused.error.code = "CONNECT_ADDRESS_LABEL_INVALID" AND !string::contains(<string> $refused.error, "pirate");
};

-- test: étiquette fixée après la création : modification refusée par la fonction
-- en tant que: admin
{
    LET $connection = <record> (SELECT VALUE boutique FROM ONLY passe:c);
    LET $updated = fn::connect_connection_update({ connection: <string> $connection, config: { shop: "autre" } });
    RETURN $updated.error.code = "CONNECT_ADDRESS_LABEL_INVALID" AND $updated.error.details.fields.shop == ["CORE_VALIDATION_NOT_ALLOWED"]
        AND fn::connect_connection_update({ connection: <string> $connection, config: { note: "autre vitrine" } }).ok
        AND fn::connect_connection_get({ connection: <string> $connection }).data.address == { shop: "boutique" };
};

-- test: étiquette fixée après la création : écriture directe refusée par la table
-- en tant que: admin
-- attendu-erreur: CONNECT_WRITE_FORBIDDEN
UPDATE <record> (SELECT VALUE boutique FROM ONLY passe:c) SET address = { shop: "autre" };

-- préparation: connexions par clé activées (session système, comme après leur essai)
{
    fn::connect_connection_activate({ connection: (SELECT VALUE boutique FROM ONLY passe:c) });
};

-- test: préparation d'un appel : gabarit de l'adresse de base et valeurs des étiquettes rendus à Rust
-- en tant que: admin
{
    LET $connection = (SELECT VALUE boutique FROM ONLY passe:c);
    LET $prepared = fn::connect_operation_prepare({ tenant: "auth_organization:alpha", connection: $connection, operation: "test_shop@0/products_list", input: { first: 10 } });
    RETURN $prepared.ok AND $prepared.data.base_url = "https://{shop}.shop.lyxal.test/admin/api/2026-10"
        AND $prepared.data.address == { shop: "boutique" } AND $prepared.data.hosts == { exact: [], suffixes: ["shop.lyxal.test"] }
        AND $prepared.data.test_operation = "shop_get" AND $prepared.data.whoami_operation IS NONE;
};

-- test: autorisation OAuth : boutique saisie au début, valeurs rendues pour l'adresse d'autorisation ; boutique absente refusée
-- en tant que: admin
{
    LET $app = fn::connect_app_create({ tenant: "auth_organization:alpha", connector: "test_shop", label: "Boutique", client_id: "lyxal-shop" });
    LET $begun = fn::connect_oauth_begin({ tenant: "auth_organization:alpha", connector: "test_shop", state_hash: string::repeat("1", 64), browser_hash: string::repeat("2", 64), config: { shop: "boutique" } });
    LET $missing = fn::connect_oauth_begin({ tenant: "auth_organization:alpha", connector: "test_shop", state_hash: string::repeat("3", 64), browser_hash: string::repeat("4", 64) });
    LET $second = fn::connect_oauth_begin({ tenant: "auth_organization:alpha", connector: "test_shop", state_hash: string::repeat("5", 64), browser_hash: string::repeat("6", 64), config: { shop: "boutique" }, label: "Boutique OAuth" });
    UPSERT passe:o SET session = <string> $begun.data.session, second = <string> $second.data.session;
    RETURN $app.ok AND $begun.ok AND $begun.data.authorize.authorize_url = "https://{shop}.shop.lyxal.test/admin/oauth/authorize"
        AND $begun.data.authorize.address == { shop: "boutique" } AND $begun.data.authorize.hosts == { exact: [], suffixes: ["shop.lyxal.test"] }
        AND $begun.data.authorize.pkce = "none"
        AND $missing.error.code = "CONNECT_ADDRESS_LABEL_INVALID";
};

-- test: retour : étiquettes token à lire ; valeur refusée par les règles ; connexion créée avec toutes ses étiquettes
{
    LET $consumed = fn::connect_oauth_consume({ state_hash: string::repeat("1", 64), browser_hash: string::repeat("2", 64) });
    LET $flow = (SELECT VALUE session FROM ONLY passe:o);
    LET $checked_bad = fn::connect_oauth_address_check({ session: $flow, address: { grant: "pas valide !" } });
    LET $checked = fn::connect_oauth_address_check({ session: $flow, address: { grant: "g-0" } });
    LET $untouched = (SELECT VALUE outcome FROM ONLY type::record($flow));
    LET $refused = fn::connect_oauth_complete({ session: $flow, account_id: "shop-1", address: { grant: "pas valide !" } });
    RETURN $checked_bad.error.code = "CONNECT_ADDRESS_LABEL_INVALID" AND $checked.ok AND $checked.data.address == { grant: "g-0" }
        AND $untouched IS NONE
        AND $consumed.ok AND $consumed.data.address == { shop: "boutique" } AND $consumed.data.token_labels == [{ name: "grant", pointer: "/grant" }]
        AND $consumed.data.hosts == { exact: [], suffixes: ["shop.lyxal.test"] }
        AND $refused.error.code = "CONNECT_ADDRESS_LABEL_INVALID";
};

-- test: retour accepté : connexion OAuth avec la boutique et l'étiquette rendue par le point de jeton, rendues pour la révocation
{
    LET $consumed = fn::connect_oauth_consume({ state_hash: string::repeat("5", 64), browser_hash: string::repeat("6", 64) });
    LET $completed = fn::connect_oauth_complete({ session: (SELECT VALUE second FROM ONLY passe:o), account_id: "shop-1", account_label: "Boutique", address: { grant: "g-1" } });
    LET $mode = fn::connect_definition_auth({ connector: "test_shop", major: 0, kind: "oauth2_code", connection: <string> $completed.data.connection.id });
    RETURN $consumed.ok AND $completed.ok AND $completed.data.connection.address == { shop: "boutique", grant: "g-1" }
        AND $mode.data.address == { shop: "boutique", grant: "g-1" }
        AND $mode.data.auth.revoke_url = "https://{shop}.shop.lyxal.test/admin/oauth/{grant}/revoke";
};

-- test: application Microsoft sans locataire : connexion d'application refusée ; locataire hors règle refusé
-- en tant que: admin
{
    LET $app = fn::connect_app_create({ tenant: "auth_organization:alpha", connector: "microsoft", label: "Graph", client_id: "lyxal-graph" });
    LET $without = fn::connect_connection_create({ tenant: "auth_organization:alpha", connector: "microsoft", auth_mode: "oauth2_client_credentials", label: "Locataire", app: <string> $app.data.id });
    fn::connect_app_update({ app: <string> $app.data.id, settings: { tenant: "pas un locataire !" } });
    LET $refused = fn::connect_connection_create({ tenant: "auth_organization:alpha", connector: "microsoft", auth_mode: "oauth2_client_credentials", label: "Locataire", app: <string> $app.data.id });
    fn::connect_app_update({ app: <string> $app.data.id, settings: { tenant: "8c1d2c7e-0b6a-4f5e-9a51-3c2d1e0f9a8b" } });
    LET $created = fn::connect_connection_create({ tenant: "auth_organization:alpha", connector: "microsoft", auth_mode: "oauth2_client_credentials", label: "Locataire", app: <string> $app.data.id });
    UPSERT passe:m SET connection = <string> $created.data.id;
    RETURN $without.error.code = "CONNECT_TENANT_REQUIRED" AND $without.error.details.fields.tenant == ["CORE_VALIDATION_REQUIRED"]
        AND $refused.error.code = "CONNECT_ADDRESS_LABEL_INVALID"
        AND $created.ok AND $created.data.address == {} AND $created.data.state = "pending";
};

-- test: connexion d'application : essai et « qui suis-je » du moyen (organisation), locataire rendu avec le contexte
-- en tant que: admin
{
    LET $connection = (SELECT VALUE connection FROM ONLY passe:m);
    LET $probe = fn::connect_operation_prepare({ tenant: "auth_organization:alpha", connection: $connection, test: true });
    LET $me = fn::connect_operation_prepare({ tenant: "auth_organization:alpha", connection: $connection, operation: "microsoft@0/me", test: true });
    RETURN $probe.ok AND $probe.data.operation = "organization_get" AND $probe.data.test_operation = "organization_get"
        AND $probe.data.whoami_operation = "organization_get" AND $probe.data.address == { tenant: "8c1d2c7e-0b6a-4f5e-9a51-3c2d1e0f9a8b" }
        AND $probe.data.auth.token_url = "https://login.microsoftonline.com/{tenant}/oauth2/v2.0/token"
        AND $me.error.code = "CONNECT_OPERATION_NOT_FOUND";
};

-- test: moyen d'authentification d'une connexion pour l'hôte : valeurs des étiquettes (renouvellement, révocation)
-- en tant que: robot
RETURN fn::connect_definition_auth({ connector: "microsoft", major: 0, kind: "oauth2_client_credentials", connection: (SELECT VALUE connection FROM ONLY passe:m) }).data.address
        == { tenant: "8c1d2c7e-0b6a-4f5e-9a51-3c2d1e0f9a8b" }
    AND fn::connect_definition_auth({ connector: "microsoft", major: 0, kind: "oauth2_client_credentials", whoami: true }).data.whoami.operation = "organization_get"
    AND fn::connect_definition_auth({ connector: "microsoft", major: 0, kind: "oauth2_code" }).data.address == {};

-- test: HTTP générique : nom de l'en-tête de la clé choisi par la connexion, contrôlé ; rendu avec le moyen
-- en tant que: admin
{
    LET $mode = { kind: "api_key_header", header: "x-api-key", header_config: "key_header" };
    LET $refused = fn::connect_connection_create({ tenant: "auth_organization:alpha", connector: "http", auth_mode: "api_key_header", label: "CRM", config: { base_url: "https://api.crm.exemple.test/v2", key_header: "X Clé" } });
    LET $created = fn::connect_connection_create({ tenant: "auth_organization:alpha", connector: "http", auth_mode: "api_key_header", label: "CRM", config: { base_url: "https://api.crm.exemple.test/v2", key_header: "x-crm-token" } });
    UPSERT passe:h SET connection = <string> $created.data.id;
    RETURN fn::connect_key_header_check($mode, { key_header: "x-crm-token" }) == { valid: true, by_field: {} }
        AND !fn::connect_key_header_check($mode, { key_header: "Authorization:" }).valid
        AND fn::connect_key_header_check({ kind: "bearer" }, { key_header: "!" }).valid
        AND $refused.error.code = "CONNECT_INVALID_PARAMETERS" AND $refused.error.details.fields["config.key_header"] != NONE
        AND $created.ok AND fn::connect_connection_update({ connection: <string> $created.data.id, config: { base_url: "https://api.crm.exemple.test/v2", key_header: "?" } }).error.code = "CONNECT_INVALID_PARAMETERS";
};

-- préparation: connexion HTTP générique activée (session système)
{
    fn::connect_connection_activate({ connection: (SELECT VALUE connection FROM ONLY passe:h) });
};

-- test: HTTP générique : l'en-tête choisi remplace celui des données dans le contexte d'un appel
-- en tant que: admin
{
    LET $connection = (SELECT VALUE connection FROM ONLY passe:h);
    LET $prepared = fn::connect_operation_prepare({ tenant: "auth_organization:alpha", connection: $connection, operation: "http@0/request", input: { method: "GET" } });
    RETURN $prepared.ok AND $prepared.data.auth.header = "x-crm-token" AND $prepared.data.apply = "api_key_header";
};
