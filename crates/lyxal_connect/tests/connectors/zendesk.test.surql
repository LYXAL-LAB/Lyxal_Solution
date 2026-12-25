-- lyxal-test: assertions
-- Connecteur Zendesk (lot C9 a) : fonctions propres jouées sous l'identité sans droits des
-- fonctions de connecteurs (« qui suis-je », erreurs) ; ticket créé,
-- page suivante par adresse complète, export par curseur, adresses de pièces jointes et
-- d'enregistrements déclarées retirées.
-- connecteurs: zendesk
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : en-tête, moyens, essai, services, opérations, exclusions, secrets retirés
-- en tant que: runner
{
    LET $pkg = fn::test_connector_zendesk();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    RETURN $pkg.header.id = "zendesk" AND $pkg.header.version = "0.1.0"
        AND array::len($pkg.operations) = 203 AND array::len($pkg.header.services) = 9
        AND array::len(array::filter($pkg.operations, |$o| $o.effect = "read")) = 122
        AND $pkg.header.test.operation = "user_whoami" AND $pkg.header.whoami.operation = "user_whoami"
        AND ($op("user_whoami")).functions == { request: true, response: true } AND ($op("user_whoami")).http IS NONE
        AND $pkg.header.auth.kind == ["basic", "bearer", "oauth2_code"] AND $pkg.header.auth[2].pkce = "S256" AND $pkg.header.auth[2].default_scopes == ["users:read"] AND $pkg.header.auth[2].offered_scopes == []
        AND $pkg.header.base_url = "https://{subdomain}.zendesk.com" AND $pkg.header.address_labels.subdomain.source = "config"
        AND $pkg.header.hosts == { exact: [], suffixes: ["zendesk.com"] } AND $pkg.header.triggers == [{ id: "events", kind: "webhook_manual", verification: "hmac", signature: { header: "x-zendesk-webhook-signature", encoding: "base64", timestamp_header: "x-zendesk-webhook-signature-timestamp", timestamp_unit: "iso8601", content: "timestamp+body" }, secret: "supplied", event_id: "/id", event_type: "/type", labels: { name: "connect.zendesk.events" } }] AND fn::connect_trigger_problems($pkg.header.triggers[0]) == []
        -- Pièces jointes et enregistrements ouverts sans connexion, HTML qui en porte l'adresse
        AND array::all(["ticket_list", "ticket_get", "ticket_comment_list", "ticket_audit_list"], |$id| ($op($id)).output.redact CONTAINSALL ["content_url", "mapped_content_url", "html_body", "recording_url"])
        -- Mots de passe, sessions, jetons, clés, exports et webhooks
        AND array::all($pkg.operations, |$o| object::keys($o.input.fields) CONTAINSNONE ["password", "uploads"])
        AND $pkg.operations.id CONTAINSNONE ["user_password_set", "session_list", "api_token_create", "oauth_token_create", "webhook_create", "upload_create"];
};

-- test: opérations déclarées : ticket créé, listes suivies, entrées et refus
-- en tant que: runner
{
    LET $op = |$id: string| array::find(fn::test_connector_zendesk().operations, |$o| $o.id = $id);
    LET $ask = |$o: object, $given: object, $page: any| fn::connect_declared_request($o, { input: $given, config: { subdomain: "exemple" }, account: {}, page: $page, language: "fr" });
    LET $read = |$o: object, $given: object, $status: int, $headers: object, $body: any| fn::connect_declared_response($o, { response: { status: $status, headers: $headers, body: $body }, input: $given, language: "fr" });
    LET $create = $op("ticket_create");
    LET $new = { ticket: { subject: "Avis", comment: { body: "Bonjour" }, priority: "high" } };
    LET $sent = $ask($create, $new, NONE);
    LET $list = $op("ticket_list");
    LET $page = $read($list, {}, 200, {}, { tickets: [{ id: 7 }], next_page: "https://exemple.zendesk.com/api/v2/tickets?page=2", count: 2 });
    LET $export = $op("search_export");
    LET $asked = { query: "avis", filter_type: "ticket" };
    LET $first = $read($export, $asked, 200, {}, { results: [{ id: 7 }], meta: { has_more: true, after_cursor: "suite" } });
    RETURN fn::connect_input_check($new, $create.input).valid
        AND $sent.method = "POST" AND $sent.path == ["api", "v2", "tickets"] AND $sent.body.json == $new AND $create.idempotency_header = "idempotency-key"
        AND $page.data == { output: { tickets: [{ id: 7 }] }, next: { url: "https://exemple.zendesk.com/api/v2/tickets?page=2" } }
        AND !($read($list, {}, 200, {}, { tickets: [], next_page: NULL, count: 0 })).data.next
        AND ($ask($export, $asked, $first.data.next)).query["page[after]"] = "suite"
        AND !($read($export, $asked, 200, {}, { results: [], meta: { has_more: false, after_cursor: "fin" } })).data.next
        AND !fn::connect_input_check({ ticket: { subject: "Avis", comment: { body: "Bonjour", uploads: ["x"] } } }, $create.input).valid
        AND !fn::connect_input_check({ user: { name: "Camille", password: "x" } }, ($op("user_create")).input).valid
        AND !fn::connect_input_check({ ticket_id: "../1" }, ($op("ticket_get")).input).valid
        AND ($read($create, {}, 422, {}, { error: "RecordInvalid", description: "personne@exemple.test" })).error.details == { status: 422, provider_code: "RecordInvalid" };
};

-- test: user_whoami : requête, compte, libellés de repli, erreurs
-- en tant que: runner
{
    LET $call = |$status: int, $headers: object, $body: any| fn::connect_op_zendesk_v0_user_whoami_response({ response: { status: $status, headers: $headers, body: $body }, input: {}, config: {}, language: "fr" });
    LET $doc = |$id: any, $name: any| { user: { id: $id, email: $name, name: "Repli" } };
    RETURN fn::connect_op_zendesk_v0_user_whoami_request({ input: {}, config: {}, account: {}, language: "fr" })
            == { method: "GET", path: ["api", "v2", "users", "me"], auth: "default" }
        AND ($call(200, {}, $doc(432, "Camille Exemple"))).data == { output: { account_id: "432", account_label: "Camille Exemple" } }
        AND ($call(200, {}, $doc(432, NONE))).data.output.account_label = "Repli"
        AND ($call(200, {}, $doc(432, string::repeat("x", 201)))).data.output.account_label = "Repli"
        AND ($call(200, {}, $doc(NONE, "Camille Exemple"))).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(200, {}, $doc("432", "Camille Exemple"))).error.code = "CONNECT_RESPONSE_INVALID"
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
    LET $err = |$status: int| fn::connect_op_zendesk_v0_error({ response: { status: $status, headers: {}, body: { message: "personne@exemple.test" } }, language: "fr" }).error;
    RETURN ($err(429)).code = "CONNECT_REMOTE_RATE_LIMITED" AND ($err(429)).details == { status: 429 }
        AND ($err(401)).code = "CONNECT_REMOTE_AUTH_FAILED"
        AND ($err(503)).code = "CONNECT_REMOTE_UNAVAILABLE"
        AND ($err(422)).code = "CONNECT_REMOTE_REJECTED" AND ($err(422)).details == { status: 422 };
};
