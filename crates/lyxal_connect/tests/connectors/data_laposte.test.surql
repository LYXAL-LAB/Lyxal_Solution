-- lyxal-test: assertions
-- Connecteur data_laposte (lot C2, administration ouverte) : connecteur entièrement déclaré (aucune
-- fonction propre) ; instance publique de Data Fair (catalogue, métadonnées, lignes et agrégations des jeux de données, en lecture).
-- connecteurs: data_laposte
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : en-tête sans identifiant, essai, opérations déclarées
-- en tant que: runner
{
    LET $pkg = fn::test_connector_data_laposte();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    RETURN $pkg.header.id = "data_laposte" AND $pkg.header.base_url = "https://data.laposte.fr/data-fair/api/v1"
        AND $pkg.header.auth.kind == ["none"] AND $pkg.header.auth[0].apply = "none"
        AND $pkg.header.test.operation = "catalog_dataset_list" AND $pkg.header.whoami IS NONE
        AND array::len($pkg.operations) = 17
        AND array::all($pkg.operations, |$o| $o.effect = "read")
        AND ($op("catalog_dataset_list")).input.fields IS NOT NONE
        AND ($op("line_list")).pagination.style = "next_url";
};

-- test: opérations déclarées : lignes d'un jeu, page suivante par adresse complète, débit
-- en tant que: runner
{
    LET $op = |$id: string| array::find(fn::test_connector_data_laposte().operations, |$o| $o.id = $id);
    LET $lines = $op("line_list");
    LET $request = fn::connect_declared_request($lines, { input: { id: "jeu-essai", q: "Lyon", size: 20 }, config: {}, account: {}, language: "fr" });
    LET $page = fn::connect_declared_response($lines, { response: { status: 200, headers: {}, body: { total: 45, next: "https://data.laposte.fr/data-fair/api/v1/datasets/jeu-essai/lines?size=20&after=20", results: [{ _id: "a" }] } }, input: {}, language: "fr" });
    LET $last = fn::connect_declared_response($lines, { response: { status: 200, headers: {}, body: { total: 1, results: [{ _id: "a" }] } }, input: {}, language: "fr" });
    LET $throttled = fn::connect_declared_response($lines, { response: { status: 429, headers: {}, body: "Too Many Requests" }, input: {}, language: "fr" });
    RETURN $request.method = "GET" AND $request.path == ["datasets", "jeu-essai", "lines"] AND $request.query.q = "Lyon" AND $request.query.size = "20"
        AND $page.ok AND $page.data.next.url = "https://data.laposte.fr/data-fair/api/v1/datasets/jeu-essai/lines?size=20&after=20" AND $last.data.next IS NONE
        AND $throttled.error.code = "CONNECT_REMOTE_RATE_LIMITED";
};
