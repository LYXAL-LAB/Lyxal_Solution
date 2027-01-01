-- lyxal-test: assertions
-- Connecteur sage_accounting (lot P4, comptabilité et facturation) : opérations déclarées,
-- « qui suis-je » et interrogation des documents en fonctions propres.
-- connecteurs: sage_accounting
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : en-tête, moyen, portées, déclencheur, entreprise de l'appel, clé d'idempotence
-- en tant que: runner
{
    LET $pkg = fn::test_connector_sage_accounting();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    LET $business = array::filter($pkg.operations, |$o| $o.http.headers["x-business"] = "input.x_business");
    RETURN $pkg.header.id = "sage_accounting" AND $pkg.header.base_url = "https://api.accounting.sage.com/v3.1"
        AND $pkg.header.auth.kind == ["oauth2_code"] AND $pkg.header.auth[0].pkce = "S256"
        AND $pkg.header.auth[0].default_scopes == ["full_access"] AND $pkg.header.auth[0].offered_scopes == ["readonly"]
        AND $pkg.header.auth[0].authorize_params == { filter: "apiv3.1" }
        AND $pkg.header.triggers.id == ["documents_polled"] AND $pkg.header.triggers[0].operation = "document_changes"
        AND array::len($pkg.operations) = 286 AND array::len($business) = 279
        AND ($op("attachment_file_get")).output.format = "binary" AND ($op("attachment_file_get")).http.headers.accept = "application/octet-stream"
        AND ($op("sales_invoice_create")).input.fields.sales_invoice.pipeline[1].options.schema.fields.idempotency_id IS NOT NONE;
};

-- test: sales_invoice_list : page et taille par défaut, suite tant que le total n'est pas atteint, erreur au pointeur /0/$dataCode
-- en tant que: runner
{
    LET $op = array::find(fn::test_connector_sage_accounting().operations, |$o| $o.id = "sales_invoice_list");
    LET $checked = fn::connect_input_check({ x_business: "f99d7e3bdd4ae1b27610e262261e1a53", items_per_page: 2 }, $op.input);
    LET $sent = fn::connect_declared_request($op, { input: $checked.value, config: {}, account: {}, language: "fr" });
    LET $read = |$page: any, $total: int| fn::connect_declared_response($op, { response: { status: 200, headers: {}, body: { "$total": $total, "$page": 1, "$next": NULL, "$items": [{ id: "f1" }, { id: "f2" }] } }, input: $checked.value, page: $page, language: "fr" });
    LET $refused = fn::connect_declared_response($op, { response: { status: 422, headers: {}, body: [{ "$severity": "error", "$dataCode": "ValidationError", "$message": "texte" }] }, input: $checked.value, language: "fr" });
    RETURN $checked.valid AND !(fn::connect_input_check({ items_per_page: 201 }, $op.input)).valid
        AND $sent.path == ["sales_invoices"] AND <int> $sent.query.items_per_page = 2 AND $sent.headers["x-business"] = "f99d7e3bdd4ae1b27610e262261e1a53"
        AND array::len(($read(NONE, 5)).data.output.items) = 2 AND <int> ($read(NONE, 5)).data.next.page = 2
        AND ($read(NONE, 2)).data.next IS NONE AND ($read({ page: 2 }, 4)).data.next IS NONE
        AND $refused.error.code = "CONNECT_REMOTE_REJECTED" AND $refused.error.details.provider_code = "ValidationError";
};

-- test: user_whoami : identifiant et nom affiché, jamais l'adresse électronique ; réponse sans identifiant refusée
-- en tant que: runner
{
    LET $call = |$status: int, $body: any| fn::connect_op_sage_accounting_v0_user_whoami_response({ response: { status: $status, headers: {}, body: $body }, input: {}, language: "fr" });
    RETURN ($call(200, { id: "u1", displayed_as: "Camille Exemple", email: "client@exemple.test" })).data.output == { account_id: "u1", account_label: "Camille Exemple" }
        AND ($call(200, { id: "u1" })).data.output == { account_id: "u1", account_label: "u1" }
        AND ($call(200, {})).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(401, [{ "$dataCode": "AccessTokenExpired" }])).error.details == { status: 401, provider_code: "AccessTokenExpired" };
};

-- test: document_changes : premier passage, depuis le curseur, page suivante relue depuis la dernière date rendue, dernière page, réponse sans date refusée
-- en tant que: runner
{
    LET $input_first = { resource: "sales_invoices" };
    LET $input_next = { resource: "sales_invoices", cursor: "2026-12-01T08:00:00Z", x_business: "f99d7e3bdd4ae1b27610e262261e1a53" };
    LET $ask = |$given: object, $page: any| fn::connect_op_sage_accounting_v0_document_changes_request({ input: $given, page: $page, config: {}, account: {}, language: "fr" });
    LET $call = |$given: object, $page: any, $total: int, $rows: any| fn::connect_op_sage_accounting_v0_document_changes_response({ response: { status: 200, headers: {}, body: { "$total": $total, "$items": $rows } }, input: $given, page: $page, language: "fr" });
    LET $row = { id: "f1", displayed_as: "SI-1", updated_at: "2026-12-01T10:00:00Z", date: "2026-11-30" };
    RETURN $ask($input_first, NONE) == { method: "GET", path: ["sales_invoices"], query: { attributes: "updated_at,date", sort: "updated_at:desc", items_per_page: "1" }, headers: {}, auth: "default" }
        AND ($ask($input_next, { page: 3 })).query == { attributes: "updated_at,date", updated_or_created_since: "2026-12-01T08:00:00Z", sort: "updated_at:asc", items_per_page: "100", page: "3" }
        AND ($ask($input_next, NONE)).headers == { "x-business": "f99d7e3bdd4ae1b27610e262261e1a53" }
        AND ($call($input_first, NONE, 40, [$row])).data == { output: { items: [{ key: "f1|2026-12-01T10:00:00Z", at: "2026-12-01T10:00:00Z", type: "sales_invoices", data: { id: "f1", resource: "sales_invoices", updated_at: "2026-12-01T10:00:00Z", date: "2026-11-30" } }], cursor: "2026-12-01T10:00:00Z" } }
        AND ($call($input_next, NONE, 101, [$row])).data.next == { top: "2026-12-01T10:00:00Z", since: "2026-12-01T10:00:00Z", page: 1 }
        AND ($call($input_next, { top: "2026-12-01T10:00:00Z", since: "2026-12-01T10:00:00Z", page: 1 }, 101, [$row])).data.next == { top: "2026-12-01T10:00:00Z", since: "2026-12-01T10:00:00Z", page: 2 }
        AND ($ask($input_next, { top: "2026-12-01T10:00:00Z", since: "2026-12-01T10:00:00Z", page: 1 })).query.updated_or_created_since = "2026-12-01T10:00:00Z"
        AND ($call($input_next, NONE, 101, [$row])).data.output.cursor IS NONE
        -- Ordre demandé non suivi : numéro de page, jamais un saut à la plus grande date
        AND ($call($input_next, NONE, 101, [$row, object::extend($row, { id: "f2", updated_at: "2026-12-01T09:00:00Z" })])).data.next == { top: "2026-12-01T10:00:00Z", since: "2026-12-01T08:00:00Z", page: 2, unordered: true }
        -- Ordre demandé une fois ignoré : une page rangée par hasard ne fait pas repartir la lecture d'une date plus récente
        AND ($call($input_next, { top: "2026-12-01T12:00:00Z", since: "2026-12-01T08:00:00Z", page: 2, unordered: true }, 400, [$row])).data.next == { top: "2026-12-01T12:00:00Z", since: "2026-12-01T08:00:00Z", page: 3, unordered: true }
        AND ($call($input_next, { page: 2, top: "2026-12-01T11:00:00Z" }, 101, [$row])).data.output.cursor = "2026-12-01T11:00:00Z"
        AND ($call($input_next, { page: 2 }, 101, [$row])).data.next IS NONE
        AND ($call($input_next, NONE, 0, [])).data == { output: { items: [], cursor: "2026-12-01T08:00:00Z" } }
        AND ($call($input_next, NONE, 1, [{ id: "f1" }])).error.code = "CONNECT_RESPONSE_INVALID";
};

-- test: error : débit avec Retry-After, indisponibilité, refus sans code
-- en tant que: runner
{
    LET $of = |$status: int, $headers: object, $body: any| fn::connect_op_sage_accounting_v0_error({ response: { status: $status, headers: $headers, body: $body }, language: "fr" });
    RETURN ($of(429, { "retry-after": "30" }, NONE)).error.details == { status: 429, retry_after: "30" }
        AND ($of(503, {}, NONE)).error.code = "CONNECT_REMOTE_UNAVAILABLE"
        AND ($of(403, {}, [])).error == ($of(403, {}, {})).error AND ($of(403, {}, [])).error.code = "CONNECT_REMOTE_REJECTED";
};

-- test: document_changes : une date impossible (mois 13) ou entourée d'espaces est une réponse refusée, jamais une erreur de la base
-- en tant que: runner
{
    LET $read = |$date: string| fn::connect_op_sage_accounting_v0_document_changes_response({
        response: { status: 200, headers: {}, body: { "$total": 1, "$page": 1, "$next": NULL, "$back": NULL, "$itemsPerPage": 100, "$items": [{ id: "44a60404cfec4b189f1052be8141d2c8", displayed_as: "SI-1", "$path": "/sales_invoices/44a60404cfec4b189f1052be8141d2c8", updated_at: $date, date: "2026-12-01" }] } },
        input: { resource: "sales_invoices", cursor: "2026-12-01T08:00:00Z", x_business: "f99d7e3bdd4ae1b27610e262261e1a53" }, page: {}, language: "fr"
    });
    RETURN ($read("2026-12-01T10:15:30Z")).ok
        AND ($read("2026-13-01T10:15:30Z")).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($read(" 2026-12-01T10:15:30Z")).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($read("2026-12-01T10:15:30Z ")).error.code = "CONNECT_RESPONSE_INVALID";
};
