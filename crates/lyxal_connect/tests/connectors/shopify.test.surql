-- lyxal-test: assertions
-- Connecteur shopify : fonctions propres jouées sous l'identité sans droits des fonctions de
-- connecteurs (« qui suis-je » de la boutique, erreurs de Shopify) ; en-tête (adresse paramétrée
-- par la boutique, jeton OAuth posé dans X-Shopify-Access-Token, abonnement de webhook) ;
-- opérations déclarées GraphQL : document, variables, page suivante, erreurs.
-- connecteurs: shopify
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : en-tête, moyens, étiquette d'adresse, essai et « qui suis-je », déclencheur, opérations déclarées
-- en tant que: runner
{
    LET $pkg = fn::test_connector_shopify();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    RETURN $pkg.header.id = "shopify" AND $pkg.header.base_url = "https://{shop}.myshopify.com/admin/api/2026-10"
        AND $pkg.header.hosts == { exact: [], suffixes: ["myshopify.com"] }
        AND $pkg.header.address_labels.shop.source = "config"
        AND $pkg.header.auth.kind == ["api_key_header", "oauth2_code"]
        AND $pkg.header.auth.apply == ["api_key_header", "api_key_header"]
        AND $pkg.header.auth[1].header = "x-shopify-access-token" AND $pkg.header.auth[1].scope_separator = ","
        AND $pkg.header.auth[1].offered_scopes CONTAINS "write_products"
        AND $pkg.header.test.operation = "shop_whoami" AND $pkg.header.whoami.operation = "shop_whoami"
        AND $pkg.header.triggers.id == ["events"]
        AND $pkg.header.triggers[0].subscription = "shopify_webhook_subscription" AND $pkg.header.triggers[0].secret = "supplied"
        AND $pkg.header.triggers[0].event_id_headers == ["x-shopify-webhook-id"] AND $pkg.header.triggers[0].event_type_header = "x-shopify-topic"
        AND $pkg.header.triggers[0].config.fields.topic.pipeline[0].options.allowed CONTAINSALL ["ORDERS_CREATE", "PRODUCTS_UPDATE", "APP_UNINSTALLED"]
        AND $pkg.operations.id CONTAINSALL ["shop_whoami", "shop_get", "product_list", "product_create", "webhook_subscription_create"]
        AND $pkg.operations.id CONTAINSNONE ["customer_payment_method_get_update_url", "customer_payment_method_get_duplication_data", "storefront_access_token_create", "delegate_access_token_create"]
        AND ($op("product_list")).effect = "read" AND ($op("product_create")).effect = "write"
        AND ($op("product_list")).scopes IS NONE
        AND ($op("product_list")).errors.style = "graphql_errors"
        AND ($op("product_list")).pagination.style = "graphql_cursor";
};

-- test: opérations déclarées : document GraphQL et variables, page suivante, refus d'une mutation, portée refusée
-- en tant que: runner
{
    LET $pkg = fn::test_connector_shopify();
    LET $list = array::find($pkg.operations, |$o| $o.id = "product_list");
    LET $create = array::find($pkg.operations, |$o| $o.id = "product_create");
    LET $request = fn::connect_declared_request($list, { input: { query: "status:active", first: 10 }, config: { shop: "boutique-essai" }, account: {}, language: "fr" });
    LET $more = fn::connect_declared_response($list, { response: { status: 200, headers: {}, body: { data: { products: { nodes: [{ id: "gid://shopify/Product/1" }], pageInfo: { hasNextPage: true, endCursor: "c2" } } } } }, input: {}, language: "fr" });
    LET $last = fn::connect_declared_response($list, { response: { status: 200, headers: {}, body: { data: { products: { nodes: [], pageInfo: { hasNextPage: false, endCursor: NULL } } } } }, input: {}, language: "fr" });
    LET $denied = fn::connect_declared_response($list, { response: { status: 200, headers: {}, body: { errors: [{ message: "Access denied", extensions: { code: "ACCESS_DENIED" } }] } }, input: {}, language: "fr" });
    LET $refused = fn::connect_declared_response($create, { response: { status: 200, headers: {}, body: { data: { productCreate: { product: NULL, userErrors: [{ field: ["title"], message: "Title can't be blank", code: "BLANK" }] } } } }, input: {}, language: "fr" });
    RETURN $request.method = "POST" AND $request.path == ["graphql.json"]
        AND string::starts_with($request.body.json.query, "query Products(") AND $request.body.json.operationName = "Products"
        AND $request.body.json.variables.query = "status:active"
        AND $request.body.json.variables.first = 10
        -- Curseur contraire (last, before) : jamais offert avec first et after
        AND !fn::connect_input_check({ last: 10 }, $list.input).valid AND !fn::connect_input_check({ before: "c1" }, $list.input).valid
        AND $more.data.next IS NOT NONE AND $last.data.next IS NONE
        AND $denied.error.code = "CONNECT_SCOPE_MISSING"
        AND $refused.error.code = "CONNECT_REMOTE_REJECTED";
};

-- test: shop_whoami : requête, compte (identifiant global, nom sinon domaine), erreurs HTTP et GraphQL
-- en tant que: runner
{
    LET $call = |$status: int, $headers: object, $body: any| fn::connect_op_shopify_v0_shop_whoami_response({ response: { status: $status, headers: $headers, body: $body }, input: {}, language: "fr" });
    RETURN fn::connect_op_shopify_v0_shop_whoami_request({ input: {}, config: { shop: "boutique-essai" }, account: {}, language: "fr" })
            == { method: "POST", path: ["graphql.json"], body: { json: { query: "query LyxalShopWhoami { shop { id name myshopifyDomain } }", variables: {} } }, auth: "default" }
        AND ($call(200, {}, { data: { shop: { id: "gid://shopify/Shop/1", name: "Atelier", myshopifyDomain: "atelier.myshopify.com" } } })).data
            == { output: { account_id: "gid://shopify/Shop/1", account_label: "Atelier" } }
        AND ($call(200, {}, { data: { shop: { id: "gid://shopify/Shop/1", name: "", myshopifyDomain: "atelier.myshopify.com" } } })).data.output.account_label = "atelier.myshopify.com"
        AND ($call(200, {}, { data: { shop: { id: "gid://shopify/Shop/1" } } })).data.output.account_label = "gid://shopify/Shop/1"
        AND ($call(200, {}, { data: { shop: { id: "gid://shopify/Product/1", name: "x" } } })).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(200, {}, { data: {} })).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(200, {}, { errors: [{ message: "Throttled", extensions: { code: "THROTTLED" } }] })).error.code = "CONNECT_REMOTE_RATE_LIMITED"
        AND ($call(200, {}, { errors: [{ message: "Access denied", extensions: { code: "ACCESS_DENIED" } }], data: NULL })).error.details == { status: 200, provider_code: "ACCESS_DENIED" }
        AND ($call(401, {}, { errors: "[API] Invalid API key or access token" })).error.code = "CONNECT_REMOTE_AUTH_FAILED"
        AND ($call(401, {}, { errors: "[API] Invalid API key or access token" })).error.details == { status: 401 }
        AND ($call(429, { "retry-after": "2" }, {})).error.details == { status: 429, retry_after: "2" }
        AND ($call(503, {}, "")).error.code = "CONNECT_REMOTE_UNAVAILABLE";
};

-- test: error : débit, jeton refusé, portée manquante, indisponibilité, autre refus avec code
-- en tant que: runner
{
    LET $e = |$status: int, $headers: object, $body: any| fn::connect_op_shopify_v0_error({ response: { status: $status, headers: $headers, body: $body }, language: "fr" }).error;
    RETURN ($e(429, {}, {})).code = "CONNECT_REMOTE_RATE_LIMITED"
        AND ($e(200, {}, { errors: [{ extensions: { code: "THROTTLED" } }] })).details == { status: 200, provider_code: "THROTTLED" }
        AND ($e(200, {}, { errors: [{ extensions: { code: "UNAUTHENTICATED" } }] })).code = "CONNECT_REMOTE_AUTH_FAILED"
        AND ($e(200, {}, { errors: [{ extensions: { code: "ACCESS_DENIED" } }] })).code = "CONNECT_SCOPE_MISSING"
        AND ($e(500, {}, {})).code = "CONNECT_REMOTE_UNAVAILABLE"
        AND ($e(200, {}, { errors: [{ message: "Field 'x' doesn't exist", extensions: { code: "undefinedField" } }] })).details == { status: 200, provider_code: "undefinedField" }
        AND ($e(400, {}, { errors: [{ extensions: { code: string::repeat("x", 65) } }] })).details == { status: 400 }
        AND ($e(400, {}, { errors: ["x"] })).code = "CONNECT_REMOTE_REJECTED";
};
