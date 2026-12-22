-- lyxal-test: assertions
-- Connecteur taleez (lot C5, social et paie) : connecteur entièrement déclaré (aucune fonction
-- propre) ; API de Taleez sous /0, clé secrète dans l'en-tête X-taleez-api-secret, listes
-- { hasMore, list } par pages comptées depuis 0.
-- connecteurs: taleez
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : en-tête, moyen, essai sans « qui suis-je », opérations déclarées
-- en tant que: runner
{
    LET $pkg = fn::test_connector_taleez();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    RETURN $pkg.header.id = "taleez" AND $pkg.header.base_url = "https://api.taleez.com/0"
        AND $pkg.header.hosts == { exact: ["api.taleez.com"], suffixes: [] }
        AND $pkg.header.auth.kind == ["api_key_header"] AND $pkg.header.auth[0].header = "x-taleez-api-secret"
        AND $pkg.header.test.operation = "job_list" AND $pkg.header.whoami IS NONE
        AND array::len($pkg.operations) = 38
        AND $pkg.operations.id CONTAINSALL ["job_list", "job_get", "job_create", "job_application_create", "candidate_list", "candidate_create", "candidate_update", "candidate_pool_add", "pool_candidate_list", "recruiter_list", "spontaneous_application_create"]
        AND array::all($pkg.operations, |$o| $o.http.base_url IS NONE)
        AND ($op("job_list")).pagination == { style: "page_number", param: "page", size: "input.page_size", start: 0, has_more: "/hasMore" }
        AND ($op("candidate_create")).effect = "write" AND ($op("candidate_list")).effect = "read";
};

-- test: opérations déclarées : liste des candidats, page suivante tant que hasMore, création, erreurs
-- en tant que: runner
{
    LET $op = |$id: string| array::find(fn::test_connector_taleez().operations, |$o| $o.id = $id);
    LET $list = $op("candidate_list");
    LET $entries = { page_size: 2, with_props: true };
    LET $request = fn::connect_declared_request($list, { input: $entries, config: {}, account: {}, language: "fr" });
    LET $more = fn::connect_declared_response($list, { response: { status: 200, headers: {}, body: { hasMore: true, listSize: 2, list: [{ id: 1 }, { id: 2 }] } }, input: $entries, language: "fr" });
    LET $last = fn::connect_declared_response($list, { response: { status: 200, headers: {}, body: { hasMore: false, listSize: 1, list: [{ id: 3 }] } }, input: $entries, page: $more.data.next, language: "fr" });
    LET $second = fn::connect_declared_request($list, { input: $entries, config: {}, account: {}, page: $more.data.next, language: "fr" });
    LET $create = fn::connect_declared_request($op("candidate_create"), { input: { first_name: "Jeanne", last_name: "Dupont", mail: "jeanne.dupont@exemple.test", phone: "0600000000" }, config: {}, account: {}, language: "fr" });
    LET $refused = fn::connect_declared_response($op("candidate_get"), { response: { status: 400, headers: {}, body: "Bad request" }, input: {}, language: "fr" });
    LET $limited = fn::connect_declared_response($op("candidate_get"), { response: { status: 429, headers: {}, body: {} }, input: {}, language: "fr" });
    RETURN $request.method = "GET" AND $request.path == ["candidates"] AND $request.query.pageSize = "2" AND $request.query.withProps = "true"
        AND fn::connect_input_check($entries, $list.input).valid
        AND !fn::connect_input_check({ inconnu: 1 }, $list.input).valid
        AND $more.ok AND $more.data.output == { candidates: [{ id: 1 }, { id: 2 }] } AND $more.data.next IS NOT NONE
        AND $second.query.page = "1"
        AND $last.ok AND $last.data.next IS NONE
        AND $create.method = "POST" AND $create.path == ["candidates"] AND $create.body.json.firstName = "Jeanne" AND $create.body.json.phone = "0600000000"
        AND !$refused.ok AND $refused.error.code = "CONNECT_REMOTE_REJECTED"
        AND $limited.error.code = "CONNECT_REMOTE_RATE_LIMITED";
};
