-- lyxal-test: assertions
-- Connecteur Trello (lot C8 a) : fonctions propres jouées sous l'identité sans droits des
-- fonctions de connecteurs (« qui suis-je », erreurs) ; entrées envoyées en
-- paramètres de requête, clé et jeton hors de l'adresse, secrets déclarés retirés.
-- connecteurs: trello
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : en-tête, moyens, débit, essai, déclencheur, services, opérations, secrets retirés
-- en tant que: runner
{
    LET $pkg = fn::test_connector_trello();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    RETURN $pkg.header.id = "trello" AND $pkg.header.version = "0.1.0"
        AND array::len($pkg.operations) = 203 AND array::len($pkg.header.services) = 14
        AND array::len(array::filter($pkg.operations, |$o| $o.effect = "read")) = 104
        AND $pkg.header.test.operation = "member_whoami" AND $pkg.header.whoami.operation = "member_whoami"
        AND ($op("member_whoami")).functions == { request: true, response: true } AND ($op("member_whoami")).http IS NONE
        AND $pkg.header.hosts == { exact: ["api.trello.com"], suffixes: [] }
        -- Clé et jeton dans l'en-tête Authorization, jamais dans l'adresse
        AND $pkg.header.auth[0].kind = "composite_key" AND array::len($pkg.header.auth) = 1
        AND $pkg.header.auth[0].parts == ["api_key", "token"] AND $pkg.header.auth[0].headers[0].name = "authorization"
        AND array::all($pkg.operations, |$o| object::keys($o.http.query ?? {}) CONTAINSNONE ["key", "token", "tokens", "pluginData"])
        AND $pkg.header.rate_limit == { per_second: 10, level: "connection" }
        AND $pkg.header.triggers == [{ id: "events", kind: "webhook_manual", verification: "hmac", signature: { header: "x-trello-webhook", algorithm: "sha1", encoding: "base64", content: "body+url" }, secret: "supplied", handshake: "head_ok", event_id: "/action/id", event_type: "/action/type", labels: { name: "connect.trello.events" } }] AND fn::connect_trigger_problems($pkg.header.triggers[0]) == []
        AND $pkg.operations.id CONTAINSNONE ["webhook_create", "webhook_update", "token_get", "batch_get"]
        AND ($op("webhook_get")).output.redact == ["callbackURL"]
        -- Adresse qui commente une carte au nom de la personne, clés du calendrier et du courriel
        AND ($op("card_get")).output.redact == ["/email"] AND ($op("board_card_list")).output.redact == ["/*/email"]
        AND ($op("board_get")).output.redact CONTAINSALL ["/**/calendarKey", "/**/emailKey", "/**/fullEmail", "/cards/*/email"];
};

-- test: opérations déclarées : carte créée avec une échéance datée et une heure, recherche, entrées refusées
-- en tant que: runner
{
    LET $op = |$id: string| array::find(fn::test_connector_trello().operations, |$o| $o.id = $id);
    LET $create = $op("card_create");
    LET $card = { id_list: "5abbe4b7ddc1b351ef961414", name: "Devis", due: "2027-01-12T10:00:00.000Z", due_complete: false };
    LET $sent = fn::connect_declared_request($create, { input: $card, config: {}, account: {}, language: "fr" });
    LET $read = fn::connect_declared_request($op("board_get"), { input: { id: "dQHqCohZ" }, config: {}, account: {}, language: "fr" });
    LET $search = $op("search");
    LET $refused = fn::connect_declared_response($create, { response: { status: 400, headers: {}, body: "invalid value for idList" }, input: $card, language: "fr" });
    RETURN fn::connect_input_check($card, $create.input).valid
        AND $sent.method = "POST" AND $sent.path == ["cards"] AND $sent.body IS NONE
        AND $sent.query == { idList: "5abbe4b7ddc1b351ef961414", name: "Devis", due: "2027-01-12T10:00:00.000Z", dueComplete: "false" }
        AND $read.path == ["boards", "dQHqCohZ"]
        AND fn::connect_input_check({ query: "devis", id_boards: "mine" }, $search.input).valid
        AND $refused.error.code = "CONNECT_REMOTE_REJECTED" AND $refused.error.details == { status: 400 }
        AND !fn::connect_input_check({ name: "Devis" }, $create.input).valid
        AND !fn::connect_input_check({ id: "../members/me" }, ($op("board_get")).input).valid;
};

-- test: member_whoami : requête, compte, libellé de repli, erreurs
-- en tant que: runner
{
    LET $call = |$status: int, $headers: object, $body: any| fn::connect_op_trello_v0_member_whoami_response({ response: { status: $status, headers: $headers, body: $body }, input: {}, config: {}, language: "fr" });
    LET $doc = |$id: any, $name: any| { id: $id, fullName: $name, username: "camilleexemple" };
    RETURN fn::connect_op_trello_v0_member_whoami_request({ input: {}, config: {}, account: {}, language: "fr" })
            == { method: "GET", path: ["members", "me"], query: { fields: "fullName,username" }, auth: "default" }
        AND ($call(200, {}, $doc("5abbe4b7ddc1b351ef961414", "Camille Exemple"))).data == { output: { account_id: "5abbe4b7ddc1b351ef961414", account_label: "Camille Exemple" } }
        AND ($call(200, {}, $doc("5abbe4b7ddc1b351ef961414", NONE))).data.output.account_label = "5abbe4b7ddc1b351ef961414"
        AND ($call(200, {}, $doc("5abbe4b7ddc1b351ef961414", string::repeat("x", 201)))).data.output.account_label = "5abbe4b7ddc1b351ef961414"
        AND ($call(200, {}, $doc(NONE, "Camille Exemple"))).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(200, {}, $doc(string::repeat("c", 129), "Camille Exemple"))).error.code = "CONNECT_RESPONSE_INVALID"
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
    LET $err = |$status: int| fn::connect_op_trello_v0_error({ response: { status: $status, headers: {}, body: { message: "personne@exemple.test" } }, language: "fr" }).error;
    RETURN ($err(429)).code = "CONNECT_REMOTE_RATE_LIMITED" AND ($err(429)).details == { status: 429 }
        AND ($err(401)).code = "CONNECT_REMOTE_AUTH_FAILED"
        AND ($err(503)).code = "CONNECT_REMOTE_UNAVAILABLE"
        AND ($err(422)).code = "CONNECT_REMOTE_REJECTED" AND ($err(422)).details == { status: 422 };
};
