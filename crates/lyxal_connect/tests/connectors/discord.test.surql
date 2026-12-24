-- lyxal-test: assertions
-- Connecteur Discord (lot C8 b) : fonctions propres jouées sous l'identité sans droits des
-- fonctions de connecteurs (« qui suis-je », erreurs) ; jeton de
-- robot, corps d'un message, pages par identifiant, jetons et adresses signées déclarés retirés.
-- connecteurs: discord
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : en-tête, moyens, essai, services, opérations, exclusions, secrets retirés
-- en tant que: runner
{
    LET $pkg = fn::test_connector_discord();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    RETURN $pkg.header.id = "discord" AND $pkg.header.version = "0.1.0"
        AND array::len($pkg.operations) = 181 AND array::len($pkg.header.services) = 13
        AND array::len(array::filter($pkg.operations, |$o| $o.effect = "read")) = 89
        AND $pkg.header.test.operation = "user_whoami" AND $pkg.header.whoami.operation = "user_whoami"
        AND ($op("user_whoami")).functions == { request: true, response: true } AND ($op("user_whoami")).http IS NONE
        AND $pkg.header.auth.kind == ["bearer", "oauth2_code"] AND $pkg.header.auth[0].token_template = "Bot {token}"
        AND $pkg.header.auth[1].pkce = "S256" AND $pkg.header.auth[1].default_scopes == ["identify"]
        AND !$pkg.header.triggers
        -- Jeton d'un webhook ou d'une interaction : jamais dans un chemin, jamais rendu
        AND array::all($pkg.operations, |$o| $o.http.path CONTAINSNONE ["input.webhook_token", "input.interaction_token"])
        AND $pkg.operations.id CONTAINSNONE ["webhook_create", "webhook_execute"]
        AND array::all(["channel_webhook_list", "guild_webhook_list", "webhook_get"], |$id| ($op($id)).output.redact CONTAINSALL ["token", "url"])
        AND ($op("guild_audit_log_get")).output.redact CONTAINS "/audit_log_entries/*/changes"
        AND ($op("guild_get")).output.redact CONTAINS "vanity_url_code"
        AND ($op("channel_message_list")).output.redact CONTAINS "/**/attachments/*/url";
};

-- test: opérations déclarées : message envoyé, page suivante par identifiant, entrées refusées
-- en tant que: runner
{
    LET $op = |$id: string| array::find(fn::test_connector_discord().operations, |$o| $o.id = $id);
    LET $send = $op("channel_message_send");
    LET $sent = fn::connect_declared_request($send, { input: { channel_id: "111", content: "Bonjour" }, config: {}, account: {}, language: "fr" });
    LET $list = $op("guild_member_list");
    LET $asked = { guild_id: "111", limit: 2 };
    LET $page = fn::connect_declared_response($list, { response: { status: 200, headers: {}, body: [{ user: { id: "8" } }, { user: { id: "9" } }] }, input: $asked, language: "fr" });
    LET $second = fn::connect_declared_request($list, { input: $asked, config: {}, account: {}, page: $page.data.next, language: "fr" });
    LET $last = fn::connect_declared_response($list, { response: { status: 200, headers: {}, body: [] }, input: $asked, language: "fr" });
    LET $refused = fn::connect_declared_response($send, { response: { status: 403, headers: {}, body: { code: 50013, message: "Missing Permissions" } }, input: {}, language: "fr" });
    RETURN $sent.method = "POST" AND $sent.path == ["channels", "111", "messages"] AND $sent.body.json == { content: "Bonjour" }
        AND $page.data.next == { after: "9" } AND $second.query == { limit: "2", after: "9" } AND !$last.data.next
        AND !fn::connect_input_check({ guild_id: "111", limit: 1001 }, $list.input).valid
        AND !fn::connect_input_check({ channel_id: "111", attachments: [] }, $send.input).valid
        AND !$refused.ok AND $refused.error.code IN ["CONNECT_REMOTE_REJECTED", "CONNECT_SCOPE_MISSING"];
};

-- test: filtres before, after et around qui s'excluent : listes d'une seule page, chaque filtre envoyé seul, page suivante demandée par l'appelant
-- en tant que: runner
{
    LET $op = |$id: string| array::find(fn::test_connector_discord().operations, |$o| $o.id = $id);
    LET $list = $op("channel_message_list");
    LET $query = |$filter: object| fn::connect_declared_request($list, { input: object::extend({ channel_id: "111" }, $filter), config: {}, account: {}, language: "fr" }).query;
    LET $answer = fn::connect_declared_response($list, { response: { status: 200, headers: {}, body: [{ id: "9" }, { id: "8" }] }, input: { channel_id: "111", after: "7" }, language: "fr" });
    RETURN array::all(["channel_message_list", "guild_ban_list", "my_guild_list"], |$id| ($op($id)).pagination IS NONE)
        AND $query({ after: "7" }) == { after: "7" } AND $query({ around: "7" }) == { around: "7" } AND $query({ before: "8", limit: 2 }) == { before: "8", limit: "2" }
        AND $answer.ok AND $answer.data.next IS NONE AND array::len($answer.data.output.messages ?? $answer.data.output.items ?? []) = 2;
};

-- test: user_whoami : requête, compte, libellés de repli, erreurs
-- en tant que: runner
{
    LET $call = |$status: int, $headers: object, $body: any| fn::connect_op_discord_v0_user_whoami_response({ response: { status: $status, headers: $headers, body: $body }, input: {}, config: {}, language: "fr" });
    LET $doc = |$id: any, $name: any| { id: $id, global_name: $name, email: "personne@exemple.test" };
    RETURN fn::connect_op_discord_v0_user_whoami_request({ input: {}, config: {}, account: {}, language: "fr" })
            == { method: "GET", path: ["users", "@me"], auth: "default" }
        AND ($call(200, {}, $doc("AAAA", "Camille Exemple"))).data == { output: { account_id: "AAAA", account_label: "Camille Exemple" } }
        AND ($call(200, {}, $doc("AAAA", NONE))).data.output.account_label = "AAAA"
        AND ($call(200, {}, $doc("AAAA", string::repeat("x", 201)))).data.output.account_label = "AAAA"
        AND ($call(200, {}, { id: "AAAA", username: "Repli" })).data.output.account_label = "Repli"
        AND ($call(200, {}, $doc(NONE, "Camille Exemple"))).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(200, {}, $doc(string::repeat("c", 33), "Camille Exemple"))).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(200, {}, "")).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(204, {}, "")).error.code = "CONNECT_REMOTE_REJECTED"
        AND ($call(401, {}, {})).error.details == { status: 401 }
        AND ($call(429, { "retry-after": "2" }, {})).error.details == { status: 429, retry_after: "2" }
        AND ($call(429, { "retry-after": "une attente trop longue" }, {})).error.details == { status: 429 }
        AND ($call(502, {}, "")).error.code = "CONNECT_REMOTE_UNAVAILABLE";
};

-- test: erreurs : classe et détails lus dans le statut, corps jamais recopié
-- en tant que: runner
{
    LET $err = |$status: int| fn::connect_op_discord_v0_error({ response: { status: $status, headers: {}, body: { message: "personne@exemple.test" } }, language: "fr" }).error;
    RETURN ($err(429)).code = "CONNECT_REMOTE_RATE_LIMITED" AND ($err(429)).details == { status: 429 }
        AND ($err(401)).code = "CONNECT_REMOTE_AUTH_FAILED"
        AND ($err(503)).code = "CONNECT_REMOTE_UNAVAILABLE"
        AND ($err(422)).code = "CONNECT_REMOTE_REJECTED" AND ($err(422)).details == { status: 422 };
};
