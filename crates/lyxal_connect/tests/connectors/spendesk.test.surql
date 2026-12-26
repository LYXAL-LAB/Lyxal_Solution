-- lyxal-test: assertions
-- Connecteur spendesk (lot C6, banque et paiement) : service déclaré, « qui suis-je » en fonction
-- propre ; API publique de Spendesk, clé d'API en connexion d'application ou OAuth 2.0 par code
-- avec PKCE, listes de la version 2 par curseur, listes de la version 1 par pages jusqu'au total
-- rendu (pagination total, lot F1).
-- connecteurs: spendesk
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : en-tête, moyens, débit, essai et « qui suis-je », opérations déclarées
-- en tant que: runner
{
    LET $pkg = fn::test_connector_spendesk();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    RETURN $pkg.header.id = "spendesk" AND $pkg.header.base_url = "https://{environment.api}"
        -- Production par défaut ; environnement de test : hôtes écrits dans le paquet
        AND $pkg.header.address_labels.environment == { source: "config", default: "production", hosts: { production: { api: "public-api.spendesk.com" }, sandbox: { api: "public-api.demo.spendesk.com" } } }
        AND $pkg.header.hosts == { exact: ["public-api.demo.spendesk.com", "public-api.spendesk.com"], suffixes: [] }
        AND $pkg.header.auth.kind == ["oauth2_client_credentials", "oauth2_code"]
        AND $pkg.header.auth[0].token_url = "https://{environment.api}/v1/auth/token" AND $pkg.header.auth[0].client_auth = "client_secret_basic"
        AND $pkg.header.auth[1].token_url = "https://{environment.api}/v1/oauth2/token/create" AND $pkg.header.auth[1].pkce = "S256"
        AND $pkg.header.auth[1].default_scopes == ["wallet-summary:read"]
        AND $pkg.header.rate_limit == { per_second: 15, burst: 50, level: "connection" }
        AND $pkg.header.test.operation = "company_whoami" AND $pkg.header.whoami.operation = "company_whoami"
        AND array::len($pkg.operations) = 106
        AND $pkg.operations.id CONTAINSALL ["payable_get", "payable_search", "payable_update", "settlement_list", "wallet_summary_get", "supplier_list", "supplier_create", "invoice_list", "purchase_order_create", "contract_list", "card_list", "transaction_successful_list", "account_list", "cost_center_create", "user_list", "user_role_update", "webhook_list"]
        AND !($pkg.operations.id CONTAINSANY ["webhook_create", "auth_token_create", "mcp_create", "intake_create"])
        AND array::all($pkg.operations, |$o| $o.http.base_url IS NONE)
        AND ($op("invoice_list")).pagination == { style: "cursor_param", param: "cursor", next: "/meta/pagination/nextCursor", has_more: "/meta/pagination/hasNextPage" }
        AND ($op("payable_search")).pagination == { style: "body_cursor", field: "cursor", next: "/nextCursor" } AND ($op("payable_search")).effect = "read"
        AND ($op("supplier_list")).pagination == { style: "page_number", param: "page", size: "input.page_size", total: "/meta/pagination/total" } AND ($op("supplier_list")).output == { pointer: "/data", key: "suppliers" }
        AND ($op("supplier_list")).input.fields.page_size.default = 30
        AND ($op("account_list")).pagination == { style: "offset_limit", param: "offset", size: "input.fetch", total: "/totalResults" }
        AND array::len(array::filter($pkg.operations, |$o| $o.pagination.total IS NOT NONE)) = 14
        AND ($op("wallet_summary_get")).scopes == ["wallet-summary:read"]
        AND ($op("user_role_update")).scopes == ["experimental:user:role:manage"];
};

-- test: opérations déclarées : factures par curseur, recherche des pièces de dépense, fournisseurs par pages jusqu'au total, erreurs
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
    LET $supplier_page = |$body: object, $input: object, $page: any| fn::connect_declared_response($suppliers, { response: { status: 200, headers: {}, body: $body }, input: $input, page: $page, language: "fr" });
    -- 31 fournisseurs par pages de 30 (taille par défaut) : une deuxième page, puis la fin
    LET $defaults = fn::connect_input_check({}, $suppliers.input).value;
    LET $page = $supplier_page({ data: [{ id: "s1" }], meta: { pagination: { page: 1, pageSize: 30, total: 31 } } }, $defaults, NONE);
    LET $page_two = fn::connect_declared_request($suppliers, { input: $defaults, config: {}, account: {}, page: $page.data.next, language: "fr" });
    LET $page_end = $supplier_page({ data: [{ id: "s31" }], meta: { pagination: { page: 2, pageSize: 30, total: 31 } } }, $defaults, $page.data.next);
    LET $page_exact = $supplier_page({ data: [{ id: "s1" }], meta: { pagination: { page: 1, pageSize: 10, total: 10 } } }, { page_size: 10 }, NONE);
    LET $accounts = $op("account_list");
    LET $account_page = |$total: int, $page: any| fn::connect_declared_response($accounts, { response: { status: 200, headers: {}, body: { currentFetch: 2, currentOffset: 0, data: [{ id: "a1" }, { id: "a2" }], totalResults: $total } }, input: { fetch: 2 }, page: $page, language: "fr" });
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
        AND $defaults == { page_size: 30 }
        AND $page.ok AND $page.data.output == { suppliers: [{ id: "s1" }] } AND $page.data.next == { page: 2 }
        AND $page_two.query.page = "2" AND $page_two.query.pageSize = "30"
        AND $page_end.ok AND $page_end.data.next IS NONE
        AND $page_exact.ok AND $page_exact.data.next IS NONE
        AND ($account_page(5, NONE)).data.output == { accounts: [{ id: "a1" }, { id: "a2" }] } AND ($account_page(5, NONE)).data.next == { offset: 2 }
        AND ($account_page(5, { offset: 2 })).data.next == { offset: 4 }
        AND ($account_page(4, { offset: 2 })).data.next IS NONE
        AND $with_company.query.page = "2" AND $with_company.headers["x-company-id"] = "7j6mvn11rqf7j5"
        AND fn::connect_input_check($center, ($op("cost_center_create")).input).valid
        AND !fn::connect_input_check({ name: "Marketing" }, ($op("cost_center_create")).input).valid
        AND $create.method = "POST" AND $create.path == ["v1", "cost-centers"] AND $create.body.json.coOwnerIds == [] AND $create.body.json.name = "Marketing"
        AND !$refused.ok AND $refused.error.code = "CONNECT_REMOTE_REJECTED"
        AND $limited.error.code = "CONNECT_REMOTE_RATE_LIMITED";
};

-- test: company_whoami : requête, compte, libellé de repli, réponses et erreurs sans contenu recopié
-- en tant que: runner
{
    LET $call = |$status: int, $headers: object, $body: any| fn::connect_op_spendesk_v0_company_whoami_response({ response: { status: $status, headers: $headers, body: $body }, input: {}, config: {}, language: "fr" });
    LET $doc = |$id: any, $name: any| { id: $id, name: $name, totalAmount: 2 };
    LET $whoami = array::find(fn::test_connector_spendesk().operations, |$o| $o.id = "company_whoami");
    LET $asked = fn::connect_declared_request($whoami, { input: {}, config: {}, account: {}, language: "fr" });
    RETURN $whoami.effect = "read" AND $whoami.input == { fields: {}, unknown_keys: "reject" } AND $whoami.functions == { response: true }
        AND $asked.path == ["v1", "wallet-summary"] AND $whoami.scopes == ["wallet-summary:read"]
        AND ($call(200, {}, $doc("w-1", "Atelier"))).data == { output: { account_id: "w-1", account_label: "Atelier" } }
        AND ($call(200, {}, $doc("w-1", NONE))).data.output.account_label = "w-1"
        AND ($call(200, {}, $doc("w-1", string::repeat("x", 201)))).data.output.account_label = "w-1"
        AND ($call(200, {}, $doc(NONE, "Atelier"))).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(200, {}, $doc(string::repeat("c", 129), "Atelier"))).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(200, {}, "")).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(401, {}, { errors: [{ code: "AUTHENTICATION_ERROR", detail: "personne@exemple.test" }] })).error.code = "CONNECT_REMOTE_AUTH_FAILED" AND ($call(401, {}, { errors: [{ code: "AUTHENTICATION_ERROR", detail: "personne@exemple.test" }] })).error.details == { status: 401, provider_code: "AUTHENTICATION_ERROR" }
        AND ($call(403, {}, { message: "personne@exemple.test" })).error.details == { status: 403 }
        AND ($call(429, { "retry-after": "2" }, {})).error.details == { status: 429, retry_after: "2" }
        AND ($call(429, { "retry-after": "une attente trop longue" }, {})).error.details == { status: 429 }
        AND ($call(502, {}, "")).error.code = "CONNECT_REMOTE_UNAVAILABLE";
};

-- test: erreurs : classe et détails lus dans le statut, corps jamais recopié
-- en tant que: runner
{
    LET $err = |$status: int| fn::connect_op_spendesk_v0_error({ response: { status: $status, headers: {}, body: { message: "personne@exemple.test" } }, language: "fr" }).error;
    RETURN ($err(429)).code = "CONNECT_REMOTE_RATE_LIMITED" AND ($err(429)).details == { status: 429 }
        AND ($err(401)).code = "CONNECT_REMOTE_AUTH_FAILED"
        AND ($err(503)).code = "CONNECT_REMOTE_UNAVAILABLE"
        AND ($err(422)).code = "CONNECT_REMOTE_REJECTED" AND ($err(422)).details == { status: 422 };
};
