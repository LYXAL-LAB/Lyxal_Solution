-- lyxal-test: assertions
-- Authentifications du catalogue (PR A7, plan §5.7) avec le connecteur d'essai test_auth :
-- installation d'application GitHub (github_app_installation : identifiant de l'application
-- vérifié par le Core et gardé en clair, installation en étiquette d'adresse du point de jeton,
-- droit connect.connection.manage), clé composée (composite_key : noms des parties saisies
-- comparés aux parties déclarées, jamais leurs valeurs) et signature AWS SigV4 (aws_sigv4 :
-- région en étiquette d'adresse) ; contrôle des moyens à la publication ; garde de la table ;
-- contexte d'un appel rendu à Rust.
-- connecteurs: test_auth
--
-- identité admin: { "id": "auth_session:admin", "pv": 1, "permissions": ["connect.catalog.read", "connect.connection.read", "connect.connection.create", "connect.connection.use", "connect.connection.manage"] }
-- identité membre: { "id": "auth_session:membre", "pv": 1, "permissions": ["connect.catalog.read", "connect.connection.read", "connect.connection.create", "connect.connection.use"] }

-- préparation: organisation, identités, sessions ; connecteur test_auth installé (release)
{
    CREATE auth_organization:alpha CONTENT { slug: "alpha", name: "Alpha BTP" };
    FOR $n IN ["admin", "membre"] {
        CREATE type::record("auth_identity", $n) CONTENT { schema: auth_identity_schema:default_v1, traits: { email: $n + "@lyxal.test" } };
        RELATE (type::record("auth_identity", $n))->auth_member_of->auth_organization:alpha;
        CREATE type::record("auth_session", $n) CONTENT { identity: type::record("auth_identity", $n), organization: auth_organization:alpha, idle_expires_at: time::now() + 1h, expires_at: time::now() + 1d };
    };
    LET $schemes = { auth: ["none", "api_key_header", "api_key_query", "basic", "bearer", "oauth2_code", "oauth2_client_credentials", "oauth2_jwt_bearer", "github_app_installation", "composite_key", "aws_sigv4"], apply: ["none", "api_key_header", "api_key_query", "basic", "bearer", "composite_key", "aws_sigv4"], verification: ["hmac", "ed25519", "rsa_sha256", "shared_token"], handshake: ["slack_url_verification", "ms_graph_validation_token", "google_channel_sync", "meta_hub_challenge", "dropbox_challenge", "zoom_url_validation", "asana_hook_secret", "twitter_crc", "notion_verification_token"], encoder: ["mime_base64url", "multipart_related", "multipart_form_data", "form_brackets"], subscription: ["google_watch", "ms_graph_subscription", "stripe_webhook_endpoint", "github_hook", "shopify_webhook_subscription", "brevo_webhook", "qonto_webhook_subscription", "pennylane_webhook_subscription"] };
    LET $pkg = fn::test_connector_test_auth();
    LET $package = fn::connect_package_register({ connector: $pkg.connector, version: $pkg.version, fingerprint: $pkg.fingerprint, header: $pkg.header, operations: $pkg.summaries, bundle: "liasse", origin: "release" });
    LET $begin = fn::connect_definition_publish_begin({ connector: $pkg.connector, version: $pkg.version, fingerprint: $pkg.fingerprint, origin: "release" });
    LET $operations = fn::connect_operations_register({ token: $begin.data.token, connector: $pkg.connector, version: $pkg.version, fingerprint: $pkg.fingerprint, operations: $pkg.operations });
    LET $registered = fn::connect_definition_register({
        token: $begin.data.token, connector: $pkg.connector, version: $pkg.version, fingerprint: $pkg.fingerprint, bundle: "liasse",
        functions: $pkg.functions, data: $pkg.header, operations: $pkg.profiles, schemes: $schemes
    });
    IF !$package.ok OR !$operations.ok OR !$registered.ok { THROW "PREPARATION_REFUSEE"; };
    DEFINE TABLE OVERWRITE passe SCHEMALESS PERMISSIONS FULL;
    UPSERT passe:schemes CONTENT $schemes;
};

-- test: moyens déclarés : point de jeton de l'installation, parties et en-têtes, service et région ; étiquettes nécessaires
{
    LET $data = (fn::connect_definition_current("test_auth", 0)).data;
    LET $github = array::find($data.auth, |$a| $a.kind = "github_app_installation");
    LET $composite = array::find($data.auth, |$a| $a.kind = "composite_key");
    LET $aws = array::find($data.auth, |$a| $a.kind = "aws_sigv4");
    RETURN $github.token_url = "https://api.auth.lyxal.test/app/installations/{installation_id}/access_tokens" AND $github.apply = "bearer"
        AND $composite.parts == ["key", "token"] AND array::len($composite.headers) = 2
        AND $aws.service = "execute-api" AND $aws.region = "{region}"
        AND fn::connect_address_needed($data, $github) == ["installation_id"]
        AND fn::connect_address_needed($data, $composite) == []
        AND fn::connect_address_needed($data, $aws) == ["region"];
};

-- test: publication : application GitHub sans point de jeton, avec autorisation ou portées (par défaut ou offertes), ou à adresse choisie refusée ; clé composée et AWS sans point OAuth ; façon d'appliquer connue du binaire
{
    LET $pkg = fn::test_connector_test_auth();
    LET $schemes = (SELECT * OMIT id FROM ONLY passe:schemes);
    LET $check = |$data: object| fn::connect_definition_check({ data: $data, connector: "test_auth", version: "0.1.0", major: 0, operations: $pkg.profiles, schemes: $schemes });
    LET $with = |$entry: object| $check(object::extend($pkg.header, { auth: [$entry] }));
    LET $no_token = $with({ kind: "github_app_installation", apply: "bearer" });
    LET $authorize = $with({ kind: "github_app_installation", apply: "bearer", token_url: "https://api.auth.lyxal.test/t", authorize_url: "https://api.auth.lyxal.test/a" });
    LET $scopes = $with({ kind: "github_app_installation", apply: "bearer", token_url: "https://api.auth.lyxal.test/t", default_scopes: ["repo"] });
    LET $offered = $with({ kind: "github_app_installation", apply: "bearer", token_url: "https://api.auth.lyxal.test/t", offered_scopes: ["repo"] });
    LET $composite = $with({ kind: "composite_key", apply: "composite_key", token_url: "https://api.auth.lyxal.test/t" });
    LET $aws = $with({ kind: "aws_sigv4", apply: "aws_sigv4", revoke_url: "https://api.auth.lyxal.test/r" });
    LET $apply = $with({ kind: "composite_key", apply: "github_app_installation" });
    LET $chosen = $check(object::extend($pkg.header, { destination: "user_chosen", hosts: { exact: [], suffixes: [] }, base_url: NONE, address_labels: {}, auth: [{ kind: "github_app_installation", apply: "bearer" }] }));
    LET $declared = $check($pkg.header);
    RETURN $declared.valid
        AND $no_token.by_field["auth[0]"] == ["CONNECT_OAUTH_URLS_REQUIRED"]
        AND $authorize.by_field["auth[0]"] == ["CONNECT_OAUTH_URLS_FORBIDDEN"]
        AND $scopes.by_field["auth[0]"] == ["CONNECT_OAUTH_URLS_FORBIDDEN"]
        AND $offered.by_field["auth[0]"] == ["CONNECT_OAUTH_URLS_FORBIDDEN"]
        AND $composite.by_field["auth[0]"] == ["CONNECT_OAUTH_URLS_FORBIDDEN"]
        AND $aws.by_field["auth[0]"] == ["CONNECT_OAUTH_URLS_FORBIDDEN"]
        AND !$apply.valid
        AND "CONNECT_AUTH_MODE_UNSUPPORTED" IN $chosen.by_field["auth[0]"];
};

-- test: aide interne : application GitHub et parties d'une clé composée, droit exigé, autres moyens refusés
{
    LET $data = (fn::connect_definition_current("test_auth", 0)).data;
    LET $github = array::find($data.auth, |$a| $a.kind = "github_app_installation");
    LET $composite = array::find($data.auth, |$a| $a.kind = "composite_key");
    LET $p = { auth_mode: "github_app_installation", language: "fr", app_installation: { app_id: "123456" } };
    LET $client_id = { auth_mode: "github_app_installation", language: "fr", app_installation: { app_id: "Iv23li.AbCd" } };
    LET $parts = { auth_mode: "composite_key", language: "fr", credential_parts: ["token", "key"] };
    RETURN fn::connect_catalog_auth_check($p, $github, true, $p) == { app_installation: { app_id: "123456" } }
        AND fn::connect_catalog_auth_check($client_id, $github, true, $client_id) == { app_installation: { app_id: "Iv23li.AbCd" } }
        AND fn::connect_catalog_auth_check($p, $github, false, $p).error.error.code = "CONNECT_PERMISSION_DENIED"
        AND fn::connect_catalog_auth_check($parts, $composite, false, $parts) == { app_installation: NONE }
        AND fn::connect_catalog_auth_check({ auth_mode: "aws_sigv4", language: "fr" }, NONE, false, {}) == { app_installation: NONE };
};

-- test: création d'une connexion GitHub refusée à un membre sans connect.connection.manage
-- en tant que: membre
RETURN fn::connect_connection_create({ tenant: "auth_organization:alpha", connector: "test_auth", auth_mode: "github_app_installation", label: "Dépôts", config: { installation_id: "42" }, app_installation: { app_id: "123456" } }).error.code = "CONNECT_PERMISSION_DENIED";

-- test: création GitHub refusée : application absente, identifiant refusé par le Core, installation absente ou hors règle
-- en tant que: admin
{
    LET $create = |$extra: object| fn::connect_connection_create(object::extend({ tenant: "auth_organization:alpha", connector: "test_auth", auth_mode: "github_app_installation", label: "Dépôts", config: { installation_id: "42" } }, $extra));
    LET $absent = $create({});
    LET $app_id = $create({ app_installation: { app_id: "0123" } });
    LET $extra = $create({ app_installation: { app_id: "123456", private_key: "x" } });
    LET $installation = $create({ app_installation: { app_id: "123456" }, config: {} });
    LET $bad_installation = $create({ app_installation: { app_id: "123456" }, config: { installation_id: "../1" } });
    RETURN $absent.error.code = "CONNECT_INVALID_PARAMETERS" AND $absent.error.details.fields.app_installation == ["CORE_VALIDATION_REQUIRED"]
        AND $app_id.error.code = "CONNECT_APP_KEY_INVALID" AND $app_id.error.details.fields.app_id IS NOT NONE
        AND $extra.error.code = "CONNECT_APP_KEY_INVALID"
        AND $installation.error.code = "CONNECT_ADDRESS_LABEL_INVALID"
        AND $bad_installation.error.code = "CONNECT_ADDRESS_LABEL_INVALID" AND !string::contains(<string> $bad_installation, "../1")
        AND count(SELECT id FROM connect_connection WHERE auth_mode = "github_app_installation") = 0;
};

-- test: application GitHub et parties refusées pour un autre moyen
-- en tant que: admin
{
    LET $refused = fn::connect_connection_create({ tenant: "auth_organization:alpha", connector: "test_auth", auth_mode: "aws_sigv4", label: "AWS", config: { region: "eu-west-3" }, app_installation: { app_id: "123456" }, credential_parts: ["key"] });
    RETURN $refused.error.code = "CONNECT_INVALID_PARAMETERS"
        AND $refused.error.details.fields == { app_installation: ["CORE_VALIDATION_NOT_ALLOWED"], credential_parts: ["CORE_VALIDATION_NOT_ALLOWED"] };
};

-- test: connexion GitHub créée pending : application gardée en clair sans clé, installation gardée à part (address)
-- en tant que: admin
{
    LET $created = fn::connect_connection_create({ tenant: "auth_organization:alpha", connector: "test_auth", auth_mode: "github_app_installation", label: "Dépôts", config: { installation_id: "42" }, app_installation: { app_id: "123456" } });
    UPSERT passe:c SET github = <string> $created.data.id;
    RETURN $created.ok AND $created.data.state = "pending" AND $created.data.app_installation == { app_id: "123456" }
        AND $created.data.address == { installation_id: "42" } AND $created.data.config == {}
        AND $created.data.scopes == [] AND $created.data.service_account IS NONE;
};

-- test: clé composée : parties saisies exactement celles du moyen (ordre libre), sinon refus
-- en tant que: membre
{
    LET $create = |$parts: any| fn::connect_connection_create({ tenant: "auth_organization:alpha", connector: "test_auth", auth_mode: "composite_key", label: "Clé", credential_parts: $parts });
    LET $missing = $create(["key"]);
    LET $unknown = $create(["key", "autre"]);
    LET $twice = $create(["key", "key"]);
    LET $absent = fn::connect_connection_create({ tenant: "auth_organization:alpha", connector: "test_auth", auth_mode: "composite_key", label: "Clé" });
    LET $created = $create(["token", "key"]);
    UPSERT passe:c SET composite = <string> $created.data.id;
    RETURN $missing.error.code = "CONNECT_INVALID_PARAMETERS" AND $missing.error.details.fields.credential_parts IS NOT NONE
        AND $unknown.error.code = "CONNECT_INVALID_PARAMETERS"
        AND $twice.error.code = "CONNECT_INVALID_PARAMETERS"
        AND $absent.error.code = "CONNECT_INVALID_PARAMETERS"
        AND $created.ok AND $created.data.state = "pending" AND $created.data.app_installation IS NONE;
};

-- test: signature AWS : région vérifiée par la règle du connecteur et gardée à part
-- en tant que: membre
{
    LET $create = |$config: object| fn::connect_connection_create({ tenant: "auth_organization:alpha", connector: "test_auth", auth_mode: "aws_sigv4", label: "AWS", config: $config });
    LET $absent = $create({});
    LET $bad = $create({ region: "EU WEST" });
    LET $created = $create({ region: "eu-west-3" });
    UPSERT passe:c SET aws = <string> $created.data.id;
    RETURN $absent.error.code = "CONNECT_ADDRESS_LABEL_INVALID" AND $bad.error.code = "CONNECT_ADDRESS_LABEL_INVALID"
        AND $created.ok AND $created.data.address == { region: "eu-west-3" };
};

-- test: application GitHub fixée : la modification d'une connexion ne la change pas
-- en tant que: admin
{
    LET $connection = (SELECT VALUE github FROM ONLY passe:c);
    LET $refused = fn::connect_connection_update({ connection: $connection, app_installation: { app_id: "999" } });
    LET $installation = fn::connect_connection_update({ connection: $connection, config: { installation_id: "43" } });
    LET $label = fn::connect_connection_update({ connection: $connection, label: "Dépôts (Alpha)" });
    RETURN $refused.error.code = "CONNECT_INVALID_PARAMETERS" AND $installation.error.code = "CONNECT_ADDRESS_LABEL_INVALID"
        AND $label.ok AND $label.data.app_installation == { app_id: "123456" } AND $label.data.address == { installation_id: "42" };
};

-- test: écriture directe : application GitHub sur un autre moyen refusée par la table
-- en tant que: admin
-- attendu-erreur: CONNECT_WRITE_FORBIDDEN
CREATE connect_connection:direct_cle CONTENT { tenant: auth_organization:alpha, connector: "test_auth", major: 0, auth_mode: "composite_key", owner: auth_identity:admin, label: "X", secret_path: "connect/connections/direct_cle/credentials", created_by: "auth_identity:admin", app_installation: { app_id: "123456" } };

-- test: écriture directe : identifiant d'application refusé par le Core dans la garde de la table
-- en tant que: admin
-- attendu-erreur: CONNECT_WRITE_FORBIDDEN
CREATE connect_connection:direct_github CONTENT { tenant: auth_organization:alpha, connector: "test_auth", major: 0, auth_mode: "github_app_installation", owner: auth_identity:admin, label: "X", secret_path: "connect/connections/direct_github/credentials", created_by: "auth_identity:admin", app_installation: { app_id: "pas un identifiant" } };

-- test: écriture directe : connexion GitHub sans application refusée par la table
-- en tant que: admin
-- attendu-erreur: CONNECT_WRITE_FORBIDDEN
CREATE connect_connection:direct_vide CONTENT { tenant: auth_organization:alpha, connector: "test_auth", major: 0, auth_mode: "github_app_installation", owner: auth_identity:admin, label: "X", secret_path: "connect/connections/direct_vide/credentials", created_by: "auth_identity:admin" };

-- préparation: connexions activées par la session système (comme après leur essai)
{
    FOR $k IN ["github", "composite", "aws"] {
        LET $activated = fn::connect_connection_activate({ connection: (SELECT * FROM ONLY passe:c)[$k] });
        IF !$activated.ok { THROW "PREPARATION_REFUSEE"; };
    };
};

-- test: préparation d'un appel : application GitHub, façon d'appliquer et valeurs des étiquettes rendues à Rust, jamais de clé
-- en tant que: admin
{
    LET $c = (SELECT * FROM ONLY passe:c);
    LET $prepare = |$connection: string| fn::connect_operation_prepare({ tenant: "auth_organization:alpha", connection: $connection, operation: "test_auth@0/me_get" });
    LET $github = $prepare($c.github);
    LET $composite = $prepare($c.composite);
    LET $aws = $prepare($c.aws);
    RETURN $github.ok AND $github.data.auth_mode = "github_app_installation" AND $github.data.apply = "bearer"
        AND $github.data.app_installation == { app_id: "123456" } AND $github.data.address == { installation_id: "42" }
        AND $github.data.auth.token_url = "https://api.auth.lyxal.test/app/installations/{installation_id}/access_tokens"
        AND $composite.ok AND $composite.data.apply = "composite_key" AND $composite.data.auth.parts == ["key", "token"] AND $composite.data.app_installation IS NONE
        AND $aws.ok AND $aws.data.apply = "aws_sigv4" AND $aws.data.auth.service = "execute-api" AND $aws.data.address == { region: "eu-west-3" };
};
