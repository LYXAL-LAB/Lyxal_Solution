-- lyxal-test: assertions
-- Connecteur axonaut (lot C4, facturation électronique) : connecteur entièrement déclaré (aucune
-- fonction propre) ; API v2 d'Axonaut, clé d'API dans l'en-tête userApiKey, page demandée par
-- l'en-tête page, clé de l'utilisateur jamais rendue par l'essai.
-- connecteurs: axonaut
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : en-tête, moyen, essai sans « qui suis-je », opérations déclarées
-- en tant que: runner
{
    LET $pkg = fn::test_connector_axonaut();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    RETURN $pkg.header.id = "axonaut" AND $pkg.header.base_url = "https://axonaut.com"
        AND $pkg.header.hosts == { exact: ["axonaut.com"], suffixes: [] }
        AND $pkg.header.auth.kind == ["api_key_header"] AND $pkg.header.auth[0].header = "userapikey"
        AND $pkg.header.test.operation = "me_get" AND $pkg.header.whoami IS NONE
        AND array::len($pkg.operations) = 136
        AND $pkg.operations.id CONTAINSALL ["me_get", "company_list", "company_create", "invoice_list", "invoice_get", "invoice_create", "invoice_download_get", "quotation_create", "expense_list"]
        AND array::all($pkg.operations, |$o| $o.http.base_url IS NONE AND $o.http.path[0] = "api" AND $o.http.path[1] = "v2")
        AND ($op("me_get")).output == { pointer: "/account", key: "accounts", redact: ["user_api_key"] }
        AND ($op("invoice_create")).effect = "write" AND ($op("invoice_list")).effect = "read";
};

-- test: opérations déclarées : liste et page par l'en-tête page, essai sans la clé de l'utilisateur, facture absente
-- en tant que: runner
{
    LET $op = |$id: string| array::find(fn::test_connector_axonaut().operations, |$o| $o.id = $id);
    LET $list = $op("company_list");
    LET $request = fn::connect_declared_request($list, { input: { search: "atelier", page: 2 }, config: {}, account: {}, language: "fr" });
    LET $me = fn::connect_declared_response($op("me_get"), { response: { status: 200, headers: {}, body: { user_api_key: "cle-jamais-rendue", account: [{ id: 1, name: "Atelier d'essai" }] } }, input: {}, language: "fr" });
    LET $absent = fn::connect_declared_response($op("invoice_get"), { response: { status: 404, headers: {}, body: { error: "Not found" } }, input: {}, language: "fr" });
    LET $limited = fn::connect_declared_response($op("invoice_get"), { response: { status: 429, headers: {}, body: {} }, input: {}, language: "fr" });
    RETURN $request.method = "GET" AND $request.path == ["api", "v2", "companies"] AND $request.query == { search: "atelier" } AND $request.headers.page = "2"
        AND fn::connect_input_check({ search: "atelier", page: 2 }, $list.input).valid
        AND !fn::connect_input_check({ inconnu: 1 }, $list.input).valid
        AND $me.ok AND $me.data.output == { accounts: [{ id: 1, name: "Atelier d'essai" }] }
        AND !$absent.ok AND $absent.error.code = "CONNECT_REMOTE_REJECTED"
        AND $limited.error.code = "CONNECT_REMOTE_RATE_LIMITED";
};

-- test: valeurs admises : champ laissé vide accepté, valeur inconnue refusée
-- en tant que: runner
{
    LET $fields = (array::find(fn::test_connector_axonaut().operations, |$o| $o.id = "contract_forecast_create")).input.fields;
    LET $check = |$value: string| fn::connect_input_check({ advance_type: $value }, { fields: { advance_type: $fields.advance_type }, unknown_keys: "reject" }).valid;
    RETURN $check("") AND !$check("autre");
};
