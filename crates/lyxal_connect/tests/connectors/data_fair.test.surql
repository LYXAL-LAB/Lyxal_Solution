-- lyxal-test: assertions
-- Connecteur data_fair (lot P1) : toute instance Data Fair à l'adresse saisie ; connecteur
-- entièrement déclaré (aucune fonction propre), catalogue, lignes et agrégations en lecture.
-- connecteurs: data_fair
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : adresse saisie, moyens, essai, opérations déclarées
-- en tant que: runner
{
    LET $pkg = fn::test_connector_data_fair();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    RETURN $pkg.header.id = "data_fair" AND $pkg.header.version = "0.1.0"
        AND $pkg.header.destination = "user_chosen" AND !$pkg.header.base_url AND !$pkg.header.hosts
        AND $pkg.header.auth == [{ kind: "none", apply: "none" }, { kind: "api_key_header", apply: "api_key_header", header: "x-apikey" }]
        AND $pkg.header.test.operation = "catalog_dataset_list" AND !$pkg.header.whoami
        AND array::len($pkg.operations) = 17
        AND array::all($pkg.operations, |$o| $o.effect = "read" AND array::slice($o.http.path, 0, 3) == ["data-fair", "api", "v1"])
        AND ($op("line_list")).pagination.style = "next_url" AND ($op("dataset_list")).pagination.max_rank = 10000;
};

-- test: opérations déclarées : lignes d'un jeu, page suivante par adresse complète, fin, refus en texte
-- en tant que: runner
{
    LET $op = |$id: string| array::find(fn::test_connector_data_fair().operations, |$o| $o.id = $id);
    LET $lines = $op("line_list");
    LET $read = |$status: int, $body: any| fn::connect_declared_response($lines, { response: { status: $status, headers: {}, body: $body }, input: {}, language: "fr" });
    LET $request = fn::connect_declared_request($lines, { input: { id: "jeu-essai", q: "Lyon", select: "ville,code", size: 20 }, config: {}, account: {}, language: "fr" });
    LET $suite = "https://portail.example/data-fair/api/v1/datasets/jeu-essai/lines?size=20&after=20";
    RETURN $request.method = "GET" AND $request.path == ["data-fair", "api", "v1", "datasets", "jeu-essai", "lines"]
        AND $request.query.q = "Lyon" AND $request.query.size = "20" AND $request.query.select = "ville,code"
        AND ($read(200, { total: 45, next: $suite, results: [{ _id: "a" }] })).data.next == { url: $suite }
        AND !($read(200, { total: 1, results: [{ _id: "a" }] })).data.next
        AND ($read(401, "Cette clé d'API est inconnue.")).error.code = "CONNECT_REMOTE_AUTH_FAILED"
        AND ($read(429, "Too Many Requests")).error.code = "CONNECT_REMOTE_RATE_LIMITED";
};
