-- lyxal-test: assertions
-- Connecteur Twilio (lot C9 a) : fonctions propres jouées sous l'identité sans droits des
-- fonctions de connecteurs (« qui suis-je », erreurs) ; message envoyé en
-- formulaire, page suivante par adresse relative, codes de vérification absents, adresses de
-- rappel déclarées retirées, webhook signé.
-- connecteurs: twilio
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : en-tête, moyens, essai, services, opérations, exclusions, secrets retirés
-- en tant que: runner
{
    LET $pkg = fn::test_connector_twilio();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    RETURN $pkg.header.id = "twilio" AND $pkg.header.version = "0.1.0"
        AND array::len($pkg.operations) = 150 AND array::len($pkg.header.services) = 9
        AND array::len(array::filter($pkg.operations, |$o| $o.effect = "read")) = 88
        AND $pkg.header.test.operation = "account_whoami" AND $pkg.header.whoami.operation = "account_whoami"
        AND ($op("account_whoami")).functions == { request: true, response: true } AND ($op("account_whoami")).http IS NONE
        AND $pkg.header.auth == [{ kind: "basic", apply: "basic" }]
        AND $pkg.header.base_url = "https://api.twilio.com/2010-04-01/Accounts/{account_sid}" AND $pkg.header.address_labels.account_sid.source = "config"
        AND $pkg.header.hosts.exact CONTAINSALL ["api.twilio.com", "verify.twilio.com", "messaging.twilio.com", "lookups.twilio.com"]
        AND $pkg.header.triggers[0].signature == { header: "x-twilio-signature", algorithm: "sha1", encoding: "base64", content: "url+sorted_params" }
        AND $pkg.header.triggers[0].body_format = "form" AND fn::connect_trigger_problems($pkg.header.triggers[0]) == []
        -- Adresses de rappel d'un numéro, d'un service ou d'une application : jamais rendues ni saisies
        AND array::all(["phone_number_list", "phone_number_get", "phone_number_buy"], |$id| ($op($id)).output.redact CONTAINSALL ["voice_url", "sms_url", "status_callback"])
        AND array::all($pkg.operations, |$o| object::keys($o.input.fields) CONTAINSNONE ["voice_url", "sms_url", "status_callback", "sip_auth_password", "custom_code", "code"])
        -- Clés, sous-comptes (auth_token), contrôle d'un code reçu par une personne
        AND $pkg.operations.id CONTAINSNONE ["key_create", "subaccount_create", "account_get", "verification_check", "access_token_create", "token_create"];
};

-- test: opérations déclarées : message envoyé, pages suivantes, hôtes propres, entrées et refus
-- en tant que: runner
{
    LET $op = |$id: string| array::find(fn::test_connector_twilio().operations, |$o| $o.id = $id);
    LET $ask = |$o: object, $given: object, $page: any| fn::connect_declared_request($o, { input: $given, config: { account_sid: "AC00000000000000000000000000000000" }, account: {}, page: $page, language: "fr" });
    LET $read = |$o: object, $given: object, $status: int, $headers: object, $body: any| fn::connect_declared_response($o, { response: { status: $status, headers: $headers, body: $body }, input: $given, language: "fr" });
    LET $send = $op("message_create");
    LET $new = { to: "+33600000000", from: "+33900000000", body: "Bonjour" };
    LET $sent = $ask($send, $new, NONE);
    LET $list = $op("message_list");
    LET $page = $read($list, {}, 200, {}, { messages: [{ sid: "SM1" }], next_page_uri: "/2010-04-01/Accounts/AC0/Messages.json?Page=1" });
    LET $start = $op("verification_start");
    RETURN fn::connect_input_check($new, $send.input).valid
        AND $sent.method = "POST" AND $sent.path == ["Messages.json"] AND $sent.body.form == { To: "+33600000000", From: "+33900000000", Body: "Bonjour" }
        AND $page.data == { output: { messages: [{ sid: "SM1" }] }, next: { url: "/2010-04-01/Accounts/AC0/Messages.json?Page=1" } }
        AND !($read($list, {}, 200, {}, { messages: [], next_page_uri: NULL })).data.next
        AND ($ask($list, { date_sent_after: "2026-01-15" }, NONE)).query == { "DateSent>": "2026-01-15" }
        AND $start.http.base_url = "https://verify.twilio.com" AND $start.effect = "write"
        AND !fn::connect_input_check(object::extend($new, { status_callback: "https://exemple.test" }), $send.input).valid
        AND !fn::connect_input_check({ body: "Bonjour" }, $send.input).valid
        AND ($read($send, {}, 400, {}, { code: 21211, message: "+33600000000", status: 400 })).error.details == { status: 400, provider_code: "21211" };
};

-- test: account_whoami : requête, compte, libellés de repli, erreurs
-- en tant que: runner
{
    LET $call = |$status: int, $headers: object, $body: any| fn::connect_op_twilio_v0_account_whoami_response({ response: { status: $status, headers: $headers, body: $body }, input: {}, config: {}, language: "fr" });
    LET $doc = |$id: any, $name: any| { account_sid: $id, balance: "12.5", currency: "EUR" };
    RETURN fn::connect_op_twilio_v0_account_whoami_request({ input: {}, config: {}, account: {}, language: "fr" })
            == { method: "GET", path: ["Balance.json"], auth: "default" }
        AND ($call(200, {}, $doc("AAAA", "Camille Exemple"))).data == { output: { account_id: "AAAA", account_label: "AAAA" } }
        AND ($call(200, {}, $doc("AAAA", NONE))).data.output.account_label = "AAAA"
        AND ($call(200, {}, $doc("AAAA", string::repeat("x", 201)))).data.output.account_label = "AAAA"
        AND ($call(200, {}, $doc(NONE, "Camille Exemple"))).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(200, {}, $doc(string::repeat("c", 35), "Camille Exemple"))).error.code = "CONNECT_RESPONSE_INVALID"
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
    LET $err = |$status: int| fn::connect_op_twilio_v0_error({ response: { status: $status, headers: {}, body: { message: "personne@exemple.test" } }, language: "fr" }).error;
    RETURN ($err(429)).code = "CONNECT_REMOTE_RATE_LIMITED" AND ($err(429)).details == { status: 429 }
        AND ($err(401)).code = "CONNECT_REMOTE_AUTH_FAILED"
        AND ($err(503)).code = "CONNECT_REMOTE_UNAVAILABLE"
        AND ($err(422)).code = "CONNECT_REMOTE_REJECTED" AND ($err(422)).details == { status: 422 };
};
