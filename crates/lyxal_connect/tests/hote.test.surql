-- lyxal-test: assertions
-- Appui de l'hôte (PR 2) : moyen d'authentification d'une version en service, issue d'une
-- révocation chez le fournisseur notée au journal, résumé de la sonde de santé ; tâches du
-- planificateur déclarées ; droits (session système ou connect.worker seulement).
-- connecteurs: test_echo
--
-- identité membre: { "id": "auth_session:membre", "pv": 1, "permissions": ["connect.catalog.read", "connect.connection.read", "connect.connection.create", "connect.connection.use"] }
-- identité robot: { "id": "auth_session:robot", "pv": 1, "permissions": ["connect.worker"] }

-- préparation: organisation, identités, sessions ; connecteur test_echo publié (release) ; une connexion
{
    CREATE auth_organization:alpha CONTENT { slug: "alpha", name: "Alpha BTP" };
    CREATE auth_identity:membre CONTENT { schema: auth_identity_schema:default_v1, traits: { email: "membre@lyxal.test" } };
    RELATE auth_identity:membre->auth_member_of->auth_organization:alpha;
    CREATE auth_session:membre CONTENT { identity: auth_identity:membre, organization: auth_organization:alpha, idle_expires_at: time::now() + 1h, expires_at: time::now() + 1d };
    CREATE auth_identity:robot CONTENT { schema: auth_identity_schema:default_v1, traits: { email: "robot@lyxal.test" } };
    CREATE auth_session:robot CONTENT { identity: auth_identity:robot, idle_expires_at: time::now() + 1h, expires_at: time::now() + 1d };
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

-- préparation: connexion par jeton du membre
-- en tant que: membre
{
    LET $created = fn::connect_connection_create({ tenant: "auth_organization:alpha", connector: "test_echo", auth_mode: "bearer", label: "Écho" });
    UPSERT passe:c SET id_connexion = <string> $created.data.id;
};

-- test: tâches du planificateur déclarées par les seeds (handlers de lyxal-server), permission connect.worker
{
    LET $refresh = (SELECT * FROM ONLY scheduler_task:⟨connect.refresh⟩);
    LET $purge = (SELECT * FROM ONLY scheduler_task:⟨connect.purge⟩);
    LET $renew = (SELECT * FROM ONLY scheduler_task:⟨connect.webhook_renew⟩);
    RETURN $refresh.executor = "handler" AND $refresh.target = "connect.refresh" AND $refresh.permission = "connect.worker"
        AND $renew.executor = "handler" AND $renew.target = "connect.webhook_renew" AND $renew.permission = "connect.worker"
        AND $purge.executor = "handler" AND $purge.target = "connect.purge" AND $purge.permission = "connect.worker";
};

-- test: moyen OAuth de la version en service, sans secret
-- en tant que: robot
{
    LET $r = fn::connect_definition_auth({ connector: "test_echo", major: 0, kind: "oauth2_code" });
    RETURN $r.ok AND $r.data.version = "0.1.0" AND $r.data.fingerprint = fn::test_connector_test_echo().fingerprint
        AND $r.data.auth.token_url = "https://echo.lyxal.test/oauth/token"
        AND $r.data.auth.revoke_url = "https://echo.lyxal.test/oauth/revoke"
        AND $r.data.auth.token_fields.account_id = "/account/id"
        AND $r.data.hosts.exact = ["echo.lyxal.test"];
};

-- test: moyen absent, connecteur inconnu, paramètres invalides
{
    RETURN fn::connect_definition_auth({ connector: "test_echo", major: 0, kind: "oauth2_jwt_bearer" }).error.details.fields.kind = ["CONNECT_AUTH_MODE_UNSUPPORTED"]
        AND fn::connect_definition_auth({ connector: "absent", major: 0, kind: "oauth2_code" }).error.code = "CONNECT_DEFINITION_NOT_FOUND"
        AND fn::connect_definition_auth({ connector: "test_echo", major: 0, kind: "bearer" }).error.code = "CONNECT_INVALID_PARAMETERS"
        AND fn::connect_definition_auth({ connector: "test_echo", kind: "oauth2_code" }).error.code = "CONNECT_INVALID_PARAMETERS";
};

-- test: un membre n'appelle aucune fonction de l'hôte
-- en tant que: membre
{
    LET $c = (SELECT VALUE id_connexion FROM ONLY passe:c);
    RETURN fn::connect_definition_auth({ connector: "test_echo", major: 0, kind: "oauth2_code" }).error.code = "CONNECT_PERMISSION_DENIED"
        AND fn::connect_connection_remote_revoke_record({ connection: $c, outcome: "revoked" }).error.code = "CONNECT_PERMISSION_DENIED"
        AND fn::connect_health({}).error.code = "CONNECT_PERMISSION_DENIED";
};

-- test: le compte de service n'écrit pas le journal de révocation (session système seulement)
-- en tant que: robot
RETURN fn::connect_connection_remote_revoke_record({ connection: (SELECT VALUE id_connexion FROM ONLY passe:c), outcome: "revoked" }).error.code = "CONNECT_PERMISSION_DENIED";

-- test: issue d'une révocation chez le fournisseur notée au journal, sans détail sensible
{
    LET $c = (SELECT VALUE id_connexion FROM ONLY passe:c);
    LET $ok = fn::connect_connection_remote_revoke_record({ connection: $c, outcome: "revoked" });
    LET $failed = fn::connect_connection_remote_revoke_record({ connection: $c, outcome: "failed", code: "CONNECT_REMOTE_UNAVAILABLE" });
    RETURN $ok.ok AND $failed.ok AND $failed.data.seq = $ok.data.seq + 1
        AND fn::connect_connection_remote_revoke_record({ connection: $c, outcome: "autre" }).error.code = "CONNECT_INVALID_PARAMETERS"
        AND fn::connect_connection_remote_revoke_record({ connection: "connect_connection:absente", outcome: "revoked" }).error.code = "CONNECT_CONNECTION_NOT_FOUND";
};

-- test: entrées du journal de révocation
{
    LET $e = (SELECT VALUE event FROM connect_audit WHERE scope_key = "alpha" AND event.action = "connection.remote_revoke" ORDER BY seq ASC);
    RETURN array::len($e) = 2 AND $e[0].outcome = "success" AND $e[0].details.outcome = "revoked"
        AND $e[1].outcome = "failure" AND $e[1].details.code = "CONNECT_REMOTE_UNAVAILABLE"
        AND fn::connect_audit_verify({ tenant: "auth_organization:alpha" }).data.valid;
};

-- test: résumé de la sonde : des nombres et le catalogue (aucun annoncé ici) seulement
-- en tant que: robot
{
    LET $h = fn::connect_health({});
    RETURN $h.ok AND $h.data = { catalog: NONE,
        connections_active: 0, refresh_exhausted: 0, reauth_required: 0, in_error: 0,
        refresh_overdue: 0, published_versions: 0, inbox_pending: 0, webhooks_overdue: 0,
        polls_active: 0, polls_overdue: 0, polls_failing: 0, remote_cleanups_pending: 0, remote_cleanups_overdue: 0
    } AND fn::connect_health({ autre: 1 }).error.code = "CONNECT_INVALID_PARAMETERS";
};

-- préparation: connexion active, puis abandonnée par la session système
{
    LET $c = <record> (SELECT VALUE id_connexion FROM ONLY passe:c);
    fn::connect_connection_activate({ connection: <string> $c, account_id: "compte-1" });
    UPDATE $c SET refresh_exhausted = true, state = "error";
};

-- test: la sonde compte la connexion abandonnée
{
    LET $h = fn::connect_health({}).data;
    RETURN $h.refresh_exhausted = 1 AND $h.in_error = 1 AND $h.connections_active = 0;
};
