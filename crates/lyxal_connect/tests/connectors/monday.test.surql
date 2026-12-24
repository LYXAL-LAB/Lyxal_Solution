-- lyxal-test: assertions
-- Connecteur monday.com (lot C8 b) : fonctions propres jouées sous l'identité sans droits des
-- fonctions de connecteurs (« qui suis-je », erreurs) ; documents
-- GraphQL, suite d'une liste par next_items_page, champs jamais demandés, refus rendu dans un 200.
-- connecteurs: monday
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : en-tête, moyens, essai, services, opérations, exclusions, secrets retirés
-- en tant que: runner
{
    LET $pkg = fn::test_connector_monday();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    RETURN $pkg.header.id = "monday" AND $pkg.header.version = "0.1.0"
        AND array::len($pkg.operations) = 93 AND array::len($pkg.header.services) = 9
        AND array::len(array::filter($pkg.operations, |$o| $o.effect = "read")) = 28
        AND $pkg.header.test.operation = "user_whoami" AND $pkg.header.whoami.operation = "user_whoami"
        AND ($op("user_whoami")).functions == { request: true, response: true } AND ($op("user_whoami")).http IS NONE
        AND $pkg.header.auth.kind == ["bearer", "oauth2_code"] AND $pkg.header.auth[0].token_template = "{token}"
        AND $pkg.header.auth[1].pkce = "S256" AND $pkg.header.auth[1].default_scopes == ["me:read"]
        AND !$pkg.header.triggers
        AND array::all($pkg.operations, |$o| $o.id = "user_whoami" OR $o.http.headers == { "api-version": "2026-10" })
        AND array::all($pkg.operations, |$o| $o.effect = "read" OR $o.http.idempotency_header = "idempotency-key" OR $o.idempotency_header = "idempotency-key")
        -- Adresses publiques de fichiers, adresse d'écriture d'un élément, valeurs d'automatisations
        AND array::all($pkg.operations, |$o| $o.id = "user_whoami" OR (!string::contains($o.http.body.graphql.query, "public_url") AND !string::contains($o.http.body.graphql.query, "url_thumbnail") AND !string::contains($o.http.body.graphql.query, "workflow_variables")))
        AND !string::contains(($op("item_list")).http.body.graphql.query, "email")
        AND $pkg.operations.id CONTAINSNONE ["webhook_create", "board_update"]
        AND ($op("board_item_list")).pagination == { style: "continue_operation", next: "/data/boards/0/items_page/cursor", operation: "item_next_page_list" };
};

-- test: opérations déclarées : éléments d'un tableau, page suivante, création, refus dans un 200
-- en tant que: runner
{
    LET $op = |$id: string| array::find(fn::test_connector_monday().operations, |$o| $o.id = $id);
    LET $list = $op("board_item_list");
    LET $asked = { board_id: "7", limit: 1, query_params: { rules: [{ column_id: "status", compare_value: [0], operator: "any_of" }], operator: "and" } };
    LET $sent = fn::connect_declared_request($list, { input: $asked, config: {}, account: {}, language: "fr" });
    LET $answer = |$cursor: any| fn::connect_declared_response($list, { response: { status: 200, headers: {}, body: { data: { boards: [{ items_page: { cursor: $cursor, items: [{ id: "1" }] } }] } } }, input: $asked, language: "fr" });
    LET $page = $answer("suite");
    LET $last = $answer(NULL);
    LET $create = $op("item_create");
    LET $refused = fn::connect_declared_response($create, { response: { status: 200, headers: {}, body: { data: NULL, errors: [{ message: "personne@exemple.test", extensions: { code: "InvalidBoardIdException" } }] } }, input: {}, language: "fr" });
    RETURN fn::connect_input_check($asked, $list.input).valid
        AND $sent.path == ["v2"] AND $sent.body.json.operationName = "BoardItemList" AND $sent.body.json.variables == $asked
        AND $page.data.output == { items: [{ id: "1" }] } AND $page.data.next == { cursor: "suite" } AND !$last.data.next
        AND !fn::connect_input_check({ board_id: "7", limit: 501 }, $list.input).valid
        AND !fn::connect_input_check({ board_id: "7", query_params: { inconnu: true } }, $list.input).valid
        AND !fn::connect_input_check({ board_id: "7" }, $create.input).valid
        AND $refused.error.code = "CONNECT_REMOTE_REJECTED" AND $refused.error.details.provider_code = "InvalidBoardIdException";
};

-- test: user_whoami : requête, compte, libellés de repli, erreurs
-- en tant que: runner
{
    LET $call = |$status: int, $headers: object, $body: any| fn::connect_op_monday_v0_user_whoami_response({ response: { status: $status, headers: $headers, body: $body }, input: {}, config: {}, language: "fr" });
    LET $doc = |$id: any, $name: any| { data: { me: { id: $id, name: $name } } };
    RETURN fn::connect_op_monday_v0_user_whoami_request({ input: {}, config: {}, account: {}, language: "fr" })
            == { method: "POST", path: ["v2"], headers: { "api-version": "2026-10" }, body: { json: { query: "query LyxalUserWhoami { me { id name } }", variables: {} } }, auth: "default" }
        AND ($call(200, {}, $doc("AAAA", "Camille Exemple"))).data == { output: { account_id: "AAAA", account_label: "Camille Exemple" } }
        AND ($call(200, {}, $doc("AAAA", NONE))).data.output.account_label = "AAAA"
        AND ($call(200, {}, $doc("AAAA", string::repeat("x", 201)))).data.output.account_label = "AAAA"
        AND ($call(200, {}, $doc(NONE, "Camille Exemple"))).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(200, {}, $doc(string::repeat("c", 33), "Camille Exemple"))).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(200, {}, "")).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(204, {}, "")).error.code = "CONNECT_REMOTE_REJECTED"
        AND ($call(401, {}, {})).error.details == { status: 401 }
        AND ($call(429, { "retry-after": "2" }, {})).error.details == { status: 429, retry_after: "2" }
        AND ($call(429, { "retry-after": "une attente trop longue" }, {})).error.details == { status: 429 }
        AND ($call(502, {}, "")).error.code = "CONNECT_REMOTE_UNAVAILABLE";
};

-- test: erreurs : classe et détails lus dans le statut et le code GraphQL, corps jamais recopié
-- en tant que: runner
{
    LET $err = |$status: int| fn::connect_op_monday_v0_error({ response: { status: $status, headers: {}, body: { message: "personne@exemple.test" } }, language: "fr" }).error;
    LET $gql = |$code: any| (fn::connect_op_monday_v0_user_whoami_response({ response: { status: 200, headers: {}, body: { data: NULL, errors: [{ message: "personne@exemple.test", extensions: { code: $code } }] } }, input: {}, config: {}, language: "fr" })).error;
    RETURN ($err(429)).code = "CONNECT_REMOTE_RATE_LIMITED" AND ($err(429)).details == { status: 429 }
        AND ($err(401)).code = "CONNECT_REMOTE_AUTH_FAILED"
        AND ($err(503)).code = "CONNECT_REMOTE_UNAVAILABLE"
        AND ($err(422)).code = "CONNECT_REMOTE_REJECTED" AND ($err(422)).details == { status: 422 }
        -- Refus rendu dans une réponse 200
        AND ($gql("COMPLEXITY_BUDGET_EXHAUSTED")).code = "CONNECT_REMOTE_RATE_LIMITED"
        AND ($gql("missingRequiredPermissions")).code = "CONNECT_SCOPE_MISSING"
        AND ($gql("ResourceNotFoundException")).details == { status: 200, provider_code: "ResourceNotFoundException" }
        AND ($gql(NONE)).code = "CONNECT_REMOTE_REJECTED";
};
