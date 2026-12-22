-- lyxal-test: assertions
-- Connecteur evoliz (lot CM1, facturation) : connecteur entièrement déclaré (aucune fonction
-- propre) ; API d'Evoliz, jeton de session rendu par un appel de connexion (clé publique et clé
-- secrète), listes paginées par l'adresse complète links.next, erreurs { error, message }.
-- connecteurs: evoliz
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : en-tête, moyen session, débit, essai, opérations déclarées et exclues
-- en tant que: runner
{
    LET $pkg = fn::test_connector_evoliz();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    LET $means = $pkg.header.auth[0];
    RETURN $pkg.header.id = "evoliz" AND $pkg.header.base_url = "https://www.evoliz.io/api/v1"
        AND $pkg.header.hosts == { exact: ["www.evoliz.io"], suffixes: [] }
        AND $pkg.header.auth.kind == ["session"] AND $means.apply = "bearer" AND $means.parts == ["public_key", "secret_key"]
        AND $means.login.url = "https://www.evoliz.io/api/login"
        AND $means.login.body == { json: { public_key: "secret.public_key", secret_key: "secret.secret_key" } }
        AND $means.login.token = "/access_token" AND $means.login.expires_at = "/expires_at" AND $means.login.ttl_seconds = 1200
        AND $means.logout == { method: "DELETE", url: "https://www.evoliz.io/api/v1/token" }
        AND $pkg.header.rate_limit == { per_second: 1, burst: 20 }
        AND $pkg.header.test.operation = "company_list" AND $pkg.header.whoami IS NONE
        AND array::len($pkg.operations) = 226
        AND $pkg.operations.id CONTAINSALL ["client_list", "invoice_create", "invoice_save", "invoice_payment_create", "credit_transmit", "quote_send", "journal_fec_get", "bank_item_list", "accounting_file_get"]
        AND !($pkg.operations.id CONTAINSANY ["user_api_keys", "myunisoft_connect", "token_delete", "api_login_create", "pdf_logo_create"])
        AND array::all($pkg.operations, |$o| $o.http.base_url IS NONE AND $o.errors == { style: "json_pointer", code: "/error" })
        AND ($op("client_list")).pagination == { style: "next_url", next: "/links/next" }
        AND ($op("client_get")).pagination IS NONE
        AND ($op("invoice_payment_create")).effect = "write" AND ($op("client_list")).effect = "read";
};

-- test: opérations déclarées : liste des clients et page suivante par adresse, création d'un paiement, erreurs
-- en tant que: runner
{
    LET $op = |$id: string| array::find(fn::test_connector_evoliz().operations, |$o| $o.id = $id);
    LET $list = $op("client_list");
    LET $entries = { companyid: 12, per_page: 2, type: "pro" };
    LET $request = fn::connect_declared_request($list, { input: $entries, config: {}, account: {}, language: "fr" });
    LET $following = "https://www.evoliz.io/api/v1/companies/12/clients?page=2";
    LET $more = fn::connect_declared_response($list, { response: { status: 200, headers: {}, body: { data: [{ clientid: 1 }, { clientid: 2 }], links: { first: "https://www.evoliz.io/api/v1/companies/12/clients?page=1", last: $following, prev: NULL, next: $following }, meta: { current_page: 1 } } }, input: $entries, language: "fr" });
    LET $second = fn::connect_declared_request($list, { input: $entries, config: {}, account: {}, page: $more.data.next, language: "fr" });
    LET $last = fn::connect_declared_response($list, { response: { status: 200, headers: {}, body: { data: [{ clientid: 3 }], links: { first: $following, last: $following, prev: $following, next: NULL }, meta: { current_page: 2 } } }, input: $entries, page: $more.data.next, language: "fr" });
    LET $refused = fn::connect_declared_response($list, { response: { status: 403, headers: {}, body: { error: "Forbidden", message: "This action is unauthorized." } }, input: $entries, language: "fr" });
    LET $limited = fn::connect_declared_response($list, { response: { status: 429, headers: {}, body: { error: "Too Many Requests", message: "Only 100 requests per minute are allowed." } }, input: $entries, language: "fr" });
    LET $expired = fn::connect_declared_response($list, { response: { status: 401, headers: {}, body: { error: "Unauthorized", message: "Unauthenticated." } }, input: $entries, language: "fr" });
    RETURN $request.method = "GET" AND $request.path == ["companies", "12", "clients"] AND $request.query == { per_page: "2", type: "pro" }
        AND fn::connect_input_check($entries, $list.input).valid
        AND !fn::connect_input_check({ per_page: 2 }, $list.input).valid
        AND !fn::connect_input_check({ companyid: 12, per_page: 101 }, $list.input).valid
        AND $more.ok AND $more.data.output == { clients: [{ clientid: 1 }, { clientid: 2 }] } AND $more.data.next == { url: $following }
        AND $second.url = $following
        AND $last.ok AND $last.data.next IS NONE
        AND !$refused.ok AND $refused.error.code = "CONNECT_REMOTE_REJECTED"
        AND $limited.error.code = "CONNECT_REMOTE_RATE_LIMITED"
        AND $expired.error.code = "CONNECT_REMOTE_AUTH_FAILED";
};
