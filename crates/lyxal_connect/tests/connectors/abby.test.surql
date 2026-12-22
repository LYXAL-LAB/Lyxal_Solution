-- lyxal-test: assertions
-- Connecteur abby (lot C4, facturation électronique) : connecteur entièrement déclaré (aucune
-- fonction propre) ; API publique d'Abby, clé d'API en Bearer, enveloppe paginée
-- { docs, hasNextPage, nextPage }, erreurs lues sur le champ type.
-- connecteurs: abby
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : en-tête, moyen, essai sans « qui suis-je », opérations déclarées
-- en tant que: runner
{
    LET $pkg = fn::test_connector_abby();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    RETURN $pkg.header.id = "abby" AND $pkg.header.base_url = "https://api.abby.fr"
        AND $pkg.header.hosts == { exact: ["api.abby.fr"], suffixes: [] }
        AND $pkg.header.auth.kind == ["bearer"]
        AND $pkg.header.test.operation = "company_me_get" AND $pkg.header.whoami IS NONE
        AND array::len($pkg.operations) = 147
        AND $pkg.operations.id CONTAINSALL ["company_me_get", "billing_list", "billing_get", "billing_finalize", "billing_download", "invoice_create", "estimate_create", "asset_create", "contact_list", "received_invoice_list", "purchase_register_item_create"]
        AND $pkg.operations.id CONTAINSNONE ["webhook_create", "billing_theme_file_upload"]
        AND array::all($pkg.operations, |$o| $o.http.base_url IS NONE)
        AND ($op("billing_list")).pagination == { style: "cursor_param", param: "page", next: "/nextPage", has_more: "/hasNextPage" }
        AND ($op("invoice_create")).effect = "write" AND ($op("billing_list")).effect = "read";
};

-- test: opérations déclarées : liste paginée par nextPage tant que hasNextPage, valeurs par défaut des contacts, erreurs
-- en tant que: runner
{
    LET $op = |$id: string| array::find(fn::test_connector_abby().operations, |$o| $o.id = $id);
    LET $list = $op("billing_list");
    LET $entries = { page: 1, limit: 20, test: false };
    LET $request = fn::connect_declared_request($list, { input: $entries, config: {}, account: {}, language: "fr" });
    LET $second = fn::connect_declared_request($list, { input: $entries, config: {}, account: {}, page: { page: "2" }, language: "fr" });
    LET $more = fn::connect_declared_response($list, { response: { status: 200, headers: {}, body: { docs: [{ id: "doc-1" }], page: 1, hasNextPage: true, nextPage: 2 } }, input: $entries, language: "fr" });
    LET $last = fn::connect_declared_response($list, { response: { status: 200, headers: {}, body: { docs: [{ id: "doc-2" }], page: 2, hasNextPage: false, nextPage: 2 } }, input: $entries, page: { page: "2" }, language: "fr" });
    LET $contacts = fn::validation_object_execute({}, ($op("contact_list")).input, 20);
    LET $absent = fn::connect_declared_response($op("billing_get"), { response: { status: 404, headers: {}, body: { statusCode: 404, type: "rsc_error", message: "introuvable" } }, input: {}, language: "fr" });
    LET $plan = fn::connect_declared_response($op("billing_get"), { response: { status: 402, headers: {}, body: { statusCode: 402, type: "rsc_error", message: "payment_required" } }, input: {}, language: "fr" });
    RETURN $request.method = "GET" AND $request.path == ["v2", "billings"] AND $request.query == { page: "1", limit: "20", test: "false" }
        AND $second.query.page = "2"
        AND fn::connect_input_check($entries, $list.input).valid
        AND !fn::connect_input_check({ page: 1, limit: 20 }, $list.input).valid
        AND $more.ok AND $more.data.output == { billings: [{ id: "doc-1" }] } AND $more.data.next == { page: "2" }
        AND $last.ok AND $last.data.next IS NONE
        AND $contacts.valid AND $contacts.value.page = 1 AND $contacts.value.limit = 50
        AND !$absent.ok AND $absent.error.code = "CONNECT_REMOTE_REJECTED" AND $absent.error.details.provider_code = "rsc_error"
        AND !$plan.ok;
};
