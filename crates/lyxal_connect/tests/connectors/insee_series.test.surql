-- lyxal-test: assertions
-- Connecteur insee_series (lot C3, comptes gratuits) : connecteur entièrement déclaré (aucune fonction
-- propre) ; API Séries chronologiques (BDM) de l'Insee, accès libre sans compte, réponses SDMX-ML en texte.
-- connecteurs: insee_series
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : en-tête sans identifiant, essai, opérations déclarées
-- en tant que: runner
{
    LET $pkg = fn::test_connector_insee_series();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    RETURN $pkg.header.id = "insee_series" AND $pkg.header.base_url = "https://api.insee.fr/series/BDM"
        AND $pkg.header.auth.kind == ["none"] AND $pkg.header.auth[0].apply = "none"
        AND $pkg.header.test.operation = "structure_get" AND $pkg.header.whoami IS NONE
        AND array::len($pkg.operations) = 4
        AND array::all($pkg.operations, |$o| $o.effect = "read")
        AND ($op("dataflow_series_list")).http.trailing_slash = true;
};

-- test: opérations déclarées : séries par idBank, métadonnées par défaut, nombre refusé
-- en tant que: runner
{
    LET $op = |$id: string| array::find(fn::test_connector_insee_series().operations, |$o| $o.id = $id);
    LET $series = $op("series_get");
    LET $request = fn::connect_declared_request($series, { input: { idbanks: "001565183+001690224", last_n_observations: 2 }, config: {}, account: {}, language: "fr" });
    LET $checked = fn::connect_input_check({}, ($op("structure_get")).input);
    LET $default = fn::connect_declared_request($op("structure_get"), { input: $checked.value, config: {}, account: {}, language: "fr" });
    LET $bad = fn::connect_input_check({ idbanks: "001565183", last_n_observations: 0 }, $series.input);
    RETURN $request.method = "GET" AND $request.path == ["data", "SERIES_BDM", "001565183+001690224"]
        AND $request.query.lastNObservations = "2"
        AND $checked.valid AND $default.path == ["codelist", "FR1", "CL_PERIODICITE"]
        AND !$bad.valid;
};
