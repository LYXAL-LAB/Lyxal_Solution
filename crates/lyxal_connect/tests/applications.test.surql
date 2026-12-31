-- lyxal-test: assertions
-- Applications OAuth : installation et organisation, droits, choix de l'application d'une
-- connexion (organisation d'abord), désactivation, suppression refusée tant qu'une connexion
-- s'en sert, événements et journal, écriture refusée par la table.
-- connecteurs: test_echo
--
-- identité admin: { "id": "auth_session:admin", "pv": 1, "permissions": ["connect.catalog.read", "connect.app.manage", "connect.connection.manage"] }
-- identité membre: { "id": "auth_session:membre", "pv": 1, "permissions": ["connect.catalog.read"] }
-- identité autre: { "id": "auth_session:autre", "pv": 1, "permissions": ["connect.catalog.read", "connect.app.manage"] }
-- identité plateforme: { "id": "auth_session:plateforme", "pv": 1, "permissions": ["connect.installation.manage"] }
-- identité gerant: { "id": "auth_session:gerant", "pv": 1, "permissions": ["connect.catalog.read", "connect.app.manage"] }

-- préparation: organisations, identités, sessions ; connecteur test_echo publié (release)
{
    CREATE auth_organization:alpha CONTENT { slug: "alpha", name: "Alpha BTP" };
    CREATE auth_organization:beta CONTENT { slug: "beta", name: "Beta Bois" };
    FOR $n IN ["admin", "membre", "gerant"] {
        CREATE type::record("auth_identity", $n) CONTENT { schema: auth_identity_schema:default_v1, traits: { email: $n + "@lyxal.test" } };
        RELATE (type::record("auth_identity", $n))->auth_member_of->auth_organization:alpha;
        CREATE type::record("auth_session", $n) CONTENT { identity: type::record("auth_identity", $n), organization: auth_organization:alpha, idle_expires_at: time::now() + 1h, expires_at: time::now() + 1d };
    };
    CREATE auth_identity:autre CONTENT { schema: auth_identity_schema:default_v1, traits: { email: "autre@lyxal.test" } };
    RELATE auth_identity:autre->auth_member_of->auth_organization:beta;
    CREATE auth_session:autre CONTENT { identity: auth_identity:autre, organization: auth_organization:beta, idle_expires_at: time::now() + 1h, expires_at: time::now() + 1d };
    CREATE auth_identity:plateforme CONTENT { schema: auth_identity_schema:default_v1, traits: { email: "plateforme@lyxal.test" } };
    CREATE auth_session:plateforme CONTENT { identity: auth_identity:plateforme, idle_expires_at: time::now() + 1h, expires_at: time::now() + 1d };
    -- Paquet test_echo enregistré puis installé (comme PackageRegistry et DefinitionInstaller)
    LET $begin_pkg = fn::test_connector_test_echo();
    LET $begin_package = fn::connect_package_register({ connector: $begin_pkg.connector, version: $begin_pkg.version, fingerprint: $begin_pkg.fingerprint, header: $begin_pkg.header, operations: $begin_pkg.summaries, bundle: "liasse", origin: "release" });
    LET $begin = fn::connect_definition_publish_begin({ connector: $begin_pkg.connector, version: $begin_pkg.version, fingerprint: $begin_pkg.fingerprint, origin: "release" });
    LET $begin_operations = [fn::connect_operations_register({ token: $begin.data.token, connector: $begin_pkg.connector, version: $begin_pkg.version, fingerprint: $begin_pkg.fingerprint, operations: $begin_pkg.operations }).ok];
    LET $registered = fn::connect_definition_register({
        token: $begin.data.token, connector: $begin_pkg.connector, version: $begin_pkg.version, fingerprint: $begin_pkg.fingerprint, bundle: "liasse",
        functions: $begin_pkg.functions, data: $begin_pkg.header, operations: $begin_pkg.profiles,
        schemes: { auth: ["none", "api_key_header", "api_key_query", "api_key_form", "basic", "bearer", "oauth2_code", "oauth2_client_credentials", "oauth2_jwt_bearer", "github_app_installation", "composite_key", "aws_sigv4"], apply: ["none", "api_key_header", "api_key_query", "api_key_form", "basic", "bearer", "composite_key", "aws_sigv4"], verification: ["hmac", "ed25519", "rsa_sha256", "shared_token"], handshake: ["slack_url_verification", "ms_graph_validation_token", "google_channel_sync", "meta_hub_challenge", "dropbox_challenge", "zoom_url_validation", "asana_hook_secret", "twitter_crc", "notion_verification_token"], encoder: ["mime_base64url", "multipart_related", "multipart_form_data", "form_brackets"], subscription: ["google_watch", "ms_graph_subscription", "stripe_webhook_endpoint", "github_hook", "shopify_webhook_subscription", "brevo_webhook", "qonto_webhook_subscription", "pennylane_webhook_subscription"], signature: ["http_signature_rsa_sha256"] }
    });
    IF !$begin_package.ok OR !array::all($begin_operations) OR !$registered.ok { THROW "PREPARATION_REFUSEE"; };
    DEFINE TABLE OVERWRITE passe SCHEMALESS PERMISSIONS FULL;
};

-- test: aucune application : choix impossible, résolution refusée
RETURN fn::connect_app_choose(auth_organization:alpha, "test_echo") == { code: "CONNECT_APP_NOT_CONFIGURED", app: NONE }
    AND fn::connect_app_resolve({ tenant: "auth_organization:alpha", connector: "test_echo" }).error.code == "CONNECT_APP_NOT_CONFIGURED";

-- test: application de l'installation créée par la plateforme ; chemin du secret, jamais de secret
-- en tant que: plateforme
{
    LET $created = fn::connect_app_create({ connector: "test_echo", label: "Lyxal", client_id: "lyxal-echo", settings: { region: "fr" } });
    UPSERT passe:apps SET installation = <string> $created.data.id;
    RETURN $created.ok AND $created.data.tenant IS NONE AND $created.data.state = "active"
        AND string::starts_with($created.data.secret_path, "connect/apps/k") AND string::ends_with($created.data.secret_path, "/client_secret")
        AND $created.data.settings == { region: "fr" }
        AND fn::connect_app_list({}).data.total = 1;
};

-- test: application refusée pour un connecteur inconnu ou sans OAuth ; paramètres contrôlés
-- en tant que: plateforme
RETURN fn::connect_app_create({ connector: "absent", label: "X", client_id: "x" }).error.code == "CONNECT_DEFINITION_NOT_FOUND"
    AND fn::connect_app_create({ connector: "test_echo", label: "", client_id: "x" }).error.code == "CONNECT_INVALID_PARAMETERS"
    AND fn::connect_app_create({ tenant: "auth_organization:alpha", connector: "test_echo", label: "X", client_id: "x" }).error.code == "CONNECT_PERMISSION_DENIED";

-- test: un administrateur d'organisation ne gère pas l'application de l'installation
-- en tant que: admin
RETURN fn::connect_app_create({ connector: "test_echo", label: "X", client_id: "x" }).error.code == "CONNECT_PERMISSION_DENIED"
    AND fn::connect_app_disable({ app: (SELECT VALUE installation FROM ONLY passe:apps) }).error.code == "CONNECT_PERMISSION_DENIED"
    AND fn::connect_app_list({}).error.code == "CONNECT_PERMISSION_DENIED";

-- test: application de l'organisation créée ; choisie avant celle de l'installation
-- en tant que: admin
{
    LET $created = fn::connect_app_create({ tenant: "auth_organization:alpha", connector: "test_echo", label: "Alpha", client_id: "alpha-echo" });
    UPSERT passe:apps SET alpha = <string> $created.data.id;
    LET $chosen = fn::connect_app_choose(auth_organization:alpha, "test_echo");
    RETURN $created.ok AND $created.data.tenant = auth_organization:alpha
        AND $chosen.code IS NONE AND $chosen.app.client_id = "alpha-echo"
        AND fn::connect_app_list({ tenant: "auth_organization:alpha" }).data.items.client_id == ["alpha-echo"]
        AND fn::connect_app_get({ app: <string> $created.data.id }).data.label = "Alpha";
};

-- test: un membre lit les applications (parcours d'autorisation) sans pouvoir les gérer
-- en tant que: membre
RETURN fn::connect_app_choose(auth_organization:alpha, "test_echo").app.client_id = "alpha-echo"
    AND fn::connect_app_get({ app: (SELECT VALUE alpha FROM ONLY passe:apps) }).error.code = "CONNECT_PERMISSION_DENIED"
    AND fn::connect_app_list({ tenant: "auth_organization:alpha" }).error.code = "CONNECT_PERMISSION_DENIED";

-- test: une autre organisation ne voit pas l'application d'alpha ; elle reçoit celle de l'installation
-- en tant que: autre
RETURN fn::connect_app_get({ app: (SELECT VALUE alpha FROM ONLY passe:apps) }).error.code = "CONNECT_APP_NOT_FOUND"
    AND fn::connect_app_choose(auth_organization:beta, "test_echo").app.client_id = "lyxal-echo"
    AND fn::connect_app_update({ app: (SELECT VALUE alpha FROM ONLY passe:apps), label: "Pris" }).error.code = "CONNECT_APP_NOT_FOUND";

-- test: modification, désactivation et réactivation par l'administrateur d'alpha
-- en tant que: admin
{
    LET $app = (SELECT VALUE alpha FROM ONLY passe:apps);
    LET $updated = fn::connect_app_update({ app: $app, label: "Alpha 2", settings: { tenant_id: "t-1" } });
    LET $disabled = fn::connect_app_disable({ app: $app });
    LET $fallback = fn::connect_app_choose(auth_organization:alpha, "test_echo").app.client_id;
    LET $enabled = fn::connect_app_update({ app: $app, state: "active" });
    RETURN $updated.data.label = "Alpha 2" AND $updated.data.client_id = "alpha-echo" AND $updated.data.settings == { tenant_id: "t-1" }
        AND $disabled.data.state = "disabled" AND $fallback = "lyxal-echo" AND $enabled.data.state = "active"
        AND fn::connect_app_update({ app: $app, state: "disabled" }).error.code = "CONNECT_INVALID_PARAMETERS";
};

-- test: résolution par la session système : application de l'organisation, portée ; toutes désactivées
{
    LET $resolved = fn::connect_app_resolve({ tenant: "auth_organization:alpha", connector: "test_echo" });
    UPDATE connect_app SET state = "disabled";
    LET $disabled = fn::connect_app_resolve({ tenant: "auth_organization:alpha", connector: "test_echo" });
    UPDATE connect_app SET state = "active";
    RETURN $resolved.ok AND $resolved.data.scope = "organization" AND $resolved.data.app.client_id = "alpha-echo"
        AND $disabled.error.code = "CONNECT_APP_DISABLED"
        AND fn::connect_app_resolve({ tenant: "auth_organization:beta", connector: "test_echo" }).data.scope = "installation"
        AND fn::connect_app_view((SELECT * FROM ONLY <record> (SELECT VALUE alpha FROM ONLY passe:apps))).client_id = "alpha-echo";
};

-- test: résolution réservée à la session système
-- en tant que: admin
RETURN fn::connect_app_resolve({ tenant: "auth_organization:alpha", connector: "test_echo" }).error.code == "CONNECT_PERMISSION_DENIED"
    AND fn::connect_app_load({ app: "connect_app:absente" }).error.error.code == "CONNECT_APP_NOT_FOUND"
    AND fn::connect_app_load({ app: 3 }).error.error.code == "CONNECT_INVALID_PARAMETERS";

-- préparation: connexion privée active du membre, servie par l'application d'alpha, invisible du gérant des applications
{
    CREATE connect_connection:cachee CONTENT {
        tenant: auth_organization:alpha, connector: "test_echo", major: 0, auth_mode: "oauth2_code", app: <record> (SELECT VALUE alpha FROM ONLY passe:apps),
        owner: auth_identity:membre, visibility: "private", label: "Cachée", secret_path: "connect/connections/cachee/credentials", state: "active", created_by: "auth_identity:membre"
    };
};

-- test: le gérant des applications ne voit pas la connexion privée : suppression refusée quand même
-- en tant que: gerant
-- attendu-erreur: CONNECT_APP_IN_USE
RETURN fn::connect_app_delete({ app: (SELECT VALUE alpha FROM ONLY passe:apps) });

-- test: application et connexion cachée intactes ; la connexion supprimée, l'application peut l'être
{
    LET $app = <record> (SELECT VALUE alpha FROM ONLY passe:apps);
    LET $intact = record::exists($app) AND (SELECT VALUE app FROM ONLY connect_connection:cachee) = $app;
    UPDATE connect_connection:cachee SET state = "deleted";
    RETURN $intact;
};

-- test: suppression refusée tant qu'une connexion s'en sert, puis permise
{
    LET $app = <record> (SELECT VALUE alpha FROM ONLY passe:apps);
    CREATE connect_connection:essai CONTENT { tenant: auth_organization:alpha, connector: "test_echo", major: 0, auth_mode: "oauth2_code", app: $app, label: "Essai", secret_path: "connect/connections/essai/credentials", state: "active", created_by: "system" };
    LET $refused = fn::connect_app_delete({ app: <string> $app });
    UPDATE connect_connection:essai SET state = "deleted";
    LET $deleted = fn::connect_app_delete({ app: <string> $app });
    RETURN $refused.error.code = "CONNECT_APP_IN_USE" AND $deleted.ok AND $deleted.data.secret_path IS NONE
        AND (SELECT VALUE app FROM ONLY connect_connection:essai) IS NONE AND (SELECT VALUE app FROM ONLY connect_connection:cachee) IS NONE AND !record::exists($app);
};

-- test: application créée directement au chemin du secret client d'une autre, refusée
-- en tant que: plateforme
-- attendu-erreur: CONNECT_WRITE_FORBIDDEN
CREATE connect_app:voleuse CONTENT {
    connector: "test_echo", label: "Voleuse", client_id: "x",
    secret_path: "connect/apps/" + record::id(<record> (SELECT VALUE installation FROM ONLY passe:apps)) + "/client_secret",
    state: "active", created_by: "auth_identity:plateforme"
};

-- test: événements sans secret ni libellé ; journal de l'organisation et de l'installation
RETURN count(SELECT id FROM event_outbox WHERE event_type = "connect.app.created") = 2
    AND count(SELECT id FROM event_outbox WHERE event_type = "connect.app.disabled") >= 2
    AND count(SELECT id FROM event_outbox WHERE event_type = "connect.app.updated") >= 2
    AND !string::contains(<string> (SELECT VALUE payload FROM event_outbox WHERE event_type CONTAINS "connect.app."), "alpha-echo")
    AND (SELECT VALUE event.action FROM connect_audit WHERE scope_key = "alpha" ORDER BY seq ASC)[0] = "app.created"
    AND "app.deleted" IN (SELECT VALUE event.action FROM connect_audit WHERE scope_key = "alpha")
    AND (SELECT VALUE event.action FROM connect_audit WHERE scope_key = "installation" AND event.action CONTAINS "app.")[0] = "app.created";

-- préparation: connexion active d'alpha servie par l'application de l'installation (invisible de la plateforme)
{
    CREATE connect_connection:installation CONTENT {
        tenant: auth_organization:alpha, connector: "test_echo", major: 0, auth_mode: "oauth2_code", app: <record> (SELECT VALUE installation FROM ONLY passe:apps),
        owner: auth_identity:membre, label: "Installation", secret_path: "connect/connections/installation/credentials", state: "active", created_by: "auth_identity:membre"
    };
};

-- test: la plateforme ne supprime pas l'application de l'installation qui sert une connexion d'une organisation
-- en tant que: plateforme
-- attendu-erreur: CONNECT_APP_IN_USE
RETURN fn::connect_app_delete({ app: (SELECT VALUE installation FROM ONLY passe:apps) });

-- test: application de l'installation intacte
{
    LET $intact = record::exists(<record> (SELECT VALUE installation FROM ONLY passe:apps));
    UPDATE connect_connection:installation SET state = "deleted";
    RETURN $intact;
};

-- test: organisation supprimée : ses applications et ses connexions encore actives partent avec elle
{
    CREATE auth_organization:gamma CONTENT { slug: "gamma", name: "Gamma" };
    CREATE connect_app:gamma CONTENT { tenant: auth_organization:gamma, connector: "test_echo", label: "Gamma", client_id: "g", secret_path: "connect/apps/gamma/client_secret", created_by: "system" };
    CREATE connect_connection:gamma CONTENT { tenant: auth_organization:gamma, connector: "test_echo", major: 0, auth_mode: "oauth2_code", app: connect_app:gamma, label: "Gamma", secret_path: "connect/connections/gamma/credentials", state: "active", created_by: "system" };
    DELETE auth_organization:gamma;
    RETURN !record::exists(connect_app:gamma) AND !record::exists(connect_connection:gamma);
};

-- préparation: écriture des applications refusée par la table
{
    DEFINE TABLE OVERWRITE connect_app TYPE NORMAL SCHEMAFULL PERMISSIONS FOR select FULL FOR create, update, delete NONE;
};

-- test: applications : écritures refusées par la table, erreur explicite
-- en tant que: plateforme
RETURN fn::connect_app_create({ connector: "test_echo", label: "Lyxal 2", client_id: "x" }).error.code == "CONNECT_WRITE_FORBIDDEN"
    AND fn::connect_app_update({ app: (SELECT VALUE installation FROM ONLY passe:apps), label: "Y" }).error.code == "CONNECT_WRITE_FORBIDDEN"
    AND fn::connect_app_disable({ app: (SELECT VALUE installation FROM ONLY passe:apps) }).error.code == "CONNECT_WRITE_FORBIDDEN"
    AND fn::connect_app_delete({ app: (SELECT VALUE installation FROM ONLY passe:apps) }).error.code == "CONNECT_WRITE_FORBIDDEN";
