-- lyxal-test: assertions
-- Connecteur dropcontact : connecteur entièrement déclaré (aucune fonction propre) ; en-tête (clé
-- d'API en en-tête X-Access-Token, essai par le solde de crédits) ; opérations déclarées :
-- envoi d'un lot, lecture du résultat, entrées d'adresse et de téléphone en texte libre.
-- connecteurs: dropcontact
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : en-tête, moyen, essai, opérations déclarées
-- en tant que: runner
{
    LET $pkg = fn::test_connector_dropcontact();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    LET $contact = ($op("enrich_all_create")).input.fields.data.pipeline[2].options.pipeline[1].options.schema.fields;
    RETURN $pkg.header.id = "dropcontact" AND $pkg.header.base_url = "https://api.dropcontact.com"
        AND $pkg.header.auth.kind == ["api_key_header"] AND $pkg.header.auth[0].header = "x-access-token"
        AND $pkg.header.test.operation = "account_credit_list" AND $pkg.header.whoami IS NONE
        AND $pkg.operations.id == ["enrich_all_create", "enrich_all_get", "enrich_webhook_get", "enrich_webhook_update", "enrich_webhook_delete", "account_credit_list"]
        AND ($op("enrich_all_create")).effect = "write" AND ($op("enrich_all_get")).effect = "read"
        AND $contact.siret_city.pipeline[0].rule = "required_string" AND $contact.phone.pipeline[0].rule = "required_string"
        AND $contact.siret.pipeline[0] == { rule: "luhn", options: { min_length: 14, max_length: 14 } };
};

-- test: opérations déclarées : envoi d'un lot, lecture du résultat, refus
-- en tant que: runner
{
    LET $pkg = fn::test_connector_dropcontact();
    LET $create = array::find($pkg.operations, |$o| $o.id = "enrich_all_create");
    LET $get = array::find($pkg.operations, |$o| $o.id = "enrich_all_get");
    LET $request = fn::connect_declared_request($create, { input: { data: [{ first_name: "Camille", last_name: "Martin", company: "Atelier d'essai" }], siren: true }, config: {}, account: {}, language: "fr" });
    LET $read = fn::connect_declared_request($get, { input: { request_id: "r1" }, config: {}, account: {}, language: "fr" });
    LET $refused = fn::connect_declared_response($get, { response: { status: 401, headers: {}, body: { error: true, reason: "Invalid token" } }, input: {}, language: "fr" });
    RETURN $request.method = "POST" AND $request.path == ["v1", "enrich", "all"] AND $request.body.json.data[0].last_name = "Martin"
        AND $read.path == ["v1", "enrich", "all", "r1"]
        AND $refused.error.code = "CONNECT_REMOTE_AUTH_FAILED";
};
