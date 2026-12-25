-- lyxal-test: assertions
-- Connecteur Baserow (lot C11 b) : opérations déclarées jouées sous l'identité sans droits des
-- fonctions de connecteurs ; champs secrets retirés et opérations exclues.
-- connecteurs: baserow
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : en-tête, moyen, essai, services, opérations, exclusions, secrets retirés
-- en tant que: runner
{
    LET $pkg = fn::test_connector_baserow();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    RETURN $pkg.header.id = "baserow" AND $pkg.header.version = "0.1.0"
        AND array::len($pkg.operations) = 11 AND array::len($pkg.header.services) = 2
        AND array::len(array::filter($pkg.operations, |$o| $o.effect = "read")) = 4
        AND $pkg.header.test.operation = "table_list" AND $pkg.header.whoami IS NONE
        AND $pkg.header.auth.kind == ["bearer"] AND $pkg.header.auth[0].token_template = "Token {token}"
        AND $pkg.header.triggers IS NONE
        AND ($op("row_list")).output.redact CONTAINSALL ["/results/*/*/*/url", "/results/*/*/*/thumbnails"]
        AND ($op("row_get")).output.redact CONTAINSALL ["/*/*/url", "/*/*/thumbnails"]
        AND array::len(array::filter($pkg.operations.id, |$id| string::contains($id, "token") OR string::contains($id, "upload") OR string::contains($id, "view") OR string::starts_with($id, "webhook"))) = 0;
};

-- test: opérations déclarées : barre oblique finale, colonnes libres, refus lu dans le code
-- en tant que: runner
{
    LET $op = |$id: string| array::find(fn::test_connector_baserow().operations, |$o| $o.id = $id);
    LET $create = $op("row_create");
    LET $sent = fn::connect_declared_request($create, { input: { table_id: 5, user_field_names: true, body: { Nom: "Exemple" } }, config: {}, account: {}, language: "fr" });
    LET $refused = fn::connect_declared_response($create, { response: { status: 400, headers: {}, body: { error: "ERROR_REQUEST_BODY_VALIDATION", detail: "personne@exemple.test" } }, input: {}, language: "fr" });
    RETURN $create.http.trailing_slash = true AND $sent.method = "POST" AND $sent.body.json == { Nom: "Exemple" }
        AND fn::connect_input_check({ table_id: 5, body: { Nom: "Exemple" } }, $create.input).valid
        AND !fn::connect_input_check({ table_id: 5 }, $create.input).valid
        AND $refused.error.code = "CONNECT_REMOTE_REJECTED" AND $refused.error.details.provider_code = "ERROR_REQUEST_BODY_VALIDATION" AND !string::contains(<string> $refused.error.details, "personne@exemple.test");
};
