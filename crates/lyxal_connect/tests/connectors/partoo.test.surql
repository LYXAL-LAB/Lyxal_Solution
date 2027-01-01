-- lyxal-test: assertions
-- Connecteur partoo (lot P13) : opérations déclarées, déclencheur des avis, webhooks signés en Ed25519.
-- connecteurs: partoo
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : production ou bac à sable au choix, premier curseur des avis, ni clé, ni jeton, ni mot de passe
-- en tant que: runner
{
    LET $pkg = fn::test_connector_partoo();
    LET $ids = $pkg.operations.id;
    LET $reviews = array::find($pkg.operations, |$o| $o.id = "review_list");
    LET $user = array::find($pkg.operations, |$o| $o.id = "user_create");
    LET $send = array::find($pkg.operations, |$o| $o.id = "review_reply_create");
    LET $hook = array::find($pkg.header.triggers, |$t| $t.id = "events");
    RETURN object::keys($pkg.header.address_labels.environment.hosts) == ["production", "sandbox"]
        AND $reviews.input.fields.cursor.default = "1" AND $send.effect = "write"
        AND !array::any($ids, |$i| string::contains($i, "api_key") OR string::contains($i, "token") OR string::contains($i, "webhook"))
        AND "password" NOT IN object::keys($user.input.fields)
        AND $hook.verification = "ed25519" AND $hook.secret = "supplied";
};

-- test: review_changes : deux jours relus, page suivante, premier passage sans rien signaler
-- en tant que: runner
{
    LET $query = |$input: object, $page: any| fn::connect_op_partoo_v0_review_changes_request({ input: $input, page: $page }).query;
    LET $read = |$rows: any, $cursor: any, $page: any, $next: any| fn::connect_op_partoo_v0_review_changes_response({ response: { status: 200, headers: {}, body: { reviews: $rows, next_cursor: $next } }, input: { cursor: $cursor }, page: $page, language: "fr" });
    LET $review = |$id: int, $created: any, $updated: any| { id: $id, date: $created, update_date: $updated, author_name: "Exemple", rating: 4 };
    LET $page = $read([$review(3, "2026-12-30T12:00:00.5+02:00", "2026-12-30T12:00:00.5+02:00"), $review(2, "2026-11-01T09:00:00Z", "2026-12-30T09:30:00Z")], "2026-12-30T09:00:00.000000000Z", NONE, "c2");
    LET $last = $read([$review(1, "2026-12-29T09:00:00Z", "2026-12-29T09:00:00Z")], "2026-12-30T09:00:00.000000000Z", $page.data.next, NULL);
    RETURN $query({}, NONE) == { cursor: "1", per_page: "1", with_count: "false" }
        AND $query({ cursor: "2026-12-30T09:00:00.000000000Z" }, NONE) == { cursor: "1", per_page: "100", with_count: "false", update_date__gte: "2026-12-28T09:00:00" }
        AND ($query({ cursor: "2026-12-30T09:00:00.000000000Z" }, $page.data.next)).cursor = "c2"
        AND ($read([$review(1, "2026-12-29T09:00:00Z", "2026-12-29T09:00:00Z")], NONE, NONE, "c2")).data == { output: { items: [], cursor: "2026-12-29T09:00:00.000000000Z" } }
        AND ($read([], NONE, NONE, NONE)).data.output.cursor = "2000-01-01T00:00:00.000000000Z"
        AND $page.data.output.items.key == ["3|2026-12-30T10:00:00.500000000Z", "2|2026-12-30T09:30:00.000000000Z"] AND $page.data.output.items.type == ["review.created", "review.updated"]
        AND $page.data.next == { cursor: "c2", top: "2026-12-30T10:00:00.500000000Z" } AND !string::contains(<string> $page.data.output, "Exemple")
        AND $last.data.output.cursor = "2026-12-30T10:00:00.500000000Z" AND $last.data.output.items[0].type = "review.created"
        -- Une suite qui n'avance pas est refusée
        AND ($read([], "2026-12-30T09:00:00.000000000Z", $page.data.next, "c2")).error.code = "CONNECT_RESPONSE_INVALID";
};

-- test: fractions de seconde : deux modifications dans la même seconde gardées, curseur qui ne recule pas
-- en tant que: runner
{
    LET $read = |$updated: any, $cursor: any, $page: any| fn::connect_op_partoo_v0_review_changes_response({ response: { status: 200, headers: {}, body: { reviews: [{ id: 1, date: "2017-08-01T09:00:00+02:00", update_date: $updated }], next_cursor: NULL } }, input: { cursor: $cursor }, page: $page, language: "fr" }).data.output;
    LET $first = $read("2017-08-01T19:15:54.256000+02:00", "2017-08-01T17:00:00.000000000Z", NONE);
    LET $second = $read("2017-08-01T19:15:54.256001+02:00", $first.cursor, NONE);
    -- Date sans fraction, plus ancienne dans la même seconde : le curseur reste
    LET $whole = $read("2017-08-01T19:15:54+02:00", $second.cursor, NONE);
    RETURN $first.items[0].key = "1|2017-08-01T17:15:54.256000000Z" AND $second.items[0].key = "1|2017-08-01T17:15:54.256001000Z"
        AND $second.cursor = "2017-08-01T17:15:54.256001000Z" AND $second.cursor > $first.cursor
        AND $whole.items[0].key = "1|2017-08-01T17:15:54.000000000Z" AND $whole.cursor = $second.cursor
        -- Même instant écrit dans un autre fuseau ou sans ses zéros : même clé
        AND ($read("2017-08-01T17:15:54.256Z", $first.cursor, NONE)).items[0].key = $first.items[0].key
        -- Filtre à la seconde, arrondi vers le passé
        AND (fn::connect_op_partoo_v0_review_changes_request({ input: { cursor: $second.cursor } })).query.update_date__gte = "2017-07-30T17:15:54";
};

-- test: dates et identifiants illisibles refusés, erreurs du service
-- en tant que: runner
{
    LET $read = |$status: int, $body: any| fn::connect_op_partoo_v0_review_changes_response({ response: { status: $status, headers: { "retry-after": "60" }, body: $body }, input: { cursor: "2026-12-30T09:00:00Z" }, language: "fr" }).error;
    RETURN array::all([{}, { reviews: [{ id: 1, update_date: "2026-13-01T00:00:00Z" }] }, { reviews: [{ id: 1, update_date: "2026-12-30T00:00:00Z " }] }, { reviews: [{ id: "a", update_date: "2026-12-30T00:00:00Z" }] }], |$b| ($read(200, $b)).code = "CONNECT_RESPONSE_INVALID")
        AND ($read(401, {})).code = "CONNECT_REMOTE_AUTH_FAILED" AND ($read(403, {})).code = "CONNECT_REMOTE_REJECTED"
        AND ($read(429, {})).details.retry_after = "60" AND ($read(503, NONE)).code = "CONNECT_REMOTE_UNAVAILABLE";
};

-- test: erreurs : débit dépassé avec et sans attente, identifiants refusés, panne, autre refus ; jamais le texte du service
-- en tant que: runner
{
    LET $read = |$status: int, $headers: object, $body: any| {
        LET $result = fn::connect_op_partoo_v0_error({ response: { status: $status, headers: $headers, body: $body }, language: "fr" });
        RETURN { code: $result.error.code, details: $result.error.details };
    };
    RETURN $read(401, {}, {}) == { code: "CONNECT_REMOTE_AUTH_FAILED", details: { status: 401 } }
        AND ($read(429, { "retry-after": "60" }, {})) == { code: "CONNECT_REMOTE_RATE_LIMITED", details: { status: 429, retry_after: "60" } }
        -- Attente absente, vide ou trop longue pour en être une : débit dépassé, sans durée inventée
        AND array::all([{}, { "retry-after": "" }, { "retry-after": "1234567890123" }], |$h| $read(429, $h, {}) == { code: "CONNECT_REMOTE_RATE_LIMITED", details: { status: 429 } })
        AND array::all([500, 502, 503], |$s| $read($s, {}, NONE) == { code: "CONNECT_REMOTE_UNAVAILABLE", details: { status: $s } })
        AND array::all([400, 403, 404, 422], |$s| $read($s, {}, { message: "texte du service" }) == { code: "CONNECT_REMOTE_REJECTED", details: { status: $s } })
        -- Langue non dite : français
        AND fn::connect_op_partoo_v0_error({ response: { status: 404, headers: {}, body: {} } }) == fn::connect_op_partoo_v0_error({ response: { status: 404, headers: {}, body: {} }, language: "fr" });
};

-- test: dates : fuseau ramené en UTC, fraction gardée sur neuf chiffres, espace et texte refusés
-- en tant que: runner
{
    RETURN fn::connect_op_partoo_v0_date("2026-12-30T10:00:00Z") = "2026-12-30T10:00:00.000000000Z"
        AND fn::connect_op_partoo_v0_date("2027-01-01T00:30:00+02:00") = "2026-12-31T22:30:00.000000000Z" AND fn::connect_op_partoo_v0_date("2026-12-31T20:30:00-05:00") = "2027-01-01T01:30:00.000000000Z"
        AND fn::connect_op_partoo_v0_date("2017-08-01T19:15:54.256000+02:00") = "2017-08-01T17:15:54.256000000Z"
        AND array::all([NONE, NULL, "", " ", "hier", 1798624800, "2026-13-01T00:00:00Z", "2026-02-30T00:00:00Z", " 2026-12-30T10:00:00Z", "2026-12-30T10:00:00Z ", "2026-12-30T10:00:00Z\n"], |$d| fn::connect_op_partoo_v0_date($d) IS NONE);
};
