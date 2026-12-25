-- lyxal-test: assertions
-- Connecteur Acuity Scheduling (lot C10 a) : fonctions propres jouées sous l'identité sans droits des
-- fonctions de connecteurs (« qui suis-je », erreurs) ; rendez-vous pris, page de confirmation et
-- lieu retirés, refus lu au champ error.
-- connecteurs: acuity
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : en-tête, moyens, essai, services, opérations, exclusions, secrets retirés
-- en tant que: runner
{
    LET $pkg = fn::test_connector_acuity();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    RETURN $pkg.header.id = "acuity" AND $pkg.header.version = "0.1.0"
        AND array::len($pkg.operations) = 30 AND array::len($pkg.header.services) = 5 AND array::len(array::filter($pkg.operations, |$o| $o.effect = "read")) = 20
        AND $pkg.header.test.operation = "user_whoami" AND $pkg.header.whoami.operation = "user_whoami"
        AND ($op("user_whoami")).functions == { request: true, response: true } AND ($op("user_whoami")).http IS NONE
        AND $pkg.header.auth.kind == ["basic", "oauth2_code"] AND $pkg.header.auth[1].pkce = "none" AND $pkg.header.auth[1].default_scopes == ["api-v1"] AND $pkg.header.auth[1].offered_scopes == []
        AND $pkg.header.base_url = "https://acuityscheduling.com/api/v1" AND $pkg.header.hosts == { exact: ["acuityscheduling.com"], suffixes: [] }
        AND $pkg.header.triggers[0].verification = "hmac" AND $pkg.header.triggers[0].signature == { header: "x-acuity-signature", algorithm: "sha256", encoding: "base64", content: "body" } AND $pkg.header.triggers[0].body_format = "form"
        -- Page de confirmation personnelle, code d'un forfait et lieu (lien d'une visioconférence)
        AND array::all(["appointment_list", "appointment_get", "appointment_create", "appointment_update", "appointment_cancel", "appointment_reschedule"], |$id| ($op($id)).output.redact CONTAINSALL ["certificate", "confirmationPage", "location"])
        AND $pkg.operations.id CONTAINSNONE ["webhook_create", "webhook_list", "certificate_create", "certificate_check", "appointment_video_get"];
};

-- test: opérations déclarées : requêtes, listes suivies, entrées et refus
-- en tant que: runner
{
    LET $op = |$id: string| array::find(fn::test_connector_acuity().operations, |$o| $o.id = $id);
    LET $ask = |$o: object, $given: object, $page: any| fn::connect_declared_request($o, { input: $given, config: {}, account: {}, page: $page, language: "fr" });
    LET $read = |$o: object, $given: object, $status: int, $body: any| fn::connect_declared_response($o, { response: { status: $status, headers: {}, body: $body }, input: $given, language: "fr" });
    LET $create = $op("appointment_create");
    LET $given = { datetime: "2026-02-03T14:00:00+0100", appointment_type_id: 1, first_name: "Camille", last_name: "Exemple", email: "camille@exemple.test", admin: true };
    LET $sent = $ask($create, $given, NONE);
    RETURN fn::connect_input_check($given, $create.input).valid
        AND $sent.method = "POST" AND $sent.path == ["appointments"] AND $sent.query.admin IN [true, "true"]
        AND $sent.body.json == { datetime: "2026-02-03T14:00:00+0100", appointmentTypeID: 1, firstName: "Camille", lastName: "Exemple", email: "camille@exemple.test" }
        AND !fn::connect_input_check({ appointment_type_id: 1 }, $create.input).valid
        AND !fn::connect_input_check(object::extend($given, { certificate: "x" }), $create.input).valid
        AND ($read($create, $given, 400, { status_code: 400, message: "personne@exemple.test", error: "not_available" })).error.details == { status: 400, provider_code: "not_available" }
        AND ($read($create, $given, 400, {})).error.code = "CONNECT_REMOTE_REJECTED";
};

-- test: user_whoami : requête, compte, libellés de repli, erreurs
-- en tant que: runner
{
    LET $call = |$status: int, $headers: object, $body: any| fn::connect_op_acuity_v0_user_whoami_response({ response: { status: $status, headers: $headers, body: $body }, input: {}, config: {}, language: "fr" });
    RETURN fn::connect_op_acuity_v0_user_whoami_request({ input: {}, config: {}, account: {}, language: "fr" })
            == { method: "GET", path: ["me"], auth: "default" }
        AND ($call(200, {}, { id: 432, email: "agenda@exemple.test", name: "Camille" })).data == { output: { account_id: "432", account_label: "agenda@exemple.test" } }
        AND ($call(200, {}, { id: 432, name: "Camille" })).data.output.account_label = "Camille"
        AND ($call(200, {}, { id: 432 })).data.output.account_label = "432"
        AND ($call(200, {}, { id: "432", email: "agenda@exemple.test" })).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(200, {}, "")).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(204, {}, "")).error.code = "CONNECT_REMOTE_REJECTED"
        AND ($call(401, {}, {})).error.details == { status: 401 }
        AND ($call(429, { "retry-after": "2" }, {})).error.details == { status: 429, retry_after: "2" }
        AND ($call(429, { "retry-after": "une attente trop longue" }, {})).error.details == { status: 429 }
        AND ($call(502, {}, "")).error.code = "CONNECT_REMOTE_UNAVAILABLE";
};

-- test: erreurs : classe et détails lus dans le statut, corps jamais recopié
-- en tant que: runner
{
    LET $err = |$status: int| fn::connect_op_acuity_v0_error({ response: { status: $status, headers: {}, body: { message: "personne@exemple.test" } }, language: "fr" }).error;
    RETURN ($err(429)).code = "CONNECT_REMOTE_RATE_LIMITED" AND ($err(429)).details == { status: 429 }
        AND ($err(401)).code = "CONNECT_REMOTE_AUTH_FAILED"
        AND ($err(503)).code = "CONNECT_REMOTE_UNAVAILABLE"
        AND ($err(422)).code = "CONNECT_REMOTE_REJECTED" AND ($err(422)).details == { status: 422 };
};
