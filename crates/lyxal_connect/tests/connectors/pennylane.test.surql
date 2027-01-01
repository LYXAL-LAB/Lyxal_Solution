-- lyxal-test: assertions
-- Connecteur pennylane : fonctions propres jouées sous l'identité sans droits des fonctions de
-- connecteurs (« qui suis-je » de l'entreprise, déclencheur par interrogation des journaux de
-- changements, erreurs de Pennylane) ; en-tête (moyens OAuth 2.0 et jeton, abonnement de
-- webhook) ; opérations déclarées : portées alternatives, erreur au pointeur /code, curseur.
-- connecteurs: pennylane
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : en-tête, moyens, essai et « qui suis-je », déclencheurs, opérations déclarées
-- en tant que: runner
{
    LET $pkg = fn::test_connector_pennylane();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    RETURN $pkg.header.id = "pennylane" AND $pkg.header.base_url = "https://app.pennylane.com/api/external/v2"
        AND $pkg.header.auth.kind == ["oauth2_code", "bearer"]
        AND $pkg.header.auth[0].offered_scopes CONTAINS "customer_invoices:readonly"
        AND $pkg.header.test.operation = "me_whoami" AND $pkg.header.whoami.operation = "me_whoami"
        AND $pkg.header.triggers.id == ["events", "changes"]
        AND $pkg.header.triggers[0].subscription = "pennylane_webhook_subscription" AND $pkg.header.triggers[1].operation = "changelog_changes"
        AND $pkg.operations.id CONTAINSALL ["me_whoami", "changelog_changes", "customer_invoice_list", "customer_invoice_create"]
        AND ($op("customer_invoice_list")).scopes IS NONE AND ($op("customer_invoice_create")).scopes == ["customer_invoices:all"]
        AND ($op("webhook_subscription_update")).scopes == ["companies:webhook_subscriptions:all"]
        -- Rend son secret : créé par Rust (pennylane_webhook_subscription), lot F4
        AND $op("webhook_subscription_create") IS NONE
        AND ($op("customer_invoice_list")).pagination == { style: "cursor_param", param: "cursor", next: "/next_cursor", has_more: "/has_more" }
        AND ($op("customer_invoice_list")).errors == { style: "json_pointer", code: "/code" };
};

-- test: opérations déclarées : en-tête X-Company-Id, erreur au pointeur /code, page suivante par curseur
-- en tant que: runner
{
    LET $list = array::find(fn::test_connector_pennylane().operations, |$o| $o.id = "supplier_list");
    LET $request = fn::connect_declared_request($list, { input: { x_company_id: "12345", limit: 10 }, config: {}, account: {}, language: "fr" });
    LET $refused = fn::connect_declared_response($list, { response: { status: 400, headers: {}, body: { message: "limit", code: "MoreThanMaximum" } }, input: {}, language: "fr" });
    LET $more = fn::connect_declared_response($list, { response: { status: 200, headers: {}, body: { items: [{ id: 1 }], has_more: true, next_cursor: "c2" } }, input: {}, language: "fr" });
    LET $last = fn::connect_declared_response($list, { response: { status: 200, headers: {}, body: { items: [{ id: 2 }], has_more: false, next_cursor: NULL } }, input: {}, language: "fr" });
    RETURN $request.path == ["suppliers"] AND $request.headers["x-company-id"] = "12345" AND $request.query.limit = "10"
        AND $refused.error.code = "CONNECT_REMOTE_REJECTED" AND $refused.error.details.provider_code = "MoreThanMaximum"
        AND $more.data.next == { cursor: "c2" } AND $last.data.next IS NONE;
};

-- test: me_whoami : requête, compte (nom commercial, sinon raison sociale, sinon identifiant), erreurs
-- en tant que: runner
{
    LET $call = |$status: int, $headers: object, $body: any| fn::connect_op_pennylane_v0_me_whoami_response({ response: { status: $status, headers: $headers, body: $body }, input: {}, language: "fr" });
    RETURN fn::connect_op_pennylane_v0_me_whoami_request({ input: {}, config: {}, account: {}, language: "fr" })
            == { method: "GET", path: ["me"], auth: "default" }
        AND ($call(200, {}, { user: { id: 1, email: "personne@exemple.test" }, company: { id: 42, name: "Atelier SAS", trade_name: "Atelier" } })).data
            == { output: { account_id: "42", account_label: "Atelier" } }
        AND ($call(200, {}, { company: { id: 42, name: "Atelier SAS", trade_name: NULL } })).data.output.account_label = "Atelier SAS"
        AND ($call(200, {}, { company: { id: 42, name: "" } })).data.output.account_label = "42"
        AND ($call(200, {}, { company: { id: "42" } })).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(200, {}, {})).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(401, {}, { error: "Unauthorized", status: 401 })).error.details == { status: 401 }
        AND ($call(429, { "retry-after": "4" }, {})).error.details == { status: 429, retry_after: "4" }
        AND ($call(503, {}, "")).error.code = "CONNECT_REMOTE_UNAVAILABLE"
        AND ($call(403, {}, { message: "Forbidden" })).error.code = "CONNECT_REMOTE_REJECTED";
};

-- test: changelog_changes : requêtes (premier passage, depuis le curseur, page), éléments, page suivante, dernière page, curseur hors rétention
-- en tant que: runner
{
    LET $call = |$input: object, $page_arg: any, $status: int, $body: any| fn::connect_op_pennylane_v0_changelog_changes_response({ response: { status: $status, headers: {}, body: $body }, input: $input, page: $page_arg, language: "fr" });
    LET $row = { id: 7, operation: "update", processed_at: "2026-12-01T10:00:00.500000Z", updated_at: "2026-12-01T09:59:59Z" };
    LET $first = fn::connect_op_pennylane_v0_changelog_changes_request({ input: { resource: "customers" }, config: {}, account: {}, language: "fr" });
    LET $more = $call({ resource: "customers", cursor: "2026-12-01T08:00:00Z" }, NONE, 200, { items: [$row], has_more: true, next_cursor: "c2" });
    LET $last = $call({ resource: "customers", cursor: "2026-12-01T08:00:00Z" }, { cursor: "c2", top: "2026-12-01T09:30:00Z" }, 200, { items: [$row], has_more: false, next_cursor: NULL });
    LET $old = time::format(time::now() - 40d, "%Y-%m-%dT%H:%M:%SZ");
    RETURN $first.path == ["changelogs", "customers"] AND $first.query.limit = "1000" AND <datetime> $first.query.start_date < time::now() AND $first.headers == {}
        AND fn::connect_op_pennylane_v0_changelog_changes_request({ input: { resource: "products", company_id: "12", cursor: "2026-12-01T08:00:00Z" }, config: {}, account: {}, language: "fr" })
            == { method: "GET", path: ["changelogs", "products"], query: { start_date: "2026-12-01T08:00:00Z", limit: "1000" }, headers: { "x-company-id": "12" }, auth: "default" }
        AND (fn::connect_op_pennylane_v0_changelog_changes_request({ input: { resource: "products", cursor: "2026-12-01T08:00:00Z" }, config: {}, account: {}, page: { cursor: "c2" }, language: "fr" })).query
            == { cursor: "c2", limit: "1000" }
        AND ($call({ resource: "customers" }, NONE, 200, { items: [$row], has_more: false, next_cursor: NULL })).data.output == { items: $more.data.output.items, cursor: "2026-12-01T10:00:00Z" }
        AND ($call({ resource: "customers" }, NONE, 200, { items: [$row], has_more: true, next_cursor: "c2" })).data == { output: { items: $more.data.output.items }, next: { cursor: "c2", top: "2026-12-01T10:00:00Z" } }
        AND ($call({ resource: "customers", cursor: "2026-12-01T08:00:00Z" }, NONE, 200, { items: [], has_more: false })).data == { output: { items: [], cursor: "2026-12-01T08:00:00Z" } }
        AND $more.data.next == { cursor: "c2", top: "2026-12-01T10:00:00Z" } AND $more.data.output.cursor IS NONE
        AND $more.data.output.items[0] == { key: "7|update|2026-12-01T10:00:00.500000Z", at: "2026-12-01T10:00:00.500000Z", type: "customers.update",
            data: { resource: "customers", id: 7, operation: "update", processed_at: "2026-12-01T10:00:00.500000Z", updated_at: "2026-12-01T09:59:59Z" } }
        AND fn::connect_op_pennylane_v0_compact({ a: 1, b: NONE, c: NULL }) == { a: 1 }
        AND $last.data.output.cursor = "2026-12-01T10:00:00Z" AND $last.data.next IS NONE
        AND ($call({ resource: "customers", cursor: $old }, NONE, 422, { message: "start_date" })).error.code = "CONNECT_POLL_CURSOR_INVALID"
        AND ($call({ resource: "customers", cursor: "2026-12-01T08:00:00Z" }, NONE, 400, { message: "start_date and cursor" })).error.code = "CONNECT_REMOTE_REJECTED"
        AND ($call({ resource: "customers", cursor: "2026-12-01T08:00:00Z" }, NONE, 200, { items: [{ id: "7" }] })).error.code = "CONNECT_RESPONSE_INVALID";
};

-- test: error : débit avec Retry-After, jeton refusé, indisponibilité, autre refus avec code
-- en tant que: runner
{
    LET $e = |$status: int, $headers: object, $body: any| fn::connect_op_pennylane_v0_error({ response: { status: $status, headers: $headers, body: $body }, language: "fr" }).error;
    RETURN ($e(429, { "retry-after": "5" }, {})).details == { status: 429, retry_after: "5" }
        AND ($e(429, {}, {})).code = "CONNECT_REMOTE_RATE_LIMITED"
        AND ($e(401, {}, { error: "Unauthorized", status: 401 })).code = "CONNECT_REMOTE_AUTH_FAILED"
        AND ($e(500, {}, {})).code = "CONNECT_REMOTE_UNAVAILABLE"
        AND ($e(400, {}, { message: "x", code: "NotEnumInclude" })).details == { status: 400, provider_code: "NotEnumInclude" }
        AND ($e(400, {}, { code: string::repeat("x", 65) })).details == { status: 400 };
};

-- test: changelog_changes : une date impossible (mois 13) ou entourée d'espaces est une réponse refusée, jamais une erreur de la base
-- en tant que: runner
{
    LET $read = |$date: string| fn::connect_op_pennylane_v0_changelog_changes_response({
        response: { status: 200, headers: {}, body: { items: [{ id: 4321, operation: "insert", processed_at: $date, updated_at: "2026-12-01T10:15:29.000000Z", created_at: "2026-12-01T10:15:29.000000Z" }, { id: 4321, operation: "update", processed_at: $date, updated_at: "2026-12-01T11:01:59.000000Z", created_at: "2026-12-01T10:15:29.000000Z" }], has_more: false, next_cursor: NULL } },
        input: { resource: "customer_invoices", company_id: "12345", cursor: "2026-12-01T10:15:30Z" }, page: {}, language: "fr"
    });
    RETURN ($read("2026-12-01T10:15:30.589480Z")).ok
        AND ($read("2026-13-01T10:15:30.589480Z")).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($read(" 2026-12-01T10:15:30.589480Z")).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($read("2026-12-01T10:15:30.589480Z ")).error.code = "CONNECT_RESPONSE_INVALID";
};
