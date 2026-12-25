-- lyxal-test: assertions
-- Connecteur Tally (lot C11 b) : fonctions propres jouées sous l'identité sans droits des
-- fonctions de connecteurs (« qui suis-je », erreurs) ; opérations déclarées, champs secrets
-- retirés et opérations exclues.
-- connecteurs: tally
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : en-tête, moyen, essai, services, opérations, exclusions, secrets retirés
-- en tant que: runner
{
    LET $pkg = fn::test_connector_tally();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    RETURN $pkg.header.id = "tally" AND $pkg.header.version = "0.1.0"
        AND array::len($pkg.operations) = 29 AND array::len($pkg.header.services) = 6
        AND array::len(array::filter($pkg.operations, |$o| $o.effect = "read")) = 16
        AND $pkg.header.test.operation = "user_whoami" AND $pkg.header.whoami.operation = "user_whoami"
        AND $pkg.header.auth.kind == ["bearer"]
        AND $pkg.header.triggers.id == ["events"] AND $pkg.header.triggers[0].verification = "hmac" AND $pkg.header.triggers[0].signature == { header: "tally-signature", content: "body", encoding: "base64" } AND $pkg.header.triggers[0].secret = "supplied"
        AND ($op("webhook_list")).output.redact CONTAINSALL ["signingSecret", "httpHeaders", "url"]
        AND ($op("form_get")).output.redact CONTAINS "password"
        AND ($op("form_submission_get")).output.redact CONTAINSALL ["pdfUrl", "previewUrl", "formattedAnswer", "/**/answer/*/url"]
        AND $pkg.operations.id CONTAINSNONE ["webhook_create", "webhook_update", "api_key_create"];
};

-- test: opérations déclarées : requête, version de l'API, mot de passe d'un formulaire refusé
-- en tant que: runner
{
    LET $op = |$id: string| array::find(fn::test_connector_tally().operations, |$o| $o.id = $id);
    LET $sent = fn::connect_declared_request($op("form_get"), { input: { form_id: "abc" }, config: {}, account: {}, language: "fr" });
    LET $rename = $op("form_update");
    LET $refused = fn::connect_declared_response($op("form_get"), { response: { status: 403, headers: {}, body: { message: "personne@exemple.test" } }, input: {}, language: "fr" });
    RETURN $sent.method = "GET" AND $sent.path == ["forms", "abc"] AND $sent.headers["tally-version"] = "2025-02-01"
        AND fn::connect_input_check({ form_id: "abc", name: "Contact" }, $rename.input).valid
        AND !fn::connect_input_check({ form_id: "abc", settings: { password: "mot-exemple" } }, $rename.input).valid
        AND $refused.error.code = "CONNECT_REMOTE_REJECTED" AND !string::contains(<string> $refused.error.details, "personne@exemple.test");
};

-- test: user_whoami : requête, compte, libellé de repli, aucune adresse rendue, erreurs
-- en tant que: runner
{
    LET $call = |$status: int, $body: any| fn::connect_op_tally_v0_user_whoami_response({ response: { status: $status, headers: {}, body: $body }, input: {}, config: {}, language: "fr" });
    LET $doc = |$id: any, $name: any| { id: $id, fullName: $name, email: "camille@exemple.test" };
    RETURN fn::connect_op_tally_v0_user_whoami_request({ input: {}, config: {}, account: {}, language: "fr" })
            == { method: "GET", path: ["users", "me"], headers: { "tally-version": "2025-02-01" }, auth: "default" }
        AND ($call(200, $doc("abc", "Camille Exemple"))).data == { output: { account_id: "abc", account_label: "Camille Exemple" } }
        AND ($call(200, $doc("abc", NONE))).data.output.account_label = "abc"
        AND ($call(200, $doc(NONE, "Camille Exemple"))).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(401, {})).error.code = "CONNECT_REMOTE_AUTH_FAILED";
};

-- test: erreurs : classe et détails lus dans le statut, corps jamais recopié
-- en tant que: runner
{
    LET $err = |$status: int, $headers: object| fn::connect_op_tally_v0_error({ response: { status: $status, headers: $headers, body: { message: "personne@exemple.test" } }, language: "fr" }).error;
    RETURN ($err(429, { "retry-after": "2" })).code = "CONNECT_REMOTE_RATE_LIMITED" AND ($err(429, { "retry-after": "2" })).details == { status: 429, retry_after: "2" }
        AND ($err(429, { "retry-after": "une attente trop longue" })).details == { status: 429 }
        AND ($err(401, {})).code = "CONNECT_REMOTE_AUTH_FAILED"
        AND ($err(503, {})).code = "CONNECT_REMOTE_UNAVAILABLE"
        AND ($err(422, {})).code = "CONNECT_REMOTE_REJECTED" AND ($err(422, {})).details == { status: 422 };
};
