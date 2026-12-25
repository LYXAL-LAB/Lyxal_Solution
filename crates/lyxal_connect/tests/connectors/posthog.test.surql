-- lyxal-test: assertions
-- Connecteur PostHog (lot C11 a) : fonctions propres jouées sous l'identité sans droits des
-- fonctions de connecteurs (« qui suis-je », erreurs) ; opérations déclarées, champs secrets
-- retirés et opérations exclues.
-- connecteurs: posthog
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : en-tête, moyens, essai, services, opérations, exclusions, secrets retirés
-- en tant que: runner
{
    LET $pkg = fn::test_connector_posthog();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    RETURN $pkg.header.id = "posthog" AND $pkg.header.version = "0.1.0"
        AND array::len($pkg.operations) = 144 AND array::len($pkg.header.services) = 16
        AND array::len(array::filter($pkg.operations, |$o| $o.effect = "read")) = 73
        AND $pkg.header.test.operation = "user_whoami" AND $pkg.header.whoami.operation = "user_whoami"
        AND ($op("user_whoami")).functions == { request: true, response: true } AND ($op("user_whoami")).http IS NONE
        AND $pkg.header.auth.kind == ["bearer"] AND object::keys($pkg.header.address_labels.region.hosts) == ["eu", "us"] AND $pkg.header.triggers IS NONE
        AND ($op("user_whoami")).output.redact CONTAINSALL ["api_token", "live_events_token", "secret_api_token"]
        AND ($op("event_definition_get")).output.redact CONTAINS "media_preview_urls"
        -- Requête libre, partage public, configuration distante déchiffrée : jamais offerts
        AND $pkg.operations.id CONTAINSNONE ["query_create", "dashboard_sharing_get", "feature_flag_remote_config_get"];
};

-- test: opérations déclarées : barre oblique finale, page suivante, refus dans un 200
-- en tant que: runner
{
    LET $op = |$id: string| array::find(fn::test_connector_posthog().operations, |$o| $o.id = $id);
    LET $list = $op("feature_flag_list");
    LET $sent = fn::connect_declared_request($list, { input: { project_id: "1", limit: 2 }, config: { region: "eu" }, account: {}, language: "fr" });
    LET $page = fn::connect_declared_response($list, { response: { status: 200, headers: {}, body: { count: 3, next: "https://eu.posthog.com/api/projects/1/feature_flags/?limit=2&offset=2", previous: NULL, results: [{ id: 1 }, { id: 2 }] } }, input: {}, language: "fr" });
    LET $merge = |$body: object, $status: int| fn::connect_declared_response($op("error_issue_merge"), { response: { status: $status, headers: {}, body: $body }, input: {}, language: "fr" });
    LET $refused = fn::connect_declared_response($list, { response: { status: 403, headers: {}, body: { type: "authentication_error", code: "permission_denied", detail: "personne@exemple.test" } }, input: {}, language: "fr" });
    RETURN $sent.path == ["api", "projects", "1", "feature_flags"] AND $sent.trailing_slash = true
        AND $page.data.output == { feature_flags: [{ id: 1 }, { id: 2 }] }
        AND $page.data.next.url = "https://eu.posthog.com/api/projects/1/feature_flags/?limit=2&offset=2"
        AND ($merge({ success: true }, 200)).ok AND ($merge({ success: false }, 200)).error.code = "CONNECT_REMOTE_REJECTED"
        AND $refused.error.details == { status: 403, provider_code: "permission_denied" };
};

-- test: user_whoami : requête, compte, libellés de repli, erreurs
-- en tant que: runner
{
    LET $call = |$status: int, $headers: object, $body: any| fn::connect_op_posthog_v0_user_whoami_response({ response: { status: $status, headers: $headers, body: $body }, input: {}, config: {}, language: "fr" });
    LET $doc = |$id: any, $name: any| { uuid: $id, first_name: $name, team: { api_token: "jeton-exemple" } };
    RETURN fn::connect_op_posthog_v0_user_whoami_request({ input: {}, config: {}, account: {}, language: "fr" })
            == { method: "GET", path: ["api", "users", "@me"], trailing_slash: true, auth: "default" }
        AND ($call(200, {}, $doc("u-1", "Camille Exemple"))).data == { output: { account_id: "u-1", account_label: "Camille Exemple" } }
        AND ($call(200, {}, $doc("u-1", NONE))).data.output.account_label = "u-1"
        AND ($call(200, {}, $doc("u-1", string::repeat("x", 201)))).data.output.account_label = "u-1"
        AND ($call(200, {}, $doc(NONE, "Camille Exemple"))).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(200, {}, {})).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(204, {}, "")).error.code = "CONNECT_REMOTE_REJECTED"
        AND ($call(401, {}, {})).error.details == { status: 401 }
        AND ($call(429, { "retry-after": "2" }, {})).error.details == { status: 429, retry_after: "2" }
        AND ($call(429, { "retry-after": "une attente trop longue" }, {})).error.details == { status: 429 }
        AND ($call(502, {}, "")).error.code = "CONNECT_REMOTE_UNAVAILABLE";
};

-- test: erreurs : classe et détails lus dans le statut, corps jamais recopié
-- en tant que: runner
{
    LET $err = |$status: int| fn::connect_op_posthog_v0_error({ response: { status: $status, headers: {}, body: { message: "personne@exemple.test" } }, language: "fr" }).error;
    RETURN ($err(429)).code = "CONNECT_REMOTE_RATE_LIMITED" AND ($err(429)).details == { status: 429 }
        AND ($err(401)).code = "CONNECT_REMOTE_AUTH_FAILED"
        AND ($err(503)).code = "CONNECT_REMOTE_UNAVAILABLE"
        AND ($err(422)).code = "CONNECT_REMOTE_REJECTED" AND ($err(422)).details == { status: 422 };
};
