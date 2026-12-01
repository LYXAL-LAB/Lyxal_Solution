-- lyxal-test: assertions
-- Exécution (PR 3) : préparation d'un essai (opération d'essai ou « qui suis-je », connexion en
-- attente, propriétaire), adresse choisie du connecteur HTTP générique (hôtes permis et refusés
-- des réglages), clé d'idempotence contrôlée par lyxal_core, opération « qui suis-je » rendue à
-- l'hôte, recherche plein texte du catalogue (libellés traduits en français et en anglais),
-- réservation de renouvellement libérée sans issue (jeton remplacé entre-temps).
-- connecteurs: test_echo, http, slack
--
-- identité admin: { "id": "auth_session:admin", "pv": 1, "permissions": ["connect.catalog.read", "connect.connection.read", "connect.connection.create", "connect.connection.use", "connect.connection.manage", "connect.settings.manage"] }
-- identité membre: { "id": "auth_session:membre", "pv": 1, "permissions": ["connect.catalog.read", "connect.connection.read", "connect.connection.create"] }
-- identité collegue: { "id": "auth_session:collegue", "pv": 1, "permissions": ["connect.catalog.read", "connect.connection.read", "connect.connection.use"] }
-- identité lecteur: { "id": "auth_session:lecteur", "pv": 1, "permissions": ["connect.catalog.read"] }
-- identité robot: { "id": "auth_session:robot", "pv": 1, "permissions": ["connect.worker"] }

-- préparation: organisation, identités, sessions ; connecteurs test_echo, http et slack enregistrés (release)
{
    CREATE auth_organization:alpha CONTENT { slug: "alpha", name: "Alpha BTP" };
    FOR $n IN ["admin", "membre", "collegue", "lecteur"] {
        CREATE type::record("auth_identity", $n) CONTENT { schema: auth_identity_schema:default_v1, traits: { email: $n + "@lyxal.test" } };
        RELATE (type::record("auth_identity", $n))->auth_member_of->auth_organization:alpha;
        CREATE type::record("auth_session", $n) CONTENT { identity: type::record("auth_identity", $n), organization: auth_organization:alpha, idle_expires_at: time::now() + 1h, expires_at: time::now() + 1d };
    };
    -- Permissions effectives au nom d'un acteur (session système) : administrateur d'organisation,
    -- rôle « créateur » (connect.connection.create) du membre
    RELATE (SELECT VALUE id FROM ONLY auth_member_of WHERE in = auth_identity:admin LIMIT 1)->auth_has_role->auth_role:organization_admin;
    CREATE auth_role:createur CONTENT { scope_key: "installation", key: "createur", name: "Créateur", scope: "organization", system: false };
    RELATE auth_role:createur->auth_role_grants->auth_permission:⟨connect.connection.create⟩;
    RELATE (SELECT VALUE id FROM ONLY auth_member_of WHERE in = auth_identity:membre LIMIT 1)->auth_has_role->auth_role:createur;
    CREATE auth_identity:robot CONTENT { schema: auth_identity_schema:default_v1, traits: { email: "robot@lyxal.test" } };
    CREATE auth_session:robot CONTENT { identity: auth_identity:robot, idle_expires_at: time::now() + 1h, expires_at: time::now() + 1d };
    LET $schemes = { auth: ["none", "api_key_header", "api_key_query", "basic", "bearer", "oauth2_code", "oauth2_client_credentials", "oauth2_jwt_bearer"], verification: ["stripe_v1", "slack_v0", "hmac_sha256_hex", "shared_token"], handshake: ["slack_url_verification", "ms_graph_validation_token", "google_channel_sync"], encoder: ["mime_base64url"], subscription: ["google_watch", "ms_graph_subscription", "stripe_webhook_endpoint"] };
    LET $register = |$connector: string, $data: object, $functions: array<string>, $fill: string| {
        LET $begin = fn::connect_definition_publish_begin({ connector: $connector, version: "0.1.0", fingerprint: string::repeat($fill, 64), origin: "release" });
        RETURN fn::connect_definition_register({ token: $begin.data.token, connector: $connector, version: "0.1.0", fingerprint: string::repeat($fill, 64), source: "-- " + $connector, functions: $functions, data: $data, schemes: $schemes }).ok;
    };
    LET $echo = $register("test_echo", fn::connect_op_test_echo_v0_definition(), ["connect_op_test_echo_v0_definition", "connect_op_test_echo_v0_ping_request", "connect_op_test_echo_v0_ping_response", "connect_op_test_echo_v0_message_send_request", "connect_op_test_echo_v0_message_send_response", "connect_op_test_echo_v0_items_list_request", "connect_op_test_echo_v0_items_list_response", "connect_op_test_echo_v0_changes_list_request", "connect_op_test_echo_v0_changes_list_response"], "a");
    LET $http = $register("http", fn::connect_op_http_v0_definition(), ["connect_op_http_v0_definition", "connect_op_http_v0_request_request", "connect_op_http_v0_request_response"], "b");
    LET $slack = $register("slack", fn::connect_op_slack_v0_definition(), ["connect_op_slack_v0_definition", "connect_op_slack_v0_error", "connect_op_slack_v0_auth_test_request", "connect_op_slack_v0_auth_test_response", "connect_op_slack_v0_chat_post_message_request", "connect_op_slack_v0_chat_post_message_response", "connect_op_slack_v0_conversations_list_request", "connect_op_slack_v0_conversations_list_response"], "c");
    IF !$echo OR !$http OR !$slack { THROW "PREPARATION_REFUSEE"; };
    DEFINE TABLE OVERWRITE passe SCHEMALESS PERMISSIONS FULL;
};

-- test: textes de recherche : identifiants et libellés traduits (fr, en)
{
    LET $search = fn::connect_definition_search("slack", fn::connect_op_slack_v0_definition());
    LET $row = (SELECT search_fr, search_en FROM ONLY connect_definition:["slack", "0.1.0"]);
    RETURN string::contains($search.fr, "Publier un message dans un canal") AND string::contains($search.en, "Post a message to a channel")
        AND string::contains($search.fr, "chat post message") AND string::contains($search.fr, "Communication")
        AND $row.search_fr = $search.fr AND $row.search_en = $search.en
        AND fn::connect_definition_search("x", { labels: { name: "connect.absent.name" }, operations: [] }).fr = "x x connect.absent.name";
};

-- test: recherche plein texte : en français (racines), en anglais, par identifiant ; rien trouvé
-- en tant que: membre
{
    LET $find = |$query: string| fn::connect_definition_list({ tenant: "auth_organization:alpha", query: $query }).data.items.connector;
    RETURN $find("canaux") == ["slack"] AND $find("message") == ["slack", "test_echo"] AND $find("channel") == ["slack"]
        AND $find("http") == ["http"] AND $find("requête") == ["http"] AND $find("facture") == []
        AND fn::connect_definition_list({ tenant: "auth_organization:alpha", query: "" }).error.code == "CONNECT_INVALID_PARAMETERS"
        AND array::all(fn::connect_definition_list({ tenant: "auth_organization:alpha" }).data.items, |$i| $i.search_fr IS NONE);
};

-- test: connexions : clé du membre (en attente), HTTP générique de l'administrateur
-- en tant que: membre
{
    LET $created = fn::connect_connection_create({ tenant: "auth_organization:alpha", connector: "test_echo", auth_mode: "bearer", label: "Écho" });
    UPSERT passe:c SET echo = <string> $created.data.id;
    RETURN $created.ok AND $created.data.state = "pending";
};

-- test: connexions HTTP générique de l'administrateur (seul à pouvoir en créer)
-- en tant que: admin
{
    LET $created = fn::connect_connection_create({ tenant: "auth_organization:alpha", connector: "http", auth_mode: "api_key_header", label: "CRM", visibility: "organization", config: { base_url: "https://api.crm.exemple.fr/v2" } });
    LET $blocked = fn::connect_connection_create({ tenant: "auth_organization:alpha", connector: "http", auth_mode: "none", label: "Interne", visibility: "organization", config: { base_url: "https://intranet.exemple.fr" } });
    UPSERT passe:c MERGE { http: <string> $created.data.id, interne: <string> $blocked.data.id };
    RETURN $created.ok AND $blocked.ok;
};

-- test: essai par le propriétaire : opération d'essai, connexion en attente permise
-- en tant que: membre
{
    LET $connection = (SELECT VALUE echo FROM ONLY passe:c);
    LET $test = fn::connect_operation_prepare({ tenant: "auth_organization:alpha", connection: $connection, test: true });
    RETURN $test.ok AND $test.data.operation = "ping" AND $test.data.state = "pending" AND $test.data.test_operation = "ping" AND $test.data.whoami_operation IS NONE
        AND $test.data.request_function = "connect_op_test_echo_v0_ping_request"
        AND fn::connect_operation_prepare({ tenant: "auth_organization:alpha", connection: $connection, test: true, operation: "test_echo@0/message_send", input: { channel: "a", text: "b" } }).error.code = "CONNECT_OPERATION_NOT_FOUND"
        AND fn::connect_operation_prepare({ tenant: "auth_organization:alpha", connection: $connection, operation: "test_echo@0/ping" }).error.code = "CONNECT_CONNECTION_NOT_USABLE"
        AND fn::connect_operation_prepare({ tenant: "auth_organization:alpha", connection: $connection }).error.code = "CONNECT_INVALID_PARAMETERS";
};

-- test: essai refusé : connexion d'autrui, en attente, pour un utilisateur sans droit
-- en tant que: collegue
RETURN fn::connect_operation_prepare({ tenant: "auth_organization:alpha", connection: (SELECT VALUE echo FROM ONLY passe:c), test: true }).error.code == "CONNECT_CONNECTION_NOT_FOUND";

-- test: droits d'un appel : gestionnaire, usage et visibilité, propriétaire pour un essai seulement
{
    LET $row = (SELECT * FROM ONLY <record> (SELECT VALUE echo FROM ONLY passe:c));
    RETURN fn::connect_operation_rights($row, auth_identity:membre, true, true)
        AND !fn::connect_operation_rights($row, auth_identity:membre, true, false)
        AND !fn::connect_operation_rights($row, auth_identity:lecteur, true, true)
        AND !fn::connect_operation_rights($row, NONE, true, true);
};

-- test: essai d'une connexion en attente ; un appel ordinaire exige une connexion active
{
    LET $connection = (SELECT VALUE echo FROM ONLY passe:c);
    LET $test = fn::connect_operation_prepare({ tenant: "auth_organization:alpha", connection: $connection, test: true, actor: "auth_identity:membre" });
    LET $call = fn::connect_operation_prepare({ tenant: "auth_organization:alpha", connection: $connection, operation: "test_echo@0/ping", actor: "auth_identity:admin" });
    UPDATE <record> $connection SET state = "revoked";
    LET $revoked = fn::connect_operation_prepare({ tenant: "auth_organization:alpha", connection: $connection, test: true, actor: "auth_identity:admin" });
    UPDATE <record> $connection SET state = "pending";
    RETURN $test.ok AND $call.error.code = "CONNECT_CONNECTION_STATE_INVALID" AND $revoked.error.code = "CONNECT_CONNECTION_STATE_INVALID";
};

-- test: HTTP générique : adresse refusée tant que l'hôte n'est pas permis par l'installation
{
    LET $connection = (SELECT VALUE http FROM ONLY passe:c);
    RETURN fn::connect_operation_prepare({ tenant: "auth_organization:alpha", connection: $connection, test: true, actor: "auth_identity:admin" }).error.code == "CONNECT_DESTINATION_FORBIDDEN";
};

-- test: HTTP générique : hôte permis (suffixe), hôte refusé par l'organisation, adresse non HTTPS
{
    UPSERT connect_settings:installation MERGE { http_allowed_hosts: { exact: [], suffixes: ["exemple.fr"] } };
    UPSERT connect_settings:alpha MERGE { tenant: auth_organization:alpha, http_denied_hosts: { exact: ["intranet.exemple.fr"], suffixes: [] } };
    LET $http = (SELECT VALUE http FROM ONLY passe:c);
    LET $allowed = fn::connect_operation_prepare({ tenant: "auth_organization:alpha", connection: $http, test: true, actor: "auth_identity:admin" });
    LET $denied = fn::connect_operation_prepare({ tenant: "auth_organization:alpha", connection: (SELECT VALUE interne FROM ONLY passe:c), test: true, actor: "auth_identity:admin" });
    LET $settings = fn::connect_settings_effective({ tenant: auth_organization:alpha });
    LET $definition = fn::connect_definition_current("http", 0);
    RETURN $allowed.ok AND $allowed.data.destination = "user_chosen" AND $allowed.data.base_url = "https://api.crm.exemple.fr/v2"
        AND $allowed.data.hosts == { exact: ["api.crm.exemple.fr"], suffixes: [] } AND $allowed.data.operation = "request"
        AND $allowed.data.input == { method: "GET", query: {}, headers: {} } AND $allowed.data.effect = "write"
        AND $denied.error.code = "CONNECT_DESTINATION_FORBIDDEN"
        AND fn::connect_operation_destination($definition, { config: { base_url: "http://api.crm.exemple.fr" } }, $settings).code = "CONNECT_DESTINATION_FORBIDDEN"
        AND fn::connect_operation_destination($definition, { config: {} }, $settings).code = "CONNECT_DESTINATION_FORBIDDEN"
        AND fn::connect_operation_destination(fn::connect_definition_current("slack", 0), {}, $settings) == { base_url: "https://slack.com/api", hosts: { exact: ["slack.com"], suffixes: [] } };
};

-- test: clé d'idempotence contrôlée par lyxal_core ; rendue avec l'en-tête déclaré
{
    LET $connection = (SELECT VALUE echo FROM ONLY passe:c);
    UPDATE <record> $connection SET state = "active", visibility = "organization";
    LET $prepared = fn::connect_operation_prepare({ tenant: "auth_organization:alpha", connection: $connection, operation: "test_echo@0/message_send", input: { channel: "general", text: "x" }, idempotency_key: "commande-42-envoi", actor: "auth_identity:admin" });
    LET $refused = fn::connect_operation_prepare({ tenant: "auth_organization:alpha", connection: $connection, operation: "test_echo@0/message_send", input: { channel: "general", text: "x" }, idempotency_key: "court", actor: "auth_identity:admin" });
    RETURN $prepared.ok AND $prepared.data.idempotency_header = "idempotency-key" AND $prepared.data.idempotency_key = "commande-42-envoi"
        AND $refused.error.code = "CONNECT_INVALID_PARAMETERS" AND $refused.error.details.fields.idempotency_key IS NOT NONE;
};

-- test: « qui suis-je » du moyen OAuth rendu à l'hôte (Slack : auth_test) ; aucun pour test_echo
-- en tant que: robot
{
    LET $slack = fn::connect_definition_auth({ connector: "slack", major: 0, kind: "oauth2_code" });
    LET $echo = fn::connect_definition_auth({ connector: "test_echo", major: 0, kind: "oauth2_code" });
    RETURN $slack.ok AND $slack.data.base_url = "https://slack.com/api"
        AND $slack.data.whoami == { operation: "auth_test", request_function: "connect_op_slack_v0_auth_test_request", response_function: "connect_op_slack_v0_auth_test_response" }
        AND $echo.ok AND $echo.data.whoami IS NONE;
};

-- test: données refusées : opération « qui suis-je » inexistante
{
    LET $data = object::extend(fn::connect_op_slack_v0_definition(), { version: "0.2.0", whoami: { operation: "absente" } });
    LET $checked = fn::connect_definition_check({ data: $data, connector: "slack", version: "0.2.0", major: 0, functions: ["connect_op_slack_v0_definition", "connect_op_slack_v0_auth_test_request", "connect_op_slack_v0_auth_test_response", "connect_op_slack_v0_chat_post_message_request", "connect_op_slack_v0_chat_post_message_response", "connect_op_slack_v0_conversations_list_request", "connect_op_slack_v0_conversations_list_response"], schemes: { auth: ["bearer", "oauth2_code"], verification: ["slack_v0"], handshake: ["slack_url_verification"], encoder: [], subscription: [] } });
    RETURN !$checked.valid AND $checked.by_field["whoami.operation"] == ["CONNECT_OPERATION_NOT_FOUND"];
};

-- test: réservation libérée sans issue : ni succès ni échec compté ; génération gardée
{
    CREATE connect_connection:oauth CONTENT { tenant: auth_organization:alpha, connector: "slack", major: 0, auth_mode: "oauth2_code", owner: auth_identity:membre, visibility: "organization", label: "Slack", scopes: [], secret_path: "connect/connections/oauth/credentials", state: "active", created_by: "system" };
    LET $claim = fn::connect_refresh_claim({ connection: "connect_connection:oauth", node: "n1" });
    LET $wrong = fn::connect_refresh_release({ connection: "connect_connection:oauth", node: "n2", generation: $claim.data.generation });
    LET $released = fn::connect_refresh_release({ connection: "connect_connection:oauth", node: "n1", generation: $claim.data.generation });
    LET $again = fn::connect_refresh_release({ connection: "connect_connection:oauth", node: "n1", generation: $claim.data.generation });
    LET $row = (SELECT * FROM ONLY connect_connection:oauth);
    LET $next = fn::connect_refresh_claim({ connection: "connect_connection:oauth", node: "n2" });
    RETURN $wrong.error.code = "CONNECT_REFRESH_FENCED"
        AND $released.ok AND $released.data.released AND $released.data.generation = $claim.data.generation
        AND $again.error.code = "CONNECT_REFRESH_FENCED"
        AND $row.claim_node IS NONE AND $row.claim_until IS NONE AND $row.refresh_attempts = 0
        AND $row.last_refresh_failure IS NONE AND $row.last_refresh_success IS NONE AND $row.last_error_code IS NONE
        AND $next.ok AND $next.data.generation = $claim.data.generation + 1;
};

-- test: libération réservée à la session système et à connect.worker
-- en tant que: membre
RETURN fn::connect_refresh_release({ connection: "connect_connection:oauth", node: "n2", generation: 2 }).error.code == "CONNECT_PERMISSION_DENIED";
