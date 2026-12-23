-- lyxal-test: assertions
-- Connecteur bridge (lot CM2, agrégation bancaire et paiements) : identifiants de l'application
-- en en-têtes (Client-Id, Client-Secret), seuls (composite_key) ou joints au jeton d'un
-- utilisateur rendu par un appel de connexion (session) ; opérations d'un utilisateur réservées
-- au moyen session ; listes { resources, pagination.next_uri } lues par des fonctions propres
-- (adresse relative de la page suivante rendue complète) ; erreurs { errors: [{ code }] }.
-- connecteurs: bridge
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : en-tête, moyens session et composite_key, en-têtes joints, débit, essais, opérations
-- en tant que: runner
{
    LET $pkg = fn::test_connector_bridge();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    LET $means = $pkg.header.auth[0];
    LET $key = $pkg.header.auth[1];
    LET $joined = [{ name: "client-id", template: "{client_id}" }, { name: "client-secret", template: "{client_secret}" }];
    LET $user_ops = ["connect_session_create", "user_management_session_create", "item_list", "item_get", "item_delete", "account_list", "account_get", "account_information_list", "transaction_list", "transaction_get", "stock_list", "stock_get", "insight_get"];
    RETURN $pkg.header.id = "bridge" AND $pkg.header.base_url = "https://api.bridgeapi.io"
        AND $pkg.header.hosts == { exact: ["api.bridgeapi.io"], suffixes: [] }
        AND $pkg.header.auth.kind == ["session", "composite_key"]
        AND $means.apply = "bearer" AND $means.parts == ["client_id", "client_secret"] AND $means.headers == $joined
        AND $means.login.url = "https://api.bridgeapi.io/v3/aggregation/authorization/token"
        AND $means.login.body == { json: { user_uuid: "config.user_uuid" } }
        AND $means.login.headers == array::concat($joined, [{ name: "bridge-version", template: "2025-01-15" }])
        AND $means.login.token = "/access_token" AND $means.login.expires_at = "/expires_at" AND $means.login.ttl_seconds = 7200
        AND $means.logout IS NONE AND $means.test.operation = "item_list"
        AND $key.apply = "composite_key" AND $key.parts == ["client_id", "client_secret"] AND $key.headers == $joined
        AND $pkg.header.rate_limit == { per_second: 1, burst: 60 }
        AND $pkg.header.test.operation = "provider_list" AND $pkg.header.whoami IS NONE
        AND array::len($pkg.operations) = 41
        AND $pkg.operations.id CONTAINSALL ["user_create", "connect_session_create", "transaction_list", "payment_link_create", "payout_create", "refund_create", "provider_list"]
        AND !($pkg.operations.id CONTAINSANY ["authorization_token_create", "transaction_attachment_get"])
        AND array::all($pkg.operations, |$o| $o.http.headers["bridge-version"] = "2025-01-15" AND $o.http.base_url IS NONE)
        AND array::sort(array::filter($pkg.operations, |$o| $o.http.auth = "bearer").id) == array::sort($user_ops)
        AND array::all($pkg.operations, |$o| $o.http.auth IS NONE OR $o.http.auth = "bearer")
        AND array::len(array::filter($pkg.operations, |$o| $o.functions.response = true)) = 12
        AND array::all($pkg.operations, |$o| ($o.functions.response = true AND $o.errors IS NONE AND $o.output IS NONE AND $o.pagination == { style: "next_url", next: "/pagination/next_uri" }) OR ($o.functions IS NONE AND $o.errors == { style: "json_pointer", code: "/errors/0/code" }))
        AND ($op("user_create")).effect = "write" AND ($op("transaction_list")).effect = "read";
};

-- test: liste des transactions : requête déclarée, réponse par la fonction propre, page suivante en adresse complète, fin de liste
-- en tant que: runner
{
    LET $list = array::find(fn::test_connector_bridge().operations, |$o| $o.id = "transaction_list");
    LET $entries = { limit: 50, account_id: 48178050, min_date: "2025-07-13" };
    LET $request = fn::connect_declared_request($list, { input: $entries, config: {}, account: {}, language: "fr" });
    LET $relative = "/v3/aggregation/transactions?after=MTczMjEx&limit=50";
    LET $following = "https://api.bridgeapi.io" + $relative;
    LET $more = fn::connect_op_bridge_v0_transaction_list_response({ response: { status: 200, headers: {}, body: { resources: [{ id: 1 }, { id: 2 }], pagination: { next_uri: $relative }, generated_at: "2024-11-25T16:41:18.533Z" } }, input: $entries, language: "fr" });
    LET $second = fn::connect_declared_request($list, { input: $entries, config: {}, account: {}, page: $more.data.next, language: "fr" });
    LET $last = fn::connect_op_bridge_v0_transaction_list_response({ response: { status: 200, headers: {}, body: { resources: [{ id: 3 }], pagination: { next_uri: NULL } } }, input: $entries, page: $more.data.next, language: "fr" });
    LET $stuck = fn::connect_op_bridge_v0_transaction_list_response({ response: { status: 200, headers: {}, body: { resources: [{ id: 2 }], pagination: { next_uri: $relative } } }, input: $entries, page: { url: $following }, language: "fr" });
    LET $text = fn::connect_op_bridge_v0_list_response({ response: { status: 200, headers: {}, body: { resources: [], pagination: { next_uri: "null" } } }, input: {}, language: "fr" }, "categories");
    LET $elsewhere = fn::connect_op_bridge_v0_list_response({ response: { status: 200, headers: {}, body: { resources: [], pagination: { next_uri: "https://ailleurs.exemple.test/v3/x" } } }, input: {}, language: "fr" }, "items");
    LET $shapeless = fn::connect_op_bridge_v0_list_response({ response: { status: 200, headers: {}, body: { message: "x" } }, input: {}, language: "fr" }, "items");
    RETURN $request.method = "GET" AND $request.path == ["v3", "aggregation", "transactions"]
        AND $request.query == { limit: "50", account_id: "48178050", min_date: "2025-07-13" }
        AND $request.headers == { "bridge-version": "2025-01-15" } AND $request.auth = "bearer"
        AND fn::connect_input_check($entries, $list.input).valid
        AND !fn::connect_input_check({ limit: 501 }, $list.input).valid
        AND $more.ok AND $more.data.output == { transactions: [{ id: 1 }, { id: 2 }] } AND $more.data.next == { url: $following }
        AND $second.url = $following AND $second.headers == { "bridge-version": "2025-01-15" }
        AND $last.ok AND $last.data.output == { transactions: [{ id: 3 }] } AND $last.data.next IS NONE
        AND $stuck.ok AND $stuck.data.next IS NONE
        AND $text.ok AND $text.data.output == { categories: [] } AND $text.data.next IS NONE
        AND $elsewhere.ok AND $elsewhere.data.next IS NONE
        AND !$shapeless.ok AND $shapeless.error.code = "CONNECT_RESPONSE_INVALID";
};

-- test: fonctions de réponse de chaque liste (clé de sortie) et erreurs
-- en tant que: runner
{
    LET $page = { response: { status: 200, headers: {}, body: { resources: [{ id: 1 }], pagination: { next_uri: NULL } } }, input: {}, language: "fr" };
    LET $err = |$status: int, $headers: object, $body: any| fn::connect_op_bridge_v0_error({ response: { status: $status, headers: $headers, body: $body }, language: "fr" }).error;
    LET $denied = fn::connect_op_bridge_v0_item_list_response({ response: { status: 401, headers: {}, body: { errors: [{ code: "invalid_access_token", message: "x" }] } }, input: {}, language: "fr" });
    RETURN fn::connect_op_bridge_v0_account_list_response($page).data.output == { accounts: [{ id: 1 }] } AND fn::connect_op_bridge_v0_beneficiary_list_response($page).data.output == { beneficiaries: [{ id: 1 }] } AND fn::connect_op_bridge_v0_category_list_response($page).data.output == { categories: [{ id: 1 }] } AND fn::connect_op_bridge_v0_item_list_response($page).data.output == { items: [{ id: 1 }] } AND fn::connect_op_bridge_v0_payment_link_list_response($page).data.output == { payment_links: [{ id: 1 }] } AND fn::connect_op_bridge_v0_payment_request_list_response($page).data.output == { payment_requests: [{ id: 1 }] } AND fn::connect_op_bridge_v0_payout_list_response($page).data.output == { payouts: [{ id: 1 }] } AND fn::connect_op_bridge_v0_provider_list_response($page).data.output == { providers: [{ id: 1 }] } AND fn::connect_op_bridge_v0_refund_list_response($page).data.output == { refunds: [{ id: 1 }] } AND fn::connect_op_bridge_v0_stock_list_response($page).data.output == { stocks: [{ id: 1 }] } AND fn::connect_op_bridge_v0_transaction_list_response($page).data.output == { transactions: [{ id: 1 }] } AND fn::connect_op_bridge_v0_user_list_response($page).data.output == { users: [{ id: 1 }] }
        AND !$denied.ok AND $denied.error.code = "CONNECT_REMOTE_AUTH_FAILED" AND $denied.error.details.provider_code = "invalid_access_token"
        AND ($err(429, { "retry-after": "30" }, {})).code = "CONNECT_REMOTE_RATE_LIMITED" AND ($err(429, { "retry-after": "30" }, {})).details.retry_after = "30"
        AND ($err(429, {}, {})).details.retry_after IS NONE
        AND ($err(503, {}, "indisponible")).code = "CONNECT_REMOTE_UNAVAILABLE"
        AND ($err(404, {}, { errors: [{ code: "not_found" }] })).code = "CONNECT_REMOTE_REJECTED" AND ($err(404, {}, { errors: [{ code: "not_found" }] })).details == { status: 404, provider_code: "not_found" }
        AND ($err(400, {}, { errors: [] })).details == { status: 400 };
};

-- test: opérations déclarées : création d'un utilisateur, remboursement, erreurs par errors[0].code
-- en tant que: runner
{
    LET $op = |$id: string| array::find(fn::test_connector_bridge().operations, |$o| $o.id = $id);
    LET $create = $op("user_create");
    LET $created = fn::connect_declared_request($create, { input: { external_user_id: "utilisateur-1" }, config: {}, account: {}, language: "fr" });
    LET $refund = $op("refund_create");
    LET $refunded = fn::connect_declared_request($refund, { input: { amount: 10, payment_account_transaction_id: "9f7052e8-96cd-45da-8e5c-08c82ef83164" }, config: {}, account: {}, language: "fr" });
    LET $refused = fn::connect_declared_response($refund, { response: { status: 400, headers: {}, body: { errors: [{ code: "invalid_request", message: "Invalid body content" }] } }, input: {}, language: "fr" });
    LET $unknown = fn::connect_declared_response($create, { response: { status: 401, headers: {}, body: { errors: [{ code: "invalid_client_credentials", message: "x" }] } }, input: {}, language: "fr" });
    RETURN $created.method = "POST" AND $created.path == ["v3", "aggregation", "users"] AND $created.body.json == { external_user_id: "utilisateur-1" } AND $created.auth = "default"
        AND $refunded.path == ["v3", "payment", "payment-account", "refunds"] AND $refunded.body.json == { amount: 10, payment_account_transaction_id: "9f7052e8-96cd-45da-8e5c-08c82ef83164" }
        AND !fn::connect_input_check({ amount: 10 }, $refund.input).valid
        AND !$refused.ok AND $refused.error.code = "CONNECT_REMOTE_REJECTED" AND $refused.error.details.provider_code = "invalid_request"
        AND $unknown.error.code = "CONNECT_REMOTE_AUTH_FAILED" AND $unknown.error.details.provider_code = "invalid_client_credentials";
};
