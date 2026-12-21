-- lyxal-test: assertions
-- Connecteur recherche_entreprises (lot C2, administration ouverte) : connecteur entièrement déclaré (aucune
-- fonction propre) ; recherche d'entreprises et d'établissements (MIT, description recopiée), essai par une recherche fixe écrite à la main.
-- connecteurs: recherche_entreprises
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : en-tête sans identifiant, essai, opérations déclarées
-- en tant que: runner
{
    LET $pkg = fn::test_connector_recherche_entreprises();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    RETURN $pkg.header.id = "recherche_entreprises" AND $pkg.header.base_url = "https://recherche-entreprises.api.gouv.fr"
        AND $pkg.header.auth.kind == ["none"] AND $pkg.header.auth[0].apply = "none"
        AND $pkg.header.test.operation = "service_check" AND $pkg.header.whoami IS NONE
        AND array::len($pkg.operations) = 3
        AND array::all($pkg.operations, |$o| $o.effect = "read")
        AND ($op("service_check")).input.fields IS NOT NONE
        AND ($op("service_check")).http.query == { q: "356000000", minimal: "true", per_page: "1" };
};

-- test: opérations déclarées : essai fixe, recherche, pages, débit
-- en tant que: runner
{
    LET $op = |$id: string| array::find(fn::test_connector_recherche_entreprises().operations, |$o| $o.id = $id);
    LET $search = $op("company_search");
    LET $request = fn::connect_declared_request($search, { input: { q: "la poste", per_page: 5 }, config: {}, account: {}, language: "fr" });
    LET $check = fn::connect_declared_request($op("service_check"), { input: {}, config: {}, account: {}, language: "fr" });
    LET $page = fn::connect_declared_response($search, { response: { status: 200, headers: {}, body: { results: [{ siren: "356000000" }], total_results: 1, page: 1, per_page: 5 } }, input: { per_page: 5 }, language: "fr" });
    LET $throttled = fn::connect_declared_response($search, { response: { status: 429, headers: {}, body: { erreur: "Trop de requêtes" } }, input: {}, language: "fr" });
    RETURN $request.method = "GET" AND $request.path == ["search"] AND $request.query.q = "la poste" AND $request.query.per_page = "5"
        AND $check.path == ["search"] AND $check.query.q = "356000000"
        AND $page.ok AND $page.data.output.search[0].siren = "356000000" AND $page.data.next IS NONE
        AND $throttled.error.code = "CONNECT_REMOTE_RATE_LIMITED";
};
