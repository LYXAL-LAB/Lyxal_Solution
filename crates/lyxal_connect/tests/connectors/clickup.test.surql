-- lyxal-test: assertions
-- Connecteur ClickUp (lot C8 a) : fonctions propres jouées sous l'identité sans droits des
-- fonctions de connecteurs (« qui suis-je », erreurs) ; tâches paginées par
-- numéro de page, listes de requête à crochets, codes d'erreur ECODE, jetons déclarés retirés.
-- connecteurs: clickup
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : en-tête, moyens, débit, essai, déclencheur, services, opérations, secrets retirés
-- en tant que: runner
{
    LET $pkg = fn::test_connector_clickup();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    RETURN $pkg.header.id = "clickup" AND $pkg.header.version = "0.1.0"
        AND array::len($pkg.operations) = 130 AND array::len($pkg.header.services) = 17
        AND array::len(array::filter($pkg.operations, |$o| $o.effect = "read")) = 50
        AND $pkg.header.test.operation = "user_whoami" AND $pkg.header.whoami.operation = "user_whoami"
        AND ($op("user_whoami")).functions == { request: true, response: true } AND ($op("user_whoami")).http IS NONE
        AND $pkg.header.hosts == { exact: ["api.clickup.com", "app.clickup.com"], suffixes: [] }
        AND $pkg.header.auth[0] == { kind: "bearer", apply: "bearer", token_template: "{token}" }
        AND $pkg.header.auth[1].kind = "oauth2_code" AND $pkg.header.auth[1].pkce = "none"
        AND $pkg.header.rate_limit == { per_second: 1, level: "connection", wait: { header: "x-ratelimit-reset", unit: "unix_seconds" } }
        AND $pkg.header.triggers[0].verification = "hmac" AND $pkg.header.triggers[0].signature.header = "x-signature"
        -- Création et modification d'un webhook : elles rendent son secret
        AND $pkg.operations.id CONTAINSNONE ["webhook_create", "webhook_update"]
        AND ($op("webhook_list")).output.redact CONTAINSALL ["endpoint", "secret"]
        AND ($op("task_get")).output.redact CONTAINSALL ["token", "/attachments/*/url", "/attachments/*/url_w_query"];
};

-- test: opérations déclarées : tâche créée, page suivante d'une liste pleine, refus par ECODE
-- en tant que: runner
{
    LET $op = |$id: string| array::find(fn::test_connector_clickup().operations, |$o| $o.id = $id);
    LET $create = $op("task_create");
    LET $task = { list_id: 901, name: "Relancer le devis", priority: 2 };
    LET $sent = fn::connect_declared_request($create, { input: $task, config: {}, account: {}, language: "fr" });
    LET $list = $op("team_task_list");
    LET $asked = { team_id: 7, space_ids: ["1", "2"] };
    LET $first = fn::connect_declared_request($list, { input: $asked, config: {}, account: {}, language: "fr" });
    LET $page = |$count: int| fn::connect_declared_response($list, { response: { status: 200, headers: {}, body: { tasks: array::repeat({ id: "9hz" }, $count) } }, input: $asked, language: "fr" });
    LET $full = $page(100);
    LET $second = fn::connect_declared_request($list, { input: $asked, config: {}, account: {}, page: $full.data.next, language: "fr" });
    LET $refused = fn::connect_declared_response($create, { response: { status: 400, headers: {}, body: { err: "personne@exemple.test", ECODE: "INPUT_005" } }, input: $task, language: "fr" });
    RETURN fn::connect_input_check($task, $create.input).valid
        AND $sent.path == ["v2", "list", "901", "task"] AND $sent.body.json == { name: "Relancer le devis", priority: 2 }
        AND $first.path == ["v2", "team", "7", "task"] AND $first.query["space_ids[]"] == ["1", "2"]
        AND $full.ok AND $second.query.page = "1"
        AND ($page(3)).data.next IS NONE
        AND !$refused.ok AND $refused.error.code = "CONNECT_REMOTE_REJECTED"
        AND $refused.error.details.provider_code = "INPUT_005" AND !string::contains(<string> $refused.error.details, "personne@")
        AND !fn::connect_input_check({ list_id: 901 }, $create.input).valid;
};

-- test: user_whoami : requête, compte, libellé de repli, erreurs
-- en tant que: runner
{
    LET $call = |$status: int, $headers: object, $body: any| fn::connect_op_clickup_v0_user_whoami_response({ response: { status: $status, headers: $headers, body: $body }, input: {}, config: {}, language: "fr" });
    LET $doc = |$id: any, $name: any| { user: { id: $id, username: $name } };
    RETURN fn::connect_op_clickup_v0_user_whoami_request({ input: {}, config: {}, account: {}, language: "fr" })
            == { method: "GET", path: ["v2", "user"], auth: "default" }
        AND ($call(200, {}, $doc(812, "Camille Exemple"))).data == { output: { account_id: "812", account_label: "Camille Exemple" } }
        AND ($call(200, {}, $doc(812, NONE))).data.output.account_label = "812"
        AND ($call(200, {}, $doc(812, string::repeat("x", 201)))).data.output.account_label = "812"
        AND ($call(200, {}, $doc(NONE, "Camille Exemple"))).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(200, {}, $doc(string::repeat("c", 129), "Camille Exemple"))).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(200, {}, $doc("812", "Camille Exemple"))).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(200, {}, $doc(0, "Camille Exemple"))).error.code = "CONNECT_RESPONSE_INVALID"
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
    LET $err = |$status: int| fn::connect_op_clickup_v0_error({ response: { status: $status, headers: {}, body: { message: "personne@exemple.test" } }, language: "fr" }).error;
    RETURN ($err(429)).code = "CONNECT_REMOTE_RATE_LIMITED" AND ($err(429)).details == { status: 429 }
        AND ($err(401)).code = "CONNECT_REMOTE_AUTH_FAILED"
        AND ($err(503)).code = "CONNECT_REMOTE_UNAVAILABLE"
        AND ($err(422)).code = "CONNECT_REMOTE_REJECTED" AND ($err(422)).details == { status: 422 };
};
