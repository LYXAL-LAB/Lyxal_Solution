-- lyxal-test: assertions
-- Connecteur Linear (lot C10 a) : fonctions propres jouées sous l'identité sans droits des
-- fonctions de connecteurs (« qui suis-je », erreurs) ; ticket créé, refus rendus dans une réponse
-- 200 (success faux, errors), suite d'une liste par curseur.
-- connecteurs: linear
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : en-tête, moyens, essai, services, opérations, exclusions, secrets retirés
-- en tant que: runner
{
    LET $pkg = fn::test_connector_linear();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    RETURN $pkg.header.id = "linear" AND $pkg.header.version = "0.1.0"
        AND array::len($pkg.operations) = 199 AND array::len($pkg.header.services) = 7 AND array::len(array::filter($pkg.operations, |$o| $o.effect = "read")) = 69
        AND $pkg.header.test.operation = "user_whoami" AND $pkg.header.whoami.operation = "user_whoami"
        AND ($op("user_whoami")).functions == { request: true, response: true } AND ($op("user_whoami")).http IS NONE
        AND $pkg.header.auth.kind == ["bearer", "oauth2_code"] AND $pkg.header.auth[0].token_template = "{token}" AND $pkg.header.auth[1].pkce = "S256" AND $pkg.header.auth[1].default_scopes == ["read"] AND $pkg.header.auth[1].offered_scopes == []
        AND $pkg.header.base_url = "https://api.linear.app" AND $pkg.header.triggers[0].signature == { header: "linear-signature", algorithm: "sha256", encoding: "hex", content: "body" }
        AND array::all($pkg.operations, |$o| $o.id = "user_whoami" OR $o.scopes == [IF $o.effect = "read" { "read" } ELSE { "write" }])
        -- Clés d'API, webhooks, invitations, adresses signées et accès de l'espace
        AND array::all($pkg.operations, |$o| $o.id = "user_whoami" OR !string::contains($o.http.body.graphql.query, "inviteHash"))
        AND array::all($pkg.operations.id, |$id| !string::contains($id, "api_key") AND !string::contains($id, "webhook") AND !string::contains($id, "invite") AND !string::contains($id, "upload"));
};

-- test: opérations déclarées : requêtes, listes suivies, entrées et refus
-- en tant que: runner
{
    LET $op = |$id: string| array::find(fn::test_connector_linear().operations, |$o| $o.id = $id);
    LET $ask = |$o: object, $given: object, $page: any| fn::connect_declared_request($o, { input: $given, config: {}, account: {}, page: $page, language: "fr" });
    LET $read = |$o: object, $given: object, $status: int, $body: any| fn::connect_declared_response($o, { response: { status: $status, headers: {}, body: $body }, input: $given, language: "fr" });
    LET $create = $op("issue_create");
    LET $given = { input: { teamId: "equipe-1", title: "Remplacer la vanne" } };
    LET $sent = $ask($create, $given, NONE);
    LET $list = $op("issue_list");
    LET $page = $read($list, {}, 200, { data: { issues: { nodes: [{ id: "a" }], pageInfo: { hasNextPage: true, endCursor: "suite" } } } });
    LET $last = $read($list, {}, 200, { data: { issues: { nodes: [], pageInfo: { hasNextPage: false, endCursor: NULL } } } });
    RETURN fn::connect_input_check($given, $create.input).valid
        AND $sent.method = "POST" AND $sent.path == ["graphql"] AND $sent.body.json.variables == $given
        AND ($read($create, $given, 200, { data: { issueCreate: { success: true, lastSyncId: 1, issue: { id: "a" } } } })).data.output == { issue: { id: "a" } }
        AND ($read($create, $given, 200, { data: { issueCreate: { success: false, lastSyncId: 1, issue: NULL } } })).error.code = "CONNECT_REMOTE_REJECTED"
        AND !($read($create, $given, 200, { errors: [{ message: "personne@exemple.test" }], data: NULL })).ok
        AND !($read($list, {}, 200, { errors: [{ message: "personne@exemple.test" }], data: NULL })).ok
        AND $page.data.output == { issues: [{ id: "a" }] } AND ($ask($list, {}, $page.data.next)).body.json.variables.after = "suite"
        AND !$last.data.next AND $last.data.output == { issues: [] };
};

-- test: user_whoami : requête, compte, libellés de repli, erreurs
-- en tant que: runner
{
    LET $call = |$status: int, $headers: object, $body: any| fn::connect_op_linear_v0_user_whoami_response({ response: { status: $status, headers: $headers, body: $body }, input: {}, config: {}, language: "fr" });
    RETURN fn::connect_op_linear_v0_user_whoami_request({ input: {}, config: {}, account: {}, language: "fr" })
            == { method: "POST", path: ["graphql"], body: { json: { query: "query LyxalUserWhoami { viewer { id name organization { name } } }", variables: {} } }, auth: "default" }
        AND ($call(200, {}, { data: { viewer: { id: "p-1", name: "Camille", organization: { name: "Atelier Exemple" } } } })).data == { output: { account_id: "p-1", account_label: "Atelier Exemple" } }
        AND ($call(200, {}, { data: { viewer: { id: "p-1", name: "Camille" } } })).data.output.account_label = "Camille"
        AND ($call(200, {}, { data: { viewer: { id: "p-1" } } })).data.output.account_label = "p-1"
        AND ($call(200, {}, { errors: [{ message: "x", extensions: { code: "AUTHENTICATION_ERROR" } }] })).error.code = "CONNECT_REMOTE_AUTH_FAILED"
        AND ($call(400, {}, { errors: [{ message: "x", extensions: { code: "RATELIMITED" } }] })).error.code = "CONNECT_REMOTE_RATE_LIMITED"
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
    LET $err = |$status: int| fn::connect_op_linear_v0_error({ response: { status: $status, headers: {}, body: { errors: [{ message: "personne@exemple.test" }] } }, language: "fr" }).error;
    RETURN ($err(429)).code = "CONNECT_REMOTE_RATE_LIMITED" AND ($err(429)).details == { status: 429 }
        AND ($err(401)).code = "CONNECT_REMOTE_AUTH_FAILED"
        AND ($err(503)).code = "CONNECT_REMOTE_UNAVAILABLE"
        AND ($err(422)).code = "CONNECT_REMOTE_REJECTED" AND ($err(422)).details == { status: 422 };
};
