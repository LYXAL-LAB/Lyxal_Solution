-- lyxal-test: assertions
-- Connecteur Intercom (lot C10 a) : fonctions propres jouées sous l'identité sans droits des
-- fonctions de connecteurs (« qui suis-je », erreurs) ; contact créé, conversations suivies par
-- curseur, adresses signées des pièces jointes et des appels déclarées retirées.
-- connecteurs: intercom
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : en-tête, moyens, essai, services, opérations, exclusions, secrets retirés
-- en tant que: runner
{
    LET $pkg = fn::test_connector_intercom();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    RETURN $pkg.header.id = "intercom" AND $pkg.header.version = "0.1.0"
        AND array::len($pkg.operations) = 213 AND array::len($pkg.header.services) = 7 AND array::len(array::filter($pkg.operations, |$o| $o.effect = "read")) = 104
        AND $pkg.header.test.operation = "user_whoami" AND $pkg.header.whoami.operation = "user_whoami"
        AND ($op("user_whoami")).functions == { request: true, response: true } AND ($op("user_whoami")).http IS NONE
        AND $pkg.header.auth.kind == ["bearer", "oauth2_code"] AND $pkg.header.auth[1].default_scopes == [] AND $pkg.header.auth[1].offered_scopes == []
        AND $pkg.header.base_url = "https://{region.api}" AND object::keys($pkg.header.address_labels.region.hosts) == ["au", "eu", "us"] AND $pkg.header.address_labels.region.hosts.eu == { api: "api.eu.intercom.io", app: "app.eu.intercom.com" } AND $pkg.header.triggers == [{ id: "events", kind: "webhook_manual", verification: "hmac", signature: { header: "x-hub-signature", prefix: "sha1=", algorithm: "sha1", content: "body" }, secret: "supplied", handshake: "head_ok", event_id: "/id", event_type: "/topic", labels: { name: "connect.intercom.events" } }] AND fn::connect_trigger_problems($pkg.header.triggers[0]) == []
        AND array::all($pkg.operations, |$o| $o.id = "user_whoami" OR $o.http.headers["intercom-version"] = "2.19")
        -- Adresses signées : pièces jointes, fichiers d'un ticket, enregistrement et transcription d'un appel
        AND array::all(["conversation_list", "conversation_get", "ticket_create"], |$id| ($op($id)).output.redact CONTAINS "/**/attachments/*/url")
        AND ($op("call_get")).output.redact CONTAINSALL ["recording_url", "transcription_url", "fin_recording_url", "fin_transcription_url"];
};

-- test: opérations déclarées : requêtes, listes suivies, entrées et refus
-- en tant que: runner
{
    LET $op = |$id: string| array::find(fn::test_connector_intercom().operations, |$o| $o.id = $id);
    LET $ask = |$o: object, $given: object, $page: any| fn::connect_declared_request($o, { input: $given, config: {}, account: {}, page: $page, language: "fr" });
    LET $read = |$o: object, $given: object, $status: int, $body: any| fn::connect_declared_response($o, { response: { status: $status, headers: {}, body: $body }, input: $given, language: "fr" });
    LET $create = $op("contact_create");
    LET $given = { role: "user", email: "camille@exemple.test" };
    LET $sent = $ask($create, $given, NONE);
    LET $list = $op("conversation_list");
    LET $page = $read($list, {}, 200, { type: "conversation.list", conversations: [{ id: "608" }], pages: { next: { starting_after: "suite" } } });
    RETURN fn::connect_input_check($given, $create.input).valid
        AND $sent.method = "POST" AND $sent.path == ["contacts"] AND $sent.body.json == $given AND $sent.headers["intercom-version"] = "2.19"
        AND $page.data.output == { conversations: [{ id: "608" }] } AND ($ask($list, {}, $page.data.next)).query.starting_after = "suite"
        AND !($read($list, {}, 200, { conversations: [], pages: { next: NULL } })).data.next
        AND !fn::connect_input_check({}, ($op("conversation_get")).input).valid
        AND ($read($create, $given, 422, { type: "error.list", errors: [{ code: "parameter_invalid", message: "personne@exemple.test" }] })).error.details == { status: 422, provider_code: "parameter_invalid" };
};

-- test: user_whoami : requête, compte, libellés de repli, erreurs
-- en tant que: runner
{
    LET $call = |$status: int, $headers: object, $body: any| fn::connect_op_intercom_v0_user_whoami_response({ response: { status: $status, headers: $headers, body: $body }, input: {}, config: {}, language: "fr" });
    RETURN fn::connect_op_intercom_v0_user_whoami_request({ input: {}, config: {}, account: {}, language: "fr" })
            == { method: "GET", path: ["me"], headers: { "intercom-version": "2.19" }, auth: "default" }
        AND ($call(200, {}, { id: "1", email: "camille@exemple.test", app: { id_code: "esp", name: "Atelier Exemple" } })).data == { output: { account_id: "esp", account_label: "Atelier Exemple" } }
        AND ($call(200, {}, { app: { id_code: "esp" } })).data.output.account_label = "esp"
        AND ($call(200, {}, { id: "1", app: { name: "Atelier Exemple" } })).error.code = "CONNECT_RESPONSE_INVALID"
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
    LET $err = |$status: int| fn::connect_op_intercom_v0_error({ response: { status: $status, headers: {}, body: { message: "personne@exemple.test" } }, language: "fr" }).error;
    RETURN ($err(429)).code = "CONNECT_REMOTE_RATE_LIMITED" AND ($err(429)).details == { status: 429 }
        AND ($err(401)).code = "CONNECT_REMOTE_AUTH_FAILED"
        AND ($err(503)).code = "CONNECT_REMOTE_UNAVAILABLE"
        AND ($err(422)).code = "CONNECT_REMOTE_REJECTED" AND ($err(422)).details == { status: 422 };
};
