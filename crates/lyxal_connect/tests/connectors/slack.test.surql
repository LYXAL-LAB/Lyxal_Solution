-- lyxal-test: assertions
-- Connecteur slack : en-tête et opérations déclarées (Web API générée : corps formulaire, page
-- suivante par response_metadata.next_cursor, erreurs slack_ok en HTTP 200), et fonctions propres
-- (auth.test, aide des erreurs), jouées sous l'identité sans droits des fonctions de connecteurs
-- (comme l'accès lyxal_connect_runner de ConnectorRunner). Un cas enregistré par opération est
-- rejoué par tests/it/execute.rs.
-- connecteurs: slack
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : opérations, essai et « qui suis-je », OAuth à virgules sans PKCE, jeton saisi, webhook d'application
-- en tant que: runner
{
    LET $pkg = fn::test_connector_slack();
    LET $data = object::extend($pkg.header, { operations: $pkg.operations });
    RETURN $data.id = "slack"
        AND array::len($data.operations) = 304
        AND $data.operations.id CONTAINSALL ["auth_test", "chat_post_message", "conversations_list", "conversations_history", "bookmarks_add", "admin_users_list"]
        AND $data.operations.id CONTAINSNONE ["files_upload", "files_get_upload_url_external", "files_complete_upload_external", "stars_add", "reminders_add", "users_set_active", "oauth_v2_access", "rtm_connect", "auth_revoke"]
        AND $data.test.operation = "auth_test" AND $data.whoami.operation = "auth_test"
        AND $data.auth.kind == ["oauth2_code", "bearer"] AND $data.auth[0].pkce = "none" AND $data.auth[0].scope_separator = ","
        AND $data.auth[0].offered_scopes CONTAINSALL ["groups:read", "im:read", "mpim:read"]
        AND $data.hosts.exact == ["slack.com"] AND $data.base_url = "https://slack.com/api"
        AND $data.triggers[0].kind = "webhook_app" AND $data.triggers[0].handshake = "slack_url_verification";
};

-- test: auth_test : requête attendue
-- en tant que: runner
RETURN fn::connect_declared_request(array::find(fn::test_connector_slack().operations, |$o| $o.id = "auth_test"), { input: {}, config: {}, account: {}, language: "fr" })
    == { method: "POST", path: ["auth.test"], query: {}, headers: {}, auth: "default" };

-- test: auth_test : compte extérieur (espace de travail), jeton révoqué
-- en tant que: runner
RETURN fn::connect_op_slack_v0_auth_test_response({ response: { status: 200, headers: {}, body: { ok: true, team_id: "T1", team: "Dupont", user_id: "U9", url: "https://dupont.slack.com/" } }, input: {}, language: "fr" })
        == { ok: true, data: { output: { account_id: "T1", account_label: "Dupont", user_id: "U9", url: "https://dupont.slack.com/" } }, error: NONE }
    AND fn::connect_op_slack_v0_auth_test_response({ response: { status: 200, headers: {}, body: { ok: false, error: "token_revoked" } }, input: {}, language: "fr" }).error.code == "CONNECT_REMOTE_AUTH_FAILED";

-- test: chat_post_message : corps formulaire (blocs en JSON encodé, fil facultatif), portée chat:write
-- en tant que: runner
{
    LET $op = array::find(fn::test_connector_slack().operations, |$o| $o.id = "chat_post_message");
    LET $request = fn::connect_declared_request($op, { input: { channel: "C123", text: "Bonjour", thread_ts: "1700000000.000100", unfurl_links: false, blocks: "[{\"type\":\"divider\"}]" }, config: {}, account: { id: "T1" }, language: "fr" });
    RETURN $op.effect = "write" AND $op.scopes == ["chat:write"] AND $op.input.fields.channel.required = true
        AND $request.method = "POST" AND $request.path == ["chat.postMessage"]
        AND $request.body.form == { channel: "C123", text: "Bonjour", thread_ts: "1700000000.000100", unfurl_links: "false", blocks: "[{\"type\":\"divider\"}]" };
};

-- test: chat_post_message : succès rendu entier, débit, portée manquante, canal inconnu, panne
-- en tant que: runner
{
    LET $op = array::find(fn::test_connector_slack().operations, |$o| $o.id = "chat_post_message");
    LET $call = |$status: int, $headers: object, $body: any| fn::connect_declared_response($op, { response: { status: $status, headers: $headers, body: $body }, input: { channel: "C123", text: "x" }, language: "fr" });
    RETURN ($call(200, {}, { ok: true, channel: "C123", ts: "1700000000.000100" })).data == { output: { ok: true, channel: "C123", ts: "1700000000.000100" } }
        AND ($call(429, { "retry-after": "30" }, { ok: false, error: "ratelimited" })).error.details == { status: 429, provider_code: "ratelimited", retry_after: "30" }
        AND ($call(200, { "retry-after": "1" }, { ok: false, error: "ratelimited" })).error.code == "CONNECT_REMOTE_RATE_LIMITED"
        AND ($call(200, {}, { ok: false, error: "missing_scope", needed: "chat:write.public" })).error.code == "CONNECT_SCOPE_MISSING"
        AND ($call(200, {}, { ok: false, error: "channel_not_found" })).error.details == { status: 200, provider_code: "channel_not_found" }
        AND ($call(503, {}, "panne")).error.code == "CONNECT_REMOTE_UNAVAILABLE";
};

-- test: conversations_list : première page puis page suivante (curseur), portées en alternatives
-- en tant que: runner
{
    LET $op = array::find(fn::test_connector_slack().operations, |$o| $o.id = "conversations_list");
    RETURN $op.scopes IS NONE AND $op.pagination == { style: "cursor_param", param: "cursor", next: "/response_metadata/next_cursor" }
        AND fn::connect_declared_request($op, { input: { limit: 200, exclude_archived: true, types: "public_channel,private_channel" }, config: {}, account: {}, language: "fr" })
            == { method: "GET", path: ["conversations.list"], query: { limit: "200", exclude_archived: "true", types: "public_channel,private_channel" }, headers: {}, auth: "default" }
        AND fn::connect_declared_request($op, { input: { limit: 10 }, config: {}, account: {}, page: { cursor: "dGVhbTpD" }, language: "fr" }).query
            == { limit: "10", cursor: "dGVhbTpD" };
};

-- test: conversations_list : canaux et curseur, dernière page, jeton refusé
-- en tant que: runner
{
    LET $op = array::find(fn::test_connector_slack().operations, |$o| $o.id = "conversations_list");
    LET $call = |$body: any| fn::connect_declared_response($op, { response: { status: 200, headers: {}, body: $body }, input: {}, language: "fr" });
    RETURN ($call({ ok: true, channels: [{ id: "C1", name: "chantier" }], response_metadata: { next_cursor: "c2" } })).data
            == { output: { channels: [{ id: "C1", name: "chantier" }] }, next: { cursor: "c2" } }
        AND ($call({ ok: true, channels: [], response_metadata: { next_cursor: "" } })).data == { output: { channels: [] } }
        AND ($call({ ok: false, error: "invalid_auth" })).error.code == "CONNECT_REMOTE_AUTH_FAILED";
};

-- test: search_messages : page numérotée sous le total rendu ; aucun numéro de page à côté d'un curseur
-- en tant que: runner
{
    LET $op = |$id: string| array::find(fn::test_connector_slack().operations, |$o| $o.id = $id);
    LET $search = $op("search_messages");
    LET $next = |$total: int| (fn::connect_declared_response($search, { response: { status: 200, headers: {}, body: { ok: true, messages: { matches: [{ ts: "1" }], total: $total } } }, input: { query: "a", count: 20 }, language: "fr" })).data.next;
    RETURN $next(21) == { page: 2 } AND !$next(20)
        AND !fn::connect_input_check({ query: "a", cursor: "c2" }, $search.input).valid
        AND array::all(["files_info", "reactions_list", "team_access_logs"], |$id| object::keys(($op($id)).input.fields) CONTAINSNONE ["page", "count"])
        AND ($op("files_info")).output IS NONE;
};

-- test: lecture envoyée en POST (effet imposé) et écriture envoyée en GET (méthodes de la documentation)
-- en tant que: runner
{
    LET $op = |$id: string| array::find(fn::test_connector_slack().operations, |$o| $o.id = $id);
    RETURN ($op("bookmarks_list")).effect = "read" AND ($op("bookmarks_list")).http.method = "POST"
        AND ($op("users_delete_photo")).effect = "write" AND ($op("users_delete_photo")).http.method = "GET"
        AND ($op("chat_post_message")).effect = "write"
        AND ($op("admin_users_list")).scopes == ["admin.users:read"];
};

-- test: erreurs de Slack (aide) : débit en HTTP 200, compte désactivé, autre refus
-- en tant que: runner
RETURN fn::connect_op_slack_v0_error({ response: { status: 200, headers: {}, body: { ok: false, error: "ratelimited" } }, language: "en" }).error.code == "CONNECT_REMOTE_RATE_LIMITED"
    AND fn::connect_op_slack_v0_error({ response: { status: 200, headers: {}, body: { ok: false, error: "account_inactive" } }, language: "fr" }).error.code == "CONNECT_REMOTE_AUTH_FAILED"
    AND fn::connect_op_slack_v0_error({ response: { status: 400, headers: {}, body: { ok: false, error: "invalid_arguments" } }, language: "fr" }).error.code == "CONNECT_REMOTE_REJECTED";
