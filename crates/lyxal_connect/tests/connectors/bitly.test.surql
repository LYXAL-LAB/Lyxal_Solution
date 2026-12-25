-- lyxal-test: assertions
-- Connecteur Bitly (lot C12 a) : fonctions propres jouées sous l'identité sans droits des
-- fonctions de connecteurs (« qui suis-je », erreurs) ; opérations déclarées, champs secrets
-- retirés et opérations exclues.
-- connecteurs: bitly
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : en-tête, moyens, essai, opérations, exclusions, champs retirés
-- en tant que: runner
{
    LET $pkg = fn::test_connector_bitly();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    RETURN $pkg.header.id = "bitly" AND $pkg.header.version = "0.1.0"
        AND array::len($pkg.operations) = 135 AND array::len($pkg.header.services) = 10
        AND $pkg.header.test.operation = "user_whoami" AND $pkg.header.whoami.operation = "user_whoami"
        AND $pkg.header.auth.kind == ["bearer", "oauth2_code"] AND $pkg.header.auth[1].token_fields.account_id = "/login"
        AND ($pkg.header.triggers ?? []) == []
        AND ($op("webhook_get")).output.redact CONTAINSALL ["client_id", "client_secret", "oauth_url", "url"]
        AND ($op("organization_bulk_upload_get")).output.redact CONTAINSALL ["upload_url", "headers", "report_url"]
        AND ($op("user_update")).output.redact CONTAINS "emails" AND ($op("qr_code_get")).output.redact CONTAINS "serialized_content"
        AND $pkg.operations.id CONTAINSNONE ["webhook_create", "webhook_update", "organization_bulk_upload_create", "qr_code_image_get"];
};

-- test: listes par curseur : suite demandée tant que le service rend un curseur
-- en tant que: runner
{
    LET $list = array::find(fn::test_connector_bitly().operations, |$o| $o.id = "group_bitlink_list");
    LET $checked = fn::connect_input_check({ group_guid: "abc" }, $list.input);
    LET $read = |$links: any, $after: any| fn::connect_declared_response($list, { response: { status: 200, headers: {}, body: { links: $links, pagination: { search_after: $after } } }, input: $checked.value, language: "fr" });
    RETURN $checked.valid AND ($read([{ id: "bit.ly/abc" }], "suite")).data.next != NONE
        AND ($read([{ id: "bit.ly/abc" }], "")).ok AND ($read([{ id: "bit.ly/abc" }], "")).data.next = NONE
        AND ($read([], "suite")).data.next = NONE;
};

-- test: user_whoami : requête, personne, réponse mal formée
-- en tant que: runner
{
    LET $call = |$status: int, $body: any| fn::connect_op_bitly_v0_user_whoami_response({ response: { status: $status, headers: {}, body: $body }, input: {}, config: {}, language: "fr" });
    RETURN fn::connect_op_bitly_v0_user_whoami_request({ input: {}, config: {}, account: {}, language: "fr" })
            == { method: "GET", path: ["user"], headers: { accept: "application/json" }, auth: "default" }
        AND ($call(200, { login: "camille", name: "Camille Exemple", emails: [{ email: "camille@example.com" }] })).data == { output: { account_id: "camille", account_label: "Camille Exemple" } }
        AND ($call(200, { login: "camille", name: "" })).data.output.account_label = "camille"
        AND ($call(200, { name: "Camille Exemple" })).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(401, {})).error.code = "CONNECT_REMOTE_AUTH_FAILED" AND ($call(403, {})).error.code = "CONNECT_REMOTE_REJECTED";
};

-- test: erreurs : classe et détails lus dans le statut, corps jamais recopié
-- en tant que: runner
{
    LET $err = |$status: int, $headers: object| fn::connect_op_bitly_v0_error({ response: { status: $status, headers: $headers, body: { message: "personne@exemple.test" } }, language: "fr" }).error;
    RETURN ($err(429, { "retry-after": "2" })).code = "CONNECT_REMOTE_RATE_LIMITED" AND ($err(429, { "retry-after": "2" })).details == { status: 429, retry_after: "2" }
        AND ($err(429, { "retry-after": "une attente trop longue" })).details == { status: 429 }
        AND ($err(503, {})).code = "CONNECT_REMOTE_UNAVAILABLE"
        AND ($err(422, {})).code = "CONNECT_REMOTE_REJECTED" AND ($err(422, {})).details == { status: 422 };
};
