-- lyxal-test: assertions
-- Compte de service Google (lot A3, plan §5.3) : moyen oauth2_jwt_bearer du connecteur google ;
-- connexion créée par un administrateur d'organisation avec l'adresse du compte et l'identifiant
-- de sa clé (lus par l'hôte dans la clé JSON, vérifiés par le Core), l'utilisateur incarné
-- (délégation à l'échelle du domaine) et les portées choisies parmi celles du connecteur ;
-- compte de service fixé à la création (fonction et table) ; contexte d'un appel rendu à Rust
-- (compte, portées de la connexion) ; portées manquantes refusées avant tout appel (opération,
-- déclencheur par interrogation) ; contrôle du moyen à la publication ;
-- suppression.
-- connecteurs: google, test_echo
--
-- identité admin: { "id": "auth_session:admin", "pv": 1, "permissions": ["connect.catalog.read", "connect.connection.read", "connect.connection.create", "connect.connection.use", "connect.connection.manage", "connect.webhook.manage"] }
-- identité membre: { "id": "auth_session:membre", "pv": 1, "permissions": ["connect.catalog.read", "connect.connection.read", "connect.connection.create", "connect.connection.use"] }
-- identité robot: { "id": "auth_session:robot", "pv": 1, "permissions": ["connect.worker"] }

-- préparation: organisation, identités, sessions ; connecteurs google et test_echo installés (release)
{
    CREATE auth_organization:alpha CONTENT { slug: "alpha", name: "Alpha BTP" };
    FOR $n IN ["admin", "membre"] {
        CREATE type::record("auth_identity", $n) CONTENT { schema: auth_identity_schema:default_v1, traits: { email: $n + "@lyxal.test" } };
        RELATE (type::record("auth_identity", $n))->auth_member_of->auth_organization:alpha;
        CREATE type::record("auth_session", $n) CONTENT { identity: type::record("auth_identity", $n), organization: auth_organization:alpha, idle_expires_at: time::now() + 1h, expires_at: time::now() + 1d };
    };
    CREATE auth_identity:robot CONTENT { schema: auth_identity_schema:default_v1, traits: { email: "robot@lyxal.test" } };
    CREATE auth_session:robot CONTENT { identity: auth_identity:robot, idle_expires_at: time::now() + 1h, expires_at: time::now() + 1d };
    LET $schemes = { auth: ["none", "api_key_header", "api_key_query", "api_key_form", "basic", "bearer", "oauth2_code", "oauth2_client_credentials", "oauth2_jwt_bearer", "github_app_installation", "composite_key", "aws_sigv4"], apply: ["none", "api_key_header", "api_key_query", "api_key_form", "basic", "bearer", "composite_key", "aws_sigv4"], verification: ["hmac", "ed25519", "rsa_sha256", "shared_token"], handshake: ["slack_url_verification", "ms_graph_validation_token", "google_channel_sync", "meta_hub_challenge", "dropbox_challenge", "zoom_url_validation", "asana_hook_secret", "twitter_crc", "notion_verification_token"], encoder: ["mime_base64url", "multipart_related", "multipart_form_data", "form_brackets"], subscription: ["google_watch", "ms_graph_subscription", "stripe_webhook_endpoint", "github_hook", "shopify_webhook_subscription", "brevo_webhook", "qonto_webhook_subscription", "pennylane_webhook_subscription"], signature: ["http_signature_rsa_sha256"] };
    FOR $pkg IN [fn::test_connector_google(), fn::test_connector_test_echo()] {
        LET $package = fn::connect_package_register({ connector: $pkg.connector, version: $pkg.version, fingerprint: $pkg.fingerprint, header: $pkg.header, operations: $pkg.summaries, bundle: "liasse", origin: "release" });
        LET $begin = fn::connect_definition_publish_begin({ connector: $pkg.connector, version: $pkg.version, fingerprint: $pkg.fingerprint, origin: "release" });
        LET $operations = fn::connect_operations_register({ token: $begin.data.token, connector: $pkg.connector, version: $pkg.version, fingerprint: $pkg.fingerprint, operations: $pkg.operations });
        LET $registered = fn::connect_definition_register({
            token: $begin.data.token, connector: $pkg.connector, version: $pkg.version, fingerprint: $pkg.fingerprint, bundle: "liasse",
            functions: $pkg.functions, data: $pkg.header, operations: $pkg.profiles, schemes: $schemes
        });
        IF !$package.ok OR !$operations.ok OR !$registered.ok { THROW "PREPARATION_REFUSEE"; };
    };
    DEFINE TABLE OVERWRITE passe SCHEMALESS PERMISSIONS FULL;
    UPSERT passe:schemes CONTENT $schemes;
};

-- test: moyen déclaré par le connecteur google : point de jeton seul, portées par défaut
{
    LET $mode = array::find((fn::connect_definition_current("google", 0)).data.auth, |$a| $a.kind = "oauth2_jwt_bearer");
    RETURN $mode.token_url = "https://oauth2.googleapis.com/token" AND $mode.apply = "bearer"
        AND $mode.default_scopes == ["openid", "email"] AND $mode.authorize_url IS NONE AND $mode.revoke_url IS NONE;
};

-- test: publication : point de jeton exigé, adresses d'autorisation et de révocation refusées
{
    LET $pkg = fn::test_connector_google();
    LET $schemes = (SELECT * OMIT id FROM ONLY passe:schemes);
    LET $with = |$entry: object| fn::connect_definition_check({ data: object::extend($pkg.header, { auth: array::concat(array::filter($pkg.header.auth, |$a| $a.kind != "oauth2_jwt_bearer"), [$entry]) }), connector: "google", version: "0.1.2", major: 0, operations: $pkg.profiles, schemes: $schemes });
    LET $declared = fn::connect_definition_check({ data: $pkg.header, connector: "google", version: "0.1.2", major: 0, operations: $pkg.profiles, schemes: $schemes });
    LET $no_token = $with({ kind: "oauth2_jwt_bearer", apply: "bearer" });
    LET $authorize = $with({ kind: "oauth2_jwt_bearer", apply: "bearer", token_url: "https://oauth2.googleapis.com/token", authorize_url: "https://accounts.google.com/o/oauth2/v2/auth" });
    LET $revoke = $with({ kind: "oauth2_jwt_bearer", apply: "bearer", token_url: "https://oauth2.googleapis.com/token", revoke_url: "https://oauth2.googleapis.com/revoke" });
    RETURN $declared.valid
        AND !$no_token.valid AND $no_token.by_field["auth[2]"] == ["CONNECT_OAUTH_URLS_REQUIRED"]
        AND !$authorize.valid AND $authorize.by_field["auth[2]"] == ["CONNECT_OAUTH_URLS_FORBIDDEN"]
        AND !$revoke.valid AND $revoke.by_field["auth[2]"] == ["CONNECT_OAUTH_URLS_FORBIDDEN"];
};

-- test: aide interne : compte et portées d'un compte de service, droit exigé, autres moyens sans compte
{
    LET $definition = fn::connect_definition_current("google", 0);
    LET $mode = array::find($definition.data.auth, |$a| $a.kind = "oauth2_jwt_bearer");
    LET $p = { auth_mode: "oauth2_jwt_bearer", language: "fr", service_account: { client_email: "robot@projet.iam.gserviceaccount.com", key_id: "k1" }, subject: "marie@alpha.test", scopes: ["https://www.googleapis.com/auth/calendar.events"] };
    LET $checked = fn::connect_service_account_check($p, $mode, $definition, true, $p);
    LET $denied = fn::connect_service_account_check($p, $mode, $definition, false, $p);
    LET $other = fn::connect_service_account_check({ auth_mode: "bearer", language: "fr" }, NONE, $definition, true, {});
    RETURN $checked.service_account == { client_email: "robot@projet.iam.gserviceaccount.com", key_id: "k1", subject: "marie@alpha.test" }
        AND $checked.scopes == ["openid", "email", "https://www.googleapis.com/auth/calendar.events"]
        AND $denied.error.error.code = "CONNECT_PERMISSION_DENIED"
        AND $other == { service_account: NONE, scopes: [] };
};

-- test: création refusée à un membre sans connect.connection.manage (délégation à l'échelle du domaine)
-- en tant que: membre
RETURN fn::connect_connection_create({ tenant: "auth_organization:alpha", connector: "google", auth_mode: "oauth2_jwt_bearer", label: "Robot", service_account: { client_email: "robot@projet.iam.gserviceaccount.com" } }).error.code = "CONNECT_PERMISSION_DENIED";

-- test: création refusée : compte absent, adresse ou identifiant de clé refusés par le Core, utilisateur incarné, portée inconnue, application
-- en tant que: admin
{
    LET $create = |$extra: object| fn::connect_connection_create(object::extend({ tenant: "auth_organization:alpha", connector: "google", auth_mode: "oauth2_jwt_bearer", label: "Robot" }, $extra));
    LET $absent = $create({});
    LET $email = $create({ service_account: { client_email: "pas une adresse" } });
    LET $key = $create({ service_account: { client_email: "robot@projet.iam.gserviceaccount.com", key_id: "clé/étrange" } });
    LET $extra = $create({ service_account: { client_email: "robot@projet.iam.gserviceaccount.com", private_key: "x" } });
    LET $subject = $create({ service_account: { client_email: "robot@projet.iam.gserviceaccount.com" }, subject: "personne" });
    LET $scope = $create({ service_account: { client_email: "robot@projet.iam.gserviceaccount.com" }, scopes: ["https://www.googleapis.com/auth/inconnue"] });
    LET $app = $create({ service_account: { client_email: "robot@projet.iam.gserviceaccount.com" }, app: "connect_app:inconnue" });
    RETURN $absent.error.code = "CONNECT_INVALID_PARAMETERS" AND $absent.error.details.fields.service_account == ["CORE_VALIDATION_REQUIRED"]
        AND $email.error.code = "CONNECT_SERVICE_ACCOUNT_INVALID" AND $email.error.details.fields.client_email IS NOT NONE
        AND $key.error.code = "CONNECT_SERVICE_ACCOUNT_INVALID" AND $key.error.details.fields.key_id IS NOT NONE
        AND $extra.error.code = "CONNECT_SERVICE_ACCOUNT_INVALID"
        AND $subject.error.code = "CONNECT_INVALID_PARAMETERS" AND $subject.error.details.fields.subject IS NOT NONE
        AND $scope.error.code = "CONNECT_INVALID_PARAMETERS" AND $scope.error.details.fields.scopes == ["CONNECT_SCOPE_UNKNOWN"]
        AND $app.error.code = "CONNECT_INVALID_PARAMETERS" AND $app.error.details.fields.app == ["CORE_VALIDATION_REQUIRED"]
        AND count(SELECT id FROM connect_connection WHERE connector = "google") = 0;
};

-- test: compte de service, utilisateur incarné et portées refusés pour un autre moyen
-- en tant que: admin
{
    LET $refused = fn::connect_connection_create({ tenant: "auth_organization:alpha", connector: "test_echo", auth_mode: "bearer", label: "Écho", service_account: { client_email: "robot@projet.iam.gserviceaccount.com" }, subject: "marie@alpha.test", scopes: ["echo.read"] });
    RETURN $refused.error.code = "CONNECT_INVALID_PARAMETERS"
        AND $refused.error.details.fields == { service_account: ["CORE_VALIDATION_NOT_ALLOWED"], subject: ["CORE_VALIDATION_NOT_ALLOWED"], scopes: ["CORE_VALIDATION_NOT_ALLOWED"] };
};

-- test: connexion à un compte de service créée pending : compte gardé en clair sans clé, portées par défaut et demandées réunies
-- en tant que: admin
{
    LET $created = fn::connect_connection_create({
        tenant: "auth_organization:alpha", connector: "google", auth_mode: "oauth2_jwt_bearer", label: "Agenda de Marie",
        service_account: { client_email: " robot@projet.iam.gserviceaccount.com ", key_id: "0a1b2c3d4e5f60718293a4b5c6d7e8f901234567" },
        subject: "marie@alpha.test", scopes: ["https://www.googleapis.com/auth/calendar.events"]
    });
    UPSERT passe:c SET robot = <string> $created.data.id;
    RETURN $created.ok AND $created.data.state = "pending" AND $created.data.auth_mode = "oauth2_jwt_bearer" AND $created.data.app IS NONE
        AND $created.data.service_account == { client_email: "robot@projet.iam.gserviceaccount.com", key_id: "0a1b2c3d4e5f60718293a4b5c6d7e8f901234567", subject: "marie@alpha.test" }
        AND $created.data.scopes == ["openid", "email", "https://www.googleapis.com/auth/calendar.events"]
        AND string::ends_with($created.data.secret_path, "/credentials")
        AND !string::contains(<string> $created, "PRIVATE KEY");
};

-- test: compte de service fixé : la modification d'une connexion ne le change pas
-- en tant que: admin
{
    LET $connection = (SELECT VALUE robot FROM ONLY passe:c);
    LET $refused = fn::connect_connection_update({ connection: $connection, service_account: { client_email: "autre@projet.iam.gserviceaccount.com" } });
    LET $label = fn::connect_connection_update({ connection: $connection, label: "Agenda de Marie (robot)" });
    RETURN $refused.error.code = "CONNECT_INVALID_PARAMETERS" AND $label.ok
        AND $label.data.service_account.subject = "marie@alpha.test";
};

-- test: écriture directe : compte de service sur un autre moyen refusé par la table
-- en tant que: admin
-- attendu-erreur: CONNECT_WRITE_FORBIDDEN
CREATE connect_connection:direct_echo CONTENT { tenant: auth_organization:alpha, connector: "test_echo", major: 0, auth_mode: "bearer", owner: auth_identity:admin, label: "X", secret_path: "connect/connections/direct_echo/credentials", created_by: "auth_identity:admin", service_account: { client_email: "robot@projet.iam.gserviceaccount.com" } };

-- test: écriture directe : adresse du compte refusée par le Core dans la garde de la table
-- en tant que: admin
-- attendu-erreur: CONNECT_WRITE_FORBIDDEN
CREATE connect_connection:direct_robot CONTENT { tenant: auth_organization:alpha, connector: "google", major: 0, auth_mode: "oauth2_jwt_bearer", owner: auth_identity:admin, label: "X", secret_path: "connect/connections/direct_robot/credentials", created_by: "auth_identity:admin", service_account: { client_email: "pas une adresse" }, scopes: ["openid"] };

-- test: écriture directe : portées sur une connexion par clé refusées par la table
-- en tant que: admin
-- attendu-erreur: CONNECT_WRITE_FORBIDDEN
CREATE connect_connection:direct_scopes CONTENT { tenant: auth_organization:alpha, connector: "test_echo", major: 0, auth_mode: "bearer", owner: auth_identity:admin, label: "X", secret_path: "connect/connections/direct_scopes/credentials", created_by: "auth_identity:admin", scopes: ["echo.read"] };

-- préparation: connexion activée par la session système (comme après son essai : compte = utilisateur incarné)
{
    LET $activated = fn::connect_connection_activate({ connection: (SELECT VALUE robot FROM ONLY passe:c), account_id: "108234567890", account_label: "marie@alpha.test" });
    IF !$activated.ok { THROW "PREPARATION_REFUSEE"; };
};

-- test: préparation d'un appel : compte de service et portées de la connexion rendus à Rust, jamais de clé
-- en tant que: admin
{
    LET $prepared = fn::connect_operation_prepare({ tenant: "auth_organization:alpha", connection: (SELECT VALUE robot FROM ONLY passe:c), operation: "google@0/userinfo" });
    RETURN $prepared.ok AND $prepared.data.auth_mode = "oauth2_jwt_bearer" AND $prepared.data.apply = "bearer"
        AND $prepared.data.service_account.client_email = "robot@projet.iam.gserviceaccount.com"
        AND $prepared.data.service_account.subject = "marie@alpha.test"
        AND $prepared.data.granted_scopes == ["openid", "email", "https://www.googleapis.com/auth/calendar.events"]
        AND $prepared.data.auth.token_url = "https://oauth2.googleapis.com/token"
        AND $prepared.data.whoami_operation = "userinfo";
};

-- test: portée absente de la connexion : opération refusée avant tout appel
-- en tant que: admin
{
    LET $prepared = fn::connect_operation_prepare({ tenant: "auth_organization:alpha", connection: (SELECT VALUE robot FROM ONLY passe:c), operation: "google@0/gmail_message_list", input: {} });
    RETURN $prepared.error.code = "CONNECT_SCOPE_MISSING" AND array::len($prepared.error.details.missing) > 0;
};

-- test: portée absente de la connexion : déclencheur par interrogation refusé, accepté avec la portée
-- en tant que: admin
{
    LET $trigger = fn::connect_trigger_subscribe({ tenant: "auth_organization:alpha", connection: (SELECT VALUE robot FROM ONLY passe:c), trigger: "gmail_messages", config: {} });
    LET $agenda = fn::connect_trigger_subscribe({ tenant: "auth_organization:alpha", connection: (SELECT VALUE robot FROM ONLY passe:c), trigger: "calendar_changes", config: {} });
    RETURN $trigger.error.code = "CONNECT_SCOPE_MISSING" AND $agenda.ok;
};

-- test: suppression : connexion supprimée, compte extérieur libéré, compte de service gardé pour le journal
-- en tant que: admin
{
    LET $deleted = fn::connect_connection_delete({ connection: (SELECT VALUE robot FROM ONLY passe:c) });
    RETURN $deleted.ok AND $deleted.data.state = "deleted" AND $deleted.data.service_account.client_email = "robot@projet.iam.gserviceaccount.com"
        AND count(SELECT id FROM connect_poll_state) = 0;
};

-- test: destruction du secret par la session système (fiche absente : rien à détruire)
{
    LET $destroyed = fn::connect_connection_secret_destroy({ connection: (SELECT VALUE robot FROM ONLY passe:c) });
    RETURN $destroyed.ok AND $destroyed.data.secret_destroyed_at IS NOT NONE;
};
