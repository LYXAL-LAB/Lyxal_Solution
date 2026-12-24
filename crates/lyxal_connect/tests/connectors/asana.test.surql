-- lyxal-test: assertions
-- Connecteur Asana (lot C8 a) : fonctions propres jouées sous l'identité sans droits des
-- fonctions de connecteurs (« qui suis-je », erreurs) ; corps sous `data`, pages
-- par `next_page.offset`, adresses de téléchargement et de rappel déclarées retirées.
-- connecteurs: asana
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : en-tête, moyens, débit, essai, déclencheur, services, opérations, secrets retirés
-- en tant que: runner
{
    LET $pkg = fn::test_connector_asana();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    RETURN $pkg.header.id = "asana" AND $pkg.header.version = "0.1.0"
        AND array::len($pkg.operations) = 302 AND array::len($pkg.header.services) = 22
        AND array::len(array::filter($pkg.operations, |$o| $o.effect = "read")) = 137
        AND $pkg.header.test.operation = "user_whoami" AND $pkg.header.whoami.operation = "user_whoami"
        AND ($op("user_whoami")).functions == { request: true, response: true } AND ($op("user_whoami")).http IS NONE
        AND $pkg.header.hosts == { exact: ["app.asana.com"], suffixes: [] }
        AND $pkg.header.auth.kind == ["bearer", "oauth2_code"] AND $pkg.header.auth[1].pkce = "S256"
        AND $pkg.header.rate_limit == { per_second: 2, level: "connection" }
        -- Secret remis une seule fois par le service, à la création du webhook
        AND $pkg.header.triggers[0].secret = "handshake" AND $pkg.header.triggers[0].handshake = "asana_hook_secret"
        AND $pkg.header.triggers[0].signature.header = "x-hook-signature"
        -- Webhooks créés à la main ; opérations groupées et exports sans déclaration
        AND $pkg.operations.id CONTAINSNONE ["webhook_create", "batch_create"]
        AND array::all(["webhook_get", "webhook_list", "webhook_update"], |$id| ($op($id)).output.redact CONTAINS "target")
        AND ($op("attachment_get")).output.redact CONTAINSALL ["download_url", "view_url"]
        AND ($op("task_list")).pagination == { style: "cursor_param", param: "offset", next: "/next_page/offset" };
};

-- test: opérations déclarées : tâche créée sous data, page suivante, entrées refusées
-- en tant que: runner
{
    LET $op = |$id: string| array::find(fn::test_connector_asana().operations, |$o| $o.id = $id);
    LET $create = $op("task_create");
    LET $task = { data: { name: "Relancer le devis", due_on: "2027-01-12", workspace: "12345" } };
    LET $sent = fn::connect_declared_request($create, { input: $task, config: {}, account: {}, language: "fr" });
    LET $list = $op("task_list");
    LET $asked = { project: "42", limit: 2 };
    LET $page = fn::connect_declared_response($list, { response: { status: 200, headers: {}, body: { data: [{ gid: "1" }], next_page: { offset: "suite", uri: "https://app.asana.com/api/1.0/tasks?offset=suite" } } }, input: $asked, language: "fr" });
    LET $second = fn::connect_declared_request($list, { input: $asked, config: {}, account: {}, page: $page.data.next, language: "fr" });
    LET $last = fn::connect_declared_response($list, { response: { status: 200, headers: {}, body: { data: [], next_page: NULL } }, input: $asked, language: "fr" });
    RETURN fn::connect_input_check($task, $create.input).valid
        AND $sent.method = "POST" AND $sent.path == ["tasks"] AND $sent.body.json == $task
        AND $page.ok AND $page.data.output == { tasks: [{ gid: "1" }] }
        AND $second.query == { project: "42", limit: "2", offset: "suite" }
        AND $last.ok AND $last.data.next IS NONE
        AND !fn::connect_input_check({ data: { name: "x", due_on: "demain" } }, $create.input).valid
        AND !fn::connect_input_check({ limit: 101 }, $list.input).valid;
};

-- test: user_whoami : requête, compte, libellé de repli, erreurs
-- en tant que: runner
{
    LET $call = |$status: int, $headers: object, $body: any| fn::connect_op_asana_v0_user_whoami_response({ response: { status: $status, headers: $headers, body: $body }, input: {}, config: {}, language: "fr" });
    LET $doc = |$id: any, $name: any| { data: { gid: $id, name: $name } };
    RETURN fn::connect_op_asana_v0_user_whoami_request({ input: {}, config: {}, account: {}, language: "fr" })
            == { method: "GET", path: ["users", "me"], query: { opt_fields: "name" }, auth: "default" }
        AND ($call(200, {}, $doc("12345", "Camille Exemple"))).data == { output: { account_id: "12345", account_label: "Camille Exemple" } }
        AND ($call(200, {}, $doc("12345", NONE))).data.output.account_label = "12345"
        AND ($call(200, {}, $doc("12345", string::repeat("x", 201)))).data.output.account_label = "12345"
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
    LET $err = |$status: int| fn::connect_op_asana_v0_error({ response: { status: $status, headers: {}, body: { message: "personne@exemple.test" } }, language: "fr" }).error;
    RETURN ($err(429)).code = "CONNECT_REMOTE_RATE_LIMITED" AND ($err(429)).details == { status: 429 }
        AND ($err(401)).code = "CONNECT_REMOTE_AUTH_FAILED"
        AND ($err(503)).code = "CONNECT_REMOTE_UNAVAILABLE"
        AND ($err(422)).code = "CONNECT_REMOTE_REJECTED" AND ($err(422)).details == { status: 422 };
};
