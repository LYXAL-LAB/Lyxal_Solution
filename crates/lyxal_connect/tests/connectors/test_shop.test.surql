-- lyxal-test: assertions
-- Connecteur d'essai test_shop (lot A2) : boutique fictive à adresse paramétrée
-- (https://{shop}.shop.lyxal.test, étiquette config ; étiquette token de l'adresse de révocation)
-- et opérations GraphQL déclarées (requête, liste paginée par pageInfo, mutation et ses
-- userErrors), jouées sous l'identité sans droits des fonctions de connecteurs.
-- connecteurs: test_shop
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : gabarits d'adresses, étiquettes, moyens, opérations GraphQL
-- en tant que: runner
{
    LET $pkg = fn::test_connector_test_shop();
    RETURN $pkg.connector = "test_shop" AND $pkg.functions == []
        AND $pkg.header.base_url = "https://{shop}.shop.lyxal.test/admin/api/2026-10"
        AND $pkg.header.address_labels.shop.source = "config" AND $pkg.header.address_labels.grant.pointer = "/grant"
        AND $pkg.header.auth.kind == ["api_key_header", "oauth2_code"]
        AND $pkg.operations.id == ["shop_get", "products_list", "product_create", "product_archive", "shelves_list"]
        AND array::all($pkg.operations, |$o| $o.http.body.graphql.query != NONE AND $o.errors.style = "graphql_errors");
};

-- test: shop_get : requête GraphQL abrégée par son nom d'opération ; boutique lue
-- en tant que: runner
{
    LET $op = array::find(fn::test_connector_test_shop().operations, |$o| $o.id = "shop_get");
    RETURN fn::connect_declared_request($op, { input: {}, config: {}, account: {}, language: "fr" })
            == { method: "POST", path: ["graphql.json"], headers: {}, auth: "default", query: {}, body: { json: { query: "query Shop { shop { id name } }", variables: {}, operationName: "Shop" } } }
        AND fn::connect_declared_response($op, { response: { status: 200, headers: {}, body: { data: { shop: { id: "gid://shop/1", name: "Boutique" } } } }, input: {}, language: "fr" }).data
            == { output: { shop: { id: "gid://shop/1", name: "Boutique" } } }
        AND fn::connect_declared_response($op, { response: { status: 200, headers: {}, body: { errors: [{ extensions: { code: "UNAUTHENTICATED" } }] } }, input: {}, language: "fr" }).error.code
            == "CONNECT_REMOTE_AUTH_FAILED";
};

-- test: products_list : variables liées, page suivante par pageInfo, curseur dans les variables
-- en tant que: runner
{
    LET $op = array::find(fn::test_connector_test_shop().operations, |$o| $o.id = "products_list");
    LET $first = fn::connect_declared_request($op, { input: { first: 2, query: "title:Devis" }, config: {}, account: {}, language: "fr" });
    LET $next = fn::connect_declared_request($op, { input: { first: 2 }, config: {}, account: {}, page: { after: "c2" }, language: "fr" });
    LET $read = fn::connect_declared_response($op, { response: { status: 200, headers: {}, body: { data: { products: { nodes: [{ id: "p1", title: "Devis" }, { id: "p2", title: "Été" }], pageInfo: { hasNextPage: true, endCursor: "c2" } } } } }, input: {}, language: "fr" });
    RETURN $first.body.json.variables == { first: 2, query: "title:Devis" } AND $next.body.json.variables == { first: 2, after: "c2" }
        AND string::starts_with($first.body.json.query, "query Products(")
        AND $read.data == { output: { products: [{ id: "p1", title: "Devis" }, { id: "p2", title: "Été" }] }, next: { after: "c2" } };
};

-- test: product_create : mutation et variables imbriquées ; produit créé ; userErrors refusées ; débit par le coût
-- en tant que: runner
{
    LET $op = array::find(fn::test_connector_test_shop().operations, |$o| $o.id = "product_create");
    LET $request = fn::connect_declared_request($op, { input: { title: "Devis été" }, config: {}, account: {}, language: "fr" });
    LET $created = fn::connect_declared_response($op, { response: { status: 200, headers: {}, body: { data: { productCreate: { product: { id: "p9", title: "Devis été" }, userErrors: [] } } } }, input: {}, language: "fr" });
    LET $refused = fn::connect_declared_response($op, { response: { status: 200, headers: {}, body: { data: { productCreate: { product: NULL, userErrors: [{ field: ["title"], message: "Title has already been taken", code: "TAKEN" }] } } } }, input: {}, language: "fr" });
    LET $throttled = fn::connect_declared_response($op, { response: { status: 200, headers: {}, body: { errors: [{ extensions: { code: "THROTTLED" } }], extensions: { cost: { requestedQueryCost: 10, throttleStatus: { currentlyAvailable: 0, restoreRate: 50 } } } } }, input: {}, language: "fr" });
    RETURN $request.body.json.variables == { product: { title: "Devis été" } } AND $request.body.json.operationName = "ProductCreate"
        AND string::starts_with($request.body.json.query, "mutation ProductCreate(")
        AND $created.data == { output: { product: { id: "p9", title: "Devis été" } } }
        AND $refused.error.code = "CONNECT_REMOTE_REJECTED" AND $refused.error.details.provider_code = "TAKEN"
        AND $throttled.error.code = "CONNECT_REMOTE_RATE_LIMITED" AND $throttled.error.details.retry_after = 1;
};

-- test: product_archive : mutation à résultat en union ; succès pointé ; rejet typé en refus avec le nom de son type
-- en tant que: runner
{
    LET $op = array::find(fn::test_connector_test_shop().operations, |$o| $o.id = "product_archive");
    LET $request = fn::connect_declared_request($op, { input: { id: "p9" }, config: {}, account: {}, language: "fr" });
    LET $respond = |$body: any| fn::connect_declared_response($op, { response: { status: 200, headers: {}, body: $body }, input: {}, language: "fr" });
    LET $archived = $respond({ data: { productArchive: { __typename: "ProductArchiveSuccess", product: { id: "p9", title: "Devis été" } } } });
    LET $rejected = $respond({ data: { productArchive: { __typename: "ProductNotFoundRejection" } } });
    LET $refused = $respond({ errors: [{ extensions: { code: "ACCESS_DENIED" } }], data: { productArchive: NULL } });
    RETURN $op.errors == { style: "graphql_errors", rejection: { pointer: "/data/productArchive", success: ["ProductArchiveSuccess"] } }
        AND $request.body.json.variables == { id: "p9" } AND $request.body.json.operationName = "ProductArchive"
        AND $archived.data == { output: { product: { id: "p9", title: "Devis été" } } }
        AND !$rejected.ok AND $rejected.error.code = "CONNECT_REMOTE_REJECTED" AND $rejected.error.details == { status: 200, provider_code: "ProductNotFoundRejection" }
        AND $refused.error.code = "CONNECT_SCOPE_MISSING";
};
