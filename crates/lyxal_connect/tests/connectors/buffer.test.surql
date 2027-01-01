-- lyxal-test: assertions
-- Connecteur buffer (lot P13) : opérations déclarées, « qui suis-je », déclencheur des publications créées.
-- connecteurs: buffer
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : rejets typés lus, commentaires réservés à la clé d'API, adresses temporaires retirées
-- en tant que: runner
{
    LET $pkg = fn::test_connector_buffer();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    LET $oauth = array::find($pkg.header.auth, |$a| $a.kind = "oauth2_code");
    RETURN ($op("post_create")).errors.rejection == { pointer: "/data/createPost", success: ["PostActionSuccess"] }
        AND ($op("engagement_reply")).http.auth = "bearer" AND "offline_access" IN $oauth.default_scopes AND $oauth.pkce = "S256"
        AND array::all($oauth.offered_scopes, |$s| !string::contains($s, "engagements"))
        AND "previewUrl" IN ($op("instagram_audio_search")).output.redact AND $pkg.header.whoami.operation = "account_whoami"
        AND !array::any($pkg.operations, |$o| string::contains(<string> ($o.http.body.graphql.query ?? ""), "backupEmail"));
};

-- test: qui suis-je : identifiant et nom du compte, jamais son adresse
-- en tant que: runner
{
    LET $read = |$status: int, $body: any| fn::connect_op_buffer_v0_account_whoami_response({ response: { status: $status, headers: {}, body: $body }, language: "fr" });
    RETURN ($read(200, { data: { account: { id: "a1", name: NULL, organizations: [{ name: "Atelier" }] } } })).data == { output: { account_id: "a1", account_label: "Atelier" } }
        AND ($read(200, { data: { account: { id: "a1", name: "Alex" } } })).data.output.account_label = "Alex"
        AND ($read(200, { data: { account: { id: "a1", organizations: [] } } })).data.output.account_label = "a1"
        AND ($read(200, {})).error.code = "CONNECT_RESPONSE_INVALID" AND ($read(401, {})).error.code = "CONNECT_REMOTE_AUTH_FAILED"
        -- Buffer rend ses refus dans une réponse 200
        AND ($read(200, { data: NULL, errors: [{ extensions: { code: "UNAUTHORIZED" } }] })).error.code = "CONNECT_REMOTE_AUTH_FAILED"
        AND (fn::connect_op_buffer_v0_account_whoami_request({ input: {} })).method = "POST";
};

-- test: post_changes : cinq minutes relues, curseur sur la dernière page, premier passage sans rien signaler
-- en tant que: runner
{
    LET $vars = |$cursor: any, $page: any, $channel: any| fn::connect_op_buffer_v0_post_changes_request({ input: { organization_id: "o1", channel_id: $channel, cursor: $cursor }, page: $page }).body.json.variables;
    LET $read = |$edges: any, $more: any, $end: any, $cursor: any, $page: any| fn::connect_op_buffer_v0_post_changes_response({ response: { status: 200, headers: {}, body: { data: { posts: { edges: $edges, pageInfo: { hasNextPage: $more, endCursor: $end } } } } }, input: { organization_id: "o1", cursor: $cursor }, page: $page, language: "fr" });
    LET $edge = |$id: any, $at: any| { node: { id: $id, createdAt: $at, text: "Bonjour", status: "scheduled" } };
    LET $c = "2026-12-30T10:00:00Z";
    LET $one = $read([$edge("p2", "2026-12-30T12:00:00.500+01:00"), $edge("p3", "2026-12-30T12:30:00Z")], true, "c1", $c, NONE);
    LET $two = $read([$edge("p4", "2026-12-30T12:10:00Z")], false, NULL, $c, $one.data.next);
    RETURN $vars(NONE, NONE, NONE) == { first: 1, input: { organizationId: "o1", filter: {}, sort: [{ field: "createdAt", direction: "desc" }] } }
        AND $vars($c, { after: "c1" }, "ch1") == { first: 100, after: "c1", input: { organizationId: "o1", filter: { channelIds: ["ch1"], createdAt: { start: "2026-12-30T09:55:00Z" } }, sort: [{ field: "createdAt", direction: "asc" }] } }
        AND ($read([$edge("p1", $c)], true, "c0", NONE, NONE)).data == { output: { items: [], cursor: $c } } AND ($read([], false, NULL, NONE, NONE)).data.output.cursor = "1970-01-01T00:00:00Z"
        AND $one.data.next == { after: "c1", top: "2026-12-30T12:30:00Z" } AND $one.data.output.items.at == ["2026-12-30T11:00:00Z", "2026-12-30T12:30:00Z"] AND $one.data.output.cursor IS NONE
        AND $two.data.output.cursor = "2026-12-30T12:30:00Z" AND $two.data.output.items[0].key = "p4"
        -- Suite annoncée qui n'avance pas, éléments illisibles
        AND ($read([], true, "c1", $c, { after: "c1" })).error.code = "CONNECT_RESPONSE_INVALID" AND ($read([], true, NULL, $c, NONE)).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($read([$edge("p2", "2026-13-01T00:00:00Z")], false, NULL, $c, NONE)).error.code = "CONNECT_RESPONSE_INVALID" AND ($read([$edge(7, $c)], false, NULL, $c, NONE)).error.code = "CONNECT_RESPONSE_INVALID";
};

-- test: erreurs du service, y compris rendues dans une réponse 200
-- en tant que: runner
{
    LET $code = |$status: int, $headers: object, $body: any| fn::connect_op_buffer_v0_post_changes_response({ response: { status: $status, headers: $headers, body: $body }, input: { organization_id: "o1" }, language: "fr" }).error;
    RETURN ($code(429, { "retry-after": "30" }, {})).details.retry_after = "30" AND ($code(200, {}, { errors: [{ extensions: { code: "RATE_LIMIT_EXCEEDED" } }] })).code = "CONNECT_REMOTE_RATE_LIMITED"
        AND ($code(200, {}, { errors: [{ extensions: { code: "FORBIDDEN" } }] })).code = "CONNECT_REMOTE_REJECTED" AND ($code(502, {}, NONE)).code = "CONNECT_REMOTE_UNAVAILABLE";
};
