-- lyxal-test: assertions
-- Connecteur trustpilot (lot P13) : opérations déclarées, moyens, déclencheur des avis de service.
-- connecteurs: trustpilot
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : clé seule pour les lectures publiques, jeton pour les opérations privées, aucune opération dépréciée
-- en tant que: runner
{
    LET $pkg = fn::test_connector_trustpilot();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    LET $private = array::filter($pkg.operations, |$o| $o.http.path IS NOT NONE AND "private" IN $o.http.path);
    RETURN $pkg.header.auth.kind == ["oauth2_client_credentials", "api_key_header"] AND $pkg.header.auth[0].headers[0].name = "apikey"
        AND array::len($private) > 20 AND array::all($private, |$o| $o.http.auth = "bearer")
        AND ($op("category_list")).http.auth IS NONE
        AND ($op("review_reply_create")).effect = "write" AND ($op("invitation_create")).effect = "write"
        AND ($op("consumer_profile_list")).effect = "read"
        AND !array::any($pkg.operations.http.path, |$p| $p IS NOT NONE AND "products" = array::last($p) AND "catalog" NOT IN $p);
};

-- test: review_changes : un jour relu, pages jusqu'à la page vide, premier passage sans rien signaler
-- en tant que: runner
{
    LET $unit = "507f191e810c19729de860ea";
    LET $since = "2026-12-30T09:00:00Z";
    LET $read = |$rows: any, $cursor: any, $page: any| fn::connect_op_trustpilot_v0_review_changes_response({ response: { status: 200, headers: {}, body: { reviews: $rows } }, input: { business_unit_id: $unit, cursor: $cursor }, page: $page, language: "fr" });
    LET $review = |$id: string, $created: any| { id: $id, createdAt: $created, stars: 4, title: "Bien", referralEmail: "personne@exemple.test", consumer: { displayName: "Exemple" } };
    LET $ask = fn::connect_op_trustpilot_v0_review_changes_request({ input: { business_unit_id: $unit, cursor: $since } });
    LET $one = $read([$review("a1", "2026-12-29T12:00:00.000Z"), $review("a2", "2026-12-30T10:00:00.000Z")], $since, NONE);
    LET $end = $read([], $since, $one.data.next);
    RETURN $ask.path == ["v1", "private", "business-units", $unit, "reviews"]
        AND $ask.query == { page: "1", perPage: "100", orderBy: "createdat.asc", startDateTime: "2026-12-29T09:00:00" }
        AND (fn::connect_op_trustpilot_v0_review_changes_request({ input: { business_unit_id: $unit } })).query == { page: "1", perPage: "1", orderBy: "createdat.desc" }
        AND (fn::connect_op_trustpilot_v0_review_changes_request({ input: { business_unit_id: $unit, cursor: $since }, page: $one.data.next })).query.page = "2"
        AND ($read([$review("a1", "2026-12-29T12:00:00.000Z")], NONE, NONE)).data == { output: { items: [], cursor: "2026-12-29T12:00:00Z" } }
        AND ($read([], NONE, NONE)).data.output.cursor = "2000-01-01T00:00:00Z"
        AND $one.data.output.items.key == ["a1", "a2"] AND $one.data.next == { number: 2, head: "a1", top: "2026-12-30T10:00:00Z" }
        AND !string::contains(<string> $one.data.output, "xemple")
        AND $end.data == { output: { items: [], cursor: "2026-12-30T10:00:00Z" } }
        -- Une page qui redit la précédente est refusée
        AND ($read([$review("a1", "2026-12-29T12:00:00.000Z")], $since, $one.data.next)).error.code = "CONNECT_RESPONSE_INVALID";
};

-- test: dates et identifiants illisibles refusés, erreurs du service
-- en tant que: runner
{
    LET $read = |$status: int, $body: any| fn::connect_op_trustpilot_v0_review_changes_response({ response: { status: $status, headers: { "retry-after": "60" }, body: $body }, input: { business_unit_id: "507f191e810c19729de860ea", cursor: "2026-12-30T09:00:00Z" }, language: "fr" }).error;
    RETURN array::all([{}, { reviews: [{ id: "a", createdAt: "2026-13-01T00:00:00Z" }] }, { reviews: [{ id: "a", createdAt: " 2026-12-30T00:00:00Z" }] }, { reviews: [{ createdAt: "2026-12-30T00:00:00Z" }] }], |$b| ($read(200, $b)).code = "CONNECT_RESPONSE_INVALID")
        AND ($read(401, {})).code = "CONNECT_REMOTE_AUTH_FAILED" AND ($read(403, {})).code = "CONNECT_REMOTE_REJECTED"
        AND ($read(429, {})).details.retry_after = "60" AND ($read(500, NONE)).code = "CONNECT_REMOTE_UNAVAILABLE";
};

-- test: erreurs : débit dépassé avec et sans attente, identifiants refusés, panne, autre refus ; jamais le texte du service
-- en tant que: runner
{
    LET $read = |$status: int, $headers: object, $body: any| {
        LET $result = fn::connect_op_trustpilot_v0_error({ response: { status: $status, headers: $headers, body: $body }, language: "fr" });
        RETURN { code: $result.error.code, details: $result.error.details };
    };
    RETURN $read(401, {}, {}) == { code: "CONNECT_REMOTE_AUTH_FAILED", details: { status: 401 } }
        AND ($read(429, { "retry-after": "60" }, {})) == { code: "CONNECT_REMOTE_RATE_LIMITED", details: { status: 429, retry_after: "60" } }
        -- Attente absente, vide ou trop longue pour en être une : débit dépassé, sans durée inventée
        AND array::all([{}, { "retry-after": "" }, { "retry-after": "1234567890123" }], |$h| $read(429, $h, {}) == { code: "CONNECT_REMOTE_RATE_LIMITED", details: { status: 429 } })
        AND array::all([500, 502, 503], |$s| $read($s, {}, NONE) == { code: "CONNECT_REMOTE_UNAVAILABLE", details: { status: $s } })
        AND array::all([400, 403, 404, 422], |$s| $read($s, {}, { message: "texte du service" }) == { code: "CONNECT_REMOTE_REJECTED", details: { status: $s } })
        -- Langue non dite : français
        AND fn::connect_op_trustpilot_v0_error({ response: { status: 404, headers: {}, body: {} } }) == fn::connect_op_trustpilot_v0_error({ response: { status: 404, headers: {}, body: {} }, language: "fr" });
};

-- test: dates : fuseau ramené en UTC, fraction coupée à la seconde, espace et texte refusés
-- en tant que: runner
{
    RETURN fn::connect_op_trustpilot_v0_date("2026-12-30T10:00:00Z") = "2026-12-30T10:00:00Z"
        AND fn::connect_op_trustpilot_v0_date("2027-01-01T00:30:00+02:00") = "2026-12-31T22:30:00Z" AND fn::connect_op_trustpilot_v0_date("2026-12-31T20:30:00-05:00") = "2027-01-01T01:30:00Z"
        AND fn::connect_op_trustpilot_v0_date("2017-08-01T19:15:54.256000+02:00") = "2017-08-01T17:15:54Z"
        AND array::all([NONE, NULL, "", " ", "hier", 1798624800, "2026-13-01T00:00:00Z", "2026-02-30T00:00:00Z", " 2026-12-30T10:00:00Z", "2026-12-30T10:00:00Z ", "2026-12-30T10:00:00Z\n"], |$d| fn::connect_op_trustpilot_v0_date($d) IS NONE);
};
