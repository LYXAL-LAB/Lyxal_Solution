-- lyxal-test: assertions
-- Connecteur judilibre (lot C3, comptes gratuits) : connecteur entièrement déclaré (aucune fonction
-- propre) ; API Judilibre de la Cour de cassation (PISTE), clé d'API dans l'en-tête KeyId, environnement en étiquette d'adresse.
-- connecteurs: judilibre
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : en-tête sans identifiant, essai, opérations déclarées
-- en tant que: runner
{
    LET $pkg = fn::test_connector_judilibre();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    RETURN $pkg.header.id = "judilibre" AND $pkg.header.base_url = "https://{environment}.piste.gouv.fr/cassation/judilibre/v1.0"
        AND $pkg.header.auth.kind == ["api_key_header"] AND $pkg.header.auth[0].apply = "api_key_header"
        AND $pkg.header.test.operation = "healthcheck_get" AND $pkg.header.whoami IS NONE
        AND array::len($pkg.operations) = 7
        AND $pkg.header.auth[0].header = "keyid"
        AND $pkg.header.address_labels.environment.source = "config"
        AND array::all($pkg.operations, |$o| $o.effect = "read");
};

-- test: opérations déclarées : recherche de décisions, page suivante, décision absente
-- en tant que: runner
{
    LET $op = |$id: string| array::find(fn::test_connector_judilibre().operations, |$o| $o.id = $id);
    LET $search = $op("decision_search");
    LET $request = fn::connect_declared_request($search, { input: { query: "bail commercial", page_size: 2 }, config: {}, account: {}, language: "fr" });
    LET $page = fn::connect_declared_response($search, { response: { status: 200, headers: {}, body: { page: 0, page_size: 2, total: 9, results: [{ id: "a" }, { id: "b" }] } }, input: { page_size: 2 }, language: "fr" });
    LET $absent = fn::connect_declared_response($op("decision_get"), { response: { status: 404, headers: {}, body: { message: "Not found" } }, input: {}, language: "fr" });
    RETURN $request.method = "GET" AND $request.path == ["search"] AND $request.query.query = "bail commercial"
        AND $page.ok AND $page.data.output.total = 9 AND $page.data.next.page = 1
        AND !$absent.ok AND $absent.error.code = "CONNECT_REMOTE_REJECTED";
};
