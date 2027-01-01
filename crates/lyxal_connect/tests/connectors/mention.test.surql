-- lyxal-test: assertions
-- Connecteur mention (lot P13) : opérations déclarées, « qui suis-je », déclencheur des mentions trouvées.
-- connecteurs: mention
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : version de l'API fixée, adresse à jeton retirée, aucun compte créé ni supprimé
-- en tant que: runner
{
    LET $pkg = fn::test_connector_mention();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    LET $oauth = array::find($pkg.header.auth, |$a| $a.kind = "oauth2_code");
    RETURN ($op("mention_list")).http.headers["accept-version"] = "1.21" AND "clickable_url" IN ($op("mention_list")).output.redact
        AND $oauth.token_params == [{ name: "response_type", value: "token" }] AND $pkg.header.whoami.operation = "account_whoami"
        AND "account_create" NOT IN $pkg.operations.id AND "account_delete" NOT IN $pkg.operations.id
        AND "password" NOT IN object::keys(($op("account_update")).input.fields);
};

-- test: qui suis-je : identifiant et nom du compte, jamais son adresse
-- en tant que: runner
{
    LET $read = |$status: int, $body: any| fn::connect_op_mention_v0_account_whoami_response({ response: { status: $status, headers: {}, body: $body }, language: "fr" });
    RETURN ($read(200, { account: { id: "12345_a", name: "Équipe", email: "personne@exemple.test" } })).data == { output: { account_id: "12345_a", account_label: "Équipe" } }
        AND ($read(200, { account: { id: "12345_a" } })).data.output.account_label = "12345_a"
        AND ($read(200, {})).error.code = "CONNECT_RESPONSE_INVALID" AND ($read(401, {})).error.code = "CONNECT_REMOTE_AUTH_FAILED"
        AND (fn::connect_op_mention_v0_account_whoami_request({ input: {} })).path == ["api", "accounts", "me"];
};

-- test: mention_changes : identifiants croissants, page pleine suivie, premier passage sans rien signaler
-- en tant que: runner
{
    LET $query = |$cursor: any, $page: any| fn::connect_op_mention_v0_mention_changes_request({ input: { account_id: "12345_a", alert_id: "77", cursor: $cursor }, page: $page }).query;
    LET $read = |$rows: any, $cursor: any, $page: any| fn::connect_op_mention_v0_mention_changes_response({ response: { status: 200, headers: {}, body: { mentions: $rows } }, input: { account_id: "12345_a", alert_id: "77", cursor: $cursor }, page: $page, language: "fr" });
    LET $mention = |$id: any| { id: $id, created_at: "2026-12-30T10:00:00.5+01:00", clickable_url: "https://exemple.test/?token=jeton-exemple", title: "Titre" };
    LET $up = array::map(<array> 101..=200, |$n| $mention(<string> $n));
    LET $page = $read($up, "100", NONE);
    -- Le Core coupe les espaces autour d'un identifiant : sa valeur validée fait la clé
    LET $last = $read([$mention(" 205 "), $mention(201)], "100", $page.data.next);
    RETURN $query(NONE, NONE) == { limit: "1000" } AND $query("100", NONE) == { since_id: "100", limit: "100" } AND $query("100", { since: "200" }) == { since_id: "200", limit: "100" }
        AND ($read([$mention("7"), $mention("12")], NONE, NONE)).data == { output: { items: [], cursor: "12" } } AND ($read([], NONE, NONE)).data.output.cursor = "0"
        AND $page.data.next == { since: "200" } AND array::len($page.data.output.items) = 100 AND $page.data.output.items[0].at = "2026-12-30T09:00:00Z"
        AND !string::contains(<string> $page.data.output, "jeton-exemple")
        AND $last.data.output.cursor = "205" AND $last.data.output.items.key == ["205", "201"]
        -- Page pleine qui ne monte pas ou qui n'avance pas : refusée, jamais suivie
        AND ($read(array::reverse($up), "100", NONE)).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($read($up, "100", $page.data.next)).error.code = "CONNECT_RESPONSE_INVALID";
};

-- test: identifiants et dates illisibles refusés, erreurs du service
-- en tant que: runner
{
    LET $read = |$status: int, $body: any| fn::connect_op_mention_v0_mention_changes_response({ response: { status: $status, headers: {}, body: $body }, input: { account_id: "12345_a", alert_id: "77", cursor: "1" }, language: "fr" }).error;
    RETURN array::all([{}, { mentions: [{ id: "a", created_at: "2026-12-30T10:00:00Z" }] }, { mentions: [{ id: "2", created_at: "2026-13-01T10:00:00Z" }] }, { mentions: [{ id: "1234567890123456789", created_at: "2026-12-30T10:00:00Z" }] }, { mentions: [{ id: "1 2", created_at: "2026-12-30T10:00:00Z" }] }, { mentions: [{ id: 1.5, created_at: "2026-12-30T10:00:00Z" }] }], |$b| ($read(200, $b)).code = "CONNECT_RESPONSE_INVALID")
        AND ($read(402, {})).code = "CONNECT_REMOTE_REJECTED" AND ($read(429, {})).code = "CONNECT_REMOTE_RATE_LIMITED" AND ($read(503, NONE)).code = "CONNECT_REMOTE_UNAVAILABLE";
};

-- test: erreurs : débit dépassé, identifiants refusés, panne, autre refus ; jamais le texte du service
-- en tant que: runner
{
    LET $read = |$status: int, $headers: object, $body: any| {
        LET $result = fn::connect_op_mention_v0_error({ response: { status: $status, headers: $headers, body: $body }, language: "fr" });
        RETURN { code: $result.error.code, details: $result.error.details };
    };
    RETURN $read(401, {}, {}) == { code: "CONNECT_REMOTE_AUTH_FAILED", details: { status: 401 } }
        AND array::all([{}, { "retry-after": "60" }], |$h| $read(429, $h, {}) == { code: "CONNECT_REMOTE_RATE_LIMITED", details: { status: 429 } })
        AND array::all([500, 502, 503], |$s| $read($s, {}, NONE) == { code: "CONNECT_REMOTE_UNAVAILABLE", details: { status: $s } })
        AND array::all([400, 403, 404, 422], |$s| $read($s, {}, { message: "texte du service" }) == { code: "CONNECT_REMOTE_REJECTED", details: { status: $s } })
        -- Langue non dite : français
        AND fn::connect_op_mention_v0_error({ response: { status: 404, headers: {}, body: {} } }) == fn::connect_op_mention_v0_error({ response: { status: 404, headers: {}, body: {} }, language: "fr" });
};

-- test: dates : fuseau ramené en UTC, fraction coupée à la seconde, espace et texte refusés
-- en tant que: runner
{
    RETURN fn::connect_op_mention_v0_date("2026-12-30T10:00:00Z") = "2026-12-30T10:00:00Z"
        AND fn::connect_op_mention_v0_date("2027-01-01T00:30:00+02:00") = "2026-12-31T22:30:00Z" AND fn::connect_op_mention_v0_date("2026-12-31T20:30:00-05:00") = "2027-01-01T01:30:00Z"
        AND fn::connect_op_mention_v0_date("2017-08-01T19:15:54.256000+02:00") = "2017-08-01T17:15:54Z"
        AND array::all([NONE, NULL, "", " ", "hier", 1798624800, "2026-13-01T00:00:00Z", "2026-02-30T00:00:00Z", " 2026-12-30T10:00:00Z", "2026-12-30T10:00:00Z ", "2026-12-30T10:00:00Z\n"], |$d| fn::connect_op_mention_v0_date($d) IS NONE);
};

-- test: identifiant d'une mention : entier, chiffres en texte ; espaces coupés par le Core, tout le reste refusé
-- en tant que: runner
{
    RETURN array::all([12, "12", " 12", "12 ", "0012"], |$i| fn::connect_op_mention_v0_number($i) = 12)
        AND fn::connect_op_mention_v0_number("999999999999999999") = 999999999999999999 AND fn::connect_op_mention_v0_number("0") = 0
        AND array::all([NONE, NULL, "", " ", "a", "1 2", "-1", -1, "1.5", 1.5, "1234567890123456789", "12\na"], |$i| fn::connect_op_mention_v0_number($i) IS NONE);
};
