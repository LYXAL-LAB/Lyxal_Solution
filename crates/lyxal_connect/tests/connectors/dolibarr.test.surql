-- lyxal-test: assertions
-- Connecteur dolibarr (lot P1) : opérations générées (services/*.json) et liste d'une ressource,
-- jouées sous l'identité sans droits des fonctions de connecteurs : pages depuis 0, liste vide
-- rendue en 404, champs à secret refusés, lien de paiement jamais rendu.
-- connecteurs: dolibarr
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : en-tête, adresse saisie, clé en en-tête, champs retirés, comptes hors de portée
-- en tant que: runner
{
    LET $pkg = fn::test_connector_dolibarr();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    LET $line = { qty: 2, subprice: 12.5, tva_tx: 20 };
    LET $check = |$input: object| fn::connect_input_check($input, ($op("order_create")).input).valid;
    RETURN $pkg.header.id = "dolibarr" AND $pkg.header.destination = "user_chosen" AND $pkg.header.base_url IS NONE
        AND $pkg.header.auth == [{ kind: "api_key_header", header: "dolapikey", apply: "api_key_header" }]
        AND array::all(["invoice_get", "invoice_validate", "order_get", "record_list"], |$id| ($op($id)).output.redact CONTAINS "online_payment_url")
        AND ($op("ticket_get")).output.redact CONTAINS "track_id"
        AND array::all(["thirdparty_get", "thirdparty_update", "contact_get", "project_get", "ticket_get", "order_get", "record_list"], |$id| ($op($id)).output.redact CONTAINSALL ["pass", "pass_crypted", "pass_indatabase", "pass_indatabase_crypted", "api_key", "token", "webservices_key"])
        AND "users" NOT IN ($op("record_list")).input.fields.resource.pipeline[0].options.allowed
        AND ($check({ socid: 1, date: 1768467600, lines: [$line] }))
        AND !($check({ socid: 1, date: 1768467600, lines: [{ qty: 2, subprice: 12.5 }] }))
        AND !($check({ socid: 1 }));
};

-- test: payment_type_list : première page 0, page suivante, dernière page, page vide, départ donné
-- en tant que: runner
{
    LET $list = array::find(fn::test_connector_dolibarr().operations, |$o| $o.id = "payment_type_list");
    LET $request = fn::connect_declared_request($list, { input: { limit: 2 }, config: {}, account: {}, language: "fr" });
    LET $call = |$input: object, $page: any, $items: array| fn::connect_declared_response($list, { response: { status: 200, headers: {}, body: $items }, input: $input, page: $page, language: "fr" }).data;
    RETURN $request.path == ["api", "index.php", "setup", "dictionary", "payment_types"] AND $request.query == { limit: "2" }
        AND ($call({ limit: 2 }, NONE, [{ id: 1 }, { id: 2 }])).next == { page: 1 }
        AND ($call({ limit: 2, page: 4 }, NONE, [{ id: 1 }, { id: 2 }])).next == { page: 5 }
        AND ($call({ limit: 2 }, { page: 1 }, [{ id: 3 }])).next IS NONE
        AND ($call({ limit: 2 }, { page: 2 }, [])).next IS NONE;
};

-- test: record_list : requête, tri complété, champs et filtres à secret refusés
-- en tant que: runner
{
    LET $request = |$input: object, $page: any| fn::connect_op_dolibarr_v0_record_list_request({ input: object::extend({ resource: "invoices", limit: 50, sort_order: "ASC" }, $input), config: {}, page: $page, language: "fr" });
    LET $full = $request({ filter: "(t.tms:>=:'20260101')", fields: ["id", "ref"], sort_field: "tms", sort_order: "DESC", page: 2 }, { page: 3 });
    LET $sent = |$input: object| ($request($input, NONE)).path[2] IS NOT NONE;
    RETURN $full == { method: "GET", path: ["api", "index.php", "invoices"], auth: "api_key_header", query: { sortfield: "t.tms,t.rowid", sortorder: "DESC", limit: "50", page: "3", pagination_data: "1", sqlfilters: "(t.tms:>=:'20260101')", properties: "id,ref" } }
        AND ($request({ page: 2 }, NONE)).query == { sortfield: "t.rowid", sortorder: "ASC", limit: "50", page: "2", pagination_data: "1" }
        AND ($request({ resource: "agendaevents" }, NONE)).query.sortfield = "t.id"
        AND ($sent({ filter: "(t.nom:like:'%Passage%')" }))
        AND !($sent({ filter: "(t.pass_crypted:like:'a%')" })) AND !($sent({ filter: "(t.nom:=:'a') and (t.track_id:like:'a%')" }))
        AND !($sent({ fields: ["id", "track_id"] })) AND !($sent({ sort_field: "pass" }))
        AND !($sent({ filter: "(t.webservices_key:like:'a%')" })) AND !($sent({ sort_field: "webservices_key" }));
};

-- test: record_list : page pleine, dernière page, listes vides, 404 d'un module éteint
-- en tant que: runner
{
    LET $call = |$status: int, $input: object, $page: any, $body: any| fn::connect_op_dolibarr_v0_record_list_response({ response: { status: $status, headers: {}, body: $body }, input: object::extend({ resource: "invoices", limit: 2 }, $input), page: $page, config: {}, language: "fr" });
    RETURN ($call(200, {}, NONE, [{ id: 1 }, { id: 2 }])).data == { output: { records: [{ id: 1 }, { id: 2 }] }, next: { page: 1 } }
        AND ($call(200, { page: 4 }, NONE, [{ id: 1 }, { id: 2 }])).data.next == { page: 5 }
        AND ($call(200, { page: 4 }, { page: 7 }, [{ id: 1 }, { id: 2 }])).data.next == { page: 8 }
        AND ($call(200, {}, { page: 1 }, [{ id: 3 }])).data == { output: { records: [{ id: 3 }] } }
        AND ($call(200, {}, NONE, [])).data == { output: { records: [] } }
        AND ($call(404, {}, NONE, { error: { code: 404, message: "Not Found: No third parties found" } })).data == { output: { records: [] } }
        AND ($call(404, {}, NONE, { error: { code: 404, message: "Not Found" } })).error.code = "CONNECT_REMOTE_REJECTED"
        AND ($call(404, {}, NONE, "<html>")).error.code = "CONNECT_REMOTE_REJECTED";
};

-- test: record_list : nombre de pages annoncé : une page courte n'est pas la dernière, une page pleine peut l'être
-- en tant que: runner
{
    LET $call = |$page: any, $rows: any, $pages: any| (fn::connect_op_dolibarr_v0_record_list_response({ response: { status: 200, headers: {}, body: { data: $rows, pagination: { total: 5, page: 0, page_count: $pages, limit: 2 } } }, input: { resource: "invoices", limit: 2 }, page: $page, config: {}, language: "fr" })).data;
    RETURN ($call(NONE, [{ id: 1 }], 3)) == { output: { records: [{ id: 1 }] }, next: { page: 1 } }
        AND ($call({ page: 1 }, [], 3)) == { output: { records: [] }, next: { page: 2 } }
        AND ($call({ page: 2 }, [{ id: 5 }, { id: 6 }], 3)) == { output: { records: [{ id: 5 }, { id: 6 }] } };
};

-- test: record_list : erreurs et réponses illisibles
-- en tant que: runner
{
    LET $code = |$status: int, $body: any| fn::connect_op_dolibarr_v0_record_list_response({ response: { status: $status, headers: {}, body: $body }, input: { resource: "invoices", limit: 2 }, config: {}, language: "fr" }).error.code;
    RETURN ($code(200, { error: { code: 403 } })) = "CONNECT_RESPONSE_INVALID" AND ($code(200, "<html>")) = "CONNECT_RESPONSE_INVALID"
        AND ($code(400, {})) = "CONNECT_REMOTE_REJECTED" AND ($code(403, {})) = "CONNECT_REMOTE_REJECTED"
        AND ($code(401, {})) = "CONNECT_REMOTE_AUTH_FAILED" AND ($code(429, {})) = "CONNECT_REMOTE_RATE_LIMITED" AND ($code(503, {})) = "CONNECT_REMOTE_UNAVAILABLE";
};
