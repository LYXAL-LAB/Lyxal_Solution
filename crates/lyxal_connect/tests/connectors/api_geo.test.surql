-- lyxal-test: assertions
-- Connecteur api_geo (lot C2, administration ouverte) : connecteur entièrement déclaré (aucune
-- fonction propre) ; découpage administratif (communes, EPCI, départements, régions), listes envoyées « a,b » dans un seul paramètre.
-- connecteurs: api_geo
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : en-tête sans identifiant, essai, opérations déclarées
-- en tant que: runner
{
    LET $pkg = fn::test_connector_api_geo();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    RETURN $pkg.header.id = "api_geo" AND $pkg.header.base_url = "https://geo.api.gouv.fr"
        AND $pkg.header.auth.kind == ["none"] AND $pkg.header.auth[0].apply = "none"
        AND $pkg.header.test.operation = "region_list" AND $pkg.header.whoami IS NONE
        AND array::len($pkg.operations) = 13
        AND array::all($pkg.operations, |$o| $o.effect = "read")
        AND ($op("region_list")).input.fields IS NOT NONE;
};

-- test: opérations déclarées : commune par code, listes à virgules, refus
-- en tant que: runner
{
    LET $op = |$id: string| array::find(fn::test_connector_api_geo().operations, |$o| $o.id = $id);
    LET $get = fn::connect_declared_request($op("commune_get"), { input: { code: "75056", fields: "nom,population" }, config: {}, account: {}, language: "fr" });
    LET $list = fn::connect_declared_request($op("commune_list"), { input: { code_postal: "75001" }, config: {}, account: {}, language: "fr" });
    LET $absent = fn::connect_declared_response($op("commune_get"), { response: { status: 404, headers: {}, body: { code: 404, message: "Commune non trouvée" } }, input: {}, language: "fr" });
    LET $throttled = fn::connect_declared_response($op("commune_get"), { response: { status: 429, headers: {}, body: {} }, input: {}, language: "fr" });
    RETURN $get.method = "GET" AND $get.path == ["communes", "75056"] AND $get.query.fields = "nom,population"
        AND $list.path == ["communes"] AND $list.query.codePostal = "75001"
        AND $absent.error.code = "CONNECT_REMOTE_REJECTED" AND $throttled.error.code = "CONNECT_REMOTE_RATE_LIMITED";
};
