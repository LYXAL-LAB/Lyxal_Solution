-- lyxal-test: assertions
-- Connecteur Todoist (lot C8 a) : fonctions propres jouées sous l'identité sans droits des
-- fonctions de connecteurs (« qui suis-je », erreurs) ; pages par curseur,
-- refus par `error_tag`, code d'invitation déclaré retiré.
-- connecteurs: todoist
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : en-tête, moyens, débit, essai, déclencheur, services, opérations, secrets retirés
-- en tant que: runner
{
    LET $pkg = fn::test_connector_todoist();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    RETURN $pkg.header.id = "todoist" AND $pkg.header.version = "0.1.0"
        AND array::len($pkg.operations) = 104 AND array::len($pkg.header.services) = 9
        AND array::len(array::filter($pkg.operations, |$o| $o.effect = "read")) = 49
        AND $pkg.header.test.operation = "user_whoami" AND $pkg.header.whoami.operation = "user_whoami"
        AND ($op("user_whoami")).functions == { request: true, response: true } AND ($op("user_whoami")).http IS NONE
        AND $pkg.header.hosts == { exact: ["api.todoist.com", "app.todoist.com"], suffixes: [] }
        AND $pkg.header.auth.kind == ["bearer", "oauth2_code"] AND $pkg.header.auth[1].scope_separator = ","
        AND $pkg.header.triggers[0].kind = "webhook_app" AND $pkg.header.triggers[0].route_by = "/user_id"
        AND $pkg.header.triggers[0].signature == { header: "x-todoist-hmac-sha256", encoding: "base64", content: "body" }
        -- Jeton d'API de la personne (GET /user) et échange de jetons : sans déclaration
        AND $pkg.operations.id CONTAINSNONE ["user_get", "access_token_create", "sync"]
        AND ($op("user_whoami")).output.redact == ["token"]
        AND ($op("task_list")).pagination == { style: "cursor_param", param: "cursor", next: "/next_cursor" };
};

-- test: opérations déclarées : tâche créée, page suivante, refus par error_tag
-- en tant que: runner
{
    LET $op = |$id: string| array::find(fn::test_connector_todoist().operations, |$o| $o.id = $id);
    LET $create = $op("task_create");
    LET $task = { content: "Relancer le devis", labels: ["client"], deadline_date: "2027-01-12" };
    LET $sent = fn::connect_declared_request($create, { input: $task, config: {}, account: {}, language: "fr" });
    LET $list = $op("task_list");
    LET $page = |$cursor: any| fn::connect_declared_response($list, { response: { status: 200, headers: {}, body: { results: [{ id: "6X" }], next_cursor: $cursor } }, input: { limit: 1 }, language: "fr" });
    LET $first = $page("abc.def");
    LET $second = fn::connect_declared_request($list, { input: { limit: 1 }, config: {}, account: {}, page: $first.data.next, language: "fr" });
    LET $refused = fn::connect_declared_response($create, { response: { status: 403, headers: {}, body: { error: "personne@exemple.test", error_tag: "FORBIDDEN" } }, input: $task, language: "fr" });
    RETURN fn::connect_input_check($task, $create.input).valid
        AND $sent.path == ["api", "v1", "tasks"] AND $sent.body.json == $task
        AND $first.data.output == { tasks: [{ id: "6X" }] } AND $second.query == { limit: "1", cursor: "abc.def" }
        AND ($page(NULL)).data.next IS NONE
        AND $refused.error.code = "CONNECT_REMOTE_REJECTED" AND $refused.error.details.provider_code = "FORBIDDEN"
        AND !fn::connect_input_check({ content: "" }, $create.input).valid
        AND !fn::connect_input_check({ content: "x", deadline_date: "demain" }, $create.input).valid;
};

-- test: user_whoami : requête, compte, libellé de repli, erreurs
-- en tant que: runner
{
    LET $call = |$status: int, $headers: object, $body: any| fn::connect_op_todoist_v0_user_whoami_response({ response: { status: $status, headers: $headers, body: $body }, input: {}, config: {}, language: "fr" });
    LET $doc = |$id: any, $name: any| { id: $id, full_name: $name };
    RETURN fn::connect_op_todoist_v0_user_whoami_request({ input: {}, config: {}, account: {}, language: "fr" })
            == { method: "GET", path: ["api", "v1", "user"], auth: "default" }
        AND ($call(200, {}, $doc("1234567", "Camille Exemple"))).data == { output: { account_id: "1234567", account_label: "Camille Exemple" } }
        AND ($call(200, {}, $doc("1234567", NONE))).data.output.account_label = "1234567"
        AND ($call(200, {}, $doc("1234567", string::repeat("x", 201)))).data.output.account_label = "1234567"
        AND ($call(200, {}, $doc(NONE, "Camille Exemple"))).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(200, {}, $doc(string::repeat("c", 129), "Camille Exemple"))).error.code = "CONNECT_RESPONSE_INVALID"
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
    LET $err = |$status: int| fn::connect_op_todoist_v0_error({ response: { status: $status, headers: {}, body: { message: "personne@exemple.test" } }, language: "fr" }).error;
    RETURN ($err(429)).code = "CONNECT_REMOTE_RATE_LIMITED" AND ($err(429)).details == { status: 429 }
        AND ($err(401)).code = "CONNECT_REMOTE_AUTH_FAILED"
        AND ($err(503)).code = "CONNECT_REMOTE_UNAVAILABLE"
        AND ($err(422)).code = "CONNECT_REMOTE_REJECTED" AND ($err(422)).details == { status: 422 };
};
