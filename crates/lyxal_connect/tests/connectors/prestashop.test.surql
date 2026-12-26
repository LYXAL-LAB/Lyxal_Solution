-- lyxal-test: assertions
-- Connecteur prestashop (lot P1) : Admin API générée (services/*.json) et opérations propres du
-- webservice en lecture, jouées sous l'identité sans droits des fonctions de connecteurs : page
-- écrite dans un seul paramètre, liste vide rendue [], permission absente rendue en 401.
-- connecteurs: prestashop
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : en-tête, adresse saisie, moyens, essais, opérations réservées à leur moyen
-- en tant que: runner
{
    LET $pkg = fn::test_connector_prestashop();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    LET $means = |$kind: string| array::find($pkg.header.auth, |$a| $a.kind = $kind);
    RETURN $pkg.header.id = "prestashop" AND $pkg.header.destination = "user_chosen" AND $pkg.header.base_url IS NONE
        AND $pkg.header.auth.kind == ["oauth2_client_credentials", "basic"]
        AND ($means("oauth2_client_credentials")).token_url IS NONE AND ($means("oauth2_client_credentials")).whoami.operation = "client_whoami"
        AND ($means("basic")).test.operation = "webservice_access_get" AND ($means("basic")).whoami IS NONE
        AND array::all($pkg.operations, |$o| $o.functions IS NOT NONE OR $o.http.auth = "bearer")
        AND ($op("webservice_record_list")).output.redact CONTAINSALL ["passwd", "secure_key"]
        AND "customer_create" NOT IN $pkg.operations.id;
};

-- test: product_list : requête, page suivante, dernière page, page vide, départ de l'appelant
-- en tant que: runner
{
    LET $list = array::find(fn::test_connector_prestashop().operations, |$o| $o.id = "product_list");
    LET $asked = { limit: 2, filters_enabled: 1, order_by: "productId" };
    LET $request = fn::connect_declared_request($list, { input: $asked, config: {}, account: {}, language: "fr" });
    LET $call = |$input: object, $page: any, $items: array| fn::connect_declared_response($list, { response: { status: 200, headers: {}, body: { totalItems: 5, limit: 2, items: $items } }, input: $input, page: $page, language: "fr" }).data;
    RETURN $request.path == ["admin-api", "products"] AND $request.auth = "bearer"
        AND $request.query == { limit: "2", "filters[enabled]": "1", orderBy: "productId" }
        AND ($call($asked, NONE, [{ productId: 1 }, { productId: 2 }])) == { output: { items: [{ productId: 1 }, { productId: 2 }] }, next: { offset: 2 } }
        AND ($call({ limit: 2, offset: 10 }, NONE, [{ productId: 1 }, { productId: 2 }])).next == { offset: 12 }
        AND ($call($asked, { offset: 4 }, [{ productId: 5 }])).next IS NONE
        AND ($call($asked, { offset: 6 }, [])) == { output: { items: [] } }
        AND fn::connect_input_check({}, $list.input).value.limit = 50
        AND !fn::connect_input_check({ limit: 101 }, $list.input).valid;
};

-- test: client_whoami : requête, compte, réponse illisible, portée absente
-- en tant que: runner
{
    LET $call = |$status: int, $body: any| fn::connect_op_prestashop_v0_client_whoami_response({ response: { status: $status, headers: {}, body: $body }, input: {}, config: {}, language: "fr" });
    RETURN fn::connect_op_prestashop_v0_client_whoami_request({ input: {}, config: {}, language: "fr" }) == { method: "GET", path: ["admin-api", "api-clients", "infos"], auth: "bearer" }
        AND ($call(200, { clientId: "lyxal", clientName: "Lyxal", scopes: [] })).data == { output: { account_id: "lyxal", account_label: "Lyxal" } }
        AND ($call(200, { clientId: "lyxal" })).data.output.account_label = "lyxal"
        AND ($call(200, {})).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(401, {})).error.code = "CONNECT_REMOTE_AUTH_FAILED" AND ($call(403, {})).error.code = "CONNECT_REMOTE_REJECTED";
};

-- test: webservice_access_get : requête, ressources ouvertes, réponse illisible
-- en tant que: runner
{
    LET $call = |$status: int, $body: any| fn::connect_op_prestashop_v0_webservice_access_get_response({ response: { status: $status, headers: {}, body: $body }, input: {}, config: {}, language: "fr" });
    RETURN fn::connect_op_prestashop_v0_webservice_access_get_request({ input: {}, config: {}, language: "fr" }) == { method: "GET", path: ["api"], query: { output_format: "JSON" }, auth: "basic" }
        AND ($call(200, ["orders"])).data == { output: { resources: ["orders"] } }
        AND ($call(200, [])).data == { output: { resources: [] } }
        AND ($call(200, "<prestashop/>")).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(401, { errors: [{ code: 18 }] })).error.code = "CONNECT_REMOTE_AUTH_FAILED";
};

-- test: webservice_record_list : requête, champs à secret et champs mal nommés refusés
-- en tant que: runner
{
    LET $request = |$input: object, $page: any| fn::connect_op_prestashop_v0_webservice_record_list_request({ input: object::extend({ resource: "orders", limit: 50 }, $input), config: {}, page: $page, language: "fr" });
    LET $full = $request({ fields: ["id", "reference"], filters: { date_upd: "[2026-01-01,2026-01-31]" }, sort: ["date_upd_DESC"], language_id: 1, shop_id: 2 }, { offset: 50 });
    RETURN $full.path == ["api", "orders"] AND $full.auth = "basic"
        AND $full.query == { output_format: "JSON", date: "1", display: "[id,reference]", sort: "[date_upd_DESC,id_ASC]", limit: "50,50", language: "1", id_shop: "2", "filter[date_upd]": "[2026-01-01,2026-01-31]" }
        AND ($request({}, NONE)).query == { output_format: "JSON", date: "1", display: "full", sort: "[id_ASC]", limit: "0,50" }
        AND ($request({ sort: ["id_DESC"] }, NONE)).query.sort = "[id_DESC]"
        AND ($request({ fields: ["secure_key"] }, NONE)).path[1] IS NONE
        AND ($request({ filters: { passwd: "[a]%" } }, NONE)).path[1] IS NONE
        AND ($request({ filters: { "id]&ps_method": "DELETE" } }, NONE)).path[1] IS NONE
        AND ($request({ sort: ["reset_password_token_ASC"] }, NONE)).path[1] IS NONE;
};

-- test: webservice_record_list : page suivante, dernière page, liste vide, réponse d'erreur
-- en tant que: runner
{
    LET $call = |$status: int, $page: any, $body: any| fn::connect_op_prestashop_v0_webservice_record_list_response({ response: { status: $status, headers: {}, body: $body }, input: { resource: "order_slip", limit: 2 }, page: $page, config: {}, language: "fr" });
    RETURN ($call(200, NONE, { order_slips: [{ id: 1 }, { id: 2 }] })).data == { output: { records: [{ id: 1 }, { id: 2 }] }, next: { offset: 2 } }
        AND ($call(200, { offset: 2 }, { order_slips: [{ id: 3 }] })).data == { output: { records: [{ id: 3 }] } }
        AND ($call(200, { offset: 4 }, [])).data == { output: { records: [] } }
        AND ($call(200, NONE, { errors: [{ code: 2 }] })).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(200, NONE, { order_slips: [], errors: [] })).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(200, NONE, "<prestashop/>")).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(200, NONE, ["orders"])).error.code = "CONNECT_RESPONSE_INVALID";
};

-- test: erreurs : permission absente rendue en 401, clé refusée, débit, indisponibilité
-- en tant que: runner
{
    LET $err = |$status: int, $headers: object, $body: any| fn::connect_op_prestashop_v0_error({ response: { status: $status, headers: $headers, body: $body }, language: "fr" }).error;
    RETURN ($err(401, {}, { errors: [{ code: 26, message: "x" }] })).code = "CONNECT_REMOTE_REJECTED"
        AND ($err(401, {}, { errors: [{ code: 26, message: "x" }] })).details == { status: 401, provider_code: "26" }
        AND ($err(401, {}, { errors: [{ code: 18 }] })).code = "CONNECT_REMOTE_AUTH_FAILED" AND ($err(401, {}, "")).code = "CONNECT_REMOTE_AUTH_FAILED"
        AND ($err(429, { "retry-after": "5" }, {})).details == { status: 429, retry_after: "5" } AND ($err(429, {}, {})).code = "CONNECT_REMOTE_RATE_LIMITED"
        AND ($err(503, {}, { errors: [{ code: 22 }] })).code = "CONNECT_REMOTE_UNAVAILABLE"
        AND ($err(400, {}, {})).code = "CONNECT_REMOTE_REJECTED";
};
