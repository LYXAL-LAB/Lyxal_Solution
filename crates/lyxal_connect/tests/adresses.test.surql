-- lyxal-test: assertions
-- Gabarits d'adresses (décision L42, lot A2) : étiquettes config (boutique de test_shop), app
-- (locataire de l'application Microsoft, connexion client_credentials) et token (rendue par le
-- point de jeton) ; valeurs vérifiées par les règles du connecteur (moteur de lyxal_core),
-- gardées à part (address), fixées après la création, rendues avec le contexte d'un appel et du
-- moyen d'authentification ; essai et « qui suis-je » propres au moyen ; nom de l'en-tête de la
-- clé choisi par une connexion HTTP générique ; OAuth 2.0 du connecteur HTTP générique
-- (application propre à une connexion, adresses saisies vérifiées et relues contre les hôtes
-- permis, réglages fixés, supprimée avec sa connexion ou retirée jamais servie) ; aides internes
-- appelées directement.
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
    LET $schemes = { auth: ["none", "api_key_header", "api_key_query", "api_key_form", "basic", "bearer", "oauth2_code", "oauth2_client_credentials", "oauth2_jwt_bearer", "github_app_installation", "composite_key", "aws_sigv4"], apply: ["none", "api_key_header", "api_key_query", "api_key_form", "basic", "bearer", "composite_key", "aws_sigv4"], verification: ["hmac", "ed25519", "rsa_sha256", "shared_token"], handshake: ["slack_url_verification", "ms_graph_validation_token", "google_channel_sync", "meta_hub_challenge", "dropbox_challenge", "zoom_url_validation", "asana_hook_secret", "twitter_crc", "notion_verification_token"], encoder: ["mime_base64url", "multipart_related", "multipart_form_data", "form_brackets"], subscription: ["google_watch", "ms_graph_subscription", "stripe_webhook_endpoint", "github_hook", "shopify_webhook_subscription", "brevo_webhook", "qonto_webhook_subscription", "pennylane_webhook_subscription"], signature: ["http_signature_rsa_sha256"] };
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
        AND fn::connect_address_sample("https://{instance.*}.my.lyxal.test/services") = "https://x.my.lyxal.test/services"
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
    LET $second = fn::connect_oauth_begin({ tenant: "auth_organization:alpha", connector: "test_shop", state_hash: string::repeat("c", 64), browser_hash: string::repeat("d", 64), config: { shop: "boutique" }, label: "Boutique OAuth" });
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
    LET $consumed = fn::connect_oauth_consume({ state_hash: string::repeat("c", 64), browser_hash: string::repeat("d", 64) });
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


-- préparation: service d'identité du CRM permis (installation)
{
    UPSERT connect_settings:installation MERGE { http_allowed_hosts: { exact: ["api.crm.exemple.test", "sso.crm.exemple.test"], suffixes: [] } };
};

-- test: HTTP générique, application propre : organisation exigée, adresses vérifiées par le Core et les hôtes permis ; jamais choisie pour une autre connexion
-- en tant que: admin
{
    LET $sso = { authorize_url: "https://sso.crm.exemple.test/oauth/authorize", token_url: "https://sso.crm.exemple.test/oauth/token", revoke_url: "https://sso.crm.exemple.test/oauth/revoke", scopes: ["clients.read"] };
    LET $installation = fn::connect_app_create({ connector: "http", label: "CRM", client_id: "crm", settings: $sso });
    LET $plain = fn::connect_app_create({ tenant: "auth_organization:alpha", connector: "http", label: "CRM", client_id: "crm", settings: { token_url: "http://sso.crm.exemple.test/oauth/token" } });
    LET $unknown = fn::connect_app_create({ tenant: "auth_organization:alpha", connector: "http", label: "CRM", client_id: "crm", settings: { token_url: "https://sso.crm.exemple.test/oauth/token", region: "eu" } });
    LET $missing = fn::connect_app_create({ tenant: "auth_organization:alpha", connector: "http", label: "CRM", client_id: "crm", settings: { authorize_url: "https://sso.crm.exemple.test/oauth/authorize" } });
    LET $elsewhere = fn::connect_app_create({ tenant: "auth_organization:alpha", connector: "http", label: "CRM", client_id: "crm", settings: { token_url: "https://pirate.exemple.test/oauth/token" } });
    LET $code = fn::connect_app_create({ tenant: "auth_organization:alpha", connector: "http", label: "CRM", client_id: "crm-code", settings: $sso });
    LET $machine = fn::connect_app_create({ tenant: "auth_organization:alpha", connector: "http", label: "CRM robot", client_id: "crm-robot", settings: { token_url: "https://sso.crm.exemple.test/oauth/token", scopes: ["clients.read"], client_auth: "client_secret_post" } });
    UPSERT passe:g SET code = <string> $code.data.id, machine = <string> $machine.data.id;
    RETURN $installation.error.code = "CONNECT_INVALID_PARAMETERS" AND $installation.error.details.fields.tenant == ["CORE_VALIDATION_REQUIRED"]
        AND $plain.error.code = "CONNECT_INVALID_PARAMETERS" AND $plain.error.details.fields["settings.token_url"] != NONE
        AND $unknown.error.code = "CONNECT_INVALID_PARAMETERS"
        AND $missing.error.details.fields["settings.token_url"] == ["CORE_VALIDATION_REQUIRED"]
        AND $elsewhere.error.code = "CONNECT_DESTINATION_FORBIDDEN"
        AND $code.ok AND $code.data.dedicated AND $code.data.settings.client_auth = "client_secret_basic" AND $code.data.settings.pkce = "S256"
        AND $machine.ok AND $machine.data.dedicated
        AND fn::connect_user_chosen("http") AND fn::connect_oauth_entry(fn::connect_definition_current("http", 0), { kind: "oauth2_code" }, $machine.data).code = "CONNECT_INVALID_PARAMETERS"
        AND fn::connect_oauth_entry(fn::connect_definition_current("http", 0), { kind: "bearer" }, NONE).auth == { kind: "bearer" }
        AND fn::connect_app_choose(auth_organization:alpha, "http").code = "CONNECT_APP_NOT_CONFIGURED"
        AND fn::connect_app_chosen_check({ token_url: "https://sso.crm.exemple.test/t", scope_separator: "comma" }).value.scope_separator = "comma"
        AND !fn::connect_app_chosen_check({ token_url: "https://sso.crm.exemple.test/t", scope_separator: ";" }).valid
        AND fn::connect_app_chosen_allowed({ token_url: "https://sso.crm.exemple.test/t" }, auth_organization:alpha)
        AND !fn::connect_app_chosen_allowed({ token_url: "https://sso.crm.exemple.test/t", revoke_url: "https://pirate.exemple.test/r" }, auth_organization:alpha);
};

-- test: application propre : réglages fixés à la création ; suppression refusée (supprimée avec sa connexion)
-- en tant que: admin
{
    LET $app = (SELECT VALUE machine FROM ONLY passe:g);
    RETURN fn::connect_app_update({ app: $app, settings: { token_url: "https://sso.crm.exemple.test/autre" } }).error.details.fields.settings == ["CORE_VALIDATION_NOT_ALLOWED"]
        AND fn::connect_app_update({ app: $app, label: "CRM machine" }).ok
        AND fn::connect_app_delete({ app: $app }).error.details.fields.app == ["CORE_VALIDATION_NOT_ALLOWED"]
        AND fn::connect_app_get({ app: $app }).data.settings.token_url = "https://sso.crm.exemple.test/oauth/token";
};

-- test: application propre : adresses saisies modifiées directement, refusées par la table
-- en tant que: admin
-- attendu-erreur: CONNECT_WRITE_FORBIDDEN
UPDATE <record> (SELECT VALUE machine FROM ONLY passe:g) SET settings.token_url = "https://pirate.exemple.test/oauth/token";

-- test: connexion d'application (client_credentials) avec son application propre : application exigée, une seule connexion
-- en tant que: admin
{
    LET $app = (SELECT VALUE machine FROM ONLY passe:g);
    LET $base = { base_url: "https://api.crm.exemple.test/v2" };
    LET $without = fn::connect_connection_create({ tenant: "auth_organization:alpha", connector: "http", auth_mode: "oauth2_client_credentials", label: "CRM robot", config: $base });
    LET $shared = fn::connect_connection_create({ tenant: "auth_organization:alpha", connector: "http", auth_mode: "oauth2_client_credentials", label: "CRM robot", config: $base, app: <string> (SELECT VALUE id FROM ONLY connect_app WHERE connector = "test_shop" LIMIT 1) });
    LET $created = fn::connect_connection_create({ tenant: "auth_organization:alpha", connector: "http", auth_mode: "oauth2_client_credentials", label: "CRM robot", config: $base, app: $app });
    LET $second = fn::connect_connection_create({ tenant: "auth_organization:alpha", connector: "http", auth_mode: "oauth2_client_credentials", label: "CRM robot 2", config: $base, app: $app });
    UPSERT passe:g MERGE { connection: <string> $created.data.id };
    RETURN $without.error.details.fields.app == ["CORE_VALIDATION_REQUIRED"]
        AND $shared.error.code = "CONNECT_APP_NOT_FOUND"
        AND $created.ok AND $created.data.state = "pending"
        AND $second.error.code = "CONNECT_APP_IN_USE";
};

-- préparation: connexion d'application HTTP générique activée (session système)
{
    fn::connect_connection_activate({ connection: (SELECT VALUE connection FROM ONLY passe:g) });
};

-- test: appel avec la connexion d'application : moyen effectif de l'application propre (adresse de jeton saisie, portées, authentification du client) rendu à Rust
-- en tant que: admin
{
    LET $prepared = fn::connect_operation_prepare({ tenant: "auth_organization:alpha", connection: (SELECT VALUE connection FROM ONLY passe:g), operation: "http@0/request", input: { method: "GET" } });
    RETURN $prepared.ok AND $prepared.data.destination = "user_chosen" AND $prepared.data.apply = "bearer"
        AND $prepared.data.auth.token_url = "https://sso.crm.exemple.test/oauth/token"
        AND $prepared.data.auth.default_scopes == ["clients.read"] AND $prepared.data.auth.client_auth = "client_secret_post"
        AND $prepared.data.base_url = "https://api.crm.exemple.test/v2";
};

-- préparation: service d'identité du CRM refusé par l'organisation
{
    UPSERT connect_settings:alpha MERGE { http_denied_hosts: { exact: ["sso.crm.exemple.test"], suffixes: [] } };
};

-- test: adresses saisies relues à chaque usage : hôte refusé depuis la création, appel et moyen refusés
-- en tant que: admin
{
    LET $prepared = fn::connect_operation_prepare({ tenant: "auth_organization:alpha", connection: (SELECT VALUE connection FROM ONLY passe:g), operation: "http@0/request", input: { method: "GET" } });
    RETURN $prepared.error.code = "CONNECT_DESTINATION_FORBIDDEN";
};

-- test: moyen pour l'hôte (renouvellement, révocation) : hôte refusé
-- en tant que: robot
RETURN fn::connect_definition_auth({ connector: "http", major: 0, kind: "oauth2_client_credentials", connection: (SELECT VALUE connection FROM ONLY passe:g) }).error.code = "CONNECT_DESTINATION_FORBIDDEN";

-- préparation: refus de l'organisation retiré
{
    UPDATE connect_settings:alpha SET http_denied_hosts = { exact: [], suffixes: [] };
};

-- test: autorisation : application propre exigée, réservée au connecteur à adresse choisie, jamais une application déjà servie ; adresse saisie rendue
-- en tant que: admin
{
    LET $code = (SELECT VALUE code FROM ONLY passe:g);
    LET $verifier = string::repeat("v", 43);
    LET $missing = fn::connect_oauth_begin({ tenant: "auth_organization:alpha", connector: "http", state_hash: string::repeat("a", 64), browser_hash: string::repeat("b", 64), code_verifier: $verifier });
    LET $declared = fn::connect_oauth_begin({ tenant: "auth_organization:alpha", connector: "test_shop", state_hash: string::repeat("a", 64), browser_hash: string::repeat("b", 64), config: { shop: "boutique" }, app: $code });
    LET $served = fn::connect_oauth_begin({ tenant: "auth_organization:alpha", connector: "http", state_hash: string::repeat("a", 64), browser_hash: string::repeat("b", 64), code_verifier: $verifier, app: (SELECT VALUE machine FROM ONLY passe:g) });
    LET $scope = fn::connect_oauth_begin({ tenant: "auth_organization:alpha", connector: "http", state_hash: string::repeat("a", 64), browser_hash: string::repeat("b", 64), code_verifier: $verifier, app: $code, scopes: ["admin"] });
    LET $config = fn::connect_oauth_begin({ tenant: "auth_organization:alpha", connector: "http", state_hash: string::repeat("a", 64), browser_hash: string::repeat("b", 64), code_verifier: $verifier, app: $code, config: "https://api.crm.exemple.test/v2" });
    LET $begun = fn::connect_oauth_begin({ tenant: "auth_organization:alpha", connector: "http", state_hash: string::repeat("7", 64), browser_hash: string::repeat("8", 64), code_verifier: $verifier, app: $code, label: "CRM", config: { base_url: "https://api.crm.exemple.test/v2" } });
    RETURN $missing.error.details.fields.app == ["CORE_VALIDATION_REQUIRED"]
        AND $declared.error.details.fields.app == ["CORE_VALIDATION_NOT_ALLOWED"]
        AND $served.error.code = "CONNECT_APP_IN_USE"
        AND $scope.error.details.fields.scopes == ["CONNECT_SCOPE_UNKNOWN"]
        AND $config.error.details.fields.config != NONE
        AND $begun.ok AND $begun.data.authorize.destination = "user_chosen"
        AND $begun.data.authorize.authorize_url = "https://sso.crm.exemple.test/oauth/authorize"
        AND $begun.data.authorize.client_id = "crm-code" AND $begun.data.authorize.scopes == ["clients.read"]
        AND $begun.data.authorize.pkce = "S256";
};

-- test: retour : moyen effectif de l'application désignée (échange du code), compte par défaut, connexion créée avec son application
{
    LET $consumed = fn::connect_oauth_consume({ state_hash: string::repeat("7", 64), browser_hash: string::repeat("8", 64) });
    LET $mode = fn::connect_definition_auth({ connector: "http", major: 0, kind: "oauth2_code", app: <string> $consumed.data.app });
    LET $alone = fn::connect_definition_auth({ connector: "http", major: 0, kind: "oauth2_code" });
    LET $completed = fn::connect_oauth_complete({ session: <string> $consumed.data.session, account_id: $mode.data.auth.account_default, scopes: ["clients.read"] });
    UPSERT passe:g MERGE { oauth: <string> $completed.data.connection.id };
    RETURN $consumed.ok AND $consumed.data.destination = "user_chosen" AND $consumed.data.app_client_id = "crm-code"
        AND $mode.data.destination = "user_chosen"
        AND $mode.data.auth.token_url = "https://sso.crm.exemple.test/oauth/token"
        AND $mode.data.auth.revoke_url = "https://sso.crm.exemple.test/oauth/revoke"
        AND $mode.data.auth.account_default = "app:" + <string> record::id($consumed.data.app)
        AND $alone.error.code = "CONNECT_APP_NOT_FOUND"
        AND $completed.ok AND $completed.data.connection.app == $consumed.data.app
        AND $completed.data.connection.config == { base_url: "https://api.crm.exemple.test/v2" }
        AND fn::connect_definition_auth({ connector: "http", major: 0, kind: "oauth2_code", connection: <string> $completed.data.connection.id }).data.auth.revoke_url = "https://sso.crm.exemple.test/oauth/revoke";
};

-- test: connexion OAuth du connecteur HTTP générique : adresse de base saisie au début, appel préparé vers elle
-- en tant que: admin
{
    LET $prepared = fn::connect_operation_prepare({ tenant: "auth_organization:alpha", connection: (SELECT VALUE oauth FROM ONLY passe:g), operation: "http@0/request", input: { method: "GET" } });
    LET $again = fn::connect_oauth_begin({ tenant: "auth_organization:alpha", connector: "http", connection: (SELECT VALUE oauth FROM ONLY passe:g), state_hash: string::repeat("6", 64), browser_hash: string::repeat("d", 64), code_verifier: string::repeat("v", 43), config: { base_url: "https://autre.exemple.test" } });
    RETURN $prepared.ok AND $prepared.data.base_url = "https://api.crm.exemple.test/v2" AND $prepared.data.apply = "bearer"
        AND $again.ok;
};

-- test: réautorisation : la configuration de la connexion est gardée
{
    LET $consumed = fn::connect_oauth_consume({ state_hash: string::repeat("6", 64), browser_hash: string::repeat("d", 64) });
    LET $completed = fn::connect_oauth_complete({ session: <string> $consumed.data.session, account_id: "app:" + <string> record::id($consumed.data.app), scopes: ["clients.read"] });
    RETURN $completed.ok AND $completed.data.connection.id == <record> (SELECT VALUE oauth FROM ONLY passe:g)
        AND $completed.data.connection.config == { base_url: "https://api.crm.exemple.test/v2" };
};

-- test: deux autorisations ouvertes avec la même application propre encore libre
-- en tant que: admin
{
    LET $app = fn::connect_app_create({ tenant: "auth_organization:alpha", connector: "http", label: "Double", client_id: "crm-double", settings: { authorize_url: "https://sso.crm.exemple.test/oauth/authorize", token_url: "https://sso.crm.exemple.test/oauth/token", account_id_pointer: "/user_id" } });
    LET $base = { base_url: "https://api.crm.exemple.test/v2" };
    LET $first = fn::connect_oauth_begin({ tenant: "auth_organization:alpha", connector: "http", state_hash: string::repeat("e", 64), browser_hash: string::repeat("f", 64), code_verifier: string::repeat("v", 43), app: <string> $app.data.id, config: $base });
    LET $second = fn::connect_oauth_begin({ tenant: "auth_organization:alpha", connector: "http", state_hash: string::repeat("9", 64), browser_hash: string::repeat("0", 64), code_verifier: string::repeat("v", 43), app: <string> $app.data.id, config: $base });
    UPSERT passe:g MERGE { double: <string> $app.data.id };
    RETURN $app.ok AND $first.ok AND $second.ok;
};

-- test: une seule connexion par application propre : la seconde autorisation conclue est refusée (CONNECT_APP_IN_USE), son issue notée ; application réservée par la connexion vivante (index unique)
{
    LET $one = fn::connect_oauth_consume({ state_hash: string::repeat("e", 64), browser_hash: string::repeat("f", 64) });
    LET $two = fn::connect_oauth_consume({ state_hash: string::repeat("9", 64), browser_hash: string::repeat("0", 64) });
    LET $first = fn::connect_oauth_complete({ session: <string> $one.data.session, account_id: "u-1", scopes: [] });
    LET $second = fn::connect_oauth_complete({ session: <string> $two.data.session, account_id: "u-2", scopes: [] });
    LET $app = <record> (SELECT VALUE double FROM ONLY passe:g);
    RETURN $first.ok AND $second.error.code = "CONNECT_APP_IN_USE"
        AND (SELECT VALUE outcome FROM ONLY $two.data.session) = "CONNECT_APP_IN_USE"
        AND (SELECT VALUE outcome FROM ONLY $one.data.session) = "completed"
        AND count(SELECT id FROM connect_connection WHERE app = $app) = 1
        AND (SELECT VALUE dedicated_app FROM ONLY $first.data.connection.id) == $app
        AND (SELECT VALUE dedicated_app FROM ONLY <record> (SELECT VALUE oauth FROM ONLY passe:g)) == <record> (SELECT VALUE code FROM ONLY passe:g);
};

-- test: connexion écrite directement sur une application propre sans la réserver : refusée par la table
-- en tant que: admin
-- attendu-erreur: CONNECT_WRITE_FORBIDDEN
CREATE connect_connection:intruse CONTENT { tenant: auth_organization:alpha, connector: "http", major: 0, auth_mode: "oauth2_client_credentials", app: <record> (SELECT VALUE double FROM ONLY passe:g), owner: auth_identity:admin, label: "Intruse", secret_path: "connect/connections/intruse/credentials", created_by: "auth_identity:admin" };

-- test: application propre : retrait réservé à la session système, à une application propre jamais servie
{
    LET $orphan = fn::connect_app_create({ tenant: "auth_organization:alpha", connector: "http", label: "Abandon", client_id: "abandon", settings: { token_url: "https://sso.crm.exemple.test/oauth/token" } });
    LET $discarded = fn::connect_app_discard({ app: <string> $orphan.data.id });
    LET $shared_cleanup = fn::connect_app_cleanup((SELECT * FROM ONLY connect_app WHERE connector = "test_shop" LIMIT 1));
    LET $shared = fn::connect_app_discard({ app: <string> (SELECT VALUE id FROM ONLY connect_app WHERE connector = "test_shop" LIMIT 1) });
    LET $served = fn::connect_app_discard({ app: (SELECT VALUE code FROM ONLY passe:g) });
    RETURN $discarded.ok AND !record::exists($orphan.data.id)
        AND $shared.error.code = "CONNECT_INVALID_PARAMETERS" AND $shared_cleanup == { done: false, code: "CONNECT_INVALID_PARAMETERS" }
        AND $served.error.code = "CONNECT_APP_IN_USE";
};

-- test: retrait d'une application propre refusé hors session système
-- en tant que: admin
RETURN fn::connect_app_discard({ app: (SELECT VALUE code FROM ONLY passe:g) }).error.code = "CONNECT_PERMISSION_DENIED";

-- test: connexion supprimée : son application propre supprimée avec ses secrets, retirée de la connexion
{
    LET $connection = (SELECT VALUE connection FROM ONLY passe:g);
    LET $app = <record> (SELECT VALUE machine FROM ONLY passe:g);
    LET $deleted = fn::connect_connection_delete({ connection: $connection });
    LET $destroyed = fn::connect_connection_secret_destroy({ connection: $connection });
    RETURN $deleted.ok AND $destroyed.ok AND $destroyed.data.secret_destroyed_at IS NOT NONE
        AND $destroyed.data.app IS NONE AND !record::exists($app)
        AND (SELECT VALUE dedicated_app FROM ONLY <record> $connection) IS NONE;
};

-- test: application propre jamais servie depuis plus d'un jour : retirée par la purge
{
    CREATE connect_app:abandonnee CONTENT { tenant: auth_organization:alpha, connector: "http", label: "Abandonnée", client_id: "x", settings: { token_url: "https://sso.crm.exemple.test/oauth/token" }, dedicated: true, secret_path: "connect/apps/abandonnee/client_secret", created_by: "system", created_at: time::now() - 2d };
    CREATE connect_app:recente CONTENT { tenant: auth_organization:alpha, connector: "http", label: "Récente", client_id: "y", settings: { token_url: "https://sso.crm.exemple.test/oauth/token" }, dedicated: true, secret_path: "connect/apps/recente/client_secret", created_by: "system" };
    LET $purged = fn::connect_purge_due({});
    RETURN $purged.ok AND !record::exists(connect_app:abandonnee) AND record::exists(connect_app:recente)
        AND record::exists(<record> (SELECT VALUE code FROM ONLY passe:g));
};

-- test: clé d'un compte extérieur : le même compte à deux environnements ou deux entreprises, deux connexions
{
    LET $key = |$address: any| fn::connect_account_key(auth_organization:alpha, "quickbooks", "personne-1", $address);
    LET $keys = [$key(NONE), $key({ environment: "production", realm_id: "1" }), $key({ environment: "sandbox", realm_id: "1" }), $key({ environment: "sandbox", realm_id: "2" })];
    RETURN $key({}) = "alpha|quickbooks|personne-1" AND $keys[0] = $key({})
        AND array::len(array::distinct($keys)) = 4 AND array::all($keys, |$k| string::starts_with($k, "alpha|quickbooks|personne-1"))
        AND $keys[2] = $key({ realm_id: "1", environment: "sandbox" });
};
