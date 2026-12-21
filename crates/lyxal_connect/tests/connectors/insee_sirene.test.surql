-- lyxal-test: assertions
-- Connecteur insee_sirene : connecteur entièrement déclaré (aucune fonction propre) ; en-tête
-- (clé d'API en en-tête X-INSEE-Api-Key-Integration, essai par l'état du service) ; opérations
-- déclarées : recherches en lecture (GET et POST), unité légale par SIREN.
-- connecteurs: insee_sirene
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : en-tête, moyen, essai, opérations déclarées
-- en tant que: runner
{
    LET $pkg = fn::test_connector_insee_sirene();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    RETURN $pkg.header.id = "insee_sirene" AND $pkg.header.base_url = "https://api.insee.fr/api-sirene/3.11"
        AND $pkg.header.auth.kind == ["api_key_header"] AND $pkg.header.auth[0].header = "x-insee-api-key-integration"
        AND $pkg.header.test.operation = "service_information_get" AND $pkg.header.whoami IS NONE
        AND $pkg.operations.id CONTAINSALL ["legal_unit_get", "legal_unit_search", "legal_unit_search_post", "establishment_get", "establishment_search", "establishment_search_post", "succession_link_search", "service_information_get"]
        AND ($op("legal_unit_search_post")).effect = "read" AND ($op("establishment_search_post")).effect = "read"
        AND ($op("legal_unit_get")).input.fields.siren.pipeline[0].rule = "siren";
};

-- test: opérations déclarées : unité légale par SIREN, refus, débit
-- en tant que: runner
{
    LET $get = array::find(fn::test_connector_insee_sirene().operations, |$o| $o.id = "legal_unit_get");
    LET $request = fn::connect_declared_request($get, { input: { siren: "552100554", champs: "siren,denominationUniteLegale" }, config: {}, account: {}, language: "fr" });
    LET $absent = fn::connect_declared_response($get, { response: { status: 404, headers: {}, body: { header: { statut: 404, message: "Aucun élément trouvé" } } }, input: {}, language: "fr" });
    LET $throttled = fn::connect_declared_response($get, { response: { status: 429, headers: {}, body: {} }, input: {}, language: "fr" });
    RETURN $request.method = "GET" AND $request.path == ["siren", "552100554"] AND $request.query.champs = "siren,denominationUniteLegale"
        AND $absent.error.code IS NOT NONE AND $throttled.error.code = "CONNECT_REMOTE_RATE_LIMITED";
};

-- test: entrées : rang debut compté depuis 0 et nombre 0 admis (bornes de la description, sinon des réglages)
-- en tant que: runner
{
    LET $pkg = fn::test_connector_insee_sirene();
    LET $check = |$id: string, $input: object| fn::connect_input_check($input, (array::find($pkg.operations, |$o| $o.id = $id)).input).valid;
    LET $links = array::find($pkg.operations, |$o| $o.id = "succession_link_search");
    LET $request = fn::connect_declared_request($links, { input: { debut: 0, nombre: 0 }, config: {}, account: {}, language: "fr" });
    RETURN $check("establishment_search", { debut: 0, nombre: 0 }) AND $check("establishment_search", { debut: 10000, nombre: 200000 })
        AND !$check("establishment_search", { debut: -1 }) AND !$check("establishment_search", { debut: 10001 })
        AND !$check("establishment_search", { nombre: 200001 })
        AND $check("succession_link_search", { debut: 0, nombre: 0 }) AND !$check("succession_link_search", { debut: -1 })
        AND $check("legal_unit_search", { debut: 0, nombre: 0 })
        AND $request.query == { debut: "0", nombre: "0" };
};
