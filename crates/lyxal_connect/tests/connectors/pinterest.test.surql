-- lyxal-test: assertions
-- Connecteur pinterest (lot P13) : opérations déclarées et « qui suis-je ».
-- connecteurs: pinterest
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : aucune écriture de publicité, aucun mot de passe de flux, aucun point de jeton
-- en tant que: runner
{
    LET $pkg = fn::test_connector_pinterest();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    LET $oauth = $pkg.header.auth[0];
    RETURN array::all($pkg.operations, |$o| $o.effect = "read" OR array::all($o.scopes ?? [], |$s| $s != "ads:write"))
        AND array::all($pkg.operations, |$o| $o.http.path[0] != "oauth") AND "credentials" NOT IN object::keys(($op("feed_create")).input.fields)
        AND "password" IN ($op("feed_get")).output.redact AND ($op("pin_list")).pagination.param = "bookmark"
        AND $oauth.token_params == [{ name: "continuous_refresh", value: "true" }] AND "boards:read_secret" IN $oauth.offered_scopes AND "boards:read_secret" NOT IN $oauth.default_scopes;
};

-- test: qui suis-je : identifiant et nom du compte
-- en tant que: runner
{
    LET $read = |$status: int, $body: any| fn::connect_op_pinterest_v0_account_whoami_response({ response: { status: $status, headers: {}, body: $body }, language: "fr" });
    RETURN ($read(200, { id: "12", username: "atelier", business_name: NULL })).data == { output: { account_id: "12", account_label: "atelier" } }
        AND ($read(200, { id: "12" })).data.output.account_label = "12" AND ($read(200, { id: 12 })).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($read(401, {})).error.code = "CONNECT_REMOTE_AUTH_FAILED" AND ($read(429, {})).error.code = "CONNECT_REMOTE_RATE_LIMITED" AND ($read(503, NONE)).error.code = "CONNECT_REMOTE_UNAVAILABLE"
        AND (fn::connect_op_pinterest_v0_account_whoami_request({ input: {} })).path == ["user_account"];
};
