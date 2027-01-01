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

-- test: erreurs : débit dépassé avec et sans attente, identifiants refusés, panne, autre refus ; jamais le texte du service
-- en tant que: runner
{
    LET $read = |$status: int, $headers: object, $body: any| {
        LET $result = fn::connect_op_buffer_v0_error({ response: { status: $status, headers: $headers, body: $body }, language: "fr" });
        RETURN { code: $result.error.code, details: $result.error.details };
    };
    RETURN $read(401, {}, {}) == { code: "CONNECT_REMOTE_AUTH_FAILED", details: { status: 401 } }
        AND ($read(429, { "retry-after": "60" }, {})) == { code: "CONNECT_REMOTE_RATE_LIMITED", details: { status: 429, retry_after: "60" } }
        -- Attente absente, vide ou trop longue pour en être une : débit dépassé, sans durée inventée
        AND array::all([{}, { "retry-after": "" }, { "retry-after": "1234567890123" }], |$h| $read(429, $h, {}) == { code: "CONNECT_REMOTE_RATE_LIMITED", details: { status: 429 } })
        AND array::all([500, 502, 503], |$s| $read($s, {}, NONE) == { code: "CONNECT_REMOTE_UNAVAILABLE", details: { status: $s } })
        AND array::all([400, 403, 404, 422], |$s| $read($s, {}, { message: "texte du service" }) == { code: "CONNECT_REMOTE_REJECTED", details: { status: $s } })
        -- Code GraphQL du service : lu même dans une réponse 200, ignoré s'il est illisible
        AND $read(200, { "retry-after": "5" }, { errors: [{ extensions: { code: "RATE_LIMIT_EXCEEDED" } }] }) == { code: "CONNECT_REMOTE_RATE_LIMITED", details: { status: 200, provider_code: "RATE_LIMIT_EXCEEDED", retry_after: "5" } }
        AND ($read(200, {}, { errors: [{ extensions: { code: "UNAUTHORIZED" } }] })).code = "CONNECT_REMOTE_AUTH_FAILED"
        AND $read(200, {}, { errors: [{ extensions: { code: "NOT_FOUND" } }] }) == { code: "CONNECT_REMOTE_REJECTED", details: { status: 200, provider_code: "NOT_FOUND" } }
        AND array::all([[], ["texte"], [{}], "texte"], |$e| $read(400, {}, { errors: $e }) == { code: "CONNECT_REMOTE_REJECTED", details: { status: 400 } })
        -- Langue non dite : français
        AND fn::connect_op_buffer_v0_error({ response: { status: 404, headers: {}, body: {} } }) == fn::connect_op_buffer_v0_error({ response: { status: 404, headers: {}, body: {} }, language: "fr" });
};

-- test: dates : fuseau ramené en UTC, fraction coupée à la seconde, espace et texte refusés
-- en tant que: runner
{
    RETURN fn::connect_op_buffer_v0_date("2026-12-30T10:00:00Z") = "2026-12-30T10:00:00Z"
        AND fn::connect_op_buffer_v0_date("2027-01-01T00:30:00+02:00") = "2026-12-31T22:30:00Z" AND fn::connect_op_buffer_v0_date("2026-12-31T20:30:00-05:00") = "2027-01-01T01:30:00Z"
        AND fn::connect_op_buffer_v0_date("2017-08-01T19:15:54.256000+02:00") = "2017-08-01T17:15:54Z"
        AND array::all([NONE, NULL, "", " ", "hier", 1798624800, "2026-13-01T00:00:00Z", "2026-02-30T00:00:00Z", " 2026-12-30T10:00:00Z", "2026-12-30T10:00:00Z ", "2026-12-30T10:00:00Z\n"], |$d| fn::connect_op_buffer_v0_date($d) IS NONE);
};

-- test: échec : hors 200, ou réponse 200 à errors non vide
-- en tant que: runner
{
    LET $failed = |$status: int, $body: any| fn::connect_op_buffer_v0_failed({ response: { status: $status, headers: {}, body: $body } });
    RETURN $failed(200, { errors: [{ message: "texte" }] }) AND $failed(200, { data: { account: NONE }, errors: [{}] }) AND $failed(401, {}) AND $failed(503, NONE) AND $failed(204, {})
        AND array::all([{ data: {} }, { data: {}, errors: [] }, { data: {}, errors: NULL }], |$b| $failed(200, $b) = false);
};
