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

-- test: codes de la Corse et de l'outre-mer acceptés, codes mal formés refusés (motifs des réglages)
-- en tant que: runner
{
    LET $pkg = fn::test_connector_api_carto();
    LET $check = |$id: string, $input: object| fn::connect_input_check($input, (array::find($pkg.operations, |$o| $o.id = $id)).input).valid;
    LET $division = fn::connect_declared_request(array::find($pkg.operations, |$o| $o.id = "cadastre_division_list"), { input: { code_dep: "2B", code_com: "033" }, config: {}, account: {}, language: "fr" });
    RETURN $check("cadastre_commune_list", { code_insee: "2A004" }) AND $check("cadastre_parcel_list", { code_insee: "2B033" })
        AND $check("cadastre_commune_list", { code_insee: "97101" }) AND $check("cadastre_commune_list", { code_insee: "75056" })
        AND $check("cadastre_commune_list", { code_dep: "2A" }) AND $check("cadastre_sheet_list", { code_dep: "2B" })
        AND $check("cadastre_division_list", { code_dep: "97", code_com: "101" })
        AND !$check("cadastre_commune_list", { code_insee: "2C004" }) AND !$check("cadastre_commune_list", { code_insee: "750560" })
        AND !$check("cadastre_commune_list", { code_insee: "2A04" }) AND !$check("cadastre_commune_list", { code_dep: "971" })
        AND !$check("cadastre_commune_list", { code_dep: "2a" })
        AND $division.query == { code_dep: "2B", code_com: "033" };
};
