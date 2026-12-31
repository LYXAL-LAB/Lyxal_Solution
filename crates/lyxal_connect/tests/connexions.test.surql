-- lyxal-test: assertions
-- Connexions : création par clé (pending), activation après essai, compte extérieur unique,
-- visibilité private / organization / roles, partage, révocation, suppression, organisations
-- isolées ; connexions utilisables par un acteur ; préparation d'un appel (droits, état, portées,
-- entrées validées par lyxal_core) ; dernier usage ; réservation du renouvellement à génération ;
-- événements et journal ; écritures refusées par la table.
-- connecteurs: test_echo
--
-- identité admin: { "id": "auth_session:admin", "pv": 1, "permissions": ["connect.catalog.read", "connect.connection.read", "connect.connection.create", "connect.connection.use", "connect.connection.manage", "connect.settings.manage"] }
-- identité membre: { "id": "auth_session:membre", "pv": 1, "permissions": ["connect.catalog.read", "connect.connection.read", "connect.connection.create", "connect.connection.use"] }
-- identité collegue: { "id": "auth_session:collegue", "pv": 1, "permissions": ["connect.catalog.read", "connect.connection.read", "connect.connection.use"] }
-- identité lecteur: { "id": "auth_session:lecteur", "pv": 1, "permissions": ["connect.catalog.read"] }
-- identité autre: { "id": "auth_session:autre", "pv": 1, "permissions": ["connect.catalog.read", "connect.connection.read", "connect.connection.create", "connect.connection.use", "connect.connection.manage"] }
-- identité robot: { "id": "auth_session:robot", "pv": 1, "permissions": ["connect.worker"] }

-- préparation: organisations, identités, adhésions et rôles, sessions ; connecteur test_echo publié (release)
{
    CREATE auth_organization:alpha CONTENT { slug: "alpha", name: "Alpha BTP" };
    CREATE auth_organization:beta CONTENT { slug: "beta", name: "Beta Bois" };
    FOR $n IN ["admin", "membre", "collegue", "lecteur"] {
        CREATE type::record("auth_identity", $n) CONTENT { schema: auth_identity_schema:default_v1, traits: { email: $n + "@lyxal.test" } };
        RELATE (type::record("auth_identity", $n))->auth_member_of->auth_organization:alpha;
        CREATE type::record("auth_session", $n) CONTENT { identity: type::record("auth_identity", $n), organization: auth_organization:alpha, idle_expires_at: time::now() + 1h, expires_at: time::now() + 1d };
    };
    CREATE auth_identity:autre CONTENT { schema: auth_identity_schema:default_v1, traits: { email: "autre@lyxal.test" } };
    RELATE auth_identity:autre->auth_member_of->auth_organization:beta;
    CREATE auth_session:autre CONTENT { identity: auth_identity:autre, organization: auth_organization:beta, idle_expires_at: time::now() + 1h, expires_at: time::now() + 1d };
    CREATE auth_identity:robot CONTENT { schema: auth_identity_schema:default_v1, traits: { email: "robot@lyxal.test" } };
    CREATE auth_session:robot CONTENT { identity: auth_identity:robot, idle_expires_at: time::now() + 1h, expires_at: time::now() + 1d };
    -- Rôles d'organisation : le collègue est comptable, le membre a le rôle par défaut
    CREATE auth_role:comptable CONTENT { scope_key: "installation", key: "comptable", name: "Comptable", scope: "organization", system: false };
    RELATE (SELECT VALUE id FROM ONLY auth_member_of WHERE in = auth_identity:collegue LIMIT 1)->auth_has_role->auth_role:comptable;
    RELATE (SELECT VALUE id FROM ONLY auth_member_of WHERE in = auth_identity:membre LIMIT 1)->auth_has_role->auth_role:organization_member;
    -- Permissions effectives (session système, au nom d'un acteur) : rôle comptable
    RELATE auth_role:comptable->auth_role_grants->auth_permission:⟨connect.connection.use⟩;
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

-- test: connexion par jeton créée pending par le membre (propriétaire, privée), sans secret
-- en tant que: membre
{
    LET $created = fn::connect_connection_create({ tenant: "auth_organization:alpha", connector: "test_echo", auth_mode: "bearer", label: "Écho du membre", config: { region: "fr" } });
    UPSERT passe:c SET membre = <string> $created.data.id;
    RETURN $created.ok AND $created.data.state = "pending" AND $created.data.owner = auth_identity:membre AND $created.data.visibility = "private"
        AND $created.data.major = 0 AND string::starts_with($created.data.secret_path, "connect/connections/k") AND string::ends_with($created.data.secret_path, "/credentials")
        AND $created.data.refresh == { last_success: NONE, last_failure: NONE, attempts: 0, exhausted: false };
};

-- test: création refusée : moyen absent du connecteur, connecteur inconnu, rôles sans liste, application requise
-- en tant que: membre
RETURN fn::connect_connection_create({ tenant: "auth_organization:alpha", connector: "test_echo", auth_mode: "basic", label: "X" }).error.details.fields.auth_mode == ["CONNECT_AUTH_MODE_UNSUPPORTED"]
    AND fn::connect_connection_create({ tenant: "auth_organization:alpha", connector: "absent", auth_mode: "bearer", label: "X" }).error.code == "CONNECT_DEFINITION_NOT_FOUND"
    AND fn::connect_connection_create({ tenant: "auth_organization:alpha", connector: "test_echo", auth_mode: "bearer", label: "X", visibility: "roles" }).error.code == "CONNECT_INVALID_PARAMETERS"
    AND fn::connect_connection_create({ tenant: "auth_organization:alpha", connector: "test_echo", auth_mode: "oauth2_client_credentials", label: "X" }).error.code == "CONNECT_INVALID_PARAMETERS"
    AND fn::connect_connection_create({ tenant: "auth_organization:beta", connector: "test_echo", auth_mode: "bearer", label: "X" }).error.code == "CONNECT_PERMISSION_DENIED";

-- test: un lecteur du catalogue ne crée pas de connexion ; un collègue sans droit de création non plus
-- en tant que: lecteur
RETURN fn::connect_connection_create({ tenant: "auth_organization:alpha", connector: "test_echo", auth_mode: "bearer", label: "X" }).error.code == "CONNECT_PERMISSION_DENIED"
    AND fn::connect_connection_list({ tenant: "auth_organization:alpha" }).error.code == "CONNECT_PERMISSION_DENIED";

-- test: activation réservée à la session système
-- en tant que: membre
RETURN fn::connect_connection_activate({ connection: (SELECT VALUE membre FROM ONLY passe:c) }).error.code == "CONNECT_PERMISSION_DENIED"
    AND fn::connect_connection_test_record({ connection: (SELECT VALUE membre FROM ONLY passe:c), ok: true }).error.code == "CONNECT_PERMISSION_DENIED";

-- test: essai noté puis activation par la session système ; compte extérieur enregistré
{
    LET $connection = (SELECT VALUE membre FROM ONLY passe:c);
    LET $failed = fn::connect_connection_test_record({ connection: $connection, ok: false, code: "CONNECT_REMOTE_AUTH_FAILED" });
    LET $passed = fn::connect_connection_test_record({ connection: $connection, ok: true });
    LET $active = fn::connect_connection_activate({ connection: $connection, account_id: "acct-1", account_label: "Compte écho" });
    RETURN $failed.data.last_test_ok = false AND $failed.data.last_error_code = "CONNECT_REMOTE_AUTH_FAILED" AND $failed.data.state = "pending"
        AND $passed.data.last_test_ok AND $passed.data.last_error_code IS NONE
        AND $active.ok AND $active.data.state = "active" AND $active.data.account_id = "acct-1"
        AND (SELECT VALUE account_key FROM ONLY <record> $connection) = "alpha|test_echo|acct-1"
        AND fn::connect_connection_activate({ connection: $connection }).error.code = "CONNECT_CONNECTION_STATE_INVALID";
};

-- test: même compte extérieur sur une seconde connexion : refusé à l'activation
{
    LET $second = fn::connect_connection_create({ tenant: "auth_organization:alpha", connector: "test_echo", auth_mode: "api_key_header", label: "Doublon" });
    UPSERT passe:c SET doublon = <string> $second.data.id;
    RETURN $second.ok AND $second.data.owner IS NONE
        AND fn::connect_connection_activate({ connection: <string> $second.data.id, account_id: "acct-1" }).error.code = "CONNECT_CONNECTION_EXISTS";
};

-- test: connexion privée : invisible et inutilisable par un collègue
-- en tant que: collegue
RETURN fn::connect_connection_get({ connection: (SELECT VALUE membre FROM ONLY passe:c) }).error.code == "CONNECT_CONNECTION_NOT_FOUND"
    AND fn::connect_connection_list({ tenant: "auth_organization:alpha" }).data.total == 0
    AND fn::connect_connection_usable_list({ tenant: "auth_organization:alpha", connector: "test_echo" }).data.items == []
    AND fn::connect_operation_prepare({ tenant: "auth_organization:alpha", connection: (SELECT VALUE membre FROM ONLY passe:c), operation: "test_echo@0/ping" }).error.code == "CONNECT_CONNECTION_NOT_FOUND";

-- test: partage avec un rôle (comptable) par le propriétaire ; un rôle absent ne voit rien
-- en tant que: membre
{
    LET $shared = fn::connect_connection_update({ connection: (SELECT VALUE membre FROM ONLY passe:c), visibility: "roles", roles: ["comptable"] });
    RETURN $shared.ok AND $shared.data.visibility = "roles" AND $shared.data.roles == ["comptable"]
        AND fn::connect_connection_update({ connection: (SELECT VALUE membre FROM ONLY passe:c), visibility: "roles", roles: [] }).error.code = "CONNECT_INVALID_PARAMETERS";
};

-- test: le comptable voit et utilise la connexion partagée
-- en tant que: collegue
{
    LET $usable = fn::connect_connection_usable_list({ tenant: "auth_organization:alpha" });
    RETURN fn::connect_connection_get({ connection: (SELECT VALUE membre FROM ONLY passe:c) }).data.label = "Écho du membre"
        AND array::len($usable.data.items) = 1 AND $usable.data.items[0].account_label = "Compte écho"
        AND fn::connect_connection_update({ connection: (SELECT VALUE membre FROM ONLY passe:c), label: "Pris" }).error.code = "CONNECT_PERMISSION_DENIED"
        AND fn::connect_connection_revoke({ connection: (SELECT VALUE membre FROM ONLY passe:c) }).error.code = "CONNECT_PERMISSION_DENIED";
};

-- test: propriétaire : portées inventées par écriture directe, refusées (champ géré par le runtime)
-- en tant que: membre
-- attendu-erreur: CONNECT_WRITE_FORBIDDEN
UPDATE <record> (SELECT VALUE membre FROM ONLY passe:c) SET scopes = ["echo:write"];

-- test: propriétaire : compte extérieur changé par écriture directe, refusé
-- en tant que: membre
-- attendu-erreur: CONNECT_WRITE_FORBIDDEN
UPDATE <record> (SELECT VALUE membre FROM ONLY passe:c) SET account_id = "acct-2", account_key = "alpha|test_echo|acct-2";

-- test: propriétaire : réservation de renouvellement forgée, refusée
-- en tant que: membre
-- attendu-erreur: CONNECT_WRITE_FORBIDDEN
UPDATE <record> (SELECT VALUE membre FROM ONLY passe:c) SET claim_generation = 99, claim_node = "pirate", claim_until = time::now() + 1h;

-- test: administrateur : état et essai forgés par écriture directe, refusés
-- en tant que: admin
-- attendu-erreur: CONNECT_WRITE_FORBIDDEN
UPDATE <record> (SELECT VALUE doublon FROM ONLY passe:c) SET state = "active", last_test_ok = true;

-- test: création directe d'une connexion active à portées inventées, refusée
-- en tant que: membre
-- attendu-erreur: CONNECT_WRITE_FORBIDDEN
CREATE connect_connection:forgee CONTENT {
    tenant: auth_organization:alpha, connector: "test_echo", major: 0, auth_mode: "bearer", owner: auth_identity:membre,
    label: "Forgée", secret_path: "connect/connections/forgee/credentials", state: "active", scopes: ["echo:write"],
    account_id: "acct-9", account_key: "alpha|test_echo|acct-9", created_by: "auth_identity:membre"
};

-- test: création directe d'une connexion au chemin du secret d'une autre, refusée
-- en tant que: membre
-- attendu-erreur: CONNECT_WRITE_FORBIDDEN
CREATE connect_connection:voleuse CONTENT {
    tenant: auth_organization:alpha, connector: "test_echo", major: 0, auth_mode: "bearer", owner: auth_identity:membre,
    label: "Voleuse", secret_path: "connect/connections/" + record::id(<record> (SELECT VALUE doublon FROM ONLY passe:c)) + "/credentials",
    state: "pending", created_by: "auth_identity:membre"
};

-- test: création directe au nom d'un autre propriétaire, refusée
-- en tant que: membre
-- attendu-erreur: CONNECT_WRITE_FORBIDDEN
CREATE connect_connection:pretee CONTENT {
    tenant: auth_organization:alpha, connector: "test_echo", major: 0, auth_mode: "bearer", owner: auth_identity:collegue,
    label: "Prêtée", secret_path: "connect/connections/pretee/credentials", state: "pending", created_by: "auth_identity:collegue"
};

-- test: écritures directes refusées sans effet ; les fonctions publiques du propriétaire restent permises
-- en tant que: membre
{
    LET $connection = (SELECT VALUE membre FROM ONLY passe:c);
    LET $row = (SELECT * FROM ONLY <record> $connection);
    LET $renamed = fn::connect_connection_update({ connection: $connection, label: "Écho renommé", config: { region: "be" } });
    LET $back = fn::connect_connection_update({ connection: $connection, label: "Écho du membre", config: { region: "fr" } });
    RETURN $row.scopes == [] AND $row.account_id = "acct-1" AND $row.claim_generation = 0 AND $row.claim_node IS NONE
        AND $renamed.ok AND $renamed.data.label = "Écho renommé" AND $back.ok AND $back.data.config == { region: "fr" }
        AND array::len(SELECT id FROM connect_connection WHERE id IN [connect_connection:forgee, connect_connection:voleuse, connect_connection:pretee]) = 0;
};

-- test: connexions utilisables au nom d'un acteur (session système) : permission effective et visibilité
RETURN array::len(fn::connect_connection_usable_list({ tenant: "auth_organization:alpha", connector: "test_echo", actor: "auth_identity:collegue" }).data.items) = 1
    AND fn::connect_connection_usable_list({ tenant: "auth_organization:alpha", actor: "auth_identity:lecteur" }).error.code = "CONNECT_PERMISSION_DENIED"
    AND fn::connect_connection_usable_list({ tenant: "auth_organization:alpha" }).error.code = "CONNECT_INVALID_PARAMETERS"
    AND fn::connect_actor_can(auth_identity:collegue, auth_organization:alpha, ["connect.connection.use"])
    AND !fn::connect_actor_can(auth_identity:lecteur, auth_organization:alpha, ["connect.connection.use"])
    AND !fn::connect_actor_can(auth_identity:collegue, auth_organization:beta, ["connect.connection.use"]);

-- test: l'administrateur voit et gère toutes les connexions ; une autre organisation rien
-- en tant que: admin
RETURN fn::connect_connection_list({ tenant: "auth_organization:alpha" }).data.total = 2
    AND fn::connect_connection_list({ tenant: "auth_organization:alpha", state: "pending" }).data.items[0].label = "Doublon"
    AND fn::connect_connection_update({ connection: (SELECT VALUE doublon FROM ONLY passe:c), label: "Doublon renommé", config: { region: "be" } }).data.label = "Doublon renommé"
    AND fn::connect_connection_usable_list({ tenant: "auth_organization:alpha", actor: "auth_identity:membre" }).error.code = "CONNECT_PERMISSION_DENIED";

-- test: organisations isolées
-- en tant que: autre
RETURN fn::connect_connection_list({ tenant: "auth_organization:alpha" }).error.code = "CONNECT_PERMISSION_DENIED"
    AND fn::connect_connection_get({ connection: (SELECT VALUE membre FROM ONLY passe:c) }).error.code = "CONNECT_CONNECTION_NOT_FOUND"
    AND array::len(SELECT * FROM connect_connection) = 0;

-- test: préparation d'un appel par le comptable : version, empreinte, fonctions, entrées validées
-- en tant que: collegue
{
    LET $prepared = fn::connect_operation_prepare({ tenant: "auth_organization:alpha", connection: (SELECT VALUE membre FROM ONLY passe:c), operation: "test_echo@0/message_send", input: { channel: "general", text: " Bonjour " } });
    RETURN $prepared.ok AND $prepared.data.version = "0.1.0" AND $prepared.data.fingerprint = fn::test_connector_test_echo().fingerprint
        AND $prepared.data.request_function = "connect_op_test_echo_v0_message_send_request" AND $prepared.data.response_function = "connect_op_test_echo_v0_message_send_response"
        AND $prepared.data.effect = "write" AND $prepared.data.apply = "bearer" AND $prepared.data.idempotency_header = "idempotency-key"
        AND $prepared.data.input == { channel: "general", text: "Bonjour", urgent: false } AND $prepared.data.base_url = "https://echo.lyxal.test/v1"
        AND $prepared.data.account == { id: "acct-1", label: "Compte écho" } AND $prepared.data.config == { region: "fr" } AND $prepared.data.max_pages = 1;
};

-- test: préparation refusée : entrées hors schéma, opération inconnue, désignation mal formée, autre acteur
-- en tant que: collegue
{
    LET $refused_input = fn::connect_operation_prepare({ tenant: "auth_organization:alpha", connection: (SELECT VALUE membre FROM ONLY passe:c), operation: "test_echo@0/message_send", input: { channel: "Général!", inconnu: 1 } });
    RETURN $refused_input.error.code = "CONNECT_INPUT_INVALID" AND $refused_input.error.details.fields.channel IS NOT NONE AND $refused_input.error.details.fields.text == ["CORE_VALIDATION_REQUIRED"]
        AND fn::connect_operation_prepare({ tenant: "auth_organization:alpha", connection: (SELECT VALUE membre FROM ONLY passe:c), operation: "test_echo@0/absente" }).error.code = "CONNECT_OPERATION_NOT_FOUND"
        AND fn::connect_operation_prepare({ tenant: "auth_organization:alpha", connection: (SELECT VALUE membre FROM ONLY passe:c), operation: "autre@0/ping" }).error.code = "CONNECT_OPERATION_NOT_FOUND"
        AND fn::connect_operation_prepare({ tenant: "auth_organization:alpha", connection: (SELECT VALUE membre FROM ONLY passe:c), operation: "ping" }).error.code = "CONNECT_INVALID_PARAMETERS"
        AND fn::connect_operation_prepare({ tenant: "auth_organization:alpha", connection: (SELECT VALUE membre FROM ONLY passe:c), operation: "test_echo@0/ping", actor: "auth_identity:membre" }).error.code = "CONNECT_PERMISSION_DENIED"
        AND fn::connect_operation_prepare({ tenant: "auth_organization:alpha", connection: (SELECT VALUE membre FROM ONLY passe:c), operation: "test_echo@0/ping", input: { x: 1 } }).error.details.fields == { "$": ["CORE_VALIDATION_NOT_ALLOWED"] };
};

-- test: entrées d'une opération : champ qui en exige un autre, date sans décalage admise avec le fuseau seulement
RETURN {
    LET $day = { pipeline: [{ rule: "required_string", options: { min_length: 1, max_length: 64 } }] };
    LET $period = { fields: { start: $day, end: $day }, unknown_keys: "reject", requires: { start: ["end"], end: ["start"] } };
    LET $meeting = { fields: { start: $day, end: $day, time_zone: $day }, unknown_keys: "reject", zoned: { fields: ["start", "end"], zone: "time_zone" } };
    LET $half = fn::connect_input_check({ start: "2026-01-01T00:00:00Z" }, $period);
    LET $floating = fn::connect_input_check({ start: "2026-01-01T10:00:00", end: "2026-01-01T11:00:00Z" }, $meeting);
    RETURN fn::connect_input_fields({ start: "a" }, $period).end.required AND fn::connect_input_fields({}, $period) == $period.fields
        AND fn::connect_input_check({}, $period).valid
        AND fn::connect_input_check({ start: "a", end: "b" }, $period).valid
        AND !$half.valid AND $half.by_field == { end: ["CORE_VALIDATION_REQUIRED"] }
        AND !$floating.valid AND $floating.by_field == { time_zone: ["CORE_VALIDATION_REQUIRED"] }
        AND fn::connect_input_check({ start: "2026-01-01T10:00:00", time_zone: "Europe/Paris" }, $meeting).valid
        AND fn::connect_input_check({ start: "2026-01-01T10:00+01:00" }, $meeting).valid
        AND fn::connect_input_check({ start: NULL, end: "b" }, $period).by_field.start IS NOT NONE
        -- Un seul rapport, celui du Core : champ exigé et clé inconnue ensemble
        AND object::len(fn::connect_input_check({ start: "a", autre: 1 }, $period).by_field) = 2;
};

-- test: entrées d'une opération : schéma sans champ (clés refusées, retirées, gardées), schéma avec champs
RETURN fn::connect_input_check({}, { fields: {}, unknown_keys: "reject" }) == { valid: true, value: {}, by_field: {} }
    AND fn::connect_input_check({ a: 1 }, { fields: {}, unknown_keys: "strip" }).value == {}
    AND fn::connect_input_check({ a: 1 }, { fields: {}, unknown_keys: "keep" }).value == { a: 1 }
    AND !fn::connect_input_check({ a: 1 }, { fields: {} }).valid
    AND fn::connect_input_check({ limit: 5 }, { fields: { limit: { pipeline: [{ rule: "integer", options: { min_value: 1, max_value: 10 } }] } }, unknown_keys: "reject" }).valid;

-- test: préparation par la session système au nom d'un acteur ; dernier usage noté une fois par minute
{
    LET $connection = (SELECT VALUE membre FROM ONLY passe:c);
    LET $prepared = fn::connect_operation_prepare({ tenant: "auth_organization:alpha", connection: $connection, operation: "test_echo@0/items_list", actor: "auth_identity:collegue" });
    LET $refused = fn::connect_operation_prepare({ tenant: "auth_organization:alpha", connection: $connection, operation: "test_echo@0/ping", actor: "auth_identity:lecteur" });
    LET $missing = fn::connect_operation_prepare({ tenant: "auth_organization:alpha", connection: $connection, operation: "test_echo@0/ping" });
    LET $first = fn::connect_usage_touch({ connection: $connection });
    LET $second = fn::connect_usage_touch({ connection: $connection });
    RETURN $prepared.ok AND $prepared.data.input == { limit: 20 } AND $prepared.data.max_pages = 5
        AND $refused.error.code = "CONNECT_CONNECTION_NOT_USABLE" AND $missing.error.code = "CONNECT_INVALID_PARAMETERS"
        AND $first.data.touched AND !$second.data.touched
        AND (SELECT VALUE last_used_at FROM ONLY <record> $connection) IS NOT NONE;
};

-- test: dernier usage réservé à la session système et à connect.worker
-- en tant que: membre
RETURN fn::connect_usage_touch({ connection: (SELECT VALUE membre FROM ONLY passe:c) }).error.code == "CONNECT_PERMISSION_DENIED";

-- test: connecteur désactivé pour l'organisation : connexion non utilisable
{
    UPSERT connect_settings:alpha MERGE { tenant: auth_organization:alpha, disabled_connectors: ["test_echo"] };
    LET $disabled = fn::connect_operation_prepare({ tenant: "auth_organization:alpha", connection: (SELECT VALUE membre FROM ONLY passe:c), operation: "test_echo@0/ping", actor: "auth_identity:collegue" });
    LET $usable = fn::connect_connection_usable_list({ tenant: "auth_organization:alpha", actor: "auth_identity:collegue" });
    UPDATE connect_settings:alpha SET disabled_connectors = [];
    RETURN $disabled.error.code = "CONNECT_DEFINITION_DISABLED" AND $usable.ok AND $usable.data.items == [];
};

-- test: connexion OAuth : portée manquante (autorisation progressive) ; réauthentification exigée
{
    CREATE connect_connection:oauth CONTENT { tenant: auth_organization:alpha, connector: "test_echo", major: 0, auth_mode: "oauth2_code", owner: auth_identity:membre, visibility: "organization", label: "OAuth", scopes: ["echo:read"], secret_path: "connect/connections/oauth/credentials", state: "active", created_by: "system" };
    LET $scope = fn::connect_operation_prepare({ tenant: "auth_organization:alpha", connection: "connect_connection:oauth", operation: "test_echo@0/message_send", input: { channel: "general", text: "x" }, actor: "auth_identity:collegue" });
    LET $read = fn::connect_operation_prepare({ tenant: "auth_organization:alpha", connection: "connect_connection:oauth", operation: "test_echo@0/ping", actor: "auth_identity:collegue" });
    UPDATE connect_connection:oauth SET state = "reauth_required";
    LET $reauth = fn::connect_operation_prepare({ tenant: "auth_organization:alpha", connection: "connect_connection:oauth", operation: "test_echo@0/ping", actor: "auth_identity:collegue" });
    UPDATE connect_connection:oauth SET state = "active";
    RETURN $scope.error.code = "CONNECT_SCOPE_MISSING" AND $scope.error.details.missing == ["echo:write"]
        AND $read.ok AND $read.data.apply = "bearer" AND $read.data.auth.token_url = "https://echo.lyxal.test/oauth/token"
        AND $reauth.error.code = "CONNECT_REAUTH_REQUIRED";
};

-- test: réservation du renouvellement : un nœud à la fois, génération croissante
{
    LET $first = fn::connect_refresh_claim({ connection: "connect_connection:oauth", node: "n1" });
    LET $second = fn::connect_refresh_claim({ connection: "connect_connection:oauth", node: "n2" });
    UPSERT passe:g SET n1 = $first.data.generation;
    RETURN $first.ok AND $first.data.generation = 1 AND $first.data.secret_path = "connect/connections/oauth/credentials"
        AND $second.error.code = "CONNECT_REFRESH_IN_PROGRESS"
        AND fn::connect_refresh_claim({ connection: (SELECT VALUE membre FROM ONLY passe:c), node: "n1" }).error.code = "CONNECT_CONNECTION_STATE_INVALID";
};

-- préparation: jetons de la connexion OAuth rangés en managed_token (clé d'alpha, version 1)
{
    fn::secrets_tenant_key_create({ tenant: "auth_organization:alpha", purpose: "secrets", key_id: "k1", wrapped: "enc:v2:m1:K1" });
    LET $fiche = fn::secrets_secret_create({ tenant: "auth_organization:alpha", path: "connect/connections/oauth/credentials", kind: "managed_token", consumers: ["lyxal_connect"] });
    LET $first = fn::secrets_version_add({ secret: <string> $fiche.data.id, number: 1, envelope: "enc:v2:k1:V1", key_id: "k1" });
    IF !$first.ok { THROW "PREPARATION_REFUSEE"; };
    UPSERT passe:j SET secret = <string> $fiche.data.id;
};

-- test: prolongation de la réservation : par son nœud seulement, jamais une réservation échue
{
    LET $generation = (SELECT VALUE n1 FROM ONLY passe:g);
    LET $until = (SELECT VALUE claim_until FROM ONLY connect_connection:oauth);
    LET $extended = fn::connect_refresh_extend({ connection: "connect_connection:oauth", node: "n1", generation: $generation, seconds: 120 });
    LET $other = fn::connect_refresh_extend({ connection: "connect_connection:oauth", node: "n2", generation: $generation });
    LET $old = fn::connect_refresh_extend({ connection: "connect_connection:oauth", node: "n1", generation: $generation + 1 });
    RETURN $extended.ok AND $extended.data.generation = $generation AND $extended.data.until > $until
        AND $extended.data.until > time::now() + 100s
        AND $other.error.code = "CONNECT_REFRESH_FENCED" AND $old.error.code = "CONNECT_REFRESH_FENCED"
        AND fn::connect_refresh_extend({ connection: "connect_connection:oauth", node: "n1", generation: $generation, seconds: 0 }).error.code = "CONNECT_INVALID_PARAMETERS"
        AND fn::connect_refresh_seconds_field().default = 30
        AND fn::connect_refresh_held((SELECT * FROM ONLY connect_connection:oauth), "n1", $generation)
        AND !fn::connect_refresh_held((SELECT * FROM ONLY connect_connection:oauth), "n2", $generation)
        AND !fn::connect_refresh_held(NONE, "n1", $generation);
};

-- test: réservation échue reprise par un autre nœud : l'ancien est écarté (FENCED), ni prolongation ni écriture du secret
{
    UPDATE connect_connection:oauth SET claim_until = time::now() - 1s;
    LET $secret = (SELECT VALUE secret FROM ONLY passe:j);
    LET $expired = fn::connect_refresh_extend({ connection: "connect_connection:oauth", node: "n1", generation: (SELECT VALUE n1 FROM ONLY passe:g) });
    LET $taken = fn::connect_refresh_claim({ connection: "connect_connection:oauth", node: "n2", seconds: 60 });
    LET $stale = fn::connect_refresh_complete({ connection: "connect_connection:oauth", node: "n1", generation: (SELECT VALUE n1 FROM ONLY passe:g),
        version: { secret: $secret, number: 2, envelope: "enc:v2:k1:EN_RETARD", key_id: "k1" }, token_expires_at: time::now() + 1h });
    LET $stale_fail = fn::connect_refresh_fail({ connection: "connect_connection:oauth", node: "n1", generation: (SELECT VALUE n1 FROM ONLY passe:g), code: "X_Y" });
    LET $unchanged = (SELECT VALUE [latest_version, labels] FROM ONLY <record> $secret);
    LET $done = fn::connect_refresh_complete({ connection: "connect_connection:oauth", node: "n2", generation: $taken.data.generation,
        version: { secret: $secret, number: 2, envelope: "enc:v2:k1:V2", key_id: "k1" }, token_expires_at: time::now() + 1h, scopes: ["echo:read", "echo:write"] });
    RETURN $expired.error.code = "CONNECT_REFRESH_FENCED"
        AND $taken.data.generation = 2 AND $taken.data.until > time::now() + 50s
        AND $stale.error.code = "CONNECT_REFRESH_FENCED" AND $stale_fail.error.code = "CONNECT_REFRESH_FENCED"
        AND $unchanged == [1, { current: 1 }]
        AND $done.ok AND $done.data.state = "active" AND $done.data.version = 2
        AND (SELECT VALUE [claim_node, claim_until, scopes] FROM ONLY connect_connection:oauth) == [NONE, NONE, ["echo:read", "echo:write"]]
        AND (SELECT VALUE [latest_version, labels] FROM ONLY <record> $secret) == [2, { current: 2, previous: 1 }]
        AND (SELECT VALUE envelope FROM ONLY secrets_version WHERE secret = <record> $secret AND number = 2 LIMIT 1) = "enc:v2:k1:V2";
};

-- test: écriture du secret refusée : version déjà écrite (écrivain en retard), autre secret, clé inconnue ; réservation gardée, rien d'écrit
{
    LET $secret = (SELECT VALUE secret FROM ONLY passe:j);
    LET $claim = fn::connect_refresh_claim({ connection: "connect_connection:oauth", node: "n1" });
    LET $late = fn::connect_refresh_complete({ connection: "connect_connection:oauth", node: "n1", generation: $claim.data.generation,
        version: { secret: $secret, number: 2, envelope: "enc:v2:k1:EN_RETARD", key_id: "k1" } });
    LET $key = fn::connect_refresh_complete({ connection: "connect_connection:oauth", node: "n1", generation: $claim.data.generation,
        version: { secret: $secret, number: 3, envelope: "enc:v2:k9:V3", key_id: "k9" } });
    LET $elsewhere = fn::connect_refresh_complete({ connection: "connect_connection:oauth", node: "n1", generation: $claim.data.generation,
        version: { secret: "secrets_secret:autre", number: 3, envelope: "enc:v2:k1:V3", key_id: "k1" } });
    LET $missing = fn::connect_refresh_complete({ connection: "connect_connection:oauth", node: "n1", generation: $claim.data.generation });
    LET $held = (SELECT VALUE [claim_node, claim_generation] FROM ONLY connect_connection:oauth);
    UPDATE connect_connection:oauth SET claim_until = time::now() - 1s;
    RETURN $late.error.code = "CONNECT_SECRET_UNAVAILABLE" AND $late.error.details.cause = "SECRETS_VERSION_CONFLICT"
        AND $key.error.code = "CONNECT_SECRET_UNAVAILABLE" AND $key.error.details.cause = "SECRETS_TENANT_KEY_CONFLICT"
        AND $elsewhere.error.code = "CONNECT_INVALID_PARAMETERS"
        AND $missing.error.code = "CONNECT_INVALID_PARAMETERS"
        AND $held == ["n1", $claim.data.generation]
        AND (SELECT VALUE latest_version FROM ONLY <record> $secret) = 2
        AND (SELECT VALUE envelope FROM ONLY secrets_version WHERE secret = <record> $secret AND number = 2 LIMIT 1) = "enc:v2:k1:V2";
};

-- test: échecs du renouvellement : compte, puis abandon après les jours d'échecs continus
{
    LET $claim = fn::connect_refresh_claim({ connection: "connect_connection:oauth", node: "n1" });
    LET $failed = fn::connect_refresh_fail({ connection: "connect_connection:oauth", node: "n1", generation: $claim.data.generation, code: "CONNECT_REMOTE_UNAVAILABLE" });
    UPDATE connect_connection:oauth SET refresh_failing_since = time::now() - 5d;
    LET $claim2 = fn::connect_refresh_claim({ connection: "connect_connection:oauth", node: "n1" });
    LET $exhausted = fn::connect_refresh_fail({ connection: "connect_connection:oauth", node: "n1", generation: $claim2.data.generation, code: "CONNECT_REMOTE_UNAVAILABLE" });
    RETURN $failed.data.attempts = 1 AND !$failed.data.exhausted AND $failed.data.state = "active"
        AND $exhausted.data.exhausted AND $exhausted.data.state = "error" AND $exhausted.data.attempts = 2
        AND fn::connect_refresh_claim({ connection: "connect_connection:oauth", node: "n1" }).error.code = "CONNECT_REFRESH_EXHAUSTED"
        AND count(SELECT id FROM event_outbox WHERE event_type = "connect.connection.refresh_failed") = 1
        AND count(SELECT id FROM event_outbox WHERE event_type = "connect.connection.error") = 1;
};

-- test: jeton refusé (invalid_grant) : réautorisation exigée
{
    UPDATE connect_connection:oauth SET state = "active", refresh_exhausted = false, refresh_failing_since = NONE, refresh_attempts = 0;
    LET $claim = fn::connect_refresh_claim({ connection: "connect_connection:oauth", node: "n1" });
    LET $reauth = fn::connect_refresh_fail({ connection: "connect_connection:oauth", node: "n1", generation: $claim.data.generation, code: "CONNECT_REAUTH_REQUIRED", reauth: true });
    RETURN $reauth.data.state = "reauth_required" AND !$reauth.data.exhausted
        AND count(SELECT id FROM event_outbox WHERE event_type = "connect.connection.reauth_required") = 2;
};

-- test: tâche de fond : connexions OAuth dont la fenêtre glissante approche (keep_alive_days)
{
    UPDATE connect_connection:oauth SET state = "active", last_refresh_success = time::now() - 40d;
    LET $due = fn::connect_refresh_due({});
    UPDATE connect_connection:oauth SET last_refresh_success = time::now();
    RETURN $due.data.items == [{ connection: connect_connection:oauth, tenant: auth_organization:alpha, connector: "test_echo" }]
        AND fn::connect_refresh_due({ limit: 10 }).data.items == []
        AND fn::connect_refresh_fields().connection.required;
};

-- test: renouvellement réservé à la session système et à connect.worker
-- en tant que: membre
RETURN fn::connect_refresh_claim({ connection: "connect_connection:oauth", node: "n1" }).error.code == "CONNECT_PERMISSION_DENIED"
    AND fn::connect_refresh_extend({ connection: "connect_connection:oauth", node: "n1", generation: 1 }).error.code == "CONNECT_PERMISSION_DENIED"
    AND fn::connect_refresh_complete({ connection: "connect_connection:oauth", node: "n1", generation: 1, version: { secret: "secrets_secret:x" } }).error.code == "CONNECT_PERMISSION_DENIED"
    AND fn::connect_refresh_due({}).error.code == "CONNECT_PERMISSION_DENIED";

-- test: le compte de service connect.worker réserve, prolonge et note un échec ; l'écriture du jeton reste à la session système
-- en tant que: robot
{
    LET $claim = fn::connect_refresh_claim({ connection: "connect_connection:oauth", node: "w1" });
    LET $extended = fn::connect_refresh_extend({ connection: "connect_connection:oauth", node: "w1", generation: $claim.data.generation });
    LET $refused = fn::connect_refresh_complete({ connection: "connect_connection:oauth", node: "w1", generation: $claim.data.generation,
        version: { secret: "secrets_secret:x", number: 3, envelope: "enc:v2:k1:V3", key_id: "k1" }, token_expires_at: time::now() + 1h });
    LET $failed = fn::connect_refresh_fail({ connection: "connect_connection:oauth", node: "w1", generation: $claim.data.generation, code: "CONNECT_REMOTE_UNAVAILABLE" });
    RETURN $claim.ok AND $extended.ok AND $refused.error.code = "CONNECT_PERMISSION_DENIED" AND $failed.ok AND fn::connect_refresh_due({}).ok;
};

-- test: révocation par le propriétaire
-- en tant que: membre
{
    LET $connection = (SELECT VALUE membre FROM ONLY passe:c);
    LET $revoked = fn::connect_connection_revoke({ connection: $connection });
    LET $again = fn::connect_connection_revoke({ connection: $connection });
    RETURN $revoked.data.state = "revoked" AND $revoked.data.revoked_at IS NOT NONE AND $again.error.code = "CONNECT_CONNECTION_STATE_INVALID";
};

-- test: connexion révoquée : réactivation par écriture directe du propriétaire, refusée
-- en tant que: membre
-- attendu-erreur: CONNECT_WRITE_FORBIDDEN
UPDATE <record> (SELECT VALUE membre FROM ONLY passe:c) SET state = "active", revoked_at = NONE;

-- test: suppression par le propriétaire ; compte libéré ; rejouable tant que le secret n'est pas détruit ; aucune renaissance
-- en tant que: membre
{
    LET $connection = (SELECT VALUE membre FROM ONLY passe:c);
    LET $deleted = fn::connect_connection_delete({ connection: $connection });
    LET $replayed = fn::connect_connection_delete({ connection: $connection });
    RETURN (SELECT VALUE state FROM ONLY <record> $connection) = "deleted"
        AND $deleted.data.state = "deleted" AND $deleted.data.deleted_at IS NOT NONE AND $deleted.data.secret_destroyed_at IS NONE
        AND $replayed.ok AND $replayed.data.deleted_at = $deleted.data.deleted_at
        AND fn::connect_connection_secret_destroy({ connection: $connection }).error.code = "CONNECT_PERMISSION_DENIED"
        AND fn::connect_connection_update({ connection: $connection, label: "X" }).error.code = "CONNECT_CONNECTION_STATE_INVALID";
};

-- test: destruction du secret d'une connexion supprimée (session système) : notée, rejouable ; suppression close ensuite
{
    LET $connection = (SELECT VALUE membre FROM ONLY passe:c);
    LET $destroyed = fn::connect_connection_secret_destroy({ connection: $connection });
    LET $again = fn::connect_connection_secret_destroy({ connection: $connection });
    RETURN $destroyed.ok AND $destroyed.data.secret_destroyed_at IS NOT NONE
        AND $again.ok AND $again.data.secret_destroyed_at = $destroyed.data.secret_destroyed_at
        AND fn::connect_connection_secret_destroy({ connection: "connect_connection:oauth" }).error.code = "CONNECT_CONNECTION_STATE_INVALID"
        AND fn::connect_connection_secret_destroy({ connection: "connect_connection:absente" }).error.code = "CONNECT_CONNECTION_NOT_FOUND"
        AND fn::connect_connection_secret_cleanup((SELECT * FROM ONLY connect_connection:oauth)).code = "CONNECT_CONNECTION_STATE_INVALID"
        AND fn::connect_connection_secret_cleanup($destroyed.data).done;
};

-- test: suppression d'une connexion dont le secret est détruit : refusée
-- en tant que: membre
RETURN fn::connect_connection_delete({ connection: (SELECT VALUE membre FROM ONLY passe:c) }).error.code == "CONNECT_CONNECTION_STATE_INVALID";

-- test: connexion supprimée : compte extérieur libéré, repris par une autre connexion
RETURN (SELECT VALUE account_key FROM ONLY <record> (SELECT VALUE membre FROM ONLY passe:c)) IS NONE
    AND fn::connect_connection_activate({ connection: (SELECT VALUE doublon FROM ONLY passe:c), account_id: "acct-1" }).data.state = "active";

-- test: connexion supprimée : renaissance refusée par la garde
-- attendu-erreur: CONNECT_CONNECTION_STATE_INVALID
UPDATE <record> (SELECT VALUE membre FROM ONLY passe:c) SET state = "active";

-- test: connexions listées sans les supprimées ; vue et chargement internes
{
    LET $row = (SELECT * FROM ONLY <record> (SELECT VALUE doublon FROM ONLY passe:c));
    RETURN fn::connect_connection_list({ tenant: "auth_organization:alpha" }).data.total = 2
        AND fn::connect_connection_list({ tenant: "auth_organization:alpha", state: "deleted" }).data.total = 1
        AND fn::connect_connection_view($row).account_id = "acct-1"
        AND fn::connect_connection_load({ connection: "connect_connection:absente" }, "read").error.error.code = "CONNECT_CONNECTION_NOT_FOUND"
        AND fn::connect_connection_load({ connection: <string> $row.id }, "system").row.id = $row.id;
};

-- test: événements sans compte extérieur ni libellé ; journal des créations, partages, états
RETURN count(SELECT id FROM event_outbox WHERE event_type = "connect.connection.created") = 3
    AND count(SELECT id FROM event_outbox WHERE event_type = "connect.connection.activated") >= 2
    AND count(SELECT id FROM event_outbox WHERE event_type = "connect.connection.revoked") = 1
    AND count(SELECT id FROM event_outbox WHERE event_type = "connect.connection.deleted") = 1
    AND count(SELECT id FROM event_outbox WHERE event_type = "connect.connection.updated") >= 2
    AND !string::contains(<string> (SELECT VALUE payload FROM event_outbox WHERE event_type CONTAINS "connect.connection."), "acct-1")
    AND !string::contains(<string> (SELECT VALUE payload FROM event_outbox WHERE event_type CONTAINS "connect.connection."), "Compte écho")
    AND "connection.share" IN (SELECT VALUE event.action FROM connect_audit WHERE scope_key = "alpha")
    AND "connection.scopes" IN (SELECT VALUE event.action FROM connect_audit WHERE scope_key = "alpha")
    AND "connection.revoked" IN (SELECT VALUE event.action FROM connect_audit WHERE scope_key = "alpha")
    AND fn::connect_audit_verify({ tenant: "auth_organization:alpha" }).data.valid;

-- préparation: connexions supprimées dont le secret est resté en place (destruction en échec chez l'hôte) : jetons, secret ordinaire, suppression récente
{
    LET $managed = fn::secrets_secret_create({ tenant: "auth_organization:alpha", path: "connect/connections/vieille/credentials", kind: "managed_token", consumers: ["lyxal_connect"] });
    LET $first = fn::secrets_version_add({ secret: <string> $managed.data.id, number: 1, envelope: "enc:v2:k1:T1", key_id: "k1" });
    LET $plain = fn::secrets_secret_create({ tenant: "auth_organization:alpha", path: "connect/connections/ordinaire/credentials", kind: "api_key", consumers: ["lyxal_connect"] });
    IF !$managed.ok OR !$first.ok OR !$plain.ok { THROW "PREPARATION_REFUSEE"; };
    CREATE connect_connection:vieille CONTENT { tenant: auth_organization:alpha, connector: "test_echo", major: 0, auth_mode: "oauth2_code", label: "Vieille", secret_path: "connect/connections/vieille/credentials", state: "deleted", deleted_at: time::now() - 1h, created_by: "system" };
    CREATE connect_connection:ordinaire CONTENT { tenant: auth_organization:alpha, connector: "test_echo", major: 0, auth_mode: "bearer", label: "Ordinaire", secret_path: "connect/connections/ordinaire/credentials", state: "deleted", deleted_at: time::now() - 1h, created_by: "system" };
    CREATE connect_connection:recente CONTENT { tenant: auth_organization:alpha, connector: "test_echo", major: 0, auth_mode: "bearer", label: "Récente", secret_path: "connect/connections/recente/credentials", state: "deleted", deleted_at: time::now(), created_by: "system" };
    UPSERT passe:p SET token = <string> $managed.data.id, plain = <string> $plain.data.id;
};

-- test: connect.purge sous le compte de service : secrets restés comptés en échec, rien détruit
-- en tant que: robot
{
    LET $purged = fn::connect_purge_due({});
    RETURN $purged.data.secrets_destroyed = 0 AND $purged.data.secrets_failed = 2;
};

-- test: connect.purge par la session système : jetons purgés, secret ordinaire détruit aussitôt (décision du CTO), destruction notée ; suppression récente laissée à l'hôte
{
    LET $purged = fn::connect_purge_due({});
    RETURN $purged.data.secrets_destroyed = 2 AND $purged.data.secrets_failed = 0
        AND !record::exists(<record> (SELECT VALUE token FROM ONLY passe:p))
        AND !record::exists(<record> (SELECT VALUE plain FROM ONLY passe:p))
        AND (SELECT VALUE secret_destroyed_at FROM ONLY connect_connection:vieille) IS NOT NONE
        AND (SELECT VALUE secret_destroyed_at FROM ONLY connect_connection:ordinaire) IS NOT NONE
        AND (SELECT VALUE secret_destroyed_at FROM ONLY connect_connection:recente) IS NONE
        AND fn::connect_purge_due({}).data == { oauth_sessions: 0, publications: 0, inbox: 0, secrets_destroyed: 0, secrets_held: 0, secrets_failed: 0, rotations_finished: 0, rotations_failed: 0, usage: 0, usage_batches: 0, poll_seen: 0 };
};

-- préparation: écriture des connexions refusée par la table
{
    DEFINE TABLE OVERWRITE connect_connection TYPE NORMAL SCHEMAFULL PERMISSIONS FOR select FULL FOR create, update, delete NONE;
};

-- test: connexions : écritures refusées par la table, erreur explicite
-- en tant que: admin
RETURN fn::connect_connection_create({ tenant: "auth_organization:alpha", connector: "test_echo", auth_mode: "bearer", label: "Refusée" }).error.code == "CONNECT_WRITE_FORBIDDEN"
    AND fn::connect_connection_update({ connection: (SELECT VALUE doublon FROM ONLY passe:c), label: "Y" }).error.code == "CONNECT_WRITE_FORBIDDEN"
    AND fn::connect_connection_revoke({ connection: (SELECT VALUE doublon FROM ONLY passe:c) }).error.code == "CONNECT_WRITE_FORBIDDEN"
    AND fn::connect_connection_delete({ connection: (SELECT VALUE doublon FROM ONLY passe:c) }).error.code == "CONNECT_WRITE_FORBIDDEN";

-- test: dernier usage, activation, essai et renouvellement : écritures refusées par la table (compte de service)
-- en tant que: robot
RETURN fn::connect_usage_touch({ connection: "connect_connection:oauth" }).error.code == "CONNECT_WRITE_FORBIDDEN"
    AND fn::connect_refresh_claim({ connection: "connect_connection:oauth", node: "w2" }).error.code == "CONNECT_REFRESH_IN_PROGRESS";
