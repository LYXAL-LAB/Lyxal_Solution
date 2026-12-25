-- lyxal-test: assertions
-- Connecteur Webflow (lot C8 b) : fonctions propres jouées sous l'identité sans droits des
-- fonctions de connecteurs (« qui suis-je », erreurs) ; articles
-- du CMS, pages par décalage, portées exigées, adresses signées déclarées retirées.
-- connecteurs: webflow
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : en-tête, moyens, essai, services, opérations, exclusions, secrets retirés
-- en tant que: runner
{
    LET $pkg = fn::test_connector_webflow();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    RETURN $pkg.header.id = "webflow" AND $pkg.header.version = "0.1.0"
        AND array::len($pkg.operations) = 116 AND array::len($pkg.header.services) = 11
        AND array::len(array::filter($pkg.operations, |$o| $o.effect = "read")) = 56
        AND $pkg.header.test.operation = "user_whoami" AND $pkg.header.whoami.operation = "user_whoami"
        AND ($op("user_whoami")).functions == { request: true, response: true } AND ($op("user_whoami")).http IS NONE
        AND $pkg.header.auth.kind == ["bearer", "oauth2_code"] AND $pkg.header.auth[1].pkce = "none" AND $pkg.header.auth[1].default_scopes == ["authorized_user:read"]
        AND $pkg.header.triggers == [{ id: "events", kind: "webhook_manual", verification: "hmac", signature: { header: "x-webflow-signature", timestamp_header: "x-webflow-timestamp", timestamp_unit: "milliseconds", content: "timestamp:body" }, secret: "supplied", event_type: "/triggerType", labels: { name: "connect.webflow.events" } }] AND fn::connect_trigger_problems($pkg.header.triggers[0]) == []
        AND ($op("user_whoami")).scopes == ["authorized_user:read"] AND ($op("item_list")).scopes == ["cms:read"] AND ($op("item_create")).scopes == ["cms:write"]
        AND array::all(["webhook_list", "webhook_get"], |$id| ($op($id)).output.redact CONTAINS "url")
        AND ($op("order_list")).output.redact CONTAINS "/orders/*/downloadFiles/*/url"
        AND ($op("order_get")).output.redact CONTAINS "/downloadFiles/*/url"
        -- Secret de webhook, adresses de téléversement signées
        AND $pkg.operations.id CONTAINSNONE ["webhook_create", "asset_create"];
};

-- test: opérations déclarées : article créé, page suivante, publication, entrées refusées
-- en tant que: runner
{
    LET $op = |$id: string| array::find(fn::test_connector_webflow().operations, |$o| $o.id = $id);
    LET $publish = $op("site_publish");
    LET $sent = fn::connect_declared_request($publish, { input: { site_id: "s1", publish_to_webflow_subdomain: true }, config: {}, account: {}, language: "fr" });
    LET $list = $op("item_list");
    LET $asked = { collection_id: "c1", limit: 1 };
    LET $page = fn::connect_declared_response($list, { response: { status: 200, headers: {}, body: { items: [{ id: "i1" }], pagination: { limit: 1, offset: 0, total: 2 } } }, input: $asked, language: "fr" });
    LET $second = fn::connect_declared_request($list, { input: $asked, config: {}, account: {}, page: $page.data.next, language: "fr" });
    RETURN $sent.path == ["sites", "s1", "publish"] AND $sent.body.json == { publishToWebflowSubdomain: true }
        AND $second.query.offset = "1" AND $second.query.limit = "1"
        AND !fn::connect_input_check({ site_id: "s1", publish_to_webflow_subdomain: "oui" }, $publish.input).valid
        AND !fn::connect_input_check({ limit: 1 }, $list.input).valid;
};

-- test: user_whoami : requête, compte, libellés de repli, erreurs
-- en tant que: runner
{
    LET $call = |$status: int, $headers: object, $body: any| fn::connect_op_webflow_v0_user_whoami_response({ response: { status: $status, headers: $headers, body: $body }, input: {}, config: {}, language: "fr" });
    LET $doc = |$id: any, $name: any| { id: $id, firstName: $name, email: "personne@exemple.test" };
    RETURN fn::connect_op_webflow_v0_user_whoami_request({ input: {}, config: {}, account: {}, language: "fr" })
            == { method: "GET", path: ["token", "authorized_by"], auth: "default" }
        AND ($call(200, {}, $doc("AAAA", "Camille Exemple"))).data == { output: { account_id: "AAAA", account_label: "Camille Exemple" } }
        AND ($call(200, {}, $doc("AAAA", NONE))).data.output.account_label = "AAAA"
        AND ($call(200, {}, $doc("AAAA", string::repeat("x", 201)))).data.output.account_label = "AAAA"
        AND ($call(200, {}, $doc(NONE, "Camille Exemple"))).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(200, {}, $doc(string::repeat("c", 65), "Camille Exemple"))).error.code = "CONNECT_RESPONSE_INVALID"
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
    LET $err = |$status: int| fn::connect_op_webflow_v0_error({ response: { status: $status, headers: {}, body: { message: "personne@exemple.test" } }, language: "fr" }).error;
    RETURN ($err(429)).code = "CONNECT_REMOTE_RATE_LIMITED" AND ($err(429)).details == { status: 429 }
        AND ($err(401)).code = "CONNECT_REMOTE_AUTH_FAILED"
        AND ($err(503)).code = "CONNECT_REMOTE_UNAVAILABLE"
        AND ($err(422)).code = "CONNECT_REMOTE_REJECTED" AND ($err(422)).details == { status: 422 };
};
