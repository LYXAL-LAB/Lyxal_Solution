-- lyxal-test: assertions
-- Connecteur spendesk (lot C6, banque et paiement) : connecteur entièrement déclaré (aucune
-- fonction propre) ; API publique de Spendesk, clé d'API en connexion d'application ou OAuth 2.0
-- par code avec PKCE, listes de la version 2 par curseur, listes de la version 1 rendues entières.
-- connecteurs: spendesk
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : en-tête, moyens, débit, essai sans « qui suis-je », opérations déclarées
-- en tant que: runner
{
    LET $pkg = fn::test_connector_spendesk();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    RETURN $pkg.header.id = "spendesk" AND $pkg.header.base_url = "https://public-api.spendesk.com"
        AND $pkg.header.hosts == { exact: ["public-api.spendesk.com"], suffixes: [] }
        AND $pkg.header.auth.kind == ["oauth2_client_credentials", "oauth2_code"]
        AND $pkg.header.auth[0].token_url = "https://public-api.spendesk.com/v1/auth/token" AND $pkg.header.auth[0].client_auth = "client_secret_basic"
        AND $pkg.header.auth[1].token_url = "https://public-api.spendesk.com/v1/oauth2/token/create" AND $pkg.header.auth[1].pkce = "S256"
        AND $pkg.header.auth[1].default_scopes == ["wallet-summary:read"]
        AND $pkg.header.rate_limit == { per_second: 15, burst: 50, level: "connection" }
        AND $pkg.header.test.operation = "wallet_summary_get" AND $pkg.header.whoami IS NONE
        AND array::len($pkg.operations) = 107
        AND $pkg.operations.id CONTAINSALL ["payable_get", "payable_search", "payable_update", "settlement_list", "wallet_summary_get", "supplier_list", "supplier_create", "invoice_list", "purchase_order_create", "contract_list", "card_list", "transaction_successful_list", "account_list", "cost_center_create", "user_list", "user_role_update", "webhook_list"]
        AND !($pkg.operations.id CONTAINSANY ["webhook_create", "auth_token_create", "mcp_create", "intake_create"])
        AND array::all($pkg.operations, |$o| $o.http.base_url IS NONE)
        AND ($op("invoice_list")).pagination == { style: "cursor_param", param: "cursor", next: "/meta/pagination/nextCursor", has_more: "/meta/pagination/hasNextPage" }
        AND ($op("payable_search")).pagination == { style: "body_cursor", field: "cursor", next: "/nextCursor" } AND ($op("payable_search")).effect = "read"
        AND ($op("supplier_list")).pagination IS NONE AND ($op("supplier_list")).output IS NONE
        AND ($op("wallet_summary_get")).scopes == ["wallet-summary:read"]
        AND ($op("user_role_update")).scopes == ["experimental:user:role:manage"];
};

-- test: opérations déclarées : factures par curseur, recherche des pièces de dépense, fournisseurs rendus entiers, erreurs
-- en tant que: runner
{
    LET $op = |$id: string| array::find(fn::test_connector_spendesk().operations, |$o| $o.id = $id);
    LET $list = $op("invoice_list");
    LET $entries = { company_id: "7j6mvn11rqf7j5", limit: 2 };
    LET $request = fn::connect_declared_request($list, { input: $entries, config: {}, account: {}, language: "fr" });
    LET $more = fn::connect_declared_response($list, { response: { status: 200, headers: {}, body: { data: [{ id: "a" }, { id: "b" }], meta: { pagination: { limit: 2, hasNextPage: true, nextCursor: "suite" } } } }, input: $entries, language: "fr" });
    LET $second = fn::connect_declared_request($list, { input: $entries, config: {}, account: {}, page: $more.data.next, language: "fr" });
    LET $last = fn::connect_declared_response($list, { response: { status: 200, headers: {}, body: { data: [{ id: "c" }], meta: { pagination: { limit: 2, hasNextPage: false, nextCursor: NULL } } } }, input: $entries, page: $more.data.next, language: "fr" });
    LET $search = $op("payable_search");
    LET $found = fn::connect_declared_response($search, { response: { status: 200, headers: {}, body: { nextCursor: "suite", referencesToRetry: [], payables: [{ id: "p1" }] } }, input: { limit: 1 }, language: "fr" });
    LET $following = fn::connect_declared_request($search, { input: { limit: 1 }, config: {}, account: {}, page: $found.data.next, language: "fr" });
    LET $suppliers = $op("supplier_list");
    LET $page = fn::connect_declared_response($suppliers, { response: { status: 200, headers: {}, body: { data: [{ id: "s1" }], meta: { pagination: { page: 1, pageSize: 30, total: 31 } } } }, input: { page: 1 }, language: "fr" });
    LET $with_company = fn::connect_declared_request($suppliers, { input: { page: 2, x_company_id: "7j6mvn11rqf7j5" }, config: {}, account: {}, language: "fr" });
    LET $center = { name: "Marketing", owner: "u1", co_owner_ids: [] };
    LET $create = fn::connect_declared_request($op("cost_center_create"), { input: $center, config: {}, account: {}, language: "fr" });
    LET $refused = fn::connect_declared_response($op("payable_get"), { response: { status: 404, headers: {}, body: { errors: [{ code: "NOT_FOUND", detail: "Not found", source: "id" }] } }, input: {}, language: "fr" });
    LET $limited = fn::connect_declared_response($op("payable_get"), { response: { status: 429, headers: {}, body: {} }, input: {}, language: "fr" });
    RETURN $request.method = "GET" AND $request.path == ["v2", "companies", "7j6mvn11rqf7j5", "invoices"] AND $request.query.limit = "2"
        AND fn::connect_input_check($entries, $list.input).valid
        AND !fn::connect_input_check({ limit: 2 }, $list.input).valid
        AND $more.ok AND $more.data.output == { invoices: [{ id: "a" }, { id: "b" }] } AND $more.data.next == { cursor: "suite" }
        AND $second.query.cursor = "suite"
        AND $last.ok AND $last.data.next IS NONE
        AND $found.ok AND $found.data.output == { payables: [{ id: "p1" }] } AND $found.data.next IS NOT NONE
        AND $following.method = "POST" AND $following.body.json.cursor = "suite" AND $following.body.json.limit = 1
        AND $page.ok AND $page.data.next IS NONE AND $page.data.output.meta.pagination.total = 31
        AND $with_company.query.page = "2" AND $with_company.headers["x-company-id"] = "7j6mvn11rqf7j5"
        AND fn::connect_input_check($center, ($op("cost_center_create")).input).valid
        AND !fn::connect_input_check({ name: "Marketing" }, ($op("cost_center_create")).input).valid
        AND $create.method = "POST" AND $create.path == ["v1", "cost-centers"] AND $create.body.json.coOwnerIds == [] AND $create.body.json.name = "Marketing"
        AND !$refused.ok AND $refused.error.code = "CONNECT_REMOTE_REJECTED"
        AND $limited.error.code = "CONNECT_REMOTE_RATE_LIMITED";
};
