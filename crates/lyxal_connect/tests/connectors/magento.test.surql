-- lyxal-test: assertions
-- Connecteur magento (lot P1) : opérations générées (services/*.json) et liste d'une ressource,
-- jouées sous l'identité sans droits des fonctions de connecteurs : réponse « faux » refusée, fin de
-- liste par le total, champs à secret refusés, données de carte jamais rendues.
-- connecteurs: magento
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : en-tête, adresse saisie, moyen, champs retirés, mot de passe jamais demandé
-- en tant que: runner
{
    LET $pkg = fn::test_connector_magento();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    LET $customer = { email: "contact@exemple.test", firstname: "Prénom", lastname: "Nom", website_id: 1 };
    RETURN $pkg.header.id = "magento" AND $pkg.header.destination = "user_chosen" AND $pkg.header.base_url IS NONE
        AND $pkg.header.auth == [{ kind: "bearer", apply: "bearer" }] AND $pkg.header.test.operation = "store_view_list"
        AND array::all(["order_get", "record_list"], |$id| ($op($id)).output.redact CONTAINSALL ["cc_number_enc", "protect_code", "additional_information", "vault_payment_token", "gift_cards", "giftcard_created_codes"])
        AND ($op("customer_get")).output.redact CONTAINS "confirmation"
        AND fn::connect_input_check({ customer: $customer }, ($op("customer_create")).input).valid
        AND !fn::connect_input_check({ customer: $customer, password: "x" }, ($op("customer_create")).input).valid
        AND !fn::connect_input_check({ customer: object::extend($customer, { password: "x" }) }, ($op("customer_create")).input).valid
        AND !fn::connect_input_check({ resource: "modules" }, ($op("record_list")).input).valid
        AND !fn::connect_input_check({ resource: "orders", filters: [{ field: "a]=1&x[", value: "1" }] }, ($op("record_list")).input).valid;
};

-- test: order_cancel et order_invoice : requêtes, réponse « faux » refusée, identifiant rendu
-- en tant que: runner
{
    LET $op = |$id: string| array::find(fn::test_connector_magento().operations, |$o| $o.id = $id);
    LET $read = |$id: string, $status: int, $body: any| fn::connect_declared_response($op($id), { response: { status: $status, headers: {}, body: $body }, input: {}, language: "fr" });
    RETURN (fn::connect_declared_request($op("order_cancel"), { input: { id: 7 }, config: {}, account: {}, language: "fr" })).path == ["V1", "orders", "7", "cancel"]
        AND ($read("order_cancel", 200, true)).data.output = true
        AND ($read("order_cancel", 200, false)).error.code = "CONNECT_REMOTE_REJECTED"
        AND ($read("order_invoice", 200, 12)).data.output = 12
        AND ($read("order_invoice", 400, { message: "personne@exemple.test" })).error.details == { status: 400 }
        AND ($read("order_get", 401, { message: "x" })).error.code = "CONNECT_REMOTE_AUTH_FAILED";
};

-- test: record_list : requête, filtres joints, départ donné, champs à secret refusés
-- en tant que: runner
{
    LET $request = |$input: object, $page: any| fn::connect_op_magento_v0_record_list_request({ input: object::extend({ resource: "orders", page_size: 50, direction: "ASC" }, $input), config: {}, page: $page, language: "fr" });
    LET $sent = |$input: object| ($request($input, NONE)).path[1] IS NOT NONE;
    LET $two = $request({ resource: "customers", filters: [{ field: "email", condition: "like", value: "%@exemple.test" }, { field: "group_id", value: "1" }], page: 4 }, { page: 5 });
    RETURN $two == { method: "GET", path: ["V1", "customers", "search"], auth: "bearer", query: {
            "searchCriteria[filter_groups][0][filters][0][field]": "email", "searchCriteria[filter_groups][0][filters][0][value]": "%@exemple.test", "searchCriteria[filter_groups][0][filters][0][condition_type]": "like",
            "searchCriteria[filter_groups][1][filters][0][field]": "group_id", "searchCriteria[filter_groups][1][filters][0][value]": "1", "searchCriteria[filter_groups][1][filters][0][condition_type]": "eq",
            "searchCriteria[sortOrders][0][field]": "entity_id", "searchCriteria[sortOrders][0][direction]": "ASC", "searchCriteria[pageSize]": "50", "searchCriteria[currentPage]": "5" } }
        AND ($request({ page: 4 }, NONE)).query["searchCriteria[currentPage]"] = "4"
        AND ($request({ fields: ["entity_id", "status"] }, NONE)).query.fields = "items[entity_id,status],total_count"
        AND ($request({ resource: "sources" }, NONE)).path == ["V1", "inventory", "sources"]
        AND ($sent({ filters: [{ field: "status", value: "processing" }] }))
        AND array::all(["password_hash", "rp_token", "protect_code", "cc_number_enc", "confirmation", "gift_cards"], |$name| !($sent({ filters: [{ field: $name, condition: "like", value: "a%" }] })) AND !($sent({ fields: [$name] })));
};

-- test: record_list : page suivante, total atteint, liste vide, page après la dernière, erreurs
-- en tant que: runner
{
    LET $call = |$status: int, $input: object, $page: any, $body: any| fn::connect_op_magento_v0_record_list_response({ response: { status: $status, headers: {}, body: $body }, input: object::extend({ resource: "orders", page_size: 2 }, $input), page: $page, config: {}, language: "fr" });
    LET $two = [{ entity_id: 1 }, { entity_id: 2 }];
    RETURN ($call(200, {}, NONE, { items: $two, total_count: 5 })).data == { output: { records: $two, total: 5 }, next: { page: 2 } }
        AND ($call(200, { page: 2 }, NONE, { items: $two, total_count: 5 })).data.next == { page: 3 }
        AND ($call(200, {}, { page: 2 }, { items: $two, total_count: 4 })).data == { output: { records: $two, total: 4 } }
        AND ($call(200, { page: 9 }, NONE, { items: $two, total_count: 4 })).data == { output: { records: [], total: 4 } }
        AND ($call(200, {}, NONE, { items: NULL, total_count: 0 })).data == { output: { records: [], total: 0 } }
        AND ($call(200, {}, NONE, { items: [], total_count: 5 })).data.next IS NONE
        AND ($call(200, {}, NONE, { message: "x" })).error.code = "CONNECT_RESPONSE_INVALID" AND ($call(200, {}, NONE, "<html>")).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(400, {}, NONE, {})).error.code = "CONNECT_REMOTE_REJECTED" AND ($call(401, {}, NONE, {})).error.code = "CONNECT_REMOTE_AUTH_FAILED"
        AND ($call(429, {}, NONE, {})).error.code = "CONNECT_REMOTE_RATE_LIMITED" AND ($call(503, {}, NONE, {})).error.code = "CONNECT_REMOTE_UNAVAILABLE";
};
