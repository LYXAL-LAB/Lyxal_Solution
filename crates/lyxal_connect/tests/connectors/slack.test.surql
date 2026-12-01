-- lyxal-test: assertions
-- Connecteur slack : cas enregistrés de chaque opération, joués sous l'identité sans droits des
-- fonctions de connecteurs (comme l'accès lyxal_connect_runner de ConnectorRunner) : la fonction
-- de requête rend exactement la description attendue, sans secret ; la fonction de réponse rend
-- le résultat attendu, erreurs de Slack (HTTP 200 avec ok faux), débit et page suivante comprises.
-- connecteurs: slack
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : opérations, essai et « qui suis-je », OAuth à virgules sans PKCE, jeton de robot
-- en tant que: runner
{
    LET $pkg = fn::test_connector_slack();
    LET $data = object::extend($pkg.header, { operations: $pkg.operations });
    RETURN $data.id = "slack" AND $data.version = "0.1.0"
        AND $data.operations.id == ["auth_test", "chat_post_message", "conversations_list"]
        AND $data.test.operation = "auth_test" AND $data.whoami.operation = "auth_test"
        AND $data.auth.kind == ["oauth2_code", "bearer"] AND $data.auth[0].pkce = "none" AND $data.auth[0].scope_separator = ","
        AND $data.hosts.exact == ["slack.com"] AND $data.base_url = "https://slack.com/api";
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

-- test: chat_post_message : requête attendue (texte nettoyé, fil facultatif)
-- en tant que: runner
RETURN fn::connect_op_slack_v0_chat_post_message_request({ input: { channel: "C123", text: "  Bonjour  " }, config: {}, account: { id: "T1" }, language: "fr" })
        == {
            method: "POST",
            path: ["chat.postMessage"],
            headers: { "content-type": "application/json; charset=utf-8" },
            body: { json: { channel: "C123", text: "Bonjour" } },
            auth: "default"
        }
    AND fn::connect_op_slack_v0_chat_post_message_request({ input: { channel: "C123", text: "Réponse", thread_ts: "1700000000.000100" }, config: {}, account: {}, language: "fr" }).body.json.thread_ts == "1700000000.000100";

-- test: chat_post_message : succès, débit, portée manquante, canal inconnu, panne
-- en tant que: runner
{
    LET $call = |$status: int, $headers: object, $body: any| fn::connect_op_slack_v0_chat_post_message_response({ response: { status: $status, headers: $headers, body: $body }, input: { channel: "C123", text: "x" }, language: "fr" });
    RETURN ($call(200, {}, { ok: true, channel: "C123", ts: "1700000000.000100" })).data == { output: { channel: "C123", ts: "1700000000.000100" } }
        AND ($call(429, { "retry-after": "30" }, { ok: false, error: "ratelimited" })).error.details == { status: 429, provider_code: "ratelimited", retry_after: "30" }
        AND ($call(200, {}, { ok: false, error: "missing_scope", needed: "chat:write,chat:write.public" })).error.details.missing == ["chat:write", "chat:write.public"]
        AND ($call(200, {}, { ok: false, error: "channel_not_found" })).error.details == { status: 200, provider_code: "channel_not_found" }
        AND ($call(503, {}, "panne")).error.code == "CONNECT_REMOTE_UNAVAILABLE";
};

-- test: conversations_list : première page puis page suivante (curseur)
-- en tant que: runner
RETURN fn::connect_declared_request(array::find(fn::test_connector_slack().operations, |$o| $o.id = "conversations_list"), { input: { limit: 200, exclude_archived: true }, config: {}, account: {}, language: "fr" })
        == { method: "GET", path: ["conversations.list"], query: { limit: "200", exclude_archived: "true", types: "public_channel" }, headers: {}, auth: "default" }
    AND fn::connect_declared_request(array::find(fn::test_connector_slack().operations, |$o| $o.id = "conversations_list"), { input: { limit: 10, exclude_archived: false }, config: {}, account: {}, page: { cursor: "dGVhbTpD" }, language: "fr" }).query
        == { limit: "10", exclude_archived: "false", types: "public_channel", cursor: "dGVhbTpD" };

-- test: conversations_list : canaux et curseur, dernière page, réponse illisible, jeton refusé
-- en tant que: runner
{
    LET $call = |$body: any| fn::connect_op_slack_v0_conversations_list_response({ response: { status: 200, headers: {}, body: $body }, input: { limit: 200, exclude_archived: true }, language: "fr" });
    RETURN ($call({ ok: true, channels: [{ id: "C1", name: "chantier", is_private: false, num_members: 4 }], response_metadata: { next_cursor: "c2" } })).data
            == { output: { channels: [{ id: "C1", name: "chantier", is_private: false }] }, next: { cursor: "c2" } }
        AND ($call({ ok: true, channels: [], response_metadata: { next_cursor: "" } })).data == { output: { channels: [] } }
        AND ($call({ ok: true })).error.code == "CONNECT_RESPONSE_INVALID"
        AND ($call({ ok: false, error: "invalid_auth" })).error.code == "CONNECT_REMOTE_AUTH_FAILED";
};

-- test: erreurs de Slack (aide) : débit en HTTP 200, compte désactivé, autre refus
-- en tant que: runner
RETURN fn::connect_op_slack_v0_error({ response: { status: 200, headers: {}, body: { ok: false, error: "ratelimited" } }, language: "en" }).error.code == "CONNECT_REMOTE_RATE_LIMITED"
    AND fn::connect_op_slack_v0_error({ response: { status: 200, headers: {}, body: { ok: false, error: "account_inactive" } }, language: "fr" }).error.code == "CONNECT_REMOTE_AUTH_FAILED"
    AND fn::connect_op_slack_v0_error({ response: { status: 400, headers: {}, body: { ok: false, error: "invalid_arguments" } }, language: "fr" }).error.code == "CONNECT_REMOTE_REJECTED";
