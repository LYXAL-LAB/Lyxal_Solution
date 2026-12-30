-- lyxal-test: assertions
-- Connecteur Chift (lot P4) : opérations déclarées, clés du logiciel relié jamais demandées,
-- pages par le total, identifiant de requête, refus, déclencheur signé. Aucune fonction propre.
-- connecteurs: chift
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : opérations, exclusions, champs retirés, écritures sensibles, déclencheur signé
-- en tant que: runner
{
    LET $pkg = fn::test_connector_chift();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    RETURN $pkg.header.id = "chift" AND $pkg.header.version = "0.1.0" AND $pkg.header.whoami IS NONE
        AND array::len($pkg.operations) = 237 AND $pkg.header.test.operation = "webhook_type_list"
        AND $pkg.header.auth.kind == ["session"] AND $pkg.header.auth[0].parts CONTAINSALL ["account_id", "client_id", "client_secret"]
        AND $pkg.operations.id CONTAINSNONE ["token_create", "webhook_create", "webhook_update", "local_agent_release_list"]
        AND ($op("connection_create")).input.fields.credentials IS NONE AND ($op("connection_update")).input.fields.credentials IS NONE
        AND ($op("connection_get")).output.redact == ["/data"] AND ($op("connection_list")).output.redact == ["/*/data"]
        AND ($op("accounting_client_create")).idempotency_header = "x-chift-client-requestid"
        AND ($op("accounting_chart_of_account_balance_list")).effect = "read" AND ($op("insight_query")).effect = "read"
        AND $pkg.header.triggers[0].verification = "hmac" AND $pkg.header.triggers[0].signature == { header: "x-chift-signature" }
        AND $pkg.header.triggers[0].secret = "supplied";
};

-- test: listes : 50 lignes par défaut, 100 au plus, page suivante tant que le total n'est pas atteint
-- en tant que: runner
{
    LET $list = array::find(fn::test_connector_chift().operations, |$o| $o.id = "accounting_client_list");
    LET $client = "0190a2b4-7c1e-7d3a-9f00-1234567890ab";
    LET $given = fn::connect_input_check({ consumer_id: $client }, $list.input);
    LET $sent = fn::connect_declared_request($list, { input: $given.value, config: {}, account: {}, language: "fr" });
    LET $read = |$total: int, $page: object| fn::connect_declared_response($list, { response: { status: 200, headers: {}, body: { items: [{ id: "cli_1" }], page: 1, size: 50, total: $total } }, input: $given.value, page: $page, language: "fr" });
    LET $first = $read(51, {});
    LET $second = $read(51, $first.data.next);
    RETURN $given.valid AND $given.value.size = 50 AND $sent.path == ["consumers", $client, "accounting", "clients"] AND <string> $sent.query.size = "50"
        AND $first.data.output == { clients: [{ id: "cli_1" }] } AND <int> $first.data.next.page = 2 AND $second.data.next IS NONE
        AND ($read(50, {})).data.next IS NONE
        AND (fn::connect_input_check({ consumer_id: $client, size: 100 }, $list.input)).valid
        AND !(fn::connect_input_check({ consumer_id: $client, size: 101 }, $list.input)).valid
        AND !(fn::connect_input_check({ consumer_id: "client-1" }, $list.input)).valid;
};

-- test: refus : code de Chift gardé, message jamais recopié ; débit dépassé avec son délai
-- en tant que: runner
{
    LET $op = array::find(fn::test_connector_chift().operations, |$o| $o.id = "accounting_invoice_create");
    LET $read = |$status: int, $code: string| fn::connect_declared_response($op, { response: { status: $status, headers: { "retry-after": "7" }, body: { status: "error", message: "client@exemple.test inconnu", error_code: $code, detail: "" } }, input: {}, language: "fr" });
    LET $refused = $read(400, "ERROR_ACCOUNTING_CLIENT_NOT_FOUND");
    RETURN $refused.error.code = "CONNECT_REMOTE_REJECTED" AND $refused.error.details.provider_code = "ERROR_ACCOUNTING_CLIENT_NOT_FOUND"
        AND !string::contains(<string> $refused, "client@exemple.test")
        AND ($read(401, "ERROR_AUTHENTICATION")).error.code = "CONNECT_REMOTE_AUTH_FAILED"
        AND ($read(429, "ERROR_RATE_LIMIT")).error.details.retry_after = "7"
        AND ($read(503, "ERROR_INTERNAL")).error.code = "CONNECT_REMOTE_UNAVAILABLE";
};
