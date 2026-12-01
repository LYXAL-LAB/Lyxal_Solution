-- lyxal-test: assertions
-- Catalogue et publication : ouverture (release, publication à droit propre et assurance
-- récente), enregistrement (jeton, empreinte, données contrôlées, ancienne version remplacée),
-- échec journalisé, version qui ne recule pas, même numéro et autre empreinte, rejeu de la
-- release, lecture du catalogue, des versions et du texte.
-- connecteurs: test_echo
--
-- identité auteur: { "id": "auth_session:auteur", "pv": 1, "permissions": ["connect.definition.publish"] }
-- identité perime: { "id": "auth_session:perime", "pv": 1, "permissions": ["connect.definition.publish"] }
-- identité plateforme: { "id": "auth_session:plateforme", "pv": 1, "permissions": ["connect.installation.manage"] }
-- identité membre: { "id": "auth_session:membre", "pv": 1, "permissions": ["connect.catalog.read"] }
-- identité admin: { "id": "auth_session:admin", "pv": 1, "permissions": ["connect.catalog.read", "connect.settings.manage"] }
-- identité exterieur: { "id": "auth_session:exterieur", "pv": 1, "permissions": [] }

-- préparation: organisations, identités, sessions ; schémas spéciaux du binaire
{
    CREATE auth_organization:alpha CONTENT { slug: "alpha", name: "Alpha BTP" };
    FOR $n IN ["auteur", "perime", "plateforme", "membre", "admin", "exterieur"] {
        CREATE type::record("auth_identity", $n) CONTENT { schema: auth_identity_schema:default_v1, traits: { email: $n + "@lyxal.test" } };
        RELATE (type::record("auth_identity", $n))->auth_member_of->auth_organization:alpha;
        CREATE type::record("auth_session", $n) CONTENT { identity: type::record("auth_identity", $n), organization: auth_organization:alpha, idle_expires_at: time::now() + 1h, expires_at: time::now() + 1d };
    };
    -- Authentification ancienne : assurance non récente
    UPDATE auth_session:perime SET authenticated_at = time::now() - 2h;
    DEFINE TABLE OVERWRITE passe SCHEMALESS PERMISSIONS FULL;
    CREATE passe:schemes CONTENT {
        auth: ["none", "api_key_header", "api_key_query", "basic", "bearer", "oauth2_code", "oauth2_client_credentials", "oauth2_jwt_bearer"],
        verification: ["stripe_v1", "slack_v0", "hmac_sha256_hex", "shared_token"],
        handshake: ["slack_url_verification", "ms_graph_validation_token", "google_channel_sync"],
        encoder: ["mime_base64url"],
        subscription: ["google_watch", "ms_graph_subscription", "stripe_webhook_endpoint"]
    };
    CREATE passe:functions SET names = ["connect_op_test_echo_v0_definition", "connect_op_test_echo_v0_ping_request", "connect_op_test_echo_v0_ping_response", "connect_op_test_echo_v0_message_send_request", "connect_op_test_echo_v0_message_send_response", "connect_op_test_echo_v0_items_list_request", "connect_op_test_echo_v0_items_list_response", "connect_op_test_echo_v0_changes_list_request", "connect_op_test_echo_v0_changes_list_response"];
};

-- test: règle de version et désignation d'une opération
RETURN fn::validation_object_execute({ v: "0.1.0" }, { fields: { v: fn::connect_version_rule() }, unknown_keys: "reject" }, 10).valid
    AND !fn::validation_object_execute({ v: "0.1.0-beta" }, { fields: { v: fn::connect_version_rule() }, unknown_keys: "reject" }, 10).valid
    AND fn::connect_operation_ref("test_echo@0/ping") == { connector: "test_echo", major: 0, operation: "ping" }
    AND fn::connect_operation_ref("Test@0/ping") IS NONE AND fn::connect_operation_ref("test_echo/ping") IS NONE;

-- test: hôte déclaré : nom exact ou suffixe, jamais un autre domaine
RETURN fn::connect_host_declared("https://echo.lyxal.test/v1", { exact: ["echo.lyxal.test"], suffixes: [] })
    AND fn::connect_host_declared("https://a.zendesk.com/api", { exact: [], suffixes: ["zendesk.com"] })
    AND !fn::connect_host_declared("https://evilzendesk.com/api", { exact: [], suffixes: ["zendesk.com"] })
    AND !fn::connect_host_declared(NONE, { exact: ["x.test"], suffixes: [] });

-- test: rien en service : plan d'installation, aucune version courante
RETURN fn::connect_definition_plan("test_echo", "0.1.0", string::repeat("a", 64)) == { action: "install", major: 0, current: NONE }
    AND fn::connect_definition_current("test_echo", NONE) IS NONE;

-- test: release réservée à la session système
-- en tant que: auteur
RETURN fn::connect_definition_publish_begin({ connector: "test_echo", version: "0.1.0", fingerprint: string::repeat("a", 64), origin: "release" }).error.code == "CONNECT_PERMISSION_DENIED";

-- test: publication refusée sans le droit propre
-- en tant que: plateforme
RETURN fn::connect_definition_publish_begin({ connector: "test_echo", version: "0.1.0", fingerprint: string::repeat("a", 64) }).error.code == "CONNECT_PERMISSION_DENIED";

-- test: publication refusée sans authentification récente
-- en tant que: perime
RETURN fn::connect_definition_publish_begin({ connector: "test_echo", version: "0.1.0", fingerprint: string::repeat("a", 64) }).error.code == "AUTH_REAUTHENTICATION_REQUIRED";

-- test: jeton de publication créé directement sans authentification récente, refusé
-- en tant que: perime
-- attendu-erreur: CONNECT_WRITE_FORBIDDEN
CREATE connect_publication CONTENT { connector: "test_echo", version: "9.0.0", fingerprint: string::repeat("b", 64), origin: "publication", actor: "auth_identity:perime", expires_at: time::now() + 60s };

-- test: jeton de publication créé directement comme une release, refusé
-- en tant que: auteur
-- attendu-erreur: CONNECT_WRITE_FORBIDDEN
CREATE connect_publication CONTENT { connector: "test_echo", version: "9.0.0", fingerprint: string::repeat("b", 64), origin: "release", actor: "system", expires_at: time::now() + 1d };

-- test: paramètres refusés par lyxal_core
RETURN fn::connect_definition_publish_begin({ connector: "Echo", version: "1.0", fingerprint: "zz" }).error.code == "CONNECT_INVALID_PARAMETERS"
    AND fn::connect_definition_publish_begin({ connector: "test_echo", version: "0.1.0", fingerprint: string::repeat("a", 64), extra: 1 }).error.code == "CONNECT_INVALID_PARAMETERS";

-- test: release ouverte par la session système : jeton de 60 s
{
    LET $begin = fn::connect_definition_publish_begin({ connector: "test_echo", version: "0.1.0", fingerprint: string::repeat("a", 64), origin: "release" });
    UPSERT passe:token SET value = $begin.data.token;
    RETURN $begin.ok AND $begin.data.action = "install" AND $begin.data.current IS NONE AND $begin.data.major = 0
        AND $begin.data.expires_at > time::now() AND $begin.data.expires_at <= time::now() + 60s
        AND (SELECT VALUE origin FROM ONLY <record> $begin.data.token) = "release";
};

-- test: données du connecteur contrôlées : conformes
RETURN fn::connect_definition_check({
    data: fn::connect_op_test_echo_v0_definition(), connector: "test_echo", version: "0.1.0", major: 0,
    functions: (SELECT VALUE names FROM ONLY passe:functions), schemes: (SELECT * OMIT id FROM ONLY passe:schemes)
}).valid;

-- test: données refusées : opération sans ses fonctions, hôte non déclaré, schéma inconnu du binaire, identifiants en double
{
    LET $data = fn::connect_op_test_echo_v0_definition();
    LET $schemes = (SELECT * OMIT id FROM ONLY passe:schemes);
    LET $names = (SELECT VALUE names FROM ONLY passe:functions);
    LET $missing = fn::connect_definition_check({ data: $data, connector: "test_echo", version: "0.1.0", major: 0, functions: array::complement($names, ["connect_op_test_echo_v0_ping_response"]), schemes: $schemes });
    LET $host = fn::connect_definition_check({ data: object::extend($data, { base_url: "https://ailleurs.test/v1" }), connector: "test_echo", version: "0.1.0", major: 0, functions: $names, schemes: $schemes });
    LET $scheme = fn::connect_definition_check({ data: $data, connector: "test_echo", version: "0.1.0", major: 0, functions: $names, schemes: object::extend($schemes, { verification: ["stripe_v1"] }) });
    LET $twice = fn::connect_definition_check({ data: object::extend($data, { operations: array::concat($data.operations, [$data.operations[0]]) }), connector: "test_echo", version: "0.1.0", major: 0, functions: $names, schemes: $schemes });
    LET $other = fn::connect_definition_check({ data: object::extend($data, { id: "autre", inconnu: 1 }), connector: "test_echo", version: "0.1.0", major: 0, functions: $names, schemes: $schemes });
    LET $test_op = fn::connect_definition_check({ data: object::extend($data, { test: { operation: "absente" } }), connector: "test_echo", version: "0.1.0", major: 0, functions: $names, schemes: $schemes });
    RETURN !$missing.valid AND $missing.by_field["operations.ping"] == ["CONNECT_OPERATION_FUNCTIONS_MISSING"]
        AND !$host.valid AND $host.by_field.base_url == ["CONNECT_HOST_NOT_DECLARED"]
        AND !$scheme.valid AND !$twice.valid AND $twice.by_field.operations == ["CONNECT_DUPLICATE_ID"]
        AND !$other.valid AND !$test_op.valid;
};

-- test: enregistrement refusé hors de la session système
-- en tant que: plateforme
RETURN fn::connect_definition_register({
    token: "connect_publication:x", connector: "test_echo", version: "0.1.0", fingerprint: string::repeat("a", 64), source: "--",
    functions: [], data: {}, schemes: { auth: [], verification: [], handshake: [], encoder: [], subscription: [] }
}).error.code == "CONNECT_PERMISSION_DENIED";

-- test: enregistrement refusé : empreinte différente de celle annoncée
RETURN fn::connect_definition_register({
    token: (SELECT VALUE value FROM ONLY passe:token), connector: "test_echo", version: "0.1.0", fingerprint: string::repeat("b", 64), source: "-- texte",
    functions: (SELECT VALUE names FROM ONLY passe:functions), data: fn::connect_op_test_echo_v0_definition(), schemes: (SELECT * OMIT id FROM ONLY passe:schemes)
}).error.code == "CONNECT_DEFINITION_FINGERPRINT_MISMATCH";

-- test: enregistrement refusé : données hors format (fonctions manquantes)
RETURN fn::connect_definition_register({
    token: (SELECT VALUE value FROM ONLY passe:token), connector: "test_echo", version: "0.1.0", fingerprint: string::repeat("a", 64), source: "-- texte",
    functions: ["connect_op_test_echo_v0_definition"], data: fn::connect_op_test_echo_v0_definition(), schemes: (SELECT * OMIT id FROM ONLY passe:schemes)
}).error.code == "CONNECT_DEFINITION_INVALID";

-- test: version 0.1.0 enregistrée en service ; journal et événement sans le texte
{
    LET $registered = fn::connect_definition_register({
        token: (SELECT VALUE value FROM ONLY passe:token), connector: "test_echo", version: "0.1.0", fingerprint: string::repeat("a", 64), source: "-- texte du fichier 0.1.0",
        functions: (SELECT VALUE names FROM ONLY passe:functions), data: fn::connect_op_test_echo_v0_definition(), schemes: (SELECT * OMIT id FROM ONLY passe:schemes)
    });
    LET $row = (SELECT * FROM ONLY connect_definition:["test_echo", "0.1.0"]);
    LET $published = (SELECT VALUE payload FROM event_outbox WHERE event_type = "connect.definition.published")[0];
    RETURN $registered.ok AND $registered.data == { connector: "test_echo", version: "0.1.0", major: 0, fingerprint: string::repeat("a", 64), origin: "release", previous_version: NONE }
        AND $row.state = "in_service" AND $row.service_key = "test_echo@0" AND $row.origin = "release" AND $row.author = "system"
        AND array::len($row.functions) = 9 AND $row.data.destination = "declared" AND $row.data.stability = "beta"
        AND $published == { connector: "test_echo", version: "0.1.0", major: 0, fingerprint: string::repeat("a", 64), origin: "release" }
        AND !string::contains(<string> $published, "texte du fichier")
        AND count(SELECT id FROM connect_audit WHERE event.action = "definition.publish" AND event.outcome = "success") = 1
        AND (SELECT VALUE consumed_at FROM ONLY <record> (SELECT VALUE value FROM ONLY passe:token)) IS NOT NONE;
};

-- test: jeton consommé : un second enregistrement est refusé
RETURN fn::connect_definition_register({
    token: (SELECT VALUE value FROM ONLY passe:token), connector: "test_echo", version: "0.1.0", fingerprint: string::repeat("a", 64), source: "-- texte",
    functions: (SELECT VALUE names FROM ONLY passe:functions), data: fn::connect_op_test_echo_v0_definition(), schemes: (SELECT * OMIT id FROM ONLY passe:schemes)
}).error.code == "CONNECT_DEFINITION_PUBLISH_EXPIRED";

-- test: rejeu de la release : même version, même empreinte, rien à faire
{
    LET $begin = fn::connect_definition_publish_begin({ connector: "test_echo", version: "0.1.0", fingerprint: string::repeat("a", 64), origin: "release" });
    RETURN $begin.ok AND $begin.data.action = "unchanged" AND $begin.data.token IS NONE AND $begin.data.current.version = "0.1.0"
        AND array::len($begin.data.current.functions) = 9;
};

-- test: même numéro, autre empreinte : refusé
RETURN fn::connect_definition_publish_begin({ connector: "test_echo", version: "0.1.0", fingerprint: string::repeat("b", 64), origin: "release" }).error.code == "CONNECT_DEFINITION_CHECKSUM_MISMATCH";

-- test: une publication ne recule pas ni ne répète la version en service
-- en tant que: auteur
RETURN fn::connect_definition_publish_begin({ connector: "test_echo", version: "0.0.9", fingerprint: string::repeat("c", 64) }).error.code == "CONNECT_DEFINITION_VERSION_NOT_NEWER"
    AND fn::connect_definition_publish_begin({ connector: "test_echo", version: "0.1.0", fingerprint: string::repeat("a", 64) }).error.code == "CONNECT_DEFINITION_VERSION_NOT_NEWER";

-- test: publication à chaud ouverte par l'auteur (droit propre, assurance récente)
-- en tant que: auteur
{
    LET $begin = fn::connect_definition_publish_begin({ connector: "test_echo", version: "0.2.0", fingerprint: string::repeat("d", 64) });
    UPSERT passe:token2 SET value = $begin.data.token;
    RETURN $begin.ok AND $begin.data.action = "install" AND $begin.data.current.version = "0.1.0";
};

-- test: version 0.2.0 enregistrée : 0.1.0 remplacée, une seule version en service, auteur gardé
{
    LET $data = object::extend((SELECT VALUE data FROM ONLY connect_definition:["test_echo", "0.1.0"]), { version: "0.2.0" });
    LET $registered = fn::connect_definition_register({
        token: (SELECT VALUE value FROM ONLY passe:token2), connector: "test_echo", version: "0.2.0", fingerprint: string::repeat("d", 64), source: "-- texte du fichier 0.2.0",
        functions: (SELECT VALUE names FROM ONLY passe:functions), data: $data, schemes: (SELECT * OMIT id FROM ONLY passe:schemes)
    });
    RETURN $registered.ok AND $registered.data.previous_version = "0.1.0" AND $registered.data.origin = "publication"
        AND (SELECT VALUE state FROM ONLY connect_definition:["test_echo", "0.1.0"]) = "superseded"
        AND (SELECT VALUE superseded_at FROM ONLY connect_definition:["test_echo", "0.1.0"]) IS NOT NONE
        AND (SELECT VALUE service_key FROM ONLY connect_definition:["test_echo", "0.1.0"]) IS NONE
        AND (SELECT VALUE author FROM ONLY connect_definition:["test_echo", "0.2.0"]) = "auth_identity:auteur"
        AND fn::connect_definition_current("test_echo", 0).version = "0.2.0";
};

-- test: release d'un binaire plus ancien : la version publiée à chaud est gardée
{
    LET $begin = fn::connect_definition_publish_begin({ connector: "test_echo", version: "0.1.0", fingerprint: string::repeat("a", 64), origin: "release" });
    RETURN $begin.ok AND $begin.data.action = "keep_newer" AND $begin.data.current.version = "0.2.0" AND $begin.data.token IS NONE;
};

-- test: jeton échu refusé ; échec journalisé sans texte, jeton consommé
{
    LET $begin = fn::connect_definition_publish_begin({ connector: "test_echo", version: "0.3.0", fingerprint: string::repeat("e", 64), origin: "release" });
    UPDATE <record> $begin.data.token SET consumed_at = NONE;
    LET $late = fn::connect_definition_register({
        token: "connect_publication:inconnu", connector: "test_echo", version: "0.3.0", fingerprint: string::repeat("e", 64), source: "--",
        functions: (SELECT VALUE names FROM ONLY passe:functions), data: {}, schemes: (SELECT * OMIT id FROM ONLY passe:schemes)
    });
    LET $failed = fn::connect_definition_publish_fail({ token: $begin.data.token, connector: "test_echo", version: "0.3.0", fingerprint: string::repeat("e", 64), code: "CONNECT_DEFINITION_FORBIDDEN_STATEMENT", rule: "statement", line: 12 });
    LET $entry = (SELECT VALUE event FROM connect_audit WHERE event.outcome = "failure" ORDER BY seq DESC LIMIT 1)[0];
    RETURN $late.error.code = "CONNECT_DEFINITION_PUBLISH_EXPIRED" AND $failed.ok AND $failed.data.recorded
        AND $entry.action = "definition.publish" AND $entry.target = "test_echo@0.3.0" AND $entry.details.rule = "statement" AND $entry.details.line = 12
        AND $entry.details.origin = "release"
        AND (SELECT VALUE consumed_at FROM ONLY <record> $begin.data.token) IS NOT NONE;
};

-- test: échec journalisé réservé à la session système
-- en tant que: auteur
RETURN fn::connect_definition_publish_fail({ connector: "test_echo", code: "X_Y" }).error.code == "CONNECT_PERMISSION_DENIED";

-- test: catalogue lu par un membre : résumé de la version en service
-- en tant que: membre
{
    LET $list = fn::connect_definition_list({ tenant: "auth_organization:alpha" });
    LET $item = $list.data.items[0];
    RETURN $list.ok AND $list.data.total = 1 AND $item.connector = "test_echo" AND $item.version = "0.2.0" AND $item.enabled
        AND $item.operations.id == ["ping", "message_send", "items_list", "changes_list"] AND $item.auth == ["bearer", "api_key_header", "oauth2_code"]
        AND $item.triggers == [{ id: "event", kind: "webhook_manual" }, { id: "app_event", kind: "webhook_app" }, { id: "watch", kind: "webhook_subscription" }, { id: "graph", kind: "webhook_subscription" }, { id: "payments", kind: "webhook_manual" }, { id: "changes", kind: "polling" }, { id: "recent", kind: "polling" }] AND $item.categories == ["test"]
        AND fn::connect_definition_list({ tenant: "auth_organization:alpha", category: "payment" }).data.total = 0
        AND fn::connect_definition_list({}).data.total = 1;
};

-- test: version, opération et données complètes ; aucune ligne de texte lisible
-- en tant que: membre
{
    LET $definition = fn::connect_definition_get({ tenant: "auth_organization:alpha", connector: "test_echo" });
    LET $operation = fn::connect_definition_operation_get({ tenant: "auth_organization:alpha", operation: "test_echo@0/message_send" });
    RETURN $definition.ok AND $definition.data.data.base_url = "https://echo.lyxal.test/v1" AND $definition.data.fingerprint = string::repeat("d", 64)
        AND $operation.ok AND $operation.data.definition.effect = "write" AND $operation.data.version = "0.2.0"
        AND fn::connect_definition_operation_get({ tenant: "auth_organization:alpha", operation: "test_echo@0/absente" }).error.code = "CONNECT_OPERATION_NOT_FOUND"
        AND fn::connect_definition_operation_get({ tenant: "auth_organization:alpha", operation: "mauvais" }).error.code = "CONNECT_INVALID_PARAMETERS"
        AND fn::connect_definition_get({ tenant: "auth_organization:alpha", connector: "absent" }).error.code = "CONNECT_DEFINITION_NOT_FOUND"
        AND count(SELECT id FROM connect_definition) = 2 AND array::all((SELECT source FROM connect_definition), |$r| $r.source IS NONE);
};

-- test: versions et texte réservés à connect.installation.manage
-- en tant que: membre
RETURN fn::connect_definition_versions({ connector: "test_echo" }).error.code == "CONNECT_PERMISSION_DENIED"
    AND fn::connect_definition_source_get({ connector: "test_echo", version: "0.1.0" }).error.code == "CONNECT_PERMISSION_DENIED";

-- test: versions et texte d'une version (retour arrière)
-- en tant que: plateforme
{
    LET $versions = fn::connect_definition_versions({ connector: "test_echo" });
    LET $source = fn::connect_definition_source_get({ connector: "test_echo", version: "0.1.0" });
    RETURN $versions.ok AND $versions.data.total = 2 AND $versions.data.items.version == ["0.2.0", "0.1.0"]
        AND $versions.data.items.origin == ["publication", "release"]
        AND $source.ok AND $source.data.source = "-- texte du fichier 0.1.0"
        AND fn::connect_definition_source_get({ connector: "test_echo", version: "9.9.9" }).error.code = "CONNECT_DEFINITION_NOT_FOUND";
};

-- test: désactivation par l'organisation : absent du catalogue de l'organisation, montré à l'administration
-- en tant que: admin
{
    LET $off = fn::connect_definition_disable({ tenant: "auth_organization:alpha", connector: "test_echo" });
    LET $hidden = fn::connect_definition_list({ tenant: "auth_organization:alpha" }).data.total;
    LET $admin_view = fn::connect_definition_list({ tenant: "auth_organization:alpha", include_disabled: true }).data.items;
    LET $get = fn::connect_definition_get({ tenant: "auth_organization:alpha", connector: "test_echo" }).error.code;
    LET $on = fn::connect_definition_enable({ tenant: "auth_organization:alpha", connector: "test_echo" });
    RETURN $off.ok AND !$off.data.enabled AND $hidden = 0 AND array::len($admin_view) = 1 AND !$admin_view[0].enabled
        AND $get = "CONNECT_DEFINITION_DISABLED" AND $on.data.enabled
        AND fn::connect_definition_list({ tenant: "auth_organization:alpha" }).data.total = 1;
};

-- test: activation refusée sans droit ; catalogue fermé sans connect.catalog.read
-- en tant que: exterieur
RETURN fn::connect_definition_disable({ tenant: "auth_organization:alpha", connector: "test_echo" }).error.code == "CONNECT_PERMISSION_DENIED"
    AND fn::connect_definition_list({ tenant: "auth_organization:alpha" }).error.code == "CONNECT_PERMISSION_DENIED"
    AND fn::connect_definition_get({ tenant: "auth_organization:alpha", connector: "test_echo" }).error.code == "CONNECT_PERMISSION_DENIED"
    AND array::len(SELECT * FROM connect_definition) = 0;

-- test: résumé d'une version
RETURN fn::connect_definition_summary((SELECT * FROM ONLY connect_definition:["test_echo", "0.2.0"])).operations[1] == { id: "message_send", effect: "write", scopes: ["echo:write"], labels: { name: "connect.test_echo.message_send" } };
