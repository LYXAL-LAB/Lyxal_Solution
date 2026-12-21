-- lyxal-test: assertions
-- Connecteur rnb (lot C2, administration ouverte) : connecteur entièrement déclaré (aucune
-- fonction propre) ; bâtiments du Référentiel national des bâtiments et OGC API Features, lectures sans compte ; chemins de Django REST Framework à barre oblique finale (trailing_slash).
-- connecteurs: rnb
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : en-tête sans identifiant, essai, opérations déclarées
-- en tant que: runner
{
    LET $pkg = fn::test_connector_rnb();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    RETURN $pkg.header.id = "rnb" AND $pkg.header.base_url = "https://rnb-api.beta.gouv.fr"
        AND $pkg.header.auth.kind == ["none"] AND $pkg.header.auth[0].apply = "none"
        AND $pkg.header.test.operation = "ogc_landing_get" AND $pkg.header.whoami IS NONE
        AND array::len($pkg.operations) = 18
        AND array::all($pkg.operations, |$o| $o.effect = "read")
        AND ($op("building_get")).http.trailing_slash = true AND ($op("ogc_landing_get")).http.trailing_slash = true
        AND ($op("ogc_collection_list")).http.trailing_slash IS NONE;
};

-- test: opérations déclarées : barre oblique finale, emprise, page suivante, refus
-- en tant que: runner
{
    LET $pkg = fn::test_connector_rnb();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    LET $get = fn::connect_declared_request($op("building_get"), { input: { rnb_id: "PG46YY6YWCX8" }, config: {}, account: {}, language: "fr" });
    LET $list = fn::connect_declared_request($op("building_list"), { input: { insee_code: "2A004", limit: 10 }, config: {}, account: {}, language: "fr" });
    LET $next = fn::connect_declared_request($op("building_list"), { input: { insee_code: "2A004" }, config: {}, account: {}, language: "fr", page: { url: "https://rnb-api.beta.gouv.fr/api/alpha/buildings/?cursor=c2&insee_code=2A004" } });
    LET $items = fn::connect_declared_request($op("ogc_building_list"), { input: { bbox: "-61.9,15.8,-61.0,16.6" }, config: {}, account: {}, language: "fr" });
    LET $check = |$id: string, $input: object| fn::connect_input_check($input, ($op($id)).input).valid;
    LET $missing = fn::connect_declared_response($op("building_get"), { response: { status: 404, headers: {}, body: { detail: "Not found." } }, input: {}, language: "fr" });
    RETURN $get.path == ["api", "alpha", "buildings", "PG46YY6YWCX8"] AND $get.trailing_slash = true
        AND $list.path == ["api", "alpha", "buildings"] AND $list.trailing_slash = true AND $list.query == { insee_code: "2A004", limit: "10" }
        AND $next.url = "https://rnb-api.beta.gouv.fr/api/alpha/buildings/?cursor=c2&insee_code=2A004" AND $next.trailing_slash IS NONE AND $next.path IS NONE
        AND $items.path == ["api", "alpha", "ogc", "collections", "buildings", "items"] AND $items.trailing_slash IS NONE AND $items.query.bbox = "-61.9,15.8,-61.0,16.6"
        AND $check("ogc_building_list", { bbox: "-61.9,15.8,-61.0,16.6" }) AND !$check("ogc_building_list", { bbox: "2.3,48.8" })
        AND !$check("building_list", { bb: "2.3,48.8,2.4,48.9" })
        AND $missing.error.code = "CONNECT_REMOTE_REJECTED";
};
