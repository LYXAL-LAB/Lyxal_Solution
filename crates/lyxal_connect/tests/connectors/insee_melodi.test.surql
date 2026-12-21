-- lyxal-test: assertions
-- Connecteur insee_melodi (lot C3, comptes gratuits) : connecteur entièrement déclaré (aucune fonction
-- propre) ; API Melodi de l'Insee, accès libre sans compte.
-- connecteurs: insee_melodi
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : en-tête sans identifiant, essai, opérations déclarées
-- en tant que: runner
{
    LET $pkg = fn::test_connector_insee_melodi();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    RETURN $pkg.header.id = "insee_melodi" AND $pkg.header.base_url = "https://api.insee.fr/melodi"
        AND $pkg.header.auth.kind == ["none"] AND $pkg.header.auth[0].apply = "none"
        AND $pkg.header.test.operation = "frequency_list" AND $pkg.header.whoami IS NONE
        AND array::len($pkg.operations) = 13
        AND array::all($pkg.operations, |$o| $o.effect = "read")
        AND ($op("data_list")).pagination.style = "next_url";
};

-- test: opérations déclarées : données filtrées (GEO, maxResult), page suivante par adresse, refus
-- en tant que: runner
{
    LET $op = |$id: string| array::find(fn::test_connector_insee_melodi().operations, |$o| $o.id = $id);
    LET $data = $op("data_list");
    LET $request = fn::connect_declared_request($data, { input: { id: "DS_POPULATIONS_REFERENCE", geo: "DEP-44", max_result: 100 }, config: {}, account: {}, language: "fr" });
    LET $page = fn::connect_declared_response($data, { response: { status: 200, headers: {}, body: { observations: [{ id: "a" }], paging: { next: "https://api.insee.fr/melodi/data/DS_POPULATIONS_REFERENCE?page=2", isLast: false } } }, input: {}, language: "fr" });
    LET $absent = fn::connect_declared_response($data, { response: { status: 404, headers: {}, body: {} }, input: {}, language: "fr" });
    RETURN $request.method = "GET" AND $request.path == ["data", "DS_POPULATIONS_REFERENCE"]
        AND $request.query.GEO = "DEP-44" AND $request.query.maxResult = "100" AND $request.headers.accept = "application/json"
        AND $page.ok AND $page.data.next.url = "https://api.insee.fr/melodi/data/DS_POPULATIONS_REFERENCE?page=2"
        AND !$absent.ok AND $absent.error.code = "CONNECT_REMOTE_REJECTED";
};
