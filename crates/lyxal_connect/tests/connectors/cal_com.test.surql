-- lyxal-test: assertions
-- Connecteur Cal.com (lot C12 a) : fonctions propres jouées sous l'identité sans droits des
-- fonctions de connecteurs (« qui suis-je », erreurs) ; opérations déclarées, champs secrets
-- retirés et opérations exclues.
-- connecteurs: cal_com
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : en-tête, moyens, essai, opérations, exclusions, champs retirés
-- en tant que: runner
{
    LET $pkg = fn::test_connector_cal_com();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    RETURN $pkg.header.id = "cal_com" AND $pkg.header.version = "0.1.0"
        AND array::len($pkg.operations) = 106 AND array::len($pkg.header.services) = 14
        AND $pkg.header.test.operation = "user_whoami" AND $pkg.header.whoami.operation = "user_whoami"
        AND $pkg.header.auth.kind == ["bearer", "oauth2_code"] AND $pkg.header.auth[1].offered_scopes == [] AND $pkg.header.auth[1].default_scopes == ["PROFILE_READ"]
        AND $pkg.header.triggers.id == ["events"] AND $pkg.header.triggers[0].signature == { header: "x-cal-signature-256", content: "body", encoding: "hex" }
        AND ($op("webhook_get")).output.redact CONTAINSALL ["secret", "subscriberUrl", "customHeaders"]
        AND ($op("booking_get")).output.redact CONTAINSALL ["meetingUrl", "location", "/**/metadata/videoCallUrl"]
        AND ($op("event_type_get")).output.redact CONTAINSALL ["link", "location"] AND ($op("calendar_list")).output.redact CONTAINS "externalId"
        AND ($op("booking_list")).http.headers["cal-api-version"] = "2026-05-01" AND ($op("event_type_list")).http.headers["cal-api-version"] = "2026-06-12"
        AND ($op("booking_list")).scopes == ["BOOKING_READ"] AND ($op("routing_form_slot_list")).effect = "read"
        AND ($op("booking_create")).input.fields.email_verification_code = NONE AND ($op("booking_create")).input.fields.meeting_url = NONE
        AND $pkg.operations.id CONTAINSNONE ["webhook_create", "webhook_update", "team_invite_create", "booking_recording_list", "calendar_busy_time_list"];
};

-- test: listes par rang : suite demandée quand la page est pleine, 250 éléments au plus
-- en tant que: runner
{
    LET $list = array::find(fn::test_connector_cal_com().operations, |$o| $o.id = "webhook_list");
    LET $checked = fn::connect_input_check({}, $list.input);
    LET $read = |$count: int| fn::connect_declared_response($list, { response: { status: 200, headers: {}, body: { status: "success", data: array::repeat({ id: 1 }, $count) } }, input: $checked.value, language: "fr" });
    RETURN $checked.valid AND $checked.value.take = 250
        AND ($read(250)).ok AND ($read(250)).data.next != NONE AND ($read(249)).ok AND ($read(249)).data.next = NONE
        AND !fn::connect_input_check({ take: 251 }, $list.input).valid;
};

-- test: refus rendu dans un 2xx : jamais annoncé comme un succès
-- en tant que: runner
{
    LET $cancel = array::find(fn::test_connector_cal_com().operations, |$o| $o.id = "booking_cancel");
    LET $read = |$body: any| fn::connect_declared_response($cancel, { response: { status: 200, headers: {}, body: $body }, input: { booking_uid: "abc" }, language: "fr" });
    RETURN ($read({ status: "success", data: { uid: "abc" } })).ok
        AND ($read({ status: "error", error: { code: "BadRequestException" } })).error.code = "CONNECT_REMOTE_REJECTED";
};

-- test: user_whoami : requête, personne, refus et réponse mal formée
-- en tant que: runner
{
    LET $call = |$status: int, $body: any| fn::connect_op_cal_com_v0_user_whoami_response({ response: { status: $status, headers: {}, body: $body }, input: {}, config: {}, language: "fr" });
    LET $doc = |$data: any| { status: "success", data: $data };
    RETURN fn::connect_op_cal_com_v0_user_whoami_request({ input: {}, config: {}, account: {}, language: "fr" })
            == { method: "GET", path: ["v2", "me"], headers: { accept: "application/json" }, auth: "default" }
        AND ($call(200, $doc({ id: 10, name: "Camille Exemple", username: "camille", email: "camille@example.com" }))).data == { output: { account_id: "10", account_label: "Camille Exemple" } }
        AND ($call(200, $doc({ id: 10, name: NULL, username: "camille" }))).data.output.account_label = "camille"
        AND ($call(200, $doc({ id: 10 }))).data.output.account_label = "10"
        AND ($call(200, $doc({ id: "10" }))).error.code = "CONNECT_RESPONSE_INVALID" AND ($call(200, {})).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(200, { status: "error" })).error.code = "CONNECT_REMOTE_REJECTED"
        AND ($call(401, {})).error.code = "CONNECT_REMOTE_AUTH_FAILED";
};

-- test: erreurs : classe et détails lus dans le statut, corps jamais recopié
-- en tant que: runner
{
    LET $err = |$status: int, $headers: object| fn::connect_op_cal_com_v0_error({ response: { status: $status, headers: $headers, body: { message: "personne@exemple.test" } }, language: "fr" }).error;
    RETURN ($err(429, { "retry-after": "2" })).code = "CONNECT_REMOTE_RATE_LIMITED" AND ($err(429, { "retry-after": "2" })).details == { status: 429, retry_after: "2" }
        AND ($err(429, { "retry-after": "une attente trop longue" })).details == { status: 429 }
        AND ($err(503, {})).code = "CONNECT_REMOTE_UNAVAILABLE"
        AND ($err(422, {})).code = "CONNECT_REMOTE_REJECTED" AND ($err(422, {})).details == { status: 422 };
};
