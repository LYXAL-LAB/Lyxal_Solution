-- lyxal-test: assertions
-- Connecteur opendatasoft (lot P1) : tout portail Opendatasoft à l'adresse saisie ; connecteur
-- entièrement déclaré (aucune fonction propre), API Explore v2.1 en lecture (exports exclus).
-- connecteurs: opendatasoft
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : adresse saisie, moyens, essai, opérations déclarées
-- en tant que: runner
{
    LET $pkg = fn::test_connector_opendatasoft();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    RETURN $pkg.header.id = "opendatasoft" AND $pkg.header.version = "0.1.0"
        -- Portail à l'adresse choisie par la personne : ni adresse ni hôte dans le paquet
        AND $pkg.header.destination = "user_chosen" AND !$pkg.header.base_url AND !$pkg.header.hosts
        AND $pkg.header.auth == [{ kind: "none", apply: "none" }, { kind: "bearer", apply: "bearer", token_template: "Apikey {token}" }]
        AND $pkg.header.test.operation = "dataset_list" AND !$pkg.header.whoami
        AND array::len($pkg.operations) = 7
        AND array::all($pkg.operations, |$o| $o.effect = "read" AND array::slice($o.http.path, 0, 3) == ["api", "explore", "v2.1"])
        AND ($op("record_list")).pagination.style = "offset_limit" AND ($op("record_list")).pagination.max_rank = 10000;
};

-- test: opérations déclarées : page demandée, départ de l'appelant, page suivante, page vide, refus
-- en tant que: runner
{
    LET $op = |$id: string| array::find(fn::test_connector_opendatasoft().operations, |$o| $o.id = $id);
    LET $list = $op("record_list");
    LET $given = { dataset_id: "jeu-essai", where: "annee = 2025", limit: 2, offset: 4 };
    LET $read = |$status: int, $body: any| fn::connect_declared_response($list, { response: { status: $status, headers: {}, body: $body }, input: $given, language: "fr" });
    LET $request = fn::connect_declared_request($list, { input: $given, config: {}, account: {}, language: "fr" });
    LET $next = fn::connect_declared_request($list, { input: $given, config: {}, account: {}, page: { offset: 6 }, language: "fr" });
    LET $page = $read(200, { total_count: 45, results: [{ id: 1 }, { id: 2 }] });
    RETURN $request.method = "GET" AND $request.path == ["api", "explore", "v2.1", "catalog", "datasets", "jeu-essai", "records"]
        AND $request.query.where = "annee = 2025" AND $request.query.limit = "2" AND $request.query.offset = "4"
        AND $next.query.offset = "6" AND $next.query.where = "annee = 2025"
        AND $page.ok AND array::len($page.data.output.records) = 2 AND $page.data.next == { offset: 6 }
        AND !($read(200, { total_count: 5, results: [{ id: 1 }] })).data.next
        AND !($read(200, { total_count: 4, results: [] })).data.next
        AND !fn::connect_input_check({ dataset_id: "jeu-essai", limit: 1000 }, $list.input).valid
        AND ($read(404, { error_code: "NotFoundResource", message: "jeu-essai" })).error.details == { status: 404, provider_code: "NotFoundResource" }
        AND ($read(401, { error: "API key is not valid" })).error.code = "CONNECT_REMOTE_AUTH_FAILED"
        AND ($read(429, { error_code: "TooManyRequests" })).error.code = "CONNECT_REMOTE_RATE_LIMITED";
};
