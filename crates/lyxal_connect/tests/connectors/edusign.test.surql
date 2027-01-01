-- lyxal-test: assertions
-- Connecteur edusign (lot P7, formation) : opérations déclarées, établissement de la clé, webhook signé.
-- connecteurs: edusign
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : clé en Bearer, webhook vérifié par son en-tête, code et liens de signature retirés
-- en tant que: runner
{
    LET $pkg = fn::test_connector_edusign();
    LET $hook = $pkg.header.triggers[0];
    RETURN $pkg.header.auth.kind == ["bearer"] AND $hook.verification = "hmac" AND $hook.signature == { header: "x-edusign-hmac" } AND $hook.event_type = "/type"
        AND $pkg.header.whoami.operation = "school_whoami"
        AND !array::is_empty(array::filter($pkg.operations, |$o| $o.errors.style = "success_code"));
};

-- test: refus d'une ancienne version rendu dans un 200 : jamais un succès, texte du service jamais recopié
-- en tant que: runner
{
    LET $op = array::find(fn::test_connector_edusign().operations, |$o| $o.errors.style = "success_code");
    LET $read = |$status: string| fn::connect_declared_response($op, { response: { status: 200, headers: {}, body: { status: $status, message: "texte", result: {} } }, input: {}, language: "fr" });
    RETURN ($read("error")).error.code = "CONNECT_REMOTE_REJECTED" AND ($read("error")).error.details == { status: 200, provider_code: "error" };
};

-- test: event_list : événements lus dans result.data, page suivante jusqu'à une page vide
-- en tant que: runner
{
    LET $op = array::find(fn::test_connector_edusign().operations, |$o| $o.id = "event_list");
    LET $read = |$events: array| fn::connect_declared_response($op, { response: { status: 200, headers: {}, body: { status: "success", result: { data: $events, total: 150, page: 1, limit: 1000 } } }, input: { page: 1 }, language: "fr" });
    RETURN ($read([{ id: "e1" }])).data.next.page = 2 AND ($read([])).data.next IS NONE;
};

-- test: school_whoami : identifiant et nom de l'établissement seulement
-- en tant que: runner
{
    LET $read = |$status: int, $body: any| fn::connect_op_edusign_v0_school_whoami_response({ response: { status: $status, headers: { "retry-after": "3" }, body: $body }, input: {}, language: "fr" });
    RETURN ($read(200, { ID: "e1", NAME: "Centre Exemple", LOGO: "x" })).data.output == { account_id: "e1", account_label: "Centre Exemple" }
        AND ($read(200, { NAME: "Centre" })).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($read(429, {})).error.details == { status: 429, retry_after: "3" } AND ($read(401, {})).error.code = "CONNECT_REMOTE_AUTH_FAILED";
};

-- test: school_whoami : requête sans entrée
-- en tant que: runner
{
    RETURN fn::connect_op_edusign_v0_school_whoami_request({ input: {}, language: "fr" }) == { method: "GET", path: ["v3", "school"], headers: { accept: "application/json" }, auth: "default" };
};
