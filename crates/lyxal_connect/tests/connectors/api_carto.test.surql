-- lyxal-test: assertions
-- Connecteur api_carto (lot C2, administration ouverte) : connecteur entièrement déclaré (aucune
-- fonction propre) ; six modules de l'API Carto réunis (cadastre, codes postaux, urbanisme, limites administratives, nature, RPG) ; essai par un code postal fixe écrit à la main.
-- connecteurs: api_carto
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : en-tête sans identifiant, essai, opérations déclarées
-- en tant que: runner
{
    LET $pkg = fn::test_connector_api_carto();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    RETURN $pkg.header.id = "api_carto" AND $pkg.header.base_url = "https://apicarto.ign.fr"
        AND $pkg.header.auth.kind == ["none"] AND $pkg.header.auth[0].apply = "none"
        AND $pkg.header.test.operation = "service_check" AND $pkg.header.whoami IS NONE
        AND array::len($pkg.operations) = 38
        AND array::all($pkg.operations, |$o| $o.effect = "read")
        AND ($op("service_check")).input.fields IS NOT NONE
        AND ($op("service_check")).http.path == ["api", "codes-postaux", "communes", "75001"];
};

-- test: opérations déclarées : essai fixe, codes postaux, parcelles, refus
-- en tant que: runner
{
    LET $op = |$id: string| array::find(fn::test_connector_api_carto().operations, |$o| $o.id = $id);
    LET $postal = fn::connect_declared_request($op("postal_code_commune_list"), { input: { code_postal: "69001" }, config: {}, account: {}, language: "fr" });
    LET $parcel = fn::connect_declared_request($op("cadastre_parcel_list"), { input: { code_insee: "75056", section: "AB", limit: 10, start: 20 }, config: {}, account: {}, language: "fr" });
    LET $check = fn::connect_declared_response($op("service_check"), { response: { status: 200, headers: {}, body: [{ codePostal: "75001", codeCommune: "75101" }] }, input: {}, language: "fr" });
    LET $refused = fn::connect_declared_response($op("cadastre_parcel_list"), { response: { status: 400, headers: {}, body: { code: 400, message: "geom ou code_insee attendu" } }, input: {}, language: "fr" });
    RETURN $postal.path == ["api", "codes-postaux", "communes", "69001"]
        AND $parcel.path == ["api", "cadastre", "parcelle"] AND $parcel.query.code_insee = "75056" AND $parcel.query._limit = "10" AND $parcel.query._start = "20"
        AND $check.ok AND $check.data.output.communes[0].codeCommune = "75101"
        AND $refused.error.code = "CONNECT_REMOTE_REJECTED";
};
