-- lyxal-test: assertions
-- Connecteur odoo (lot P1, API JSON-2 d'Odoo 19) : paquet écrit à la main, adresse saisie par la
-- personne, base facultative dans un en-tête ; fonctions propres jouées sous l'identité sans droits
-- des fonctions de connecteurs (requêtes sur les fiches, champs à secret refusés, « qui suis-je »).
-- connecteurs: odoo
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : en-tête, adresse saisie, moyen, essai et « qui suis-je », modèles admis
-- en tant que: runner
{
    LET $pkg = fn::test_connector_odoo();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    LET $list = ($op("record_list")).input;
    LET $model = |$model: string| fn::connect_input_check({ model: $model, fields: ["name"] }, $list).valid;
    RETURN $pkg.header.id = "odoo" AND $pkg.header.destination = "user_chosen" AND $pkg.header.base_url IS NONE
        AND $pkg.header.auth.kind == ["bearer"]
        AND $pkg.header.test.operation = "user_whoami" AND $pkg.header.whoami.operation = "user_whoami"
        AND array::len($pkg.operations) = 15
        AND array::sort(array::filter($pkg.operations, |$o| $o.effect = "write").id) == ["invoice_post", "opportunity_mark_won", "record_create", "record_delete", "record_update", "sale_order_cancel", "sale_order_confirm"]
        AND array::all($pkg.operations, |$o| $o.idempotency_header IS NONE)
        AND ($op("version_get")).http.auth = "none"
        AND $model("res.partner") AND $model("sale.order.line") AND $model("x_chantier.ligne")
        -- Modèles techniques ou qui portent des secrets : hors de portée
        AND !$model("res.users") AND !$model("res.users.apikeys") AND !$model("ir.config_parameter") AND !$model("ir.mail_server")
        AND !$model("payment.provider") AND !$model("res.company") AND !$model("res.partner/../res.users") AND !$model("resXpartner")
        AND !fn::connect_input_check({ model: "res.partner" }, $list).valid
        AND !fn::connect_input_check({ model: "res.partner", fields: ["name"], order: "name; drop" }, $list).valid
        AND !fn::connect_input_check({ model: "res.partner", fields: ["name"], limit: 0 }, $list).valid;
};

-- test: record_list : corps, tri complété par id, contexte, base, page suivante, dernière page
-- en tant que: runner
{
    LET $op = array::find(fn::test_connector_odoo().operations, |$o| $o.id = "record_list");
    LET $asked = { model: "sale.order", fields: ["name"], domain: [["state", "=", "sale"]], order: "date_order desc", limit: 2, company_ids: [1, 2], include_archived: true };
    LET $request = fn::connect_op_odoo_v0_record_list_request({ input: $asked, config: { base_url: "https://erp.example", database: "atelier" }, account: {}, language: "fr" });
    LET $second = fn::connect_op_odoo_v0_record_list_request({ input: { model: "sale.order", fields: ["name"], domain: [], limit: 2 }, config: {}, account: {}, page: { offset: 2 }, language: "fr" });
    LET $call = |$body: any, $page: any| fn::connect_declared_response($op, { response: { status: 200, headers: {}, body: $body }, input: $asked, page: $page, language: "fr" });
    RETURN $request.method = "POST" AND $request.path == ["json", "2", "sale.order", "search_read"]
        AND $request.headers == { "x-odoo-database": "atelier" }
        AND $request.body.json == { domain: [["state", "=", "sale"]], fields: ["name"], order: "date_order desc, id", limit: 2, offset: 0, context: { allowed_company_ids: [1, 2], active_test: false } }
        AND $second.headers == {} AND $second.body.json == { domain: [], fields: ["name"], order: "id", limit: 2, offset: 2 }
        AND ($call([{ id: 1 }, { id: 2 }], NONE)).data == { output: { records: [{ id: 1 }, { id: 2 }] }, next: { offset: 2 } }
        AND ($call([{ id: 1 }, { id: 2 }], { offset: 2 })).data.next == { offset: 4 }
        AND ($call([{ id: 3 }], { offset: 4 })).data == { output: { records: [{ id: 3 }] } }
        AND ($call([], { offset: 4 })).data == { output: { records: [] } };
};

-- test: champs à secret refusés, à lire, à chercher et à écrire ; nom de base mal formé refusé
-- en tant que: runner
{
    LET $config = { base_url: "https://erp.example" };
    LET $list = |$fields: array, $domain: array| fn::connect_op_odoo_v0_record_list_request({ input: { model: "sale.order", fields: $fields, domain: $domain, limit: 10 }, config: $config, language: "fr" }).path[3];
    RETURN fn::connect_op_odoo_v0_allowed(["name", "partner_id.city", "shipping_policy"])
        AND !fn::connect_op_odoo_v0_allowed(["access_token"]) AND !fn::connect_op_odoo_v0_allowed(["employee_id.pin"])
        AND !fn::connect_op_odoo_v0_allowed(["pin"]) AND !fn::connect_op_odoo_v0_allowed(["signup_url"]) AND !fn::connect_op_odoo_v0_allowed(["x_API_Key"])
        AND ($list(["name"], [["name", "=", "access_token"]])) = "search_read"
        AND array::all(["access_token", "name desc,password", "name, pin asc"], |$order| fn::connect_op_odoo_v0_record_list_request({ input: { model: "sale.order", fields: ["name"], domain: [], order: $order, limit: 10 }, config: $config, language: "fr" }).path[3] IS NONE)
        AND ($list(["name"], ["|", ["name", "=", "a"], ["access_token", "=like", "a%"]])) IS NONE
        AND ($list(["name"], [["order_line", "any", [["order_id.access_token", "=like", "a%"]]]])) IS NONE
        AND ($list(["access_token"], [])) IS NONE
        AND fn::connect_op_odoo_v0_record_create_request({ input: { model: "res.partner", records: [{ name: "a" }, { signup_token: "b" }] }, config: $config, language: "fr" }).path[3] IS NONE
        AND fn::connect_op_odoo_v0_record_update_request({ input: { model: "hr.department", ids: [1], values: { access_token: "b" } }, config: $config, language: "fr" }).path[3] IS NONE
        AND fn::connect_op_odoo_v0_record_count_request({ input: { model: "res.partner", domain: [] }, config: { database: "a b\r\nx: y" }, language: "fr" }).headers["x-odoo-database"] IS NONE;
};

-- test: autres requêtes sur les fiches
-- en tant que: runner
{
    LET $p = |$input: object| { input: object::extend({ model: "res.partner" }, $input), config: {}, account: {}, language: "fr" };
    RETURN fn::connect_op_odoo_v0_record_get_request($p({ ids: [1], fields: ["name"] })) == { method: "POST", path: ["json", "2", "res.partner", "read"], headers: {}, body: { json: { ids: [1], fields: ["name"] } }, auth: "default" }
        AND fn::connect_op_odoo_v0_record_count_request($p({ domain: [] })).body.json == { domain: [] }
        AND fn::connect_op_odoo_v0_record_name_search_request($p({ name: "vis", domain: [], limit: 5, lang: "fr_FR" })).body.json == { name: "vis", domain: [], limit: 5, context: { lang: "fr_FR" } }
        AND fn::connect_op_odoo_v0_record_create_request($p({ records: [{ name: "a" }] })).body.json == { vals_list: [{ name: "a" }] }
        AND fn::connect_op_odoo_v0_record_update_request($p({ ids: [1], values: { city: "Lyon" } })).body.json == { ids: [1], vals: { city: "Lyon" } }
        AND fn::connect_op_odoo_v0_record_delete_request($p({ ids: [1] })).path[3] = "unlink"
        AND fn::connect_op_odoo_v0_field_list_request($p({})).body.json.attributes CONTAINSALL ["type", "relation"]
        AND fn::connect_op_odoo_v0_compact({ a: 1, b: NONE }) == { a: 1 }
        AND fn::connect_op_odoo_v0_records_request($p({}), "read", { ids: [1] }, ["name"]).path == ["json", "2", "res.partner", "read"];
};

-- test: user_whoami : requête, compte, réponse illisible, erreurs sans message ni trace
-- en tant que: runner
{
    LET $request = fn::connect_op_odoo_v0_user_whoami_request({ input: {}, config: { database: "atelier" }, account: {}, language: "fr" });
    LET $call = |$status: int, $headers: object, $body: any| fn::connect_op_odoo_v0_user_whoami_response({ response: { status: $status, headers: $headers, body: $body }, input: {}, config: {}, language: "fr" });
    LET $err = |$status: int, $headers: object, $body: any| fn::connect_op_odoo_v0_error({ response: { status: $status, headers: $headers, body: $body }, language: "fr" }).error;
    RETURN $request.path == ["json", "2", "res.users", "context_get"] AND $request.body.json == {} AND $request.headers == { "x-odoo-database": "atelier" }
        AND ($call(200, {}, { lang: "fr_FR", tz: "Europe/Paris", uid: 7 })).data == { output: { account_id: "7", account_label: "Odoo #7" } }
        AND ($call(200, {}, {})).error.code = "CONNECT_RESPONSE_INVALID" AND ($call(200, {}, { uid: false })).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(200, {}, "<html>")).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(401, {}, {})).error.code = "CONNECT_REMOTE_AUTH_FAILED"
        AND ($err(403, {}, { name: "odoo.exceptions.AccessError", message: "x", debug: "y" })).details == { status: 403, provider_code: "odoo.exceptions.AccessError" }
        AND ($err(404, {}, "x")).code = "CONNECT_REMOTE_REJECTED"
        AND ($err(429, { "retry-after": "3" }, {})).details == { status: 429, retry_after: "3" } AND ($err(429, {}, {})).code = "CONNECT_REMOTE_RATE_LIMITED"
        AND ($err(502, {}, "")).code = "CONNECT_REMOTE_UNAVAILABLE";
};

-- test: actions déclarées : requête et refus
-- en tant que: runner
{
    LET $op = |$id: string| array::find(fn::test_connector_odoo().operations, |$o| $o.id = $id);
    LET $request = fn::connect_declared_request($op("invoice_post"), { input: { ids: [9] }, config: {}, account: {}, language: "fr" });
    LET $refused = fn::connect_declared_response($op("invoice_post"), { response: { status: 422, headers: {}, body: { name: "odoo.exceptions.UserError" } }, input: {}, language: "fr" });
    RETURN $request.path == ["json", "2", "account.move", "action_post"] AND $request.body.json == { ids: [9] } AND ($request.headers ?? {}) == {}
        AND $refused.error.code = "CONNECT_REMOTE_REJECTED" AND $refused.error.details.provider_code = "odoo.exceptions.UserError"
        AND !fn::connect_input_check({ ids: [] }, ($op("invoice_post")).input).valid;
};

-- test: écriture : lignes d'un document et liens connus admis ; fiche liée d'un modèle interdit refusée
-- en tant que: runner
{
    LET $ok = |$model: string, $values: object| fn::connect_op_odoo_v0_record_create_request({ input: { model: $model, records: [{ name: "a" }, $values] }, config: {}, language: "fr" }).path[3] = "create"
        AND fn::connect_op_odoo_v0_record_update_request({ input: { model: $model, ids: [1], values: $values }, config: {}, language: "fr" }).path[3] = "write";
    LET $refused = |$model: string, $values: object| fn::connect_op_odoo_v0_record_create_request({ input: { model: $model, records: [{ name: "a" }, $values] }, config: {}, language: "fr" }).path[3] IS NONE
        AND fn::connect_op_odoo_v0_record_update_request({ input: { model: $model, ids: [1], values: $values }, config: {}, language: "fr" }).path[3] IS NONE;
    RETURN $ok("sale.order", { order_line: [[0, 0, { product_id: 3, price_unit: 12.5, tax_ids: [[6, 0, [1, 2]]] }], [1, 8, { name: "b" }], [2, 9, 0]], tag_ids: [[4, 5]] })
        AND $ok("account.move", { invoice_line_ids: [[0, 0, { name: "a", quantity: 1 }]] })
        AND $ok("project.task", { user_ids: [[6, 0, [7]]] }) AND $ok("res.partner", { category_id: [[4, 2], [3, 1]], x_metiers: [[6, 0, []]], active: false, comment: NULL })
        -- Personne liée à un contact : ni création, ni modification, ni suppression, ni lien
        AND $refused("res.partner", { user_ids: [[1, 7, { password: "b" }]] }) AND $refused("res.partner", { user_ids: [[0, 0, { login: "b" }]] })
        AND $refused("res.partner", { user_ids: [[2, 7, 0]] }) AND $refused("res.partner", { user_ids: [[4, 7]] })
        AND $refused("project.task", { user_ids: [[1, 7, { login: "b" }]] }) AND $refused("res.partner", { bank_ids: [[5, 0, 0]] })
        -- Par une ligne : champ à secret, ou fiche liée à la ligne
        AND $refused("sale.order", { order_line: [[0, 0, { access_token: "b" }]] })
        AND $refused("sale.order", { order_line: [[1, 8, { order_partner_id: { user_ids: [] } }]] })
        AND $refused("sale.order", { order_line: [[1, 8, { tax_ids: [[1, 1, { name: "b" }]] }]] })
        AND $refused("sale.order", { order_line: [[1, 8, 0]] })
        -- Autres formes : objet, liste nue, commande inconnue, champ ajouté qui écrirait
        AND $refused("res.partner", { parent_id: { name: "b" } }) AND $refused("sale.order", { order_line: [{ name: "b" }] })
        AND $refused("res.partner", { category_id: [1, 2] }) AND $refused("res.partner", { category_id: [["1", 1, {}]] })
        AND $refused("res.partner", { x_equipe: [[1, 7, { name: "b" }]] }) AND $refused("res.partner", { category_id: [[6, 0, [{ a: 1 }]]] })
        AND $refused("sale.order", { order_line: [[1, 8, { order_line: [[0, 0, { name: "b" }]] }]] }) AND $refused("sale.order", { order_line: { name: "b" } })
        AND fn::connect_op_odoo_v0_links_only("res.partner", { category_id: [[4, 2]] }) AND !fn::connect_op_odoo_v0_links_only("sale.order", { order_line: [[2, 9, 0]] })
        AND fn::connect_op_odoo_v0_writable("res.partner", { name: "a" }) AND !fn::connect_op_odoo_v0_writable("res.partner", { user_ids: [[4, 7]] })
        AND fn::connect_op_odoo_v0_write_request({ input: { model: "res.partner" }, config: {} }, "write", { ids: [1] }, [{ user_ids: [[4, 7]] }]).path[3] IS NONE;
};
