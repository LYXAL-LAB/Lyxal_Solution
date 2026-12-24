-- lyxal-test: assertions
-- Connecteur mailjet (lot C7 quinquies, relation client et communication) : fonctions propres jouées
-- sous l'identité sans droits des fonctions de connecteurs (réponse de l'envoi Send API v3.1 : un
-- statut par message du lot) ; API de courriel de Mailjet, clé d'API et clé secrète en Basic,
-- listes { Count, Data, Total } par le décalage Offset, erreurs lues dans le statut HTTP.
-- connecteurs: mailjet
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : en-tête, moyen, essai, services, opérations, secrets écartés
-- en tant que: runner
{
    LET $pkg = fn::test_connector_mailjet();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    RETURN $pkg.header.id = "mailjet" AND $pkg.header.base_url = "https://api.mailjet.com"
        AND $pkg.header.hosts == { exact: ["api.mailjet.com"], suffixes: [] }
        AND $pkg.header.categories == ["email", "marketing"]
        AND $pkg.header.auth == [{ kind: "basic", apply: "basic" }]
        AND $pkg.header.test.operation = "user_get" AND $pkg.header.whoami IS NONE
        AND $pkg.header.triggers IS NONE
        AND array::sort($pkg.header.services.id) == ["account", "campaigns", "contacts", "messages", "send", "senders", "statistics", "templates"]
        AND array::len($pkg.operations) = 101
        AND array::len(array::filter($pkg.operations, |$o| $o.effect = "read")) = 54
        AND $pkg.operations.id CONTAINSALL ["user_get", "email_send", "message_list", "contact_list", "contact_create", "contact_list_create", "template_create", "campaign_draft_send", "sender_list", "stat_counter_list"]
        -- Clés d'API (clé secrète), adresses de rappel des webhooks et de la Parse API, jeton de
        -- propriété DNS, clé de confirmation d'inscription, import CSV, vérification de liste : absents
        AND array::len(array::filter($pkg.operations, |$o| $o.http.path CONTAINSANY ["apikey", "eventcallbackurl", "parseroute", "dns", "contactslistsignup", "csvimport", "verify"] AND $o.id != "dns_check")) = 0
        AND ($op("dns_check")).http.path == ["v3", "REST", "dns", "input.dns_id", "check"]
        -- Opérations dépréciées (newsletter, statistiques anciennes) : absentes
        AND array::len(array::filter($pkg.operations, |$o| $o.http.path CONTAINSANY ["newsletter", "campaignstatistics", "liststatistics"])) = 0
        AND array::all($pkg.operations, |$o| $o.id = "email_send" OR $o.errors == { style: "http_status" })
        AND ($op("email_send")).functions == { response: true } AND ($op("email_send")).errors IS NONE
        AND ($op("email_send")).effect = "write" AND ($op("email_send")).http.path == ["v3.1", "send"]
        AND ($op("contact_list")).pagination == { style: "offset_limit", param: "Offset", size: "input.limit" }
        AND ($op("contact_list")).output == { pointer: "/Data", key: "contact" }
        -- Lectures d'une ressource unique : ni page ni paramètres de liste
        AND ($op("user_get")).pagination IS NONE AND ($op("user_get")).output IS NONE
        AND !(object::keys(($op("user_get")).input.fields) CONTAINSANY ["limit", "offset", "sort"])
        AND array::len(array::filter($pkg.operations, |$o| $o.pagination IS NOT NONE)) = 26;
};

-- test: opérations déclarées : contacts par pages, envoi, entrées refusées, erreurs
-- en tant que: runner
{
    LET $op = |$id: string| array::find(fn::test_connector_mailjet().operations, |$o| $o.id = $id);
    LET $list = $op("contact_list");
    LET $entries = { limit: 2, contacts_list: 42 };
    LET $request = fn::connect_declared_request($list, { input: $entries, config: {}, account: {}, language: "fr" });
    LET $more = fn::connect_declared_response($list, { response: { status: 200, headers: {}, body: { Count: 2, Data: [{ ID: 1 }, { ID: 2 }], Total: 2 } }, input: $entries, language: "fr" });
    LET $second = fn::connect_declared_request($list, { input: $entries, config: {}, account: {}, page: $more.data.next, language: "fr" });
    LET $last = fn::connect_declared_response($list, { response: { status: 200, headers: {}, body: { Count: 1, Data: [{ ID: 3 }], Total: 1 } }, input: $entries, page: $more.data.next, language: "fr" });
    LET $send = $op("email_send");
    LET $mail = { messages: [{ From: { Email: "expediteur@exemple.test" }, To: [{ Email: "destinataire@exemple.test" }], Subject: "Bonjour", TextPart: "Essai" }] };
    LET $post = fn::connect_declared_request($send, { input: $mail, config: {}, account: {}, language: "fr" });
    LET $refused = fn::connect_declared_response($op("email_send_v3"), { response: { status: 400, headers: {}, body: { ErrorIdentifier: "x", ErrorCode: "mj-0002", StatusCode: 400, ErrorMessage: "refusé" } }, input: {}, language: "fr" });
    LET $limited = fn::connect_declared_response($list, { response: { status: 429, headers: {}, body: {} }, input: $entries, language: "fr" });
    LET $expired = fn::connect_declared_response($list, { response: { status: 401, headers: {}, body: {} }, input: $entries, language: "fr" });
    RETURN $request.method = "GET" AND $request.path == ["v3", "REST", "contact"]
        AND $request.query == { Limit: "2", ContactsList: "42" }
        AND fn::connect_input_check($entries, $list.input).valid
        AND !fn::connect_input_check({ limit: 1001 }, $list.input).valid
        AND !fn::connect_input_check({ offset: -1 }, $list.input).valid
        AND !fn::connect_input_check({ count_only: true }, $list.input).valid
        AND $more.ok AND $more.data.output == { contact: [{ ID: 1 }, { ID: 2 }] } AND $more.data.next == { Offset: 2 }
        AND $second.query.Offset = "2" AND $second.query.Limit = "2"
        AND $last.ok AND $last.data.output == { contact: [{ ID: 3 }] } AND $last.data.next IS NONE
        AND $post.method = "POST" AND $post.path == ["v3.1", "send"]
        AND $post.body.json == { Messages: [{ From: { Email: "expediteur@exemple.test" }, To: [{ Email: "destinataire@exemple.test" }], Subject: "Bonjour", TextPart: "Essai" }] }
        AND fn::connect_input_check($mail, $send.input).valid
        AND !fn::connect_input_check({ messages: [{ To: [{ Email: "pas une adresse" }] }] }, $send.input).valid
        AND !$refused.ok AND $refused.error.code = "CONNECT_REMOTE_REJECTED"
        AND !$limited.ok AND $limited.error.code = "CONNECT_REMOTE_RATE_LIMITED"
        AND !$expired.ok AND $expired.error.code = "CONNECT_REMOTE_AUTH_FAILED";
};

-- test: email_send : un statut par message (tous acceptés, lot mêlé en 2xx et en 400, aucun détail personnel), forme fausse, erreurs
-- en tant que: runner
{
    LET $call = |$status: int, $headers: object, $body: any| fn::connect_op_mailjet_v0_email_send_response({ response: { status: $status, headers: $headers, body: $body }, input: {}, language: "fr" });
    LET $ok = { Status: "success", CustomID: "", To: [{ Email: "destinataire@exemple.test", MessageID: 1152921500000000001 }], Cc: [], Bcc: [] };
    LET $ko = { Status: "error", Errors: [{ ErrorIdentifier: "1ab23cd4-e567-4901-a345-6789f0ab1c2d", ErrorCode: "send-0010", StatusCode: 400, ErrorMessage: "Template ID doesn't exist for destinataire@exemple.test", ErrorRelatedTo: ["TemplateID"] }] };
    LET $all = $call(200, {}, { Messages: [$ok, $ok] });
    LET $created = $call(201, {}, { Messages: [$ok] });
    LET $partial = $call(200, {}, { Messages: [$ok, $ko, $ko] });
    LET $partial400 = $call(400, {}, { Messages: [$ko, $ok] });
    LET $none = $call(400, {}, { Messages: [$ko] });
    LET $long = $call(200, {}, { Messages: [{ Status: "error", Errors: [{ ErrorCode: "un libellé libre qui n'est pas un code", ErrorMessage: "x" }] }] });
    LET $other = $call(200, {}, { Messages: [$ok, { Status: "queued" }] });
    RETURN $all.ok AND $all.data == { output: { Messages: [$ok, $ok] } }
        AND $created.ok AND $created.data.output.Messages == [$ok]
        AND ($call(200, {}, { Messages: [] })).ok
        AND !$partial.ok AND $partial.error.code = "CONNECT_REMOTE_REJECTED"
        AND $partial.error.details == { status: 200, accepted: 1, refused: 2, provider_code: "send-0010" }
        AND !$partial400.ok AND $partial400.error.code = "CONNECT_REMOTE_REJECTED"
        AND $partial400.error.details == { status: 400, accepted: 1, refused: 1, provider_code: "send-0010" }
        AND $none.error.details == { status: 400, accepted: 0, refused: 1, provider_code: "send-0010" }
        AND $long.error.code = "CONNECT_REMOTE_REJECTED" AND $long.error.details == { status: 200, accepted: 0, refused: 1 }
        AND $other.error.details == { status: 200, accepted: 1, refused: 1 }
        -- Liste absente ou mal formée dans un 2xx : réponse invalide ; refus global en 400 : statut HTTP
        AND ($call(200, {}, {})).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(200, {}, { Messages: [{ To: [] }] })).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(200, {}, { Messages: "x" })).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(200, {}, "")).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(400, {}, { ErrorIdentifier: "x", ErrorCode: "mj-0002", StatusCode: 400, ErrorMessage: "refusé" })).error == ($call(400, {}, {})).error
        AND ($call(400, {}, {})).error.code = "CONNECT_REMOTE_REJECTED" AND ($call(400, {}, {})).error.details == { status: 400 }
        AND ($call(400, {}, { Messages: [] })).error.details == { status: 400 }
        AND ($call(401, {}, { Messages: [$ok] })).error.code = "CONNECT_REMOTE_AUTH_FAILED"
        AND ($call(429, { "retry-after": "7" }, {})).error.code = "CONNECT_REMOTE_RATE_LIMITED"
        AND ($call(429, { "retry-after": "7" }, {})).error.details == { status: 429, retry_after: "7" }
        AND ($call(503, {}, "")).error.code = "CONNECT_REMOTE_UNAVAILABLE";
};

-- test: erreurs : débit avec attente, identifiants refusés, indisponibilité, autre refus, corps jamais lu
-- en tant que: runner
{
    LET $err = |$status: int, $headers: object, $body: any| fn::connect_op_mailjet_v0_error({ response: { status: $status, headers: $headers, body: $body }, language: "fr" }).error;
    RETURN ($err(429, { "retry-after": "12" }, {})).code = "CONNECT_REMOTE_RATE_LIMITED" AND ($err(429, { "retry-after": "12" }, {})).details == { status: 429, retry_after: "12" }
        AND ($err(429, { "retry-after": "une attente trop longue" }, {})).details == { status: 429 }
        AND ($err(401, {}, {})).code = "CONNECT_REMOTE_AUTH_FAILED" AND ($err(401, {}, {})).details == { status: 401 }
        AND ($err(500, {}, "")).code = "CONNECT_REMOTE_UNAVAILABLE"
        AND ($err(404, {}, { message: "personne@exemple.test" })).code = "CONNECT_REMOTE_REJECTED"
        AND ($err(404, {}, { message: "personne@exemple.test" })).details == { status: 404 };
};
