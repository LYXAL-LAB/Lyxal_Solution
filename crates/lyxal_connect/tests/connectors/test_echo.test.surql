-- lyxal-test: assertions
-- Connecteur test_echo : cas enregistrés de chaque opération, joués sous l'identité sans droits
-- des fonctions de connecteurs (utilisateur d'enregistrement connect_runner:runner, comme
-- l'accès lyxal_connect_runner de ConnectorRunner) : la fonction de requête rend exactement la
-- description attendue, sans secret ; la fonction de réponse rend le résultat attendu, erreurs du
-- fournisseur et page suivante comprises. Garde-fous : sous cette identité, une fonction qui écrit
-- n'écrit rien, aucune table n'est lisible, et la session n'est jamais la session système.
-- connecteurs: test_echo
--
-- identité runner: { "id": "connect_runner:runner" }

-- préparation: une connexion et une fonction qui tente d'écrire (contrôle du garde-fou)
{
    CREATE auth_organization:alpha CONTENT { slug: "alpha", name: "Alpha BTP" };
    CREATE connect_connection:echo CONTENT { tenant: auth_organization:alpha, connector: "test_echo", major: 0, auth_mode: "bearer", label: "Écho", secret_path: "connect/connections/echo/credentials", state: "active", created_by: "system" };
    DEFINE FUNCTION OVERWRITE fn::essai_ecriture() {
        CREATE connect_audit CONTENT { scope_key: "essai", seq: 1, event: {}, entry_hash: "x" };
        UPDATE connect_connection:echo SET label = "Pris";
        RETURN "écrit";
    } PERMISSIONS FULL;
};

-- test: données du connecteur lues sous l'identité sans droits
-- en tant que: runner
{
    LET $pkg = fn::test_connector_test_echo();
    LET $data = object::extend($pkg.header, { operations: $pkg.operations });
    RETURN $data.id = "test_echo" AND $data.version = "0.1.0" AND $data.operations.id == ["ping", "message_send", "items_list", "changes_list", "archive_get", "file_upload", "pages_list", "folder_list", "folder_list_continue", "file_content_get", "batch_send", "changes_delta", "label_create", "notes_search", "traces_search", "comments_list"]
        AND $data.test.operation = "ping" AND $data.hosts.exact == ["echo.lyxal.test"];
};

-- test: ping : requête attendue, sans secret
-- en tant que: runner
RETURN fn::connect_declared_request(array::find(fn::test_connector_test_echo().operations, |$o| $o.id = "ping"), { input: {}, config: {}, account: { id: NONE, label: NONE }, page: NONE, language: "fr" })
    == { method: "GET", path: ["ping"], query: {}, headers: { accept: "application/json" }, auth: "default" };

-- test: ping : réponse acceptée, identifiants refusés, autre refus
-- en tant que: runner
RETURN fn::connect_op_test_echo_v0_ping_response({ response: { status: 200, headers: {}, body: { account: "a-1" } }, input: {}, page: NONE, language: "fr" }) == { ok: true, data: { output: { pong: true, account: "a-1" } }, error: NONE }
    AND fn::connect_op_test_echo_v0_ping_response({ response: { status: 401, headers: {}, body: {} }, input: {}, page: NONE, language: "en" }).error.code == "CONNECT_REMOTE_AUTH_FAILED"
    AND fn::connect_op_test_echo_v0_ping_response({ response: { status: 404, headers: {}, body: "absent" }, input: {}, page: NONE, language: "fr" }).error.details == { status: 404 };

-- test: message_send : requête attendue (chemin en segments, texte nettoyé, priorité)
-- en tant que: runner
RETURN fn::connect_op_test_echo_v0_message_send_request({ input: { channel: "general", text: "  Bonjour  ", urgent: true }, config: {}, account: { id: "a-1", label: NONE }, page: NONE, language: "fr" })
    == {
        method: "POST",
        path: ["channels", "general", "messages"],
        headers: { "content-type": "application/json; charset=utf-8" },
        body: { json: { text: "Bonjour", priority: "high" } },
        auth: "default"
    };

-- test: message_send : succès, débit (Retry-After), portée manquante, indisponibilité, refus
-- en tant que: runner
{
    LET $call = |$status: int, $headers: object, $body: any| fn::connect_op_test_echo_v0_message_send_response({ response: { status: $status, headers: $headers, body: $body }, input: { channel: "general", text: "x", urgent: false }, page: NONE, language: "fr" });
    RETURN ($call(201, {}, { id: "m-1" })).data == { output: { id: "m-1", channel: "general" } }
        AND ($call(429, { "retry-after": "7" }, {})).error.code == "CONNECT_REMOTE_RATE_LIMITED" AND ($call(429, { "retry-after": "7" }, {})).error.details.retry_after == "7"
        AND ($call(403, {}, { error: "missing_scope" })).error.code == "CONNECT_SCOPE_MISSING"
        AND ($call(503, {}, "panne")).error.code == "CONNECT_REMOTE_UNAVAILABLE"
        AND ($call(400, {}, { error: "channel_not_found" })).error.details == { status: 400, provider_code: "channel_not_found" };
};

-- test: items_list : première page puis page suivante (curseur rendu par la réponse)
-- en tant que: runner
RETURN fn::connect_declared_request(array::find(fn::test_connector_test_echo().operations, |$o| $o.id = "items_list"), { input: { limit: 20 }, config: {}, account: {}, page: NONE, language: "fr" })
        == { method: "GET", path: ["items"], query: { limit: "20" }, headers: {}, auth: "default" }
    AND fn::connect_declared_request(array::find(fn::test_connector_test_echo().operations, |$o| $o.id = "items_list"), { input: { limit: 20 }, config: {}, account: {}, page: { cursor: "c2" }, language: "fr" }).query == { limit: "20", cursor: "c2" };

-- test: items_list (opération déclarée) : éléments et page suivante ; dernière page ; réponse illisible ; indisponibilité ; refus
-- en tant que: runner
{
    LET $call = |$status: int, $body: any| fn::connect_declared_response(array::find(fn::test_connector_test_echo().operations, |$o| $o.id = "items_list"), { response: { status: $status, headers: {}, body: $body }, input: { limit: 20 }, page: NONE, language: "fr" });
    RETURN ($call(200, { items: [{ id: 1 }], next_cursor: "c2" })).data == { output: { items: [{ id: 1 }] }, next: { cursor: "c2" } }
        AND ($call(200, { items: [], next_cursor: "" })).data == { output: { items: [] } }
        AND ($call(200, { autre: 1 })).error.code == "CONNECT_RESPONSE_INVALID"
        AND ($call(500, {})).error.code == "CONNECT_REMOTE_UNAVAILABLE" AND ($call(404, {})).error.code == "CONNECT_REMOTE_REJECTED";
};

-- test: changes_list : curseur courant (premier passage), changements depuis un curseur, page suivante, curseur refusé
-- en tant que: runner
{
    LET $call = |$status: int, $body: any| fn::connect_op_test_echo_v0_changes_list_response({ response: { status: $status, headers: {}, body: $body }, input: { list: "commandes", cursor: "c1" }, page: NONE, language: "fr" });
    RETURN fn::connect_op_test_echo_v0_changes_list_request({ input: { list: "commandes" }, config: {}, account: {}, page: NONE, language: "fr" })
            == { method: "GET", path: ["lists", "commandes", "changes"], query: { current: "true" }, auth: "default" }
        AND fn::connect_op_test_echo_v0_changes_list_request({ input: { list: "commandes", cursor: "c1" }, config: {}, account: {}, page: { page_token: "p2" }, language: "fr" }).query
            == { since: "c1", page_token: "p2" }
        AND ($call(200, { changes: [{ id: "a", at: "2026-12-01T10:00:00Z", kind: "created" }], cursor: "c2", next_page: "p2" })).data
            == { output: { items: [{ key: "a", at: "2026-12-01T10:00:00Z", type: "created", data: { id: "a", at: "2026-12-01T10:00:00Z", kind: "created" } }], cursor: "c2" }, next: { page_token: "p2" } }
        AND ($call(200, { cursor: "c2" })).data == { output: { items: [], cursor: "c2" } }
        AND ($call(410, {})).error.code == "CONNECT_POLL_CURSOR_INVALID"
        AND ($call(401, {})).error.code == "CONNECT_REMOTE_AUTH_FAILED"
        AND ($call(500, {})).error.code == "CONNECT_REMOTE_REJECTED";
};

-- test: garde-fou : sous l'identité sans droits, une écriture n'écrit rien (échec silencieux de la base)
-- en tant que: runner
RETURN fn::essai_ecriture() == "écrit";

-- test: rien n'a été écrit par l'identité sans droits
RETURN count(SELECT id FROM connect_audit WHERE scope_key = "essai") = 0
    AND (SELECT VALUE label FROM ONLY connect_connection:echo) = "Écho";

-- test: garde-fou : aucune table lisible, jamais la session système, aucune permission
-- en tant que: runner
RETURN array::len(SELECT * FROM connect_connection) = 0
    AND array::len(SELECT * FROM connect_definition) = 0
    AND !fn::auth_session_valid({}).valid AND !fn::auth_session_valid({}).system
    AND !fn::connect_can({ action: "installation" }) AND !fn::connect_can({ action: "worker" });
