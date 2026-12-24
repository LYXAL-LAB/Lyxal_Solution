-- lyxal-test: assertions
-- Connecteur Freshdesk (lot C9 a) : fonctions propres jouées sous l'identité sans droits des
-- fonctions de connecteurs (« qui suis-je », erreurs) ; ticket créé, page
-- suivante par l'en-tête Link, recherche bornée à dix pages, adresses de pièces jointes déclarées
-- retirées.
-- connecteurs: freshdesk
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : en-tête, moyens, essai, services, opérations, exclusions, secrets retirés
-- en tant que: runner
{
    LET $pkg = fn::test_connector_freshdesk();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    RETURN $pkg.header.id = "freshdesk" AND $pkg.header.version = "0.1.0"
        AND array::len($pkg.operations) = 94 AND array::len($pkg.header.services) = 8
        AND array::len(array::filter($pkg.operations, |$o| $o.effect = "read")) = 48
        AND $pkg.header.test.operation = "user_whoami" AND $pkg.header.whoami.operation = "user_whoami"
        AND ($op("user_whoami")).functions == { request: true, response: true } AND ($op("user_whoami")).http IS NONE
        AND $pkg.header.auth == [{ kind: "basic", apply: "basic" }]
        AND $pkg.header.base_url = "https://{domain}.freshdesk.com" AND $pkg.header.address_labels.domain.source = "config"
        AND $pkg.header.hosts == { exact: [], suffixes: ["freshdesk.com"] } AND !$pkg.header.triggers
        -- Pièces jointes ouvertes sans connexion, HTML qui en porte l'adresse
        AND array::all(["ticket_list", "ticket_get", "ticket_search", "conversation_list"], |$id| ($op($id)).output.redact CONTAINSALL ["attachment_url", "body", "structured_body"])
        AND ($op("ticket_get")).output.redact CONTAINSALL ["description", "structured_description"]
        AND ($op("contact_get")).output.redact CONTAINS "avatar_url"
        AND $pkg.operations.id CONTAINSNONE ["mailbox_list", "api_key_list", "contact_export", "contact_export_get"];
};

-- test: opérations déclarées : ticket créé, listes suivies, entrées et refus
-- en tant que: runner
{
    LET $op = |$id: string| array::find(fn::test_connector_freshdesk().operations, |$o| $o.id = $id);
    LET $ask = |$o: object, $given: object, $page: any| fn::connect_declared_request($o, { input: $given, config: { domain: "exemple" }, account: {}, page: $page, language: "fr" });
    LET $read = |$o: object, $given: object, $status: int, $headers: object, $body: any| fn::connect_declared_response($o, { response: { status: $status, headers: $headers, body: $body }, input: $given, language: "fr" });
    LET $create = $op("ticket_create");
    LET $new = { email: "personne@exemple.test", subject: "Avis", description: "<p>Bonjour</p>", status: 2, priority: 1 };
    LET $sent = $ask($create, $new, NONE);
    LET $list = $op("ticket_list");
    LET $page = $read($list, {}, 200, { link: '<https://exemple.freshdesk.com/api/v2/tickets?page=2>; rel="next"' }, [{ id: 7 }]);
    LET $search = $op("ticket_search");
    LET $asked = { query: '"status:2"' };
    LET $found = $read($search, $asked, 200, {}, { total: 31, results: [{ id: 7 }] });
    RETURN fn::connect_input_check($new, $create.input).valid
        AND $sent.method = "POST" AND $sent.path == ["api", "v2", "tickets"] AND $sent.body.json == $new
        AND $page.data == { output: [{ id: 7 }], next: { url: "https://exemple.freshdesk.com/api/v2/tickets?page=2" } }
        AND !($read($list, {}, 200, {}, [])).data.next
        AND $search.max_pages = 10 AND $found.data.output == { items: [{ id: 7 }] } AND ($ask($search, $asked, $found.data.next)).query.page = "2"
        AND !($read($search, $asked, 200, {}, { total: 1, results: [{ id: 7 }] })).data.next
        AND !fn::connect_input_check(object::extend($new, { priority: 9 }), $create.input).valid
        AND !fn::connect_input_check(object::extend($new, { attachments: [] }), $create.input).valid
        AND !fn::connect_input_check({ id: "../1" }, ($op("ticket_get")).input).valid
        AND ($read($create, {}, 400, {}, { description: "Validation failed", errors: [{ field: "email", message: "personne@exemple.test", code: "invalid_value" }] })).error.details == { status: 400, provider_code: "invalid_value" };
};

-- test: user_whoami : requête, compte, libellés de repli, erreurs
-- en tant que: runner
{
    LET $call = |$status: int, $headers: object, $body: any| fn::connect_op_freshdesk_v0_user_whoami_response({ response: { status: $status, headers: $headers, body: $body }, input: {}, config: {}, language: "fr" });
    LET $doc = |$id: any, $name: any| { id: $id, contact: { email: $name, name: "Repli" } };
    RETURN fn::connect_op_freshdesk_v0_user_whoami_request({ input: {}, config: {}, account: {}, language: "fr" })
            == { method: "GET", path: ["api", "v2", "agents", "me"], auth: "default" }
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
    LET $err = |$status: int| fn::connect_op_freshdesk_v0_error({ response: { status: $status, headers: {}, body: { message: "personne@exemple.test" } }, language: "fr" }).error;
    RETURN ($err(429)).code = "CONNECT_REMOTE_RATE_LIMITED" AND ($err(429)).details == { status: 429 }
        AND ($err(401)).code = "CONNECT_REMOTE_AUTH_FAILED"
        AND ($err(503)).code = "CONNECT_REMOTE_UNAVAILABLE"
        AND ($err(422)).code = "CONNECT_REMOTE_REJECTED" AND ($err(422)).details == { status: 422 };
};
