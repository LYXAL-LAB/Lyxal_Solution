-- lyxal-test: assertions
-- Connecteur inpi_rne (lot CM1, Registre national des entreprises de l'INPI) : paquet écrit à la
-- main, lectures seulement ; jeton de session rendu par un appel de connexion (identifiant et mot
-- de passe) ; fonctions propres des listes à curseur (suite lue dans l'en-tête de réponse
-- pagination-search-after), jouées sous l'identité sans droits des fonctions de connecteurs.
-- connecteurs: inpi_rne
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : en-tête, moyen session, essai, opérations en lecture seule
-- en tant que: runner
{
    LET $pkg = fn::test_connector_inpi_rne();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    LET $means = $pkg.header.auth[0];
    RETURN $pkg.header.id = "inpi_rne" AND $pkg.header.base_url = "https://{environment.api}/api"
        -- Production par défaut ; environnement de test : hôtes écrits dans le paquet
        AND $pkg.header.address_labels.environment == { source: "config", default: "production", hosts: { production: { api: "registre-national-entreprises.inpi.fr" }, sandbox: { api: "registre-national-entreprises-pprod.inpi.fr" } } }
        AND $pkg.header.hosts == { exact: ["registre-national-entreprises-pprod.inpi.fr", "registre-national-entreprises.inpi.fr"], suffixes: [] }
        AND $pkg.header.auth.kind == ["session"] AND $means.apply = "bearer" AND $means.parts == ["username", "password"]
        AND $means.login.url = "https://{environment.api}/api/sso/login"
        AND $means.login.body == { json: { username: "secret.username", password: "secret.password" } }
        AND $means.login.token = "/token" AND $means.login.ttl_seconds = 3600 AND $means.logout IS NONE
        AND $pkg.header.test.operation = "service_check" AND $pkg.header.whoami IS NONE
        AND array::len($pkg.operations) = 14
        AND array::all($pkg.operations, |$o| $o.effect = "read")
        AND array::all($pkg.operations, |$o| $o.http IS NONE OR $o.http.method = "GET")
        AND ($op("company_list")).pagination == { style: "page_number", param: "page", size: "input.page_size" }
        AND ($op("company_diff_list")).functions == { request: true, response: true }
        AND ($op("acte_download")).http.path == ["actes", "input.id", "download"];
};

-- test: opérations déclarées : recherche des entreprises, lecture à une date, entrées refusées
-- en tant que: runner
{
    LET $op = |$id: string| array::find(fn::test_connector_inpi_rne().operations, |$o| $o.id = $id);
    LET $list = $op("company_list");
    LET $entries = { page_size: 2, siren: ["732829320"], zip_codes: ["75001", "2A"], activity_sector: "COMMERCIALE", submit_date_from: "2021-08-01" };
    LET $request = fn::connect_declared_request($list, { input: $entries, config: {}, account: {}, language: "fr" });
    LET $full = fn::connect_declared_response($list, { response: { status: 200, headers: {}, body: [{ siren: "732829320" }, { siren: "552100554" }] }, input: $entries, language: "fr" });
    LET $short = fn::connect_declared_response($list, { response: { status: 200, headers: {}, body: [{ siren: "732829320" }] }, input: $entries, language: "fr" });
    LET $get = fn::connect_declared_request($op("company_get"), { input: { siren: "732829320", date: "2022-12-20" }, config: {}, account: {}, language: "fr" });
    LET $quota = fn::connect_declared_response($op("company_get"), { response: { status: 429, headers: {}, body: {} }, input: {}, language: "fr" });
    RETURN $request.method = "GET" AND $request.path == ["companies"]
        AND $request.query == { pageSize: "2", "siren[]": ["732829320"], "zipCodes[]": ["75001", "2A"], activitySectors: "COMMERCIALE", submitDateFrom: "2021-08-01" }
        AND fn::connect_input_check($entries, $list.input).valid
        AND !fn::connect_input_check({ siren: ["732829321"] }, $list.input).valid
        AND !fn::connect_input_check({ page_size: 101 }, $list.input).valid
        AND !fn::connect_input_check({ activity_sector: "AUTRE" }, $list.input).valid
        AND !fn::connect_input_check({ code_category: "0601" }, $list.input).valid
        AND !fn::connect_input_check({ submit_date_from: "01/08/2021" }, $list.input).valid
        AND $full.ok AND $full.data.output == { companies: [{ siren: "732829320" }, { siren: "552100554" }] } AND $full.data.next == { page: 2 }
        AND $short.ok AND $short.data.next IS NONE
        AND $get.path == ["companies", "732829320"] AND $get.query == { date: "2022-12-20" }
        AND !fn::connect_input_check({}, ($op("company_get")).input).valid
        AND !fn::connect_input_check({ id: "../x" }, ($op("acte_get")).input).valid
        AND fn::connect_input_check({ id: "65af743309a2d3419a06d134" }, ($op("acte_download")).input).valid
        AND $quota.error.code = "CONNECT_REMOTE_RATE_LIMITED";
};

-- test: fonctions propres : listes à curseur (requêtes, suite par l'en-tête, fin de liste, erreurs)
-- en tant que: runner
{
    LET $diff = fn::connect_op_inpi_rne_v0_company_diff_list_request({ input: { page_size: 10, from: "2023-05-31", to: "2023-06-30", siren: ["732829320"], zip_codes: ["75"], company_name: "exemple" }, config: {}, account: {}, language: "fr" });
    LET $next = fn::connect_op_inpi_rne_v0_company_diff_list_request({ input: { page_size: 10 }, config: {}, account: {}, page: { search_after: "111111111" }, language: "fr" });
    LET $page = fn::connect_op_inpi_rne_v0_company_diff_list_response({ response: { status: 200, headers: { "pagination-search-after": "111111111" }, body: [{ siren: "111111111" }] }, input: {}, language: "fr" });
    LET $stuck = fn::connect_op_inpi_rne_v0_company_diff_list_response({ response: { status: 200, headers: { "pagination-search-after": "111111111" }, body: [{ siren: "111111111" }] }, input: {}, page: { search_after: "111111111" }, language: "fr" });
    LET $empty = fn::connect_op_inpi_rne_v0_company_diff_list_response({ response: { status: 200, headers: { "pagination-search-after": "111111111" }, body: [] }, input: {}, language: "fr" });
    LET $end = fn::connect_op_inpi_rne_v0_company_diff_list_response({ response: { status: 200, headers: {}, body: [{ siren: "111111111" }] }, input: {}, language: "fr" });
    LET $object = fn::connect_op_inpi_rne_v0_company_diff_list_response({ response: { status: 200, headers: {}, body: { message: "x" } }, input: {}, language: "fr" });
    LET $actes = fn::connect_op_inpi_rne_v0_acte_list_request({ input: { page_size: 20, date_from: "2023-12-20", date_to: "2023-12-31" }, config: {}, account: {}, language: "fr" });
    LET $bilans = fn::connect_op_inpi_rne_v0_bilan_list_request({ input: { page_size: 20, siren: ["732829320"] }, config: {}, account: {}, page: { search_after: "65af2fc9a2c5e1f9d306d524" }, language: "fr" });
    LET $saisis = fn::connect_op_inpi_rne_v0_bilan_saisi_list_request({ input: { page_size: 20 }, config: {}, account: {}, language: "fr" });
    LET $acte_page = fn::connect_op_inpi_rne_v0_acte_list_response({ response: { status: 200, headers: { "pagination-search-after": "65af743309a2d3419a06d134" }, body: [{ id: "65af743309a2d3419a06d134" }] }, input: {}, language: "fr" });
    LET $bilan_page = fn::connect_op_inpi_rne_v0_bilan_list_response({ response: { status: 200, headers: {}, body: [{ id: "b1" }] }, input: {}, language: "fr" });
    LET $saisi_page = fn::connect_op_inpi_rne_v0_bilan_saisi_list_response({ response: { status: 200, headers: {}, body: [] }, input: {}, language: "fr" });
    LET $generic = fn::connect_op_inpi_rne_v0_cursor_request({ input: { page_size: 5 }, config: {}, account: {}, language: "fr" }, "bilans-saisis", { dateTo: "2024-01-01" });
    LET $keyed = fn::connect_op_inpi_rne_v0_cursor_response({ response: { status: 500, headers: {}, body: {} }, input: {}, language: "fr" }, "actes");
    LET $err = |$status: int, $headers: object| fn::connect_op_inpi_rne_v0_error({ response: { status: $status, headers: $headers, body: {} }, language: "fr" }).error;
    RETURN $diff == { method: "GET", path: ["companies", "diff"], query: { pageSize: "10", from: "2023-05-31", to: "2023-06-30", "siren[]": ["732829320"], "zipCodes[]": ["75"], companyName: "exemple" }, auth: "default" }
        AND $next.query == { pageSize: "10", searchAfter: "111111111" }
        AND $page.ok AND $page.data.output == { companies: [{ siren: "111111111" }] } AND $page.data.next == { search_after: "111111111" }
        AND $stuck.ok AND $stuck.data.next IS NONE
        AND $empty.ok AND $empty.data.output == { companies: [] } AND $empty.data.next IS NONE
        AND $end.ok AND $end.data.next IS NONE
        AND !$object.ok AND $object.error.code = "CONNECT_RESPONSE_INVALID"
        AND $actes.path == ["actes"] AND $actes.query == { pageSize: "20", dateFrom: "2023-12-20", dateTo: "2023-12-31" }
        AND $bilans.path == ["bilans"] AND $bilans.query == { pageSize: "20", "siren[]": ["732829320"], searchAfter: "65af2fc9a2c5e1f9d306d524" }
        AND $saisis.path == ["bilans-saisis"] AND $saisis.query == { pageSize: "20" }
        AND $acte_page.data.output == { actes: [{ id: "65af743309a2d3419a06d134" }] } AND $acte_page.data.next == { search_after: "65af743309a2d3419a06d134" }
        AND $bilan_page.data.output == { bilans: [{ id: "b1" }] } AND $bilan_page.data.next IS NONE
        AND $saisi_page.data.output == { bilans_saisis: [] }
        AND $generic.path == ["bilans-saisis"] AND $generic.query == { pageSize: "5", dateTo: "2024-01-01" }
        AND !$keyed.ok AND $keyed.error.code = "CONNECT_REMOTE_UNAVAILABLE"
        AND ($err(429, { "retry-after": "60" })).code = "CONNECT_REMOTE_RATE_LIMITED" AND ($err(429, { "retry-after": "60" })).details.retry_after = "60"
        AND ($err(401, {})).code = "CONNECT_REMOTE_AUTH_FAILED"
        AND ($err(503, {})).code = "CONNECT_REMOTE_UNAVAILABLE"
        AND ($err(403, {})).code = "CONNECT_REMOTE_REJECTED";
};
