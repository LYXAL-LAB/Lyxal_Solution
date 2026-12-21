-- lyxal-test: assertions
-- Connecteur insee_metadonnees (lot C3, comptes gratuits) : connecteur entièrement déclaré (aucune fonction
-- propre) ; API Métadonnées de l'Insee (code officiel géographique, nomenclatures, concepts), accès libre sans compte.
-- connecteurs: insee_metadonnees
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : en-tête sans identifiant, essai, opérations déclarées
-- en tant que: runner
{
    LET $pkg = fn::test_connector_insee_metadonnees();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    RETURN $pkg.header.id = "insee_metadonnees" AND $pkg.header.base_url = "https://api.insee.fr/metadonnees/V2"
        AND $pkg.header.auth.kind == ["none"] AND $pkg.header.auth[0].apply = "none"
        AND $pkg.header.test.operation = "region_list" AND $pkg.header.whoami IS NONE
        AND array::len($pkg.operations) = 99
        AND array::all($pkg.operations, |$o| $o.effect = "read");
};

-- test: opérations déclarées : commune par code, code de la Corse accepté, code refusé
-- en tant que: runner
{
    LET $op = |$id: string| array::find(fn::test_connector_insee_metadonnees().operations, |$o| $o.id = $id);
    LET $get = $op("municipality_get");
    LET $request = fn::connect_declared_request($get, { input: { code: "2A004", date: "2025-01-01" }, config: {}, account: {}, language: "fr" });
    LET $bad = fn::connect_input_check({ code: "abc" }, $get.input);
    LET $absent = fn::connect_declared_response($get, { response: { status: 404, headers: {}, body: {} }, input: {}, language: "fr" });
    RETURN $request.method = "GET" AND $request.path == ["geo", "commune", "2A004"] AND $request.query.date = "2025-01-01"
        AND $request.headers.accept = "application/json"
        AND !$bad.valid
        AND !$absent.ok AND $absent.error.code = "CONNECT_REMOTE_REJECTED";
};
