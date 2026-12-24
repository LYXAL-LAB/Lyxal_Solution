-- lyxal-test: assertions
-- Connecteur Calendly (lot C8 a) : fonctions propres jouées sous l'identité sans droits des
-- fonctions de connecteurs (« qui suis-je », erreurs) ; pages par jeton, liens
-- personnels d'un invité déclarés retirés, portées exigées par opération.
-- connecteurs: calendly
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : en-tête, moyens, débit, essai, déclencheur, services, opérations, secrets retirés
-- en tant que: runner
{
    LET $pkg = fn::test_connector_calendly();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    RETURN $pkg.header.id = "calendly" AND $pkg.header.version = "0.1.0"
        AND array::len($pkg.operations) = 84 AND array::len($pkg.header.services) = 10
        AND array::len(array::filter($pkg.operations, |$o| $o.effect = "read")) = 51
        AND $pkg.header.test.operation = "user_whoami" AND $pkg.header.whoami.operation = "user_whoami"
        AND ($op("user_whoami")).functions == { request: true, response: true } AND ($op("user_whoami")).http IS NONE
        AND $pkg.header.hosts == { exact: ["api.calendly.com", "auth.calendly.com"], suffixes: [] }
        AND $pkg.header.auth.kind == ["bearer", "oauth2_code"] AND $pkg.header.auth[1].pkce = "S256" AND $pkg.header.auth[1].default_scopes == ["users:read"]
        AND $pkg.header.triggers[0].signature == { header: "calendly-webhook-signature", content: "timestamp.body", list: { timestamp: "t", signature: "v1" } }
        AND $pkg.operations.id CONTAINSNONE ["webhook_subscription_create"]
        -- Liens personnels d'annulation et de report d'un invité, accès à la réunion
        AND array::all(["scheduled_event_invitee_list", "scheduled_event_invitee_get", "invitee_create"], |$id| ($op($id)).output.redact CONTAINSALL ["cancel_url", "reschedule_url"])
        AND array::all(["scheduled_event_list", "scheduled_event_get"], |$id| ($op($id)).output.redact CONTAINSALL ["join_url", "password"])
        AND array::all(["webhook_subscription_list", "webhook_subscription_get"], |$id| ($op($id)).output.redact CONTAINS "callback_url")
        AND ($op("event_type_list")).pagination == { style: "page_token", param: "page_token", next: "/pagination/next_page_token" };
};

-- test: opérations déclarées : lien à usage unique, annulation, page suivante, entrées refusées
-- en tant que: runner
{
    LET $op = |$id: string| array::find(fn::test_connector_calendly().operations, |$o| $o.id = $id);
    LET $link = $op("scheduling_link_create");
    LET $wanted = { max_event_count: 1, owner: "https://api.calendly.com/event_types/AAAA", owner_type: "EventType" };
    LET $sent = fn::connect_declared_request($link, { input: $wanted, config: {}, account: {}, language: "fr" });
    LET $cancel = fn::connect_declared_request($op("scheduled_event_cancel"), { input: { uuid: "BBBB", reason: "Reporté" }, config: {}, account: {}, language: "fr" });
    LET $list = $op("event_type_list");
    LET $asked = { count: 1 };
    LET $page = fn::connect_declared_response($list, { response: { status: 200, headers: {}, body: { collection: [{ uri: "u" }], pagination: { count: 1, next_page_token: "suite" } } }, input: $asked, language: "fr" });
    LET $second = fn::connect_declared_request($list, { input: $asked, config: {}, account: {}, page: $page.data.next, language: "fr" });
    RETURN fn::connect_input_check($wanted, $link.input).valid AND $sent.body.json == $wanted
        -- Nombre attendu en entier, jamais en texte
        AND !fn::connect_input_check(object::extend($wanted, { max_event_count: "1" }), $link.input).valid
        AND !fn::connect_input_check(object::extend($wanted, { max_event_count: 2 }), $link.input).valid
        AND $cancel.path == ["scheduled_events", "BBBB", "cancellation"] AND $cancel.body.json == { reason: "Reporté" }
        AND $page.data.output == { event_types: [{ uri: "u" }] } AND $second.query == { count: "1", page_token: "suite" }
        AND $link.scopes == ["scheduling_links:write"]
        AND !fn::connect_input_check({ count: 101 }, $list.input).valid;
};

-- test: user_whoami : requête, compte, libellé de repli, erreurs
-- en tant que: runner
{
    LET $call = |$status: int, $headers: object, $body: any| fn::connect_op_calendly_v0_user_whoami_response({ response: { status: $status, headers: $headers, body: $body }, input: {}, config: {}, language: "fr" });
    LET $doc = |$id: any, $name: any| { resource: { uri: $id, name: $name } };
    RETURN fn::connect_op_calendly_v0_user_whoami_request({ input: {}, config: {}, account: {}, language: "fr" })
            == { method: "GET", path: ["users", "me"], auth: "default" }
        AND ($call(200, {}, $doc("https://api.calendly.com/users/AAAA", "Camille Exemple"))).data == { output: { account_id: "https://api.calendly.com/users/AAAA", account_label: "Camille Exemple" } }
        AND ($call(200, {}, $doc("https://api.calendly.com/users/AAAA", NONE))).data.output.account_label = "https://api.calendly.com/users/AAAA"
        AND ($call(200, {}, $doc("https://api.calendly.com/users/AAAA", string::repeat("x", 201)))).data.output.account_label = "https://api.calendly.com/users/AAAA"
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
    LET $err = |$status: int| fn::connect_op_calendly_v0_error({ response: { status: $status, headers: {}, body: { message: "personne@exemple.test" } }, language: "fr" }).error;
    RETURN ($err(429)).code = "CONNECT_REMOTE_RATE_LIMITED" AND ($err(429)).details == { status: 429 }
        AND ($err(401)).code = "CONNECT_REMOTE_AUTH_FAILED"
        AND ($err(503)).code = "CONNECT_REMOTE_UNAVAILABLE"
        AND ($err(422)).code = "CONNECT_REMOTE_REJECTED" AND ($err(422)).details == { status: 422 };
};
