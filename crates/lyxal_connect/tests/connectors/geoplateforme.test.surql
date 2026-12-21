-- lyxal-test: assertions
-- Connecteur geoplateforme (lot C2, administration ouverte) : connecteur entièrement déclaré (aucune
-- fonction propre) ; géocodage, autocomplétion et recherche de la Géoplateforme, trois descriptions réunies (chemins préfixés /geocodage, /geocodage/completion, /recherche) ; recherche par POST en lecture.
-- connecteurs: geoplateforme
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : en-tête sans identifiant, essai, opérations déclarées
-- en tant que: runner
{
    LET $pkg = fn::test_connector_geoplateforme();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    RETURN $pkg.header.id = "geoplateforme" AND $pkg.header.base_url = "https://data.geopf.fr"
        AND $pkg.header.auth.kind == ["none"] AND $pkg.header.auth[0].apply = "none"
        AND $pkg.header.test.operation = "geocoding_capabilities_get" AND $pkg.header.whoami IS NONE
        AND array::len($pkg.operations) = 11
        AND array::all($pkg.operations, |$o| $o.effect = "read")
        AND ($op("geocoding_capabilities_get")).input.fields IS NOT NONE
        AND ($op("index_search")).http.method = "POST";
};

-- test: opérations déclarées : géocodage, recherche par POST, débit
-- en tant que: runner
{
    LET $op = |$id: string| array::find(fn::test_connector_geoplateforme().operations, |$o| $o.id = $id);
    LET $search = fn::connect_declared_request($op("address_search"), { input: { q: "8 boulevard du Port", limit: 1 }, config: {}, account: {}, language: "fr" });
    LET $index = fn::connect_declared_request($op("index_search"), { input: { index: "adresse", body: { q: "Lyon" }, size: 10 }, config: {}, account: {}, language: "fr" });
    LET $found = fn::connect_declared_response($op("address_search"), { response: { status: 200, headers: {}, body: { type: "FeatureCollection", features: [{ type: "Feature" }] } }, input: {}, language: "fr" });
    LET $throttled = fn::connect_declared_response($op("address_search"), { response: { status: 429, headers: {}, body: {} }, input: {}, language: "fr" });
    RETURN $search.method = "GET" AND $search.path == ["geocodage", "search"] AND $search.query.q = "8 boulevard du Port" AND $search.query.limit = "1"
        AND $index.method = "POST" AND $index.path == ["recherche", "api", "indexes", "adresse"] AND $index.query.size = "10"
        AND $found.ok AND array::len($found.data.output.search) = 1
        AND $throttled.error.code = "CONNECT_REMOTE_RATE_LIMITED";
};

-- test: coordonnées négatives de l'autocomplétion acceptées (motifs des réglages)
-- en tant que: runner
{
    LET $pkg = fn::test_connector_geoplateforme();
    LET $check = |$input: object| fn::connect_input_check($input, (array::find($pkg.operations, |$o| $o.id = "address_autocomplete")).input).valid;
    RETURN $check({ text: "Brest", lonlat: "-4.48,48.39" }) AND $check({ text: "Pointe", bbox: "-61.9,15.8,-61.0,16.6" })
        AND $check({ text: "Lyon", lonlat: "4.83,45.76" })
        AND !$check({ text: "Brest", lonlat: "-4.48;48.39" }) AND !$check({ text: "Pointe", bbox: "-61.9,15.8,-61.0" });
};
