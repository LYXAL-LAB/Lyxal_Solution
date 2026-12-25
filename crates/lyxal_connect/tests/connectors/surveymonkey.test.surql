-- lyxal-test: assertions
-- Connecteur SurveyMonkey (lot C12 a) : fonctions propres jouées sous l'identité sans droits des
-- fonctions de connecteurs (« qui suis-je », erreurs) ; opérations déclarées, régions, portées,
-- champs secrets retirés et opérations exclues.
-- connecteurs: surveymonkey
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : en-tête, moyens, régions, opérations, exclusions, champs retirés
-- en tant que: runner
{
    LET $pkg = fn::test_connector_surveymonkey();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    RETURN $pkg.header.id = "surveymonkey" AND $pkg.header.version = "0.1.0"
        AND array::len($pkg.operations) = 128 AND array::len($pkg.header.services) = 14
        AND $pkg.header.test.operation = "user_whoami" AND $pkg.header.whoami.operation = "user_whoami"
        AND $pkg.header.auth.kind == ["bearer", "oauth2_code"] AND $pkg.header.auth[1].offered_scopes == []
        AND object::keys($pkg.header.address_labels.region.hosts) == ["ca", "eu", "us"]
        AND $pkg.header.address_labels.region.default = NONE AND $pkg.header.hosts.suffixes == []
        AND ($pkg.header.triggers ?? []) == []
        AND ($op("survey_list")).scopes == ["surveys_read"] AND ($op("survey_response_list")).scopes == ["responses_read"]
        AND ($op("survey_response_details_list")).scopes == ["responses_read_detail"]
        AND ($op("recipient_get")).output.redact CONTAINSALL ["survey_link", "remove_link"]
        AND ($op("survey_response_details_get")).output.redact CONTAINSALL ["edit_url", "download_url", "human_download_url"]
        AND ($op("survey_result_link_list")).output.redact CONTAINSALL ["key", "password"]
        AND ($op("webhook_get")).output.redact CONTAINSALL ["authorization", "subscription_url"]
        AND ($op("survey_get")).output.redact CONTAINS "preview"
        AND ($op("collector_create")).input.fields.password = NONE AND ($op("collector_update")).input.fields.password = NONE
        AND $pkg.operations.id CONTAINSNONE ["collector_replace", "webhook_create", "webhook_update", "contact_bulk_create", "survey_share_create"];
};

-- test: listes : taille bornée au maximum documenté, page suivante par l'adresse rendue
-- en tant que: runner
{
    LET $ops = fn::test_connector_surveymonkey().operations;
    LET $list = array::find($ops, |$o| $o.id = "survey_response_details_list");
    LET $surveys = array::find($ops, |$o| $o.id = "survey_list");
    LET $checked = fn::connect_input_check({ survey_id: "1234", per_page: 100 }, $list.input);
    LET $read = |$links: any| fn::connect_declared_response($list, { response: { status: 200, headers: {}, body: { data: [{ id: "1", edit_url: "x" }], page: 1, per_page: 100, total: 101, links: $links } }, input: $checked.value, language: "fr" });
    LET $next = "https://api.eu.surveymonkey.com/v3/surveys/1234/responses/bulk?page=2&per_page=100";
    RETURN $checked.valid AND ($read({ next: $next })).data.next.url = $next
        AND ($read({ self: "x" })).ok AND ($read({ self: "x" })).data.next = NONE
        AND !(fn::connect_input_check({ survey_id: "1234", per_page: 101 }, $list.input)).valid
        AND (fn::connect_input_check({ per_page: 1000 }, $surveys.input)).valid
        AND !(fn::connect_input_check({ per_page: 1001 }, $surveys.input)).valid;
};

-- test: user_whoami : requête, personne sans adresse, réponse mal formée
-- en tant que: runner
{
    LET $call = |$status: int, $body: any| fn::connect_op_surveymonkey_v0_user_whoami_response({ response: { status: $status, headers: {}, body: $body }, input: {}, config: {}, language: "fr" });
    RETURN fn::connect_op_surveymonkey_v0_user_whoami_request({ input: {}, config: {}, account: {}, language: "fr" })
            == { method: "GET", path: ["users", "me"], headers: { accept: "application/json" }, auth: "default" }
        AND ($call(200, { id: "1234", first_name: "Camille", last_name: "Martin", username: "camille@exemple.test", email: "camille@exemple.test" })).data == { output: { account_id: "1234", account_label: "Camille Martin" } }
        AND ($call(200, { id: "1234", first_name: "", last_name: "Martin" })).data.output.account_label = "Martin"
        AND ($call(200, { id: "1234", username: "camille@exemple.test" })).data.output.account_label = "1234"
        AND ($call(200, { status: 1, errmsg: "Client revoked access grant" })).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(401, {})).error.code = "CONNECT_REMOTE_AUTH_FAILED" AND ($call(403, {})).error.code = "CONNECT_REMOTE_REJECTED";
};

-- test: erreurs : classe et détails lus dans le statut, corps jamais recopié
-- en tant que: runner
{
    LET $err = |$status: int, $headers: object| fn::connect_op_surveymonkey_v0_error({ response: { status: $status, headers: $headers, body: { error: { message: "personne@exemple.test" } } }, language: "fr" }).error;
    RETURN ($err(429, { "retry-after": "2" })).code = "CONNECT_REMOTE_RATE_LIMITED" AND ($err(429, { "retry-after": "2" })).details == { status: 429, retry_after: "2" }
        AND ($err(503, {})).code = "CONNECT_REMOTE_UNAVAILABLE"
        AND ($err(402, {})).code = "CONNECT_REMOTE_REJECTED" AND ($err(402, {})).details == { status: 402 };
};
