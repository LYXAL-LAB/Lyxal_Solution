-- lyxal-test: assertions
-- Connecteur sumup (lot C6, banque et paiement) : service déclaré, « qui suis-je » en fonction
-- propre ; API de SumUp, clé d'API en Bearer ou OAuth 2.0 par code, ventes paginées par jeton,
-- remboursement et paiement sur lecteur.
-- connecteurs: sumup
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : en-tête, moyens, essai et « qui suis-je », opérations déclarées
-- en tant que: runner
{
    LET $pkg = fn::test_connector_sumup();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    RETURN $pkg.header.id = "sumup" AND $pkg.header.base_url = "https://api.sumup.com"
        AND $pkg.header.hosts == { exact: ["api.sumup.com"], suffixes: [] }
        AND $pkg.header.auth.kind == ["bearer", "oauth2_code"]
        AND $pkg.header.auth[1].token_url = "https://api.sumup.com/token" AND $pkg.header.auth[1].pkce = "none"
        AND $pkg.header.auth[1].client_auth = "client_secret_post" AND $pkg.header.auth[1].default_scopes == ["user.profile_readonly"] AND $pkg.header.auth[1].whoami.operation = "merchant_whoami"
        AND $pkg.header.auth[1].offered_scopes CONTAINSALL ["payments", "transactions.history"]
        AND $pkg.header.test.operation = "membership_list" AND $pkg.header.whoami IS NONE
        AND array::len($pkg.operations) = 46
        AND $pkg.operations.id CONTAINSALL ["checkout_create", "checkout_get", "checkout_deactivate", "transaction_get", "transaction_list", "transaction_refund", "payout_list", "receipt_get", "reader_list", "reader_checkout_create", "customer_create", "member_create", "membership_list", "role_list", "merchant_get", "sale_list", "sale_search"]
        AND array::all($pkg.operations, |$o| $o.http.base_url IS NONE)
        AND ($op("sale_list")).pagination == { style: "cursor_param", param: "pagination_token", next: "/pagination_token" }
        AND ($op("transaction_list")).pagination IS NONE
        AND ($op("sale_search")).effect = "read" AND ($op("transaction_refund")).effect = "write";
};

-- test: opérations déclarées : ventes et jeton de pagination, paiement en ligne, remboursement, erreurs
-- en tant que: runner
{
    LET $op = |$id: string| array::find(fn::test_connector_sumup().operations, |$o| $o.id = $id);
    LET $list = $op("sale_list");
    LET $entries = { merchant_code: "MH4H92C7", pagination_limit: 2 };
    LET $request = fn::connect_declared_request($list, { input: $entries, config: {}, account: {}, language: "fr" });
    LET $more = fn::connect_declared_response($list, { response: { status: 200, headers: {}, body: { items: [{ id: "a" }, { id: "b" }], pagination_token: "suite" } }, input: $entries, language: "fr" });
    LET $second = fn::connect_declared_request($list, { input: $entries, config: {}, account: {}, page: $more.data.next, language: "fr" });
    LET $last = fn::connect_declared_response($list, { response: { status: 200, headers: {}, body: { items: [{ id: "c" }] } }, input: $entries, page: $more.data.next, language: "fr" });
    LET $checkout = { checkout_reference: "commande-1", amount: 10.5, currency: "EUR", merchant_code: "MH4H92C7" };
    LET $create = fn::connect_declared_request($op("checkout_create"), { input: $checkout, config: {}, account: {}, language: "fr" });
    LET $refund = fn::connect_declared_request($op("transaction_refund"), { input: { merchant_code: "MH4H92C7", transaction_id: "410fc44a-5956-44e1-b5cc-19c6f8d727a4", amount: 5 }, config: {}, account: {}, language: "fr" });
    LET $refused = fn::connect_declared_response($op("checkout_get"), { response: { status: 404, headers: {}, body: { error_code: "NOT_FOUND", message: "Resource not found" } }, input: {}, language: "fr" });
    LET $limited = fn::connect_declared_response($op("checkout_get"), { response: { status: 429, headers: {}, body: {} }, input: {}, language: "fr" });
    RETURN $request.method = "GET" AND $request.path == ["v1.0", "merchants", "MH4H92C7", "sales"] AND $request.query.pagination_limit = "2"
        AND fn::connect_input_check($entries, $list.input).valid
        AND !fn::connect_input_check({ pagination_limit: 2 }, $list.input).valid
        AND !fn::connect_input_check({ merchant_code: "MH4H92C7", inconnu: 1 }, $list.input).valid
        AND $more.ok AND $more.data.output == { sales: [{ id: "a" }, { id: "b" }] } AND $more.data.next == { pagination_token: "suite" }
        AND $second.query.pagination_token = "suite"
        AND $last.ok AND $last.data.next IS NONE
        AND fn::connect_input_check($checkout, ($op("checkout_create")).input).valid
        AND !fn::connect_input_check({ checkout_reference: "commande-1", amount: 10.5, currency: "EUR" }, ($op("checkout_create")).input).valid
        AND $create.method = "POST" AND $create.path == ["v0.1", "checkouts"] AND $create.body.json.checkout_reference = "commande-1" AND $create.body.json.currency = "EUR"
        AND $refund.method = "POST" AND $refund.path == ["v1.0", "merchants", "MH4H92C7", "payments", "410fc44a-5956-44e1-b5cc-19c6f8d727a4", "refunds"] AND $refund.body.json.amount = 5
        AND !$refused.ok AND $refused.error.code = "CONNECT_REMOTE_REJECTED"
        AND $limited.error.code = "CONNECT_REMOTE_RATE_LIMITED";
};

-- test: merchant_whoami : requête, compte, libellé de repli, réponses et erreurs sans contenu recopié
-- en tant que: runner
{
    LET $call = |$status: int, $headers: object, $body: any| fn::connect_op_sumup_v0_merchant_whoami_response({ response: { status: $status, headers: $headers, body: $body }, input: {}, config: {}, language: "fr" });
    LET $doc = |$id: any, $name: any| { total_count: 1, items: [{ created_at: "2023-01-20T15:16:17Z", resource: { id: $id, name: $name } }] };
    LET $whoami = array::find(fn::test_connector_sumup().operations, |$o| $o.id = "merchant_whoami");
    LET $asked = fn::connect_declared_request($whoami, { input: {}, config: {}, account: {}, language: "fr" });
    RETURN $whoami.effect = "read" AND $whoami.input == { fields: {}, unknown_keys: "reject" } AND $whoami.functions == { response: true }
        AND $asked.path == ["v0.1", "memberships"] AND $asked.query == { kind: "merchant", status: "accepted", limit: "25" }
        AND ($call(200, {}, $doc("MK10CL2A", "Atelier"))).data == { output: { account_id: "MK10CL2A", account_label: "Atelier" } }
        AND ($call(200, {}, $doc("MK10CL2A", NONE))).data.output.account_label = "MK10CL2A"
        AND ($call(200, {}, $doc("MK10CL2A", string::repeat("x", 201)))).data.output.account_label = "MK10CL2A"
        AND ($call(200, {}, $doc(NONE, "Atelier"))).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(200, {}, $doc(string::repeat("c", 129), "Atelier"))).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(200, {}, "")).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(401, {}, {})).error.code = "CONNECT_REMOTE_AUTH_FAILED" AND ($call(401, {}, {})).error.details == { status: 401 }
        AND ($call(403, {}, { message: "personne@exemple.test" })).error.details == { status: 403 }
        AND ($call(429, { "retry-after": "2" }, {})).error.details == { status: 429, retry_after: "2" }
        AND ($call(429, { "retry-after": "une attente trop longue" }, {})).error.details == { status: 429 }
        AND ($call(502, {}, "")).error.code = "CONNECT_REMOTE_UNAVAILABLE"
        -- Plusieurs comptes marchands : le plus ancien accès, quel que soit l'ordre rendu
        AND ($call(200, {}, { total_count: 2, items: [{ created_at: "2026-12-01T09:00:00Z", resource: { id: "A1", name: "Essai" } }, { created_at: "2023-01-20T15:16:17Z", resource: { id: "MK10CL2A", name: "Atelier" } }] })).data.output
            == { account_id: "MK10CL2A", account_label: "Atelier (+1)" }
        AND ($call(200, {}, { total_count: 0, items: [] })).error.code = "CONNECT_RESPONSE_INVALID"
        -- Accès au-delà de la page lue, total ou accès illisible : refus, jamais un choix au hasard
        AND ($call(200, {}, object::extend($doc("MK10CL2A", "Atelier"), { total_count: 26 }))).error.code = "CONNECT_RESPONSE_TOO_LARGE"
        AND ($call(200, {}, object::extend($doc("MK10CL2A", "Atelier"), { total_count: 26 }))).error.details == { status: 200, total: 26 }
        AND ($call(200, {}, object::remove($doc("MK10CL2A", "Atelier"), "total_count"))).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(200, {}, { total_count: 2, items: [{ resource: { id: "A1" } }, { created_at: "2023-01-20T15:16:17Z", resource: { id: "MK10CL2A" } }] })).error.code = "CONNECT_RESPONSE_INVALID";
};

-- test: erreurs : classe et détails lus dans le statut, corps jamais recopié
-- en tant que: runner
{
    LET $err = |$status: int| fn::connect_op_sumup_v0_error({ response: { status: $status, headers: {}, body: { message: "personne@exemple.test" } }, language: "fr" }).error;
    RETURN ($err(429)).code = "CONNECT_REMOTE_RATE_LIMITED" AND ($err(429)).details == { status: 429 }
        AND ($err(401)).code = "CONNECT_REMOTE_AUTH_FAILED"
        AND ($err(503)).code = "CONNECT_REMOTE_UNAVAILABLE"
        AND ($err(422)).code = "CONNECT_REMOTE_REJECTED" AND ($err(422)).details == { status: 422 };
};
