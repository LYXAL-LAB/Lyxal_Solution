-- lyxal-test: assertions
-- Connecteur Jotform (lot C8 c) : fonctions propres jouées sous l'identité sans droits des
-- fonctions de connecteurs (« qui suis-je », erreurs) ; refus rendus dans
-- un 200, fichiers et signatures des répondants retirés, champs de formulaire imbriqués.
-- connecteurs: jotform
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : en-tête, moyens, essai, services, opérations, exclusions, secrets retirés
-- en tant que: runner
{
    LET $pkg = fn::test_connector_jotform();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    RETURN $pkg.header.id = "jotform" AND $pkg.header.version = "0.1.0"
        AND array::len($pkg.operations) = 38 AND array::len($pkg.header.services) = 6
        AND array::len(array::filter($pkg.operations, |$o| $o.effect = "read")) = 21
        AND $pkg.header.test.operation = "user_whoami" AND $pkg.header.whoami.operation = "user_whoami"
        AND ($op("user_whoami")).functions == { request: true, response: true } AND ($op("user_whoami")).http IS NONE
        AND $pkg.header.auth == [{ kind: "api_key_header", apply: "api_key_header", header: "apikey" }]
        AND $pkg.header.base_url = "https://{region}.jotform.com" AND $pkg.header.address_labels.region.source = "config"
        AND !$pkg.header.triggers
        -- Clé d'API : jamais dans l'adresse
        AND array::all($pkg.operations, |$o| $o.http.query IS NONE OR object::keys($o.http.query) CONTAINSNONE ["apiKey", "apikey", "APIKEY"])
        AND ($op("form_file_list")).output.redact CONTAINS "url"
        AND array::all(["question_list", "question_get", "form_property_list"], |$id| ($op($id)).output.redact CONTAINSALL ["password", "secret", "token", "apiKey"])
        AND $pkg.operations.id CONTAINSNONE ["webhook_list", "webhook_create", "user_settings_get"];
};

-- test: réponses d'un formulaire : pages, fichiers et signatures retirés, refus dans un 200
-- en tant que: runner
{
    LET $answers = {
        a: { type: "control_fullname", text: "Nom", answer: { first: "Camille" }, prettyFormat: "Camille" },
        b: { type: "control_fileupload", text: "Plan", answer: ["https://exemple.test/plan.png"], prettyFormat: "plan" },
        c: { type: "control_signature", text: "Signature", answer: "data:image/png;base64,AAAA" },
        d: { type: "control_widget", text: "Photo", answer: "https://exemple.test/widget-uploads/photo.png" }
    };
    LET $clean = {
        a: { type: "control_fullname", text: "Nom", answer: { first: "Camille" }, prettyFormat: "Camille" },
        b: { type: "control_fileupload", text: "Plan", answer_withheld: true },
        c: { type: "control_signature", text: "Signature", answer_withheld: true },
        d: { type: "control_widget", text: "Photo", answer_withheld: true }
    };
    LET $asked = { form_id: "25", limit: 1 };
    LET $first = fn::connect_op_jotform_v0_form_submission_list_request({ input: $asked, config: {}, account: {}, language: "fr" });
    LET $list = |$body: any| fn::connect_op_jotform_v0_form_submission_list_response({ response: { status: 200, headers: {}, body: $body }, input: $asked, language: "fr" });
    LET $page = $list({ responseCode: 200, content: [{ id: "1", answers: $answers }] });
    LET $second = fn::connect_op_jotform_v0_form_submission_list_request({ input: $asked, config: {}, account: {}, page: $page.data.next, language: "fr" });
    LET $one = |$body: any| fn::connect_op_jotform_v0_submission_get_response({ response: { status: 200, headers: {}, body: $body }, input: { submission_id: "1" }, language: "fr" });
    RETURN $first == { method: "GET", path: ["form", "25", "submissions"], query: { limit: "1", offset: "0" }, auth: "default" }
        AND $page.data == { output: { submissions: [{ id: "1", answers: $clean }] }, next: { offset: 1 } }
        AND $second.query == { limit: "1", offset: "1" }
        AND !($list({ responseCode: 200, content: [] })).data.next
        AND ($one({ responseCode: 200, content: { id: "1", answers: $answers } })).data.output == { id: "1", answers: $clean }
        -- Refus rendu dans une réponse 200 : jamais un succès
        AND ($list({ responseCode: 404, message: "personne@exemple.test", content: "" })).error.code = "CONNECT_REMOTE_REJECTED"
        AND ($one({ responseCode: 404, content: "" })).error.code = "CONNECT_REMOTE_REJECTED"
        AND ($list({ responseCode: 200, content: "" })).error.code = "CONNECT_RESPONSE_INVALID";
};

-- test: réponses du compte entier et réponse seule : requêtes, aides communes, réponse sans questions
-- en tant que: runner
{
    LET $asked = { limit: 2, offset: 4, filter: "{}", orderby: "created_at" };
    LET $rows = [{ id: "1", answers: { a: { type: "control_signature", answer: "data:image/png;base64,AAAA" } } }, { id: "2", answers: [] }];
    LET $answer = { response: { status: 200, headers: {}, body: { responseCode: 200, content: $rows } }, input: $asked, page: { offset: 6 }, language: "fr" };
    LET $list = fn::connect_op_jotform_v0_submission_list_response($answer);
    RETURN fn::connect_op_jotform_v0_submission_list_request({ input: $asked, config: {}, account: {}, language: "fr" })
            == { method: "GET", path: ["user", "submissions"], query: { limit: "2", offset: "4", filter: "{}", orderby: "created_at" }, auth: "default" }
        AND fn::connect_op_jotform_v0_submissions_request({ input: {}, page: { offset: 100 } }, ["user", "submissions"]).query == { limit: "100", offset: "100" }
        AND fn::connect_op_jotform_v0_submission_get_request({ input: { submission_id: "1" }, config: {}, account: {}, language: "fr" })
            == { method: "GET", path: ["submission", "1"], auth: "default" }
        AND $list.data == { output: { submissions: [{ id: "1", answers: { a: { type: "control_signature", answer_withheld: true } } }, { id: "2", answers: [] }] }, next: { offset: 8 } }
        AND fn::connect_op_jotform_v0_submissions_response($answer) == $list
        AND fn::connect_op_jotform_v0_submission_clean({ id: "2" }) == { id: "2" }
        AND fn::connect_op_jotform_v0_submission_list_response({ response: { status: 401, headers: {}, body: {} }, input: {}, language: "fr" }).error.code = "CONNECT_REMOTE_AUTH_FAILED";
};

-- test: opérations déclarées : question modifiée, formulaires page par page, refus dans un 200
-- en tant que: runner
{
    LET $op = |$id: string| array::find(fn::test_connector_jotform().operations, |$o| $o.id = $id);
    LET $update = $op("question_update");
    LET $sent = fn::connect_declared_request($update, { input: { form_id: "25", question_id: "4", question: { text: "Quelle date ?" } }, config: {}, account: {}, language: "fr" });
    LET $list = $op("form_list");
    LET $answer = |$body: any| fn::connect_declared_response($list, { response: { status: 200, headers: {}, body: $body }, input: { limit: 1 }, language: "fr" });
    LET $page = $answer({ responseCode: 200, content: [{ id: "25" }] });
    LET $second = fn::connect_declared_request($list, { input: { limit: 1 }, config: {}, account: {}, page: $page.data.next, language: "fr" });
    LET $refused = $answer({ responseCode: 401, message: "personne@exemple.test", content: "" });
    RETURN $sent.path == ["form", "25", "question", "4"] AND $sent.body == { encoder: "form_brackets", value: { question: { text: "Quelle date ?" } } }
        AND $page.data.next == { offset: 1 } AND $second.query == { limit: "1", offset: "1" }
        AND $refused.error.code = "CONNECT_REMOTE_REJECTED" AND $refused.error.details == { status: 200, provider_code: "401" }
        AND !fn::connect_input_check({ limit: 0 }, $list.input).valid;
};

-- test: user_whoami : requête, compte, libellés de repli, erreurs
-- en tant que: runner
{
    LET $call = |$status: int, $headers: object, $body: any| fn::connect_op_jotform_v0_user_whoami_response({ response: { status: $status, headers: $headers, body: $body }, input: {}, config: {}, language: "fr" });
    LET $doc = |$id: any, $name: any| { responseCode: 200, content: { username: $id, name: $name, email: "personne@exemple.test" } };
    RETURN fn::connect_op_jotform_v0_user_whoami_request({ input: {}, config: {}, account: {}, language: "fr" })
            == { method: "GET", path: ["user"], auth: "default" }
        AND ($call(200, {}, $doc("AAAA", "Camille Exemple"))).data == { output: { account_id: "AAAA", account_label: "Camille Exemple" } }
        AND ($call(200, {}, $doc("AAAA", NONE))).data.output.account_label = "AAAA"
        AND ($call(200, {}, $doc("AAAA", string::repeat("x", 201)))).data.output.account_label = "AAAA"
        AND ($call(200, {}, { responseCode: 401, content: "" })).error.code = "CONNECT_REMOTE_REJECTED"
        AND ($call(200, {}, $doc(NONE, "Camille Exemple"))).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(200, {}, $doc(string::repeat("c", 129), "Camille Exemple"))).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(200, {}, "")).error.code = "CONNECT_REMOTE_REJECTED"
        AND ($call(204, {}, "")).error.code = "CONNECT_REMOTE_REJECTED"
        AND ($call(401, {}, {})).error.details == { status: 401 }
        AND ($call(429, { "retry-after": "2" }, {})).error.details == { status: 429, retry_after: "2" }
        AND ($call(429, { "retry-after": "une attente trop longue" }, {})).error.details == { status: 429 }
        AND ($call(502, {}, "")).error.code = "CONNECT_REMOTE_UNAVAILABLE";
};

-- test: erreurs : classe et détails lus dans le statut, corps jamais recopié
-- en tant que: runner
{
    LET $err = |$status: int| fn::connect_op_jotform_v0_error({ response: { status: $status, headers: {}, body: { message: "personne@exemple.test" } }, language: "fr" }).error;
    RETURN ($err(429)).code = "CONNECT_REMOTE_RATE_LIMITED" AND ($err(429)).details == { status: 429 }
        AND ($err(401)).code = "CONNECT_REMOTE_AUTH_FAILED"
        AND ($err(503)).code = "CONNECT_REMOTE_UNAVAILABLE"
        AND ($err(422)).code = "CONNECT_REMOTE_REJECTED" AND ($err(422)).details == { status: 422 };
};
