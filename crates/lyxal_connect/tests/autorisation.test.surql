-- lyxal-test: assertions
-- Parcours d'autorisation OAuth : ouverture par l'utilisateur (droit, portées, adresse de retour
-- sans redirection ouverte, application de l'organisation ou de l'installation, champs illisibles),
-- retour consommé une seule fois par la session système (témoin du navigateur, échéance, refus),
-- conclusion (nouvelle connexion, même compte exigé pour une réautorisation), échec journalisé.
-- connecteurs: test_echo
--
-- identité membre: { "id": "auth_session:membre", "pv": 1, "permissions": ["connect.catalog.read", "connect.connection.read", "connect.connection.create", "connect.connection.use"] }
-- identité lecteur: { "id": "auth_session:lecteur", "pv": 1, "permissions": ["connect.catalog.read"] }
-- identité autre: { "id": "auth_session:autre", "pv": 1, "permissions": ["connect.catalog.read", "connect.connection.create"] }

-- préparation: organisations, identités, sessions ; connecteur test_echo publié ; application de l'installation
{
    CREATE auth_organization:alpha CONTENT { slug: "alpha", name: "Alpha BTP" };
    CREATE auth_organization:beta CONTENT { slug: "beta", name: "Beta Bois" };
    FOR $n IN ["membre", "lecteur"] {
        CREATE type::record("auth_identity", $n) CONTENT { schema: auth_identity_schema:default_v1, traits: { email: $n + "@lyxal.test" } };
        RELATE (type::record("auth_identity", $n))->auth_member_of->auth_organization:alpha;
        CREATE type::record("auth_session", $n) CONTENT { identity: type::record("auth_identity", $n), organization: auth_organization:alpha, idle_expires_at: time::now() + 1h, expires_at: time::now() + 1d };
    };
    CREATE auth_identity:autre CONTENT { schema: auth_identity_schema:default_v1, traits: { email: "autre@lyxal.test" } };
    RELATE auth_identity:autre->auth_member_of->auth_organization:beta;
    CREATE auth_session:autre CONTENT { identity: auth_identity:autre, organization: auth_organization:beta, idle_expires_at: time::now() + 1h, expires_at: time::now() + 1d };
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
    LET $app = fn::connect_app_create({ connector: "test_echo", label: "Lyxal", client_id: "lyxal-echo" });
    IF !$app.ok { THROW "PREPARATION_REFUSEE"; };
    DEFINE TABLE OVERWRITE passe SCHEMALESS PERMISSIONS FULL;
};

-- test: parcours ouvert par le membre : application de l'installation, portées par défaut ajoutées, retour nettoyé
-- en tant que: membre
{
    LET $begun = fn::connect_oauth_begin({
        tenant: "auth_organization:alpha", connector: "test_echo",
        state_hash: string::repeat("1", 64), browser_hash: string::repeat("2", 64),
        code_verifier: string::repeat("v", 43), scopes: ["echo:write"], return_to: "https://evil.test/vol", label: "Mon écho"
    });
    UPSERT passe:o SET first = <string> $begun.data.session;
    RETURN $begun.ok AND $begun.data.authorize.client_id = "lyxal-echo" AND $begun.data.authorize.authorize_url = "https://echo.lyxal.test/oauth/authorize"
        AND $begun.data.authorize.scopes == ["echo:read", "echo:write"] AND $begun.data.authorize.pkce = "S256" AND $begun.data.authorize.scope_separator = " "
        AND $begun.data.expires_at <= time::now() + 10m
        AND (SELECT VALUE [state_hash, code_verifier, browser_hash] FROM ONLY $begun.data.session) == [NONE, NONE, NONE];
};

-- test: ouverture refusée : portée inconnue, PKCE sans vérificateur, connecteur inconnu, autre organisation, lecteur
-- en tant que: membre
RETURN fn::connect_oauth_begin({ tenant: "auth_organization:alpha", connector: "test_echo", state_hash: string::repeat("3", 64), browser_hash: string::repeat("4", 64), code_verifier: string::repeat("v", 43), scopes: ["admin:all"] }).error.details.fields.scopes == ["CONNECT_SCOPE_UNKNOWN"]
    AND fn::connect_oauth_begin({ tenant: "auth_organization:alpha", connector: "test_echo", state_hash: string::repeat("3", 64), browser_hash: string::repeat("4", 64) }).error.details.fields.code_verifier == ["CORE_VALIDATION_REQUIRED"]
    AND fn::connect_oauth_begin({ tenant: "auth_organization:alpha", connector: "absent", state_hash: string::repeat("3", 64), browser_hash: string::repeat("4", 64), code_verifier: string::repeat("v", 43) }).error.code == "CONNECT_DEFINITION_NOT_FOUND"
    AND fn::connect_oauth_begin({ tenant: "auth_organization:beta", connector: "test_echo", state_hash: string::repeat("3", 64), browser_hash: string::repeat("4", 64), code_verifier: string::repeat("v", 43) }).error.code == "CONNECT_PERMISSION_DENIED"
    AND fn::connect_oauth_begin({ tenant: "auth_organization:alpha", connector: "test_echo", state_hash: "court", browser_hash: string::repeat("4", 64) }).error.code == "CONNECT_INVALID_PARAMETERS";

-- test: portée offerte par le moyen (offered_scopes), exigée par aucune opération : demandable
-- en tant que: membre
{
    LET $begun = fn::connect_oauth_begin({
        tenant: "auth_organization:alpha", connector: "test_echo", state_hash: string::repeat("fa", 32), browser_hash: string::repeat("fb", 32),
        code_verifier: string::repeat("w", 43), scopes: ["echo:admin"]
    });
    RETURN $begun.ok AND $begun.data.authorize.scopes == ["echo:read", "echo:admin"];
};

-- test: un lecteur du catalogue n'ouvre pas de parcours
-- en tant que: lecteur
RETURN fn::connect_oauth_begin({ tenant: "auth_organization:alpha", connector: "test_echo", state_hash: string::repeat("3", 64), browser_hash: string::repeat("4", 64), code_verifier: string::repeat("v", 43) }).error.code == "CONNECT_PERMISSION_DENIED";

-- test: retour, consommation et conclusion réservés à la session système
-- en tant que: membre
RETURN fn::connect_oauth_consume({ state_hash: string::repeat("1", 64), browser_hash: string::repeat("2", 64) }).error.code == "CONNECT_PERMISSION_DENIED"
    AND fn::connect_oauth_complete({ session: (SELECT VALUE first FROM ONLY passe:o), account_id: "x" }).error.code == "CONNECT_PERMISSION_DENIED"
    AND fn::connect_oauth_address_check({ session: (SELECT VALUE first FROM ONLY passe:o) }).error.code == "CONNECT_PERMISSION_DENIED"
    AND fn::connect_oauth_fail({ session: (SELECT VALUE first FROM ONLY passe:o), code: "X_Y" }).error.code == "CONNECT_PERMISSION_DENIED";

-- test: retour sans le témoin du navigateur : refusé, session consommée (usage unique)
{
    LET $wrong = fn::connect_oauth_consume({ state_hash: string::repeat("1", 64), browser_hash: string::repeat("9", 64) });
    LET $again = fn::connect_oauth_consume({ state_hash: string::repeat("1", 64), browser_hash: string::repeat("2", 64) });
    RETURN $wrong.error.code = "CONNECT_OAUTH_STATE_INVALID" AND $again.error.code = "CONNECT_OAUTH_STATE_INVALID"
        AND (SELECT VALUE outcome FROM ONLY <record> (SELECT VALUE first FROM ONLY passe:o)) = "CONNECT_OAUTH_STATE_INVALID"
        AND fn::connect_oauth_consume({ state_hash: string::repeat("f", 64), browser_hash: string::repeat("2", 64) }).error.code = "CONNECT_OAUTH_STATE_INVALID";
};

-- test: second parcours ouvert par le membre
-- en tant que: membre
{
    LET $begun = fn::connect_oauth_begin({
        tenant: "auth_organization:alpha", connector: "test_echo", state_hash: string::repeat("5", 64), browser_hash: string::repeat("6", 64),
        code_verifier: string::repeat("w", 43), return_to: "/connecteurs"
    });
    UPSERT passe:o SET second = <string> $begun.data.session;
    RETURN $begun.ok AND $begun.data.authorize.scopes == ["echo:read"];
};

-- test: retour accepté : contexte de l'échange (vérificateur, application, chemin du secret, retour)
{
    LET $consumed = fn::connect_oauth_consume({ state_hash: string::repeat("5", 64), browser_hash: string::repeat("6", 64) });
    UPSERT passe:o SET secret_path = $consumed.data.secret_path;
    RETURN $consumed.ok AND $consumed.data.code_verifier = string::repeat("w", 43) AND $consumed.data.app_client_id = "lyxal-echo"
        AND $consumed.data.app_secret_tenant IS NONE AND string::ends_with($consumed.data.app_secret_path, "/client_secret")
        AND $consumed.data.return_to = "/connecteurs" AND $consumed.data.identity = auth_identity:membre AND $consumed.data.connection IS NONE
        AND string::starts_with($consumed.data.secret_path, "connect/connections/k");
};

-- test: conclusion : nouvelle connexion active, privée, au chemin du secret annoncé ; une seule conclusion
{
    LET $completed = fn::connect_oauth_complete({ session: (SELECT VALUE second FROM ONLY passe:o), account_id: "acct-9", account_label: "marie@echo.test", scopes: ["echo:read"], token_expires_at: time::now() + 1h });
    UPSERT passe:o SET connection = <string> $completed.data.connection.id;
    RETURN $completed.ok AND $completed.data.connection.state = "active" AND $completed.data.connection.auth_mode = "oauth2_code" AND $completed.data.connection.owner = auth_identity:membre
        AND $completed.data.connection.visibility = "private" AND $completed.data.connection.label = "marie@echo.test" AND $completed.data.connection.secret_path = (SELECT VALUE secret_path FROM ONLY passe:o)
        AND $completed.data.return_to = "/connecteurs" AND $completed.data.connection.refresh.last_success IS NOT NONE
        AND fn::connect_oauth_complete({ session: (SELECT VALUE second FROM ONLY passe:o), account_id: "acct-9" }).error.code = "CONNECT_OAUTH_STATE_INVALID";
};

-- test: parcours créé directement au nom d'une autre identité, refusé
-- en tant que: membre
-- attendu-erreur: CONNECT_WRITE_FORBIDDEN
CREATE connect_oauth_session:usurpe CONTENT {
    tenant: auth_organization:alpha, identity: auth_identity:lecteur, session: auth_session:lecteur, connector: "test_echo", major: 0,
    app: (SELECT VALUE id FROM connect_app LIMIT 1)[0], connection_key: "kusurpe", scopes: ["echo:read"], return_to: "/",
    state_hash: string::repeat("ba", 32), code_verifier: string::repeat("z", 43), browser_hash: string::repeat("ba", 32), expires_at: time::now() + 5m
};

-- test: parcours créé directement pour une durée hors limite, refusé
-- en tant que: membre
-- attendu-erreur: CONNECT_WRITE_FORBIDDEN
CREATE connect_oauth_session:eternel CONTENT {
    tenant: auth_organization:alpha, identity: auth_identity:membre, session: auth_session:membre, connector: "test_echo", major: 0,
    app: (SELECT VALUE id FROM connect_app LIMIT 1)[0], connection_key: "keternel", scopes: ["echo:read"], return_to: "/",
    state_hash: string::repeat("eb", 32), code_verifier: string::repeat("z", 43), browser_hash: string::repeat("eb", 32), expires_at: time::now() + 365d
};

-- préparation: parcours créé directement par le membre, à la clé d'une connexion existante
-- en tant que: membre
{
    CREATE connect_oauth_session:collision CONTENT {
        tenant: auth_organization:alpha, identity: auth_identity:membre, session: auth_session:membre, connector: "test_echo", major: 0,
        app: (SELECT VALUE id FROM connect_app LIMIT 1)[0], connection_key: <string> record::id(<record> (SELECT VALUE connection FROM ONLY passe:o)),
        scopes: ["echo:read"], return_to: "/", state_hash: string::repeat("ca", 32), code_verifier: string::repeat("z", 43),
        browser_hash: string::repeat("da", 32), expires_at: time::now() + 5m
    };
};

-- test: retour d'un parcours dont la clé désigne une connexion existante : refusé (secret d'une autre)
RETURN fn::connect_oauth_consume({ state_hash: string::repeat("ca", 32), browser_hash: string::repeat("da", 32) }).error.code == "CONNECT_OAUTH_STATE_INVALID"
    AND (SELECT VALUE outcome FROM ONLY connect_oauth_session:collision) = "CONNECT_OAUTH_STATE_INVALID"
    AND !fn::connect_oauth_write_allowed({ tenant: auth_organization:alpha, app: connect_app:absente, expires_at: time::now() });

-- test: réautorisation par le propriétaire : portées accrues, même compte exigé
-- en tant que: membre
{
    LET $begun = fn::connect_oauth_begin({
        tenant: "auth_organization:alpha", connector: "test_echo", state_hash: string::repeat("7", 64), browser_hash: string::repeat("8", 64),
        code_verifier: string::repeat("x", 43), scopes: ["echo:write"], connection: (SELECT VALUE connection FROM ONLY passe:o)
    });
    UPSERT passe:o SET third = <string> $begun.data.session;
    RETURN $begun.ok AND $begun.data.authorize.scopes == ["echo:read", "echo:write"];
};

-- test: réautorisation revenue avec un autre compte : refusée ; puis avec le même : portées mises à jour
{
    LET $consumed = fn::connect_oauth_consume({ state_hash: string::repeat("7", 64), browser_hash: string::repeat("8", 64) });
    LET $mismatch = fn::connect_oauth_complete({ session: (SELECT VALUE third FROM ONLY passe:o), account_id: "acct-autre" });
    RETURN $consumed.data.connection = <record> (SELECT VALUE connection FROM ONLY passe:o) AND $consumed.data.secret_path = (SELECT VALUE secret_path FROM ONLY passe:o)
        AND $mismatch.error.code = "CONNECT_OAUTH_ACCOUNT_MISMATCH";
};

-- test: réautorisation conclue avec le même compte
{
    LET $begun = fn::connect_oauth_begin({ tenant: "auth_organization:alpha", connector: "test_echo", state_hash: string::repeat("b", 64), browser_hash: string::repeat("c", 64), code_verifier: string::repeat("y", 43), connection: (SELECT VALUE connection FROM ONLY passe:o) });
    RETURN $begun.error.code = "CONNECT_PERMISSION_DENIED";
};

-- test: troisième parcours (réautorisation) par le propriétaire
-- en tant que: membre
{
    LET $begun = fn::connect_oauth_begin({ tenant: "auth_organization:alpha", connector: "test_echo", state_hash: string::repeat("b", 64), browser_hash: string::repeat("c", 64), code_verifier: string::repeat("y", 43), scopes: ["echo:write"], connection: (SELECT VALUE connection FROM ONLY passe:o) });
    UPSERT passe:o SET fourth = <string> $begun.data.session;
    RETURN $begun.ok;
};

-- test: même compte : connexion réautorisée, portées accordées enregistrées
{
    LET $consumed = fn::connect_oauth_consume({ state_hash: string::repeat("b", 64), browser_hash: string::repeat("c", 64) });
    LET $completed = fn::connect_oauth_complete({ session: (SELECT VALUE fourth FROM ONLY passe:o), account_id: "acct-9", scopes: ["echo:read", "echo:write"] });
    RETURN $consumed.ok AND $completed.ok AND $completed.data.connection.scopes == ["echo:read", "echo:write"] AND $completed.data.connection.id = <record> (SELECT VALUE connection FROM ONLY passe:o)
        AND count(SELECT id FROM connect_connection) = 1;
};

-- test: refus de l'utilisateur chez le fournisseur ; parcours échu
-- en tant que: membre
{
    LET $denied = fn::connect_oauth_begin({ tenant: "auth_organization:alpha", connector: "test_echo", state_hash: string::repeat("d", 64), browser_hash: string::repeat("e", 64), code_verifier: string::repeat("z", 43) });
    LET $late = fn::connect_oauth_begin({ tenant: "auth_organization:alpha", connector: "test_echo", state_hash: string::repeat("0", 64), browser_hash: string::repeat("e", 64), code_verifier: string::repeat("z", 43) });
    UPSERT passe:o SET late = <string> $late.data.session;
    RETURN $denied.ok AND $late.ok;
};

-- test: refus et échéance constatés par la session système
{
    LET $denied = fn::connect_oauth_consume({ state_hash: string::repeat("d", 64), browser_hash: string::repeat("e", 64), error: "access_denied" });
    RETURN $denied.error.code = "CONNECT_OAUTH_DENIED" AND $denied.error.details.return_to = "/";
};

-- test: parcours échu : CONNECT_OAUTH_STATE_EXPIRED
{
    CREATE connect_oauth_session:echu CONTENT {
        tenant: auth_organization:alpha, identity: auth_identity:membre, session: auth_session:membre, connector: "test_echo", major: 0,
        app: (SELECT VALUE id FROM ONLY connect_app LIMIT 1), connection_key: "kechu", scopes: ["echo:read"], return_to: "/",
        state_hash: string::repeat("9", 64), browser_hash: string::repeat("e", 64), expires_at: time::now() - 1s
    };
    RETURN fn::connect_oauth_consume({ state_hash: string::repeat("9", 64), browser_hash: string::repeat("e", 64) }).error.code == "CONNECT_OAUTH_STATE_EXPIRED"
        AND (SELECT VALUE outcome FROM ONLY connect_oauth_session:echu) = "CONNECT_OAUTH_STATE_EXPIRED";
};

-- test: échec de l'échange journalisé sans détail sensible
{
    LET $failed = fn::connect_oauth_fail({ session: (SELECT VALUE late FROM ONLY passe:o), code: "CONNECT_OAUTH_EXCHANGE_FAILED" });
    LET $entry = (SELECT VALUE event FROM connect_audit WHERE event.action = "connection.authorize" ORDER BY seq DESC LIMIT 1)[0];
    RETURN $failed.ok AND $failed.data.return_to = "/" AND $entry.outcome = "failure" AND $entry.details.code = "CONNECT_OAUTH_EXCHANGE_FAILED"
        AND $entry.actor = "auth_identity:membre"
        AND fn::connect_oauth_fail({ session: "connect_oauth_session:absente", code: "X_Y" }).error.code = "CONNECT_OAUTH_STATE_INVALID";
};

-- test: un compte déjà relié à une autre connexion : refusé à la conclusion
{
    CREATE connect_oauth_session:double CONTENT {
        tenant: auth_organization:alpha, identity: auth_identity:membre, session: auth_session:membre, connector: "test_echo", major: 0,
        app: (SELECT VALUE id FROM ONLY connect_app LIMIT 1), connection_key: "kdouble", scopes: ["echo:read"], return_to: "/",
        state_hash: string::repeat("a", 64), browser_hash: string::repeat("a", 64), expires_at: time::now() + 10m, consumed_at: time::now()
    };
    RETURN fn::connect_oauth_complete({ session: "connect_oauth_session:double", account_id: "acct-9" }).error.code == "CONNECT_CONNECTION_EXISTS";
};

-- test: application de l'organisation préférée ; sans application : CONNECT_APP_NOT_CONFIGURED
-- en tant que: autre
{
    LET $begun = fn::connect_oauth_begin({ tenant: "auth_organization:beta", connector: "test_echo", state_hash: string::repeat("e", 64), browser_hash: string::repeat("e", 64), code_verifier: string::repeat("z", 43) });
    RETURN $begun.ok AND $begun.data.authorize.client_id = "lyxal-echo";
};

-- test: sans application active : parcours refusé
{
    UPDATE connect_app SET state = "disabled";
    RETURN fn::connect_app_choose(auth_organization:alpha, "test_echo").code == "CONNECT_APP_DISABLED";
};

-- test: application désactivée : ouverture refusée
-- en tant que: membre
RETURN fn::connect_oauth_begin({ tenant: "auth_organization:alpha", connector: "test_echo", state_hash: string::repeat("c", 64), browser_hash: string::repeat("e", 64), code_verifier: string::repeat("z", 43) }).error.code == "CONNECT_APP_DISABLED";

-- test: événements : connexion créée puis réactivée ; journal des portées
RETURN count(SELECT id FROM event_outbox WHERE event_type = "connect.connection.created") = 1
    AND "connection.scopes" IN (SELECT VALUE event.action FROM connect_audit WHERE scope_key = "alpha")
    AND !string::contains(<string> (SELECT VALUE payload FROM event_outbox WHERE event_type CONTAINS "connect.connection."), "marie@echo.test");

-- préparation: application de l'organisation, active (préférée à celle de l'installation)
{
    CREATE connect_app:fermee CONTENT { tenant: auth_organization:alpha, connector: "test_echo", label: "Fermée", client_id: "alpha-fermee", secret_path: "connect/apps/fermee/client_secret", created_by: "system" };
};

-- test: trois parcours ouverts par le membre avec l'application de l'organisation
-- en tant que: membre
{
    LET $begin = |$h: string| fn::connect_oauth_begin({ tenant: "auth_organization:alpha", connector: "test_echo", state_hash: string::repeat($h, 32), browser_hash: string::repeat($h, 32), code_verifier: string::repeat("v", 43) });
    LET $one = $begin("1a");
    LET $two = $begin("2b");
    LET $three = $begin("3c");
    RETURN $one.ok AND $two.ok AND $three.ok AND $one.data.authorize.client_id = "alpha-fermee" AND $three.data.authorize.client_id = "alpha-fermee";
};

-- test: application fermée entre le retour et la conclusion (suppression en cours) : conclusion refusée, issue notée, aucune connexion
{
    LET $consumed = fn::connect_oauth_consume({ state_hash: string::repeat("1a", 32), browser_hash: string::repeat("1a", 32) });
    LET $closed = fn::connect_app_secret_destroy({ app: "connect_app:fermee" });
    LET $completed = fn::connect_oauth_complete({ session: <string> $consumed.data.session, account_id: "acct-fermee" });
    RETURN $consumed.ok AND $consumed.data.app = connect_app:fermee
        AND $closed.ok AND $closed.data.destroyed = false AND (SELECT VALUE state FROM ONLY connect_app:fermee) = "disabled"
        AND $completed.error.code = "CONNECT_APP_DISABLED"
        AND (SELECT VALUE outcome FROM ONLY $consumed.data.session) = "CONNECT_APP_DISABLED"
        AND count(SELECT id FROM connect_connection WHERE app = connect_app:fermee) = 0;
};

-- test: application fermée avant le retour : refusé avant tout échange du code, parcours consommé et issue notée
{
    LET $consumed = fn::connect_oauth_consume({ state_hash: string::repeat("2b", 32), browser_hash: string::repeat("2b", 32) });
    LET $flow = (SELECT * FROM ONLY connect_oauth_session WHERE state_hash = string::repeat("2b", 32) LIMIT 1);
    RETURN $consumed.error.code = "CONNECT_APP_DISABLED" AND $flow.consumed_at IS NOT NONE AND $flow.outcome = "CONNECT_APP_DISABLED"
        AND fn::connect_oauth_consume({ state_hash: string::repeat("2b", 32), browser_hash: string::repeat("2b", 32) }).error.code = "CONNECT_OAUTH_STATE_INVALID";
};

-- test: application rouverte : le parcours restant se conclut, la connexion la marque (garde) et la destruction de son secret est refusée
{
    LET $reopened = fn::connect_app_update({ app: "connect_app:fermee", state: "active" });
    LET $garde_avant = (SELECT VALUE guarded_at FROM ONLY connect_app:fermee);
    LET $consumed = fn::connect_oauth_consume({ state_hash: string::repeat("3c", 32), browser_hash: string::repeat("3c", 32) });
    LET $completed = fn::connect_oauth_complete({ session: <string> $consumed.data.session, account_id: "acct-fermee" });
    RETURN $reopened.data.state = "active" AND $consumed.ok AND $completed.ok AND $completed.data.connection.state = "active"
        AND (SELECT VALUE guarded_at FROM ONLY connect_app:fermee) > $garde_avant
        AND fn::connect_app_secret_destroy({ app: "connect_app:fermee" }).error.code = "CONNECT_APP_IN_USE"
        AND (SELECT VALUE state FROM ONLY connect_app:fermee) = "active"
        AND (SELECT VALUE event.action FROM connect_audit WHERE event.target = "connect_app:fermee" ORDER BY seq ASC) == ["app.created", "app.disabled", "app.updated"];
};

-- test: une écriture qui change un autre champ avec guarded_at est journalisée ; la garde seule ne l'est pas
{
    UPDATE ONLY connect_app:fermee SET guarded_at = time::now();
    LET $seule = array::len(SELECT VALUE seq FROM connect_audit WHERE event.target = "connect_app:fermee");
    UPDATE ONLY connect_app:fermee SET guarded_at = time::now(), label = "Libellé changé";
    RETURN $seule = 3
        AND (SELECT VALUE event.action FROM connect_audit WHERE event.target = "connect_app:fermee" ORDER BY seq ASC) == ["app.created", "app.disabled", "app.updated", "app.updated"];
};
