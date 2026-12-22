-- lyxal-test: assertions
-- Connecteur urssaf_tiers_prestation (lot C5, social et paie) : connecteur entièrement déclaré
-- (aucune fonction propre) ; API Tiers de prestation de l'Urssaf, connexion d'application OAuth
-- 2.0 client_credentials, erreurs en liste [{ code, message, description }].
-- connecteurs: urssaf_tiers_prestation
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : en-tête, moyen, essai sans « qui suis-je », opérations déclarées
-- en tant que: runner
{
    LET $pkg = fn::test_connector_urssaf_tiers_prestation();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    RETURN $pkg.header.id = "urssaf_tiers_prestation" AND $pkg.header.base_url = "https://api.urssaf.fr/atp/v1/tiersPrestations"
        AND $pkg.header.hosts == { exact: ["api.urssaf.fr"], suffixes: [] }
        AND $pkg.header.auth.kind == ["oauth2_client_credentials"] AND $pkg.header.auth[0].apply = "bearer"
        AND $pkg.header.auth[0].token_url = "https://api.urssaf.fr/api/oauth/v1/token"
        AND $pkg.header.auth[0].default_scopes == ["homeplus.tiersprestations"]
        AND $pkg.header.test.operation = "demande_paiement_search" AND $pkg.header.whoami IS NONE
        AND array::sort($pkg.operations.id) == ["demande_paiement_create", "demande_paiement_search", "particulier_create"]
        AND array::all($pkg.operations, |$o| $o.http.base_url IS NONE AND $o.errors == { style: "json_pointer", code: "/0/code" })
        AND ($op("demande_paiement_search")).effect = "read"
        AND ($op("demande_paiement_create")).effect = "write" AND ($op("particulier_create")).effect = "write";
};

-- test: opérations déclarées : recherche en POST, numéro de voie contrôlé sans anticipation, erreurs de l'Urssaf
-- en tant que: runner
{
    LET $op = |$id: string| array::find(fn::test_connector_urssaf_tiers_prestation().operations, |$o| $o.id = $id);
    LET $search = $op("demande_paiement_search");
    LET $entries = { id_demande_paiements: ["11000000000104"], date_debut: "2019-11-01T00:00:00Z", date_fin: "2019-11-30T00:00:00Z" };
    LET $request = fn::connect_declared_request($search, { input: $entries, config: {}, account: {}, language: "fr" });
    LET $found = fn::connect_declared_response($search, { response: { status: 200, headers: {}, body: { errors: [], infoDemandePaiements: [{ idDemandePaiement: "11000000000104" }] } }, input: $entries, language: "fr" });
    LET $voie = ($op("particulier_create")).input.fields.adresse_postale.pipeline[1].options.schema.fields.numeroVoie.pipeline;
    LET $invalid = fn::connect_declared_response($op("particulier_create"), { response: { status: 400, headers: {}, body: [{ code: "PARAM_INVALIDE", message: "Requête incorrecte", description: "format incorrect" }] }, input: {}, language: "fr" });
    LET $limited = fn::connect_declared_response($search, { response: { status: 429, headers: {}, body: {} }, input: {}, language: "fr" });
    RETURN $request.method = "POST" AND $request.path == ["demandePaiement", "rechercher"]
        AND $request.body.json == { idDemandePaiements: ["11000000000104"], dateDebut: "2019-11-01T00:00:00Z", dateFin: "2019-11-30T00:00:00Z" }
        AND fn::connect_input_check($entries, $search.input).valid
        AND fn::connect_input_check({}, $search.input).valid
        AND !fn::connect_input_check({ inconnu: 1 }, $search.input).valid
        AND $found.ok AND $found.data.output.infoDemandePaiements == [{ idDemandePaiement: "11000000000104" }]
        AND fn::validation_pipeline_execute("8", $voie, 20).valid
        AND fn::validation_pipeline_execute("08", $voie, 20).valid
        AND !fn::validation_pipeline_execute("0", $voie, 20).valid
        AND !fn::validation_pipeline_execute("8 bis", $voie, 20).valid
        AND !$invalid.ok AND $invalid.error.code = "CONNECT_REMOTE_REJECTED" AND $invalid.error.details.provider_code = "PARAM_INVALIDE"
        AND $limited.error.code = "CONNECT_REMOTE_RATE_LIMITED";
};
