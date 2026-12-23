-- lyxal-test: assertions
-- Connecteur bridge (lot CM2, agrégation bancaire et paiements) : identifiants de l'application
-- en en-têtes (Client-Id, Client-Secret), seuls (composite_key) ou joints au jeton d'un
-- utilisateur rendu par un appel de connexion (session) ; opérations d'un utilisateur réservées
-- au moyen session ; listes { resources, pagination.next_uri } déclarées (style next_url :
-- adresse relative de la page suivante rendue telle quelle, puis rendue complète par Rust sur
-- l'adresse de base, lot F1) ; erreurs { errors: [{ code }] }.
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
        AND array::len(array::filter($pkg.operations, |$o| $o.pagination IS NOT NONE)) = 12
        AND array::all($pkg.operations, |$o| $o.functions IS NONE AND $o.errors == { style: "json_pointer", code: "/errors/0/code" } AND ($o.pagination IS NONE OR ($o.pagination == { style: "next_url", next: "/pagination/next_uri" } AND $o.output.pointer = "/resources")))
        AND ($op("user_create")).effect = "write" AND ($op("transaction_list")).effect = "read";
};

-- test: liste des transactions : requête et réponse déclarées, page suivante en adresse relative, fin de liste
-- en tant que: runner
{
    LET $list = array::find(fn::test_connector_bridge().operations, |$o| $o.id = "transaction_list");
    LET $entries = { limit: 50, account_id: 48178050, min_date: "2025-07-13" };
    LET $request = fn::connect_declared_request($list, { input: $entries, config: {}, account: {}, language: "fr" });
    LET $relative = "/v3/aggregation/transactions?after=MTczMjEx&limit=50";
    LET $read = |$body: any, $page: any| fn::connect_declared_response($list, { response: { status: 200, headers: {}, body: $body }, input: $entries, page: $page, language: "fr" });
    LET $more = $read({ resources: [{ id: 1 }, { id: 2 }], pagination: { next_uri: $relative }, generated_at: "2024-11-25T16:41:18.533Z" }, NONE);
    LET $second = fn::connect_declared_request($list, { input: $entries, config: {}, account: {}, page: $more.data.next, language: "fr" });
    LET $last = $read({ resources: [{ id: 3 }], pagination: { next_uri: NULL } }, $more.data.next);
    LET $stuck = $read({ resources: [{ id: 2 }], pagination: { next_uri: $relative } }, { url: $relative });
    LET $text = $read({ resources: [], pagination: { next_uri: "null" } }, NONE);
    -- Adresse d'un autre hôte : rendue telle quelle, refusée par Rust à la requête suivante (hôte non déclaré)
    LET $elsewhere = $read({ resources: [], pagination: { next_uri: "https://ailleurs.exemple.test/v3/x" } }, NONE);
    LET $shapeless = $read({ message: "x" }, NONE);
    RETURN $request.method = "GET" AND $request.path == ["v3", "aggregation", "transactions"]
        AND $request.query == { limit: "50", account_id: "48178050", min_date: "2025-07-13" }
        AND $request.headers == { "bridge-version": "2025-01-15" } AND $request.auth = "bearer"
        AND fn::connect_input_check($entries, $list.input).valid
        AND !fn::connect_input_check({ limit: 501 }, $list.input).valid
        AND $more.ok AND $more.data.output == { transactions: [{ id: 1 }, { id: 2 }] } AND $more.data.next == { url: $relative }
        AND $second.url = $relative AND $second.base_url IS NONE AND $second.path IS NONE AND $second.query IS NONE
        AND $second.headers == { "bridge-version": "2025-01-15" } AND $second.auth = "bearer"
        AND $last.ok AND $last.data.output == { transactions: [{ id: 3 }] } AND $last.data.next IS NONE
        AND $stuck.ok AND $stuck.data.next IS NONE
        AND $text.ok AND $text.data.output == { transactions: [] } AND $text.data.next IS NONE
        AND $elsewhere.ok AND $elsewhere.data.next == { url: "https://ailleurs.exemple.test/v3/x" }
        AND !$shapeless.ok AND $shapeless.error.code = "CONNECT_RESPONSE_INVALID";
};

-- test: chaque liste rend ses éléments sous sa clé ; erreurs des listes par errors[0].code
-- en tant que: runner
{
    LET $op = |$id: string| array::find(fn::test_connector_bridge().operations, |$o| $o.id = $id);
    LET $page = { response: { status: 200, headers: {}, body: { resources: [{ id: 1 }], pagination: { next_uri: NULL } } }, input: {}, language: "fr" };
    LET $keys = { account_list: "accounts", beneficiary_list: "beneficiaries", category_list: "categories", item_list: "items", payment_link_list: "payment_links", payment_request_list: "payment_requests", payout_list: "payouts", provider_list: "providers", refund_list: "refunds", stock_list: "stocks", transaction_list: "transactions", user_list: "users" };
    LET $err = |$status: int, $headers: object, $body: any| fn::connect_declared_response($op("item_list"), { response: { status: $status, headers: $headers, body: $body }, input: {}, language: "fr" }).error;
    RETURN array::all(object::keys($keys), |$id| fn::connect_declared_response($op($id), $page).data == { output: object::from_entries([[$keys[$id], [{ id: 1 }]]]) })
        AND ($err(401, {}, { errors: [{ code: "invalid_access_token", message: "x" }] })).code = "CONNECT_REMOTE_AUTH_FAILED" AND ($err(401, {}, { errors: [{ code: "invalid_access_token", message: "x" }] })).details.provider_code = "invalid_access_token"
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
