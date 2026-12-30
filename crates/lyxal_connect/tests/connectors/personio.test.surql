-- lyxal-test: assertions
-- Connecteur personio (lot P8, ressources humaines) : opérations déclarées, webhook vérifié.
-- connecteurs: personio
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : jeton d'application, webhook signé avec son horodatage, secrets d'un webhook retirés
-- en tant que: runner
{
    LET $pkg = fn::test_connector_personio();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    LET $hook = $pkg.header.triggers[0];
    RETURN $pkg.header.auth.kind == ["oauth2_client_credentials"] AND $pkg.header.base_url = "https://api.personio.de"
        AND $hook.signature.content = "timestamp.body" AND $hook.signature.timestamp_unit = "iso8601" AND fn::connect_trigger_problems($hook) == []
        AND ["token", "custom_headers", "url"] ALLINSIDE ($op("webhook_get")).output.redact AND $op("signing_secret_create") IS NONE;
};

-- test: person_list : page suivante par l'adresse que le service rend, fin quand elle est absente ; code d'erreur seul
-- en tant que: runner
{
    LET $op = array::find(fn::test_connector_personio().operations, |$o| $o.id = "person_list");
    LET $read = |$meta: object| fn::connect_declared_response($op, { response: { status: 200, headers: {}, body: { _data: [{ id: "1" }], _meta: $meta } }, input: {}, language: "fr" });
    LET $refused = fn::connect_declared_response($op, { response: { status: 422, headers: {}, body: { errors: [{ title: "ValidationError", detail: "personne@exemple.test" }] } }, input: {}, language: "fr" });
    RETURN ($read({ links: { next: { href: "https://api.personio.de/v2/persons?cursor=a" } } })).data.next != NONE AND ($read({ links: {} })).data.next IS NONE
        AND $refused.error.code = "CONNECT_REMOTE_REJECTED" AND !string::contains(<string> $refused.error.details, "exemple.test");
};
