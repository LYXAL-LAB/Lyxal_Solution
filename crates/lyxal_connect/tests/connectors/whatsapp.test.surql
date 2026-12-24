-- lyxal-test: assertions
-- Connecteur whatsapp : fonctions propres jouées sous l'identité sans droits des fonctions de
-- connecteurs (« qui suis-je » de l'utilisateur du jeton, erreurs de la Graph API) ; opérations
-- déclarées : version de l'API fixée dans le chemin, envoi d'un média en multipart/form-data,
-- erreurs au style meta.
-- connecteurs: whatsapp
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : en-tête, moyen, essai et « qui suis-je », webhook saisi, opérations déclarées
-- en tant que: runner
{
    LET $pkg = fn::test_connector_whatsapp();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    RETURN $pkg.header.id = "whatsapp" AND $pkg.header.base_url = "https://graph.facebook.com"
        AND $pkg.header.auth.kind == ["bearer"]
        AND $pkg.header.test.operation = "me_whoami" AND $pkg.header.whoami.operation = "me_whoami"
        AND $pkg.header.triggers.id == ["events"] AND $pkg.header.triggers[0].kind = "webhook_manual"
        AND $pkg.header.triggers[0].handshake = "meta_hub_challenge" AND $pkg.header.triggers[0].signature.header = "x-hub-signature-256"
        AND $pkg.operations.id CONTAINSALL ["me_whoami", "media_upload", "message_send", "flow_create"]
        AND ($op("media_upload")).http.path == ["v23.0", "input.phone_number_id", "media"]
        AND ($op("media_upload")).http.body.encoder = "multipart_form_data"
        AND ($op("message_send")).errors == { style: "meta" };
};

-- test: opérations déclarées : chemin versionné, envoi d'un média, erreurs au style meta
-- en tant que: runner
{
    LET $media = array::find(fn::test_connector_whatsapp().operations, |$o| $o.id = "media_upload");
    LET $request = fn::connect_declared_request($media, { input: { phone_number_id: "1234567890", filename: "a.gif", content_type: "image/gif", content_base64: "R0lGODlh" }, config: {}, account: {}, language: "fr" });
    LET $fail = |$status: int, $body: any| fn::connect_declared_response($media, { response: { status: $status, headers: {}, body: $body }, input: {}, language: "fr" });
    RETURN $request.path == ["v23.0", "1234567890", "media"] AND $request.body.encoder = "multipart_form_data"
        AND ($fail(400, { error: { code: 131056, message: "Pair rate limit hit" } })).error.code = "CONNECT_REMOTE_RATE_LIMITED"
        AND ($fail(400, { error: { code: 190 } })).error.code = "CONNECT_REMOTE_AUTH_FAILED"
        AND ($fail(403, { error: { code: 200 } })).error.code = "CONNECT_SCOPE_MISSING"
        AND ($fail(400, { error: { code: 100 } })).error.details == { status: 400, provider_code: "100" };
};

-- test: me_whoami : requête, compte (nom, sinon identifiant), erreurs (jeton, débit, permission, indisponibilité, réponse hors contrat)
-- en tant que: runner
{
    LET $call = |$status: int, $headers: object, $body: any| fn::connect_op_whatsapp_v0_me_whoami_response({ response: { status: $status, headers: $headers, body: $body }, input: {}, language: "fr" });
    RETURN fn::connect_op_whatsapp_v0_me_whoami_request({ input: {}, config: {}, account: {}, language: "fr" })
            == { method: "GET", path: ["v23.0", "me"], query: { fields: "id,name" }, auth: "default" }
        AND ($call(200, {}, { id: "1234567890", name: "Utilisateur systeme" })).data == { output: { account_id: "1234567890", account_label: "Utilisateur systeme" } }
        AND ($call(200, {}, { id: "1234567890" })).data.output.account_label = "1234567890"
        AND ($call(200, {}, { id: "abc" })).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(400, {}, { error: { code: 190, type: "OAuthException" } })).error.details == { status: 400, provider_code: "190" }
        AND ($call(400, {}, { error: { code: 190 } })).error.code = "CONNECT_REMOTE_AUTH_FAILED"
        AND ($call(429, { "retry-after": "5" }, { error: { code: 4 } })).error.details == { status: 429, provider_code: "4", retry_after: "5" }
        AND ($call(403, {}, { error: { code: 10 } })).error.code = "CONNECT_SCOPE_MISSING"
        AND ($call(500, {}, {})).error.code = "CONNECT_REMOTE_UNAVAILABLE"
        AND ($call(400, {}, { error: { code: 100 } })).error.code = "CONNECT_REMOTE_REJECTED";
};

-- test: error : débit (429 ou codes de débit), indisponibilité, jeton refusé, permission manquante, autre refus
-- en tant que: runner
{
    LET $e = |$status: int, $headers: object, $body: any| fn::connect_op_whatsapp_v0_error({ response: { status: $status, headers: $headers, body: $body }, language: "fr" }).error;
    RETURN ($e(429, { "retry-after": "5" }, {})).details == { status: 429, retry_after: "5" }
        AND ($e(400, {}, { error: { code: 130429 } })).details == { status: 400, provider_code: "130429" }
        AND ($e(500, {}, {})).code = "CONNECT_REMOTE_UNAVAILABLE"
        AND ($e(400, {}, { error: { code: 190 } })).code = "CONNECT_REMOTE_AUTH_FAILED"
        AND ($e(403, {}, { error: { code: 10 } })).code = "CONNECT_SCOPE_MISSING"
        AND ($e(400, {}, { error: { code: 200 } })).code = "CONNECT_SCOPE_MISSING"
        AND ($e(400, {}, { error: { code: 100 } })).code = "CONNECT_REMOTE_REJECTED"
        AND ($e(400, {}, { error: { code: "100" } })).details == { status: 400 };
};

-- test: liste par curseur after : filtre inverse before absent des entrées, deux pages
-- en tant que: runner
{
    LET $list = array::find(fn::test_connector_whatsapp().operations, |$o| $o.id = "phone_number_list");
    LET $asked = { waba_id: "1234567890", limit: 1 };
    LET $first = fn::connect_declared_response($list, { response: { status: 200, headers: {}, body: { data: [{ id: "1" }], paging: { cursors: { before: "avant", after: "apres" } } } }, input: $asked, language: "fr" });
    LET $second = fn::connect_declared_request($list, { input: $asked, config: {}, account: {}, page: $first.data.next, language: "fr" });
    RETURN fn::connect_input_check($asked, $list.input).valid AND !fn::connect_input_check(object::extend($asked, { before: "avant" }), $list.input).valid
        AND $first.data.next == { after: "apres" } AND $second.query.after = "apres" AND !$second.query.before;
};
