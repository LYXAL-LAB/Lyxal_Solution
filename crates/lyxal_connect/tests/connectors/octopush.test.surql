-- lyxal-test: assertions
-- Connecteur octopush (lot P12) : opérations déclarées, deux en-têtes d'accès, webhook à jeton.
-- connecteurs: octopush
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : adresse du compte et clé en deux en-têtes, codes et mots de passe jamais repris, page courte jamais prise pour la fin (taille maximale propre au compte), clé d'un sous-compte retirée
-- en tant que: runner
{
    LET $pkg = fn::test_connector_octopush();
    LET $by_id = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    LET $list = $by_id("conversation_list");
    LET $read = |$body: any, $input: object| fn::connect_declared_response($list, { response: { status: 200, headers: {}, body: $body }, input: $input, language: "fr" });
    RETURN $pkg.header.auth[0].headers == [{ name: "api-login", template: "{login}" }, { name: "api-key", template: "{api_key}" }]
        AND $by_id("subaccount_create") IS NONE AND array::is_empty(array::filter($pkg.operations, |$o| string::contains($o.http.path.join("/"), "otp") OR string::contains($o.http.path.join("/"), "credit-transfer")))
        AND ($by_id("subaccount_get")).output.redact == ["api_key", "callbacks"]
        AND ($read([{ conversation_id: "c1" }], {})).data.next == { page: 2 } AND ($read([], {})).data.next IS NONE AND ($read([{ conversation_id: "c1" }], { per_page: 50 })).data.next == { page: 2 }
        AND ($pkg.header.triggers[0]).verification = "shared_token" AND ($pkg.header.triggers[0]).signature.header = "x-octopush-token";
};
