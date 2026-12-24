-- lyxal-test: assertions
-- Connecteur Typeform (lot C8 c) : fonctions propres jouées sous l'identité sans droits des
-- fonctions de connecteurs (« qui suis-je », erreurs) ; formulaire créé,
-- réponses page par page, fichiers des répondants et secret d'un webhook déclarés retirés.
-- connecteurs: typeform
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : en-tête, moyens, essai, services, opérations, exclusions, secrets retirés
-- en tant que: runner
{
    LET $pkg = fn::test_connector_typeform();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    RETURN $pkg.header.id = "typeform" AND $pkg.header.version = "0.1.0"
        AND array::len($pkg.operations) = 38 AND array::len($pkg.header.services) = 8
        AND array::len(array::filter($pkg.operations, |$o| $o.effect = "read")) = 18
        AND $pkg.header.test.operation = "account_whoami" AND $pkg.header.whoami.operation = "account_whoami"
        AND ($op("account_whoami")).functions == { request: true, response: true } AND ($op("account_whoami")).http IS NONE
        AND $pkg.header.auth.kind == ["bearer", "oauth2_code"] AND $pkg.header.auth[1].pkce = "none"
        AND $pkg.header.triggers[0].signature == { header: "typeform-signature", prefix: "sha256=", encoding: "base64" } AND $pkg.header.triggers[0].secret = "supplied"
        -- Fichiers des répondants, secret et adresse de rappel d'un webhook
        AND array::all(["response_list", "response_search"], |$id| ($op($id)).output.redact CONTAINSALL ["file_url", "file_urls", "video_url", "audio_url"])
        AND array::all(["webhook_list", "webhook_get"], |$id| ($op($id)).output.redact CONTAINSALL ["secret", "url"])
        AND $pkg.operations.id CONTAINSNONE ["webhook_set", "webhook_create", "video_create"];
};

-- test: opérations déclarées : formulaire créé, réponses page par page, listes par numéro, refus
-- en tant que: runner
{
    LET $op = |$id: string| array::find(fn::test_connector_typeform().operations, |$o| $o.id = $id);
    LET $create = $op("form_create");
    LET $sent = fn::connect_declared_request($create, { input: { title: "Avis" }, config: {}, account: {}, language: "fr" });
    LET $list = $op("response_list");
    LET $asked = { form_id: "abc", page_size: 2 };
    LET $answer = |$items: array| fn::connect_declared_response($list, { response: { status: 200, headers: {}, body: { total_items: 3, page_count: 2, items: $items } }, input: $asked, language: "fr" });
    LET $page = $answer([{ token: "r3" }, { token: "r2" }]);
    LET $second = fn::connect_declared_request($list, { input: $asked, config: {}, account: {}, page: $page.data.next, language: "fr" });
    LET $forms = $op("form_list");
    LET $count = |$n: int| (fn::connect_declared_response($forms, { response: { status: 200, headers: {}, body: { total_items: $n, items: [{ id: "abc" }] } }, input: { page_size: 200 }, language: "fr" })).data.next;
    LET $refused = fn::connect_declared_response($create, { response: { status: 400, headers: {}, body: { code: "VALIDATION_ERROR", description: "personne@exemple.test" } }, input: {}, language: "fr" });
    RETURN $sent.method = "POST" AND $sent.path == ["forms"] AND $sent.body.json == { title: "Avis" }
        AND $page.data.output == { responses: [{ token: "r3" }, { token: "r2" }] } AND $page.data.next == { before: "r2" }
        AND $second.path == ["forms", "abc", "responses"] AND $second.query == { page_size: "2", before: "r2" }
        AND !($answer([])).data.next
        -- Filtre inverse du curseur : jamais offert avec lui
        AND !fn::connect_input_check({ form_id: "abc", after: "r1" }, $list.input).valid
        AND $count(201) == { page: 2 } AND !$count(200)
        AND !fn::connect_input_check({ page_size: 201 }, $forms.input).valid
        AND ($op("response_search")).effect = "read"
        AND $refused.error.details == { status: 400, provider_code: "VALIDATION_ERROR" };
};

-- test: response_list : plusieurs valeurs en un texte à virgules, valeurs de response_type contrôlées
-- en tant que: runner
{
    LET $list = array::find(fn::test_connector_typeform().operations, |$o| $o.id = "response_list");
    LET $asked = { form_id: "abc", page_size: 2, response_type: "completed,partial", fields: "champ1,champ2" };
    RETURN fn::connect_input_check($asked, $list.input).valid
        AND (fn::connect_declared_request($list, { input: $asked, config: {}, account: {}, language: "fr" })).query
            == { page_size: "2", response_type: "completed,partial", fields: "champ1,champ2" }
        AND !fn::connect_input_check({ form_id: "abc", response_type: "completed,inconnu" }, $list.input).valid
        AND !fn::connect_input_check({ form_id: "abc", fields: ["champ1"] }, $list.input).valid;
};

-- test: account_whoami : requête, compte, libellés de repli, erreurs
-- en tant que: runner
{
    LET $call = |$status: int, $headers: object, $body: any| fn::connect_op_typeform_v0_account_whoami_response({ response: { status: $status, headers: $headers, body: $body }, input: {}, config: {}, language: "fr" });
    LET $doc = |$id: any, $name: any| { email: $id, alias: $name, language: "fr" };
    RETURN fn::connect_op_typeform_v0_account_whoami_request({ input: {}, config: {}, account: {}, language: "fr" })
            == { method: "GET", path: ["me"], auth: "default" }
        AND ($call(200, {}, $doc("AAAA", "Camille Exemple"))).data == { output: { account_id: "AAAA", account_label: "Camille Exemple" } }
        AND ($call(200, {}, $doc("AAAA", NONE))).data.output.account_label = "AAAA"
        AND ($call(200, {}, $doc("AAAA", string::repeat("x", 201)))).data.output.account_label = "AAAA"
        AND ($call(200, {}, $doc(NONE, "Camille Exemple"))).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(200, {}, $doc(string::repeat("c", 255), "Camille Exemple"))).error.code = "CONNECT_RESPONSE_INVALID"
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
    LET $err = |$status: int| fn::connect_op_typeform_v0_error({ response: { status: $status, headers: {}, body: { message: "personne@exemple.test" } }, language: "fr" }).error;
    RETURN ($err(429)).code = "CONNECT_REMOTE_RATE_LIMITED" AND ($err(429)).details == { status: 429 }
        AND ($err(401)).code = "CONNECT_REMOTE_AUTH_FAILED"
        AND ($err(503)).code = "CONNECT_REMOTE_UNAVAILABLE"
        AND ($err(422)).code = "CONNECT_REMOTE_REJECTED" AND ($err(422)).details == { status: 422 };
};
