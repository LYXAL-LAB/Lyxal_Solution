-- lyxal-test: assertions
-- Connecteur payfit : fonctions propres jouées sous l'identité sans droits des fonctions de
-- connecteurs (« qui suis-je » de l'entreprise de la connexion, erreurs de PayFit) ; en-tête
-- (clé d'API en Bearer, essai) ; opérations déclarées : page suivante par jeton ; événements remis par
-- Svix (signature de l'identifiant, de l'horodatage et du corps, secret saisi ; lot F1).
-- connecteurs: payfit
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : en-tête, moyen, essai et « qui suis-je », opérations déclarées
-- en tant que: runner
{
    LET $pkg = fn::test_connector_payfit();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    RETURN $pkg.header.id = "payfit" AND $pkg.header.base_url = "https://partner-api.payfit.com"
        AND $pkg.header.hosts == { exact: ["partner-api.payfit.com"], suffixes: [] }
        AND $pkg.header.auth.kind == ["bearer"]
        AND $pkg.header.test.operation = "company_whoami" AND $pkg.header.whoami.operation = "company_whoami"
        AND $pkg.operations.id CONTAINSALL ["company_whoami", "company_get", "collaborator_list", "contract_list", "absence_create", "payslip_get"]
        AND ($op("collaborator_list")).effect = "read" AND ($op("absence_create")).effect = "write"
        AND ($op("collaborator_list")).pagination == { style: "page_token", param: "nextPageToken", next: "/meta/nextPageToken" }
        AND ($op("collaborator_list")).errors == { style: "http_status" }
        AND ($op("payslip_get")).output == { format: "binary" }
        AND $pkg.header.triggers == [{ id: "events", kind: "webhook_manual", verification: "hmac", signature: { header: "svix-signature", id_header: "svix-id", timestamp_header: "svix-timestamp", content: "id.timestamp.body", encoding: "base64", secret_encoding: "base64", secret_prefix: "whsec_", list: { form: "versioned", signature: "v1" } }, secret: "supplied", event_id_headers: ["svix-id"], labels: { name: "connect.payfit.events" } }]
        AND fn::connect_trigger_problems($pkg.header.triggers[0]) == [];
};

-- test: opérations déclarées : requête, page suivante par jeton, dernière page, refus
-- en tant que: runner
{
    LET $list = array::find(fn::test_connector_payfit().operations, |$o| $o.id = "collaborator_list");
    LET $request = fn::connect_declared_request($list, { input: { company_id: "5e8a1b2c3d4f5a6b7c8d9e0f", max_results: 10 }, config: {}, account: {}, language: "fr" });
    LET $more = fn::connect_declared_response($list, { response: { status: 200, headers: {}, body: { collaborators: [{ id: "c1" }], meta: { nextPageToken: "p2" } } }, input: {}, language: "fr" });
    LET $last = fn::connect_declared_response($list, { response: { status: 200, headers: {}, body: { collaborators: [], meta: {} } }, input: {}, language: "fr" });
    LET $refused = fn::connect_declared_response($list, { response: { status: 404, headers: {}, body: { error: "Not found" } }, input: {}, language: "fr" });
    RETURN $request.method = "GET" AND $request.path == ["companies", "5e8a1b2c3d4f5a6b7c8d9e0f", "collaborators"] AND $request.query.maxResults = "10"
        AND $more.data.output == { collaborators: [{ id: "c1" }] } AND $more.data.next IS NOT NONE
        AND $last.data.next IS NONE
        AND $refused.error.code = "CONNECT_REMOTE_REJECTED";
};

-- test: company_whoami : requête (entreprise de la configuration, contrôlée), compte, erreurs
-- en tant que: runner
{
    LET $request = |$config: object| fn::connect_op_payfit_v0_company_whoami_request({ input: {}, config: $config, account: {}, language: "fr" });
    LET $call = |$status: int, $headers: object, $body: any| fn::connect_op_payfit_v0_company_whoami_response({ response: { status: $status, headers: $headers, body: $body }, input: {}, config: {}, language: "fr" });
    RETURN $request({ company_id: "5e8a1b2c3d4f5a6b7c8d9e0f" }) == { method: "GET", path: ["companies", "5e8a1b2c3d4f5a6b7c8d9e0f"], auth: "default" }
        AND ($request({ company_id: "../admin" })).path[1] IS NONE
        AND ($request({})).path[1] IS NONE
        AND ($call(200, {}, { id: "c1", name: "Atelier d'essai SAS" })).data == { output: { account_id: "c1", account_label: "Atelier d'essai SAS" } }
        AND ($call(200, {}, { id: "c1", name: "" })).data.output.account_label = "c1"
        AND ($call(200, {}, { name: "x" })).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(401, {}, { error: "Unauthorized" })).error.code = "CONNECT_REMOTE_AUTH_FAILED"
        AND ($call(429, { "retry-after": "2" }, {})).error.details == { status: 429, retry_after: "2" }
        AND ($call(503, {}, "")).error.code = "CONNECT_REMOTE_UNAVAILABLE"
        AND ($call(403, {}, { error: "Forbidden" })).error.code = "CONNECT_REMOTE_REJECTED";
};

-- test: erreurs : débit avec attente, clé refusée, indisponibilité, autre refus
-- en tant que: runner
{
    LET $err = |$status: int, $headers: object| fn::connect_op_payfit_v0_error({ response: { status: $status, headers: $headers, body: {} }, language: "fr" }).error;
    RETURN ($err(429, { "retry-after": "30" })).code = "CONNECT_REMOTE_RATE_LIMITED" AND ($err(429, { "retry-after": "30" })).details.retry_after = "30"
        AND ($err(429, {})).details == { status: 429 }
        AND ($err(401, {})).code = "CONNECT_REMOTE_AUTH_FAILED"
        AND ($err(503, {})).code = "CONNECT_REMOTE_UNAVAILABLE"
        AND ($err(422, {})).code = "CONNECT_REMOTE_REJECTED";
};
