-- lyxal-test: assertions
-- Connecteur learning360 (lot P7, formation) : opérations déclarées, région, jeton par appel de connexion, webhook signé.
-- connecteurs: learning360
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : deux régions seulement, identifiants échangés contre un jeton, webhook signé au format Standard Webhooks
-- en tant que: runner
{
    LET $pkg = fn::test_connector_learning360();
    LET $hook = $pkg.header.triggers[0];
    RETURN object::keys($pkg.header.address_labels.region.hosts) == ["eu", "us"] AND $pkg.header.auth[0].kind = "session"
        AND $pkg.header.auth[0].parts == ["client_id", "client_secret"] AND $pkg.header.auth[0].login.token = "/access_token"
        AND $hook.signature.content = "id.timestamp.body" AND $hook.signature.secret_prefix = "whsec_" AND $hook.event_id_headers == ["webhook-id"]
        AND array::len($pkg.operations) = 148;
};

-- test: erreurs : statut lu, texte du service jamais recopié, attente du débit rendue
-- en tant que: runner
{
    LET $op = array::find(fn::test_connector_learning360().operations, |$o| $o.id = "group_list");
    LET $read = |$status: int| fn::connect_declared_response($op, { response: { status: $status, headers: { "retry-after": "7" }, body: { message: "personne@exemple.test" } }, input: {}, language: "fr" }).error;
    RETURN ($read(429)).code = "CONNECT_REMOTE_RATE_LIMITED" AND ($read(429)).details.retry_after = "7"
        AND ($read(401)).code = "CONNECT_REMOTE_AUTH_FAILED" AND ($read(403)).code = "CONNECT_REMOTE_REJECTED"
        AND !string::contains(<string> ($read(403)).details, "exemple.test");
};
