-- lyxal-test: assertions
-- Connecteur alma (lot CM1, paiement en plusieurs fois) : connecteur entièrement déclaré (aucune
-- fonction propre) ; clé d'API envoyée sous le préfixe déclaré « Alma-Auth », listes
-- { data, has_more } paginées par starting_after, vérifications d'éligibilité en lecture.
-- connecteurs: alma
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : en-tête, gabarit de l'en-tête du jeton, essai, opérations déclarées et exclue
-- en tant que: runner
{
    LET $pkg = fn::test_connector_alma();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    RETURN $pkg.header.id = "alma" AND $pkg.header.base_url = "https://{environment.api}"
        -- Production par défaut ; environnement de test : hôtes écrits dans le paquet
        AND $pkg.header.address_labels.environment == { source: "config", default: "production", hosts: { production: { api: "api.getalma.eu" }, sandbox: { api: "api.sandbox.getalma.eu" } } }
        AND $pkg.header.hosts == { exact: ["api.getalma.eu", "api.sandbox.getalma.eu"], suffixes: [] }
        AND $pkg.header.auth == [{ kind: "bearer", apply: "bearer", token_template: "Alma-Auth {token}" }]
        AND $pkg.header.test.operation = "payment_list" AND $pkg.header.whoami IS NONE
        AND array::len($pkg.operations) = 16
        AND $pkg.operations.id CONTAINSALL ["payment_create", "payment_get", "payment_refund_create", "payment_cancel", "payment_capture_create", "payment_eligibility_check", "balance_transaction_list", "order_shipment_send"]
        AND !($pkg.operations.id CONTAINSANY ["order_status", "order_status_send"])
        AND ($op("payment_list")).pagination == { style: "cursor_param", param: "starting_after", next: "/data/-1/id", has_more: "/has_more" }
        AND ($op("payment_eligibility_check")).effect = "read" AND ($op("payment_eligibility_check_v1")).effect = "read"
        AND ($op("payment_refund_create")).effect = "write"
        AND ($op("payment_eligibility_check")).http.path == ["v2", "payments", "eligibility"]
        AND ($op("payment_eligibility_check_v1")).http.path == ["v1", "payments", "eligibility"];
};

-- test: opérations déclarées : liste des paiements par curseur, remboursement, erreurs
-- en tant que: runner
{
    LET $op = |$id: string| array::find(fn::test_connector_alma().operations, |$o| $o.id = $id);
    LET $list = $op("payment_list");
    LET $entries = { limit: 2, state: "paid" };
    LET $request = fn::connect_declared_request($list, { input: $entries, config: {}, account: {}, language: "fr" });
    LET $more = fn::connect_declared_response($list, { response: { status: 200, headers: {}, body: { data: [{ id: "payment_b" }, { id: "payment_a" }], has_more: true } }, input: $entries, language: "fr" });
    LET $second = fn::connect_declared_request($list, { input: $entries, config: {}, account: {}, page: $more.data.next, language: "fr" });
    LET $last = fn::connect_declared_response($list, { response: { status: 200, headers: {}, body: { data: [], has_more: false } }, input: $entries, page: $more.data.next, language: "fr" });
    LET $refund = $op("payment_refund_create");
    LET $refunded = fn::connect_declared_request($refund, { input: { payment_id: "payment_a", amount: 1500, merchant_reference: "commande-1" }, config: {}, account: {}, language: "fr" });
    LET $refused = fn::connect_declared_response($refund, { response: { status: 400, headers: {}, body: { error_code: "validation_error", errors: [] } }, input: {}, language: "fr" });
    LET $denied = fn::connect_declared_response($refund, { response: { status: 401, headers: {}, body: { message: "Unauthorized access" } }, input: {}, language: "fr" });
    RETURN $request.method = "GET" AND $request.path == ["v1", "payments"] AND $request.query == { limit: "2", state: "paid" }
        AND fn::connect_input_check($entries, $list.input).valid
        AND !fn::connect_input_check({ limit: 101 }, ($op("balance_transaction_list")).input).valid
        AND $more.ok AND $more.data.output == { payments: [{ id: "payment_b" }, { id: "payment_a" }] } AND $more.data.next == { starting_after: "payment_a" }
        AND $second.query.starting_after = "payment_a"
        AND $last.ok AND $last.data.next IS NONE
        AND $refunded.method = "POST" AND $refunded.path == ["v1", "payments", "payment_a", "refunds"]
        AND $refunded.body.json == { amount: 1500, merchant_reference: "commande-1" }
        AND !fn::connect_input_check({ amount: 1500 }, $refund.input).valid
        AND !$refused.ok AND $refused.error.code = "CONNECT_REMOTE_REJECTED" AND $refused.error.details.provider_code = "validation_error"
        AND $denied.error.code = "CONNECT_REMOTE_AUTH_FAILED";
};
