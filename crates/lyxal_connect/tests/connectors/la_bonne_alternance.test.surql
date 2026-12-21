-- lyxal-test: assertions
-- Connecteur la_bonne_alternance (lot C3, comptes gratuits) : connecteur entièrement déclaré (aucune fonction
-- propre) ; API Apprentissage (La bonne alternance), clé d'API en Bearer.
-- connecteurs: la_bonne_alternance
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : en-tête sans identifiant, essai, opérations déclarées
-- en tant que: runner
{
    LET $pkg = fn::test_connector_la_bonne_alternance();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    RETURN $pkg.header.id = "la_bonne_alternance" AND $pkg.header.base_url = "https://api.apprentissage.beta.gouv.fr/api"
        AND $pkg.header.auth.kind == ["bearer"] AND $pkg.header.auth[0].apply = "bearer"
        AND $pkg.header.test.operation = "healthcheck_get" AND $pkg.header.whoami IS NONE
        AND array::len($pkg.operations) = 18
        AND ($op("formation_search")).pagination.style = "page_number" AND ($op("formation_search")).pagination.start = 0
        AND ($op("job_search")).effect = "read" AND ($op("job_offer_create")).effect = "write";
};

-- test: opérations déclarées : recherche de formations, page suivante comptée depuis 0, refus
-- en tant que: runner
{
    LET $op = |$id: string| array::find(fn::test_connector_la_bonne_alternance().operations, |$o| $o.id = $id);
    LET $search = $op("formation_search");
    LET $request = fn::connect_declared_request($search, { input: { page_size: 2 }, config: {}, account: {}, language: "fr" });
    LET $page = fn::connect_declared_response($search, { response: { status: 200, headers: {}, body: { data: [{ identifiant: { cle_ministere_educatif: "a" } }, { identifiant: { cle_ministere_educatif: "b" } }], pagination: { page_count: 3, page_index: 0, page_size: 2 } } }, input: { page_size: 2 }, language: "fr" });
    LET $refused = fn::connect_declared_response($search, { response: { status: 403, headers: {}, body: { message: "Forbidden" } }, input: {}, language: "fr" });
    RETURN $request.method = "GET" AND $request.query.page_size = "2"
        AND $page.ok AND $page.data.next.page_index = 1
        AND !$refused.ok AND $refused.error.code = "CONNECT_REMOTE_REJECTED";
};
