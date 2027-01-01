-- lyxal-test: assertions
-- Connecteur back_market (lot P11, places de marché) : opérations déclarées et interrogation des
-- commandes en fonctions propres.
-- connecteurs: back_market
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : listes par l'adresse suivante, documents d'identité retirés
-- en tant que: runner
{
    LET $pkg = fn::test_connector_back_market();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    LET $orders = $op("order_list");
    LET $buyback = $op("buyback_order_get");
    RETURN $orders.pagination == { style: "next_url", next: "/next", items: "/results" }
        AND array::any($buyback.output.redact, |$r| string::contains($r, "documents"));
};

-- test: order_changes : relecture dix minutes avant le curseur ; page demandée ; premier passage sur la veille
-- en tant que: runner
{
    LET $ask = |$given: object, $page: any| fn::connect_op_back_market_v0_order_changes_request({ input: $given, page: $page, config: {}, account: {}, language: "fr" });
    LET $from = $ask({ cursor: "2026-01-02T00:00:00Z" }, NONE);
    LET $next = $ask({ cursor: "2026-01-02T00:00:00Z" }, { number: 3, top: "x" });
    LET $first = $ask({}, NONE);
    RETURN $from.path = ["ws", "orders"]
        AND $from.query == { date_modification: "2026-01-01T23:50:00Z", "page-size": "50", page: "1" }
        AND $next.query.page = "3" AND $next.query.date_modification = "2026-01-01T23:50:00Z"
        AND <datetime> $first.query.date_modification > time::now() - 26h AND <datetime> $first.query.date_modification < time::now() - 23h;
};

-- test: order_changes : premier passage sans rien signaler ; curseur au plus récent, sur la dernière page seulement ; dates sans fuseau ; ni client ni adresse
-- en tant que: runner
{
    LET $row = |$id: any, $state: any, $on: any| { order_id: $id, state: $state, date_modification: $on, shipping_address: { firstName: "Camille" } };
    LET $read = |$given: object, $page: any, $rows: any, $following: any| fn::connect_op_back_market_v0_order_changes_response({ response: { status: 200, headers: {}, body: { results: $rows, next: $following } }, input: $given, page: $page, language: "fr" });
    LET $from = { cursor: "2026-01-02T00:00:00.000Z" };
    LET $first = $read({}, NONE, [$row(1, 1, "2026-01-05T00:00:00Z")], NULL);
    LET $nothing = $read({}, NONE, [], NULL);
    LET $page = $read($from, NONE, [$row(1, 1, "2026-01-03T00:00:00"), $row(2, 3, "2026-01-03T01:00:00+02:00")], "https://www.backmarket.fr/ws/orders?page=2");
    LET $end = $read($from, $page.data.next, [$row(1, 3, "2026-01-02T12:00:00Z")], NULL);
    LET $quiet = $read($from, NONE, [], NULL);
    RETURN $first.data.output == { items: [], cursor: "2026-01-05T00:00:00.000Z" }
        AND <datetime> $nothing.data.output.cursor < time::now() - 23h
        AND $page.data.next == { number: 2, top: "2026-01-03T00:00:00.000Z" } AND $page.data.output.cursor IS NONE
        AND $page.data.output.items.key == ["1|1|2026-01-03T00:00:00", "2|3|2026-01-03T01:00:00+02:00"]
        AND $end.data.output.cursor = "2026-01-03T00:00:00.000Z" AND $end.data.output.items.key == ["1|3|2026-01-02T12:00:00Z"]
        AND $quiet.data.output == { items: [], cursor: "2026-01-02T00:00:00.000Z" }
        AND !string::contains(<string> $page.data.output, "Camille")
        AND ($read($from, NONE, [$row(1, 1, "hier")], NULL)).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($read($from, NONE, [$row("1", 1, "2026-01-03T00:00:00Z")], NULL)).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($read($from, NONE, NONE, NULL)).error.code = "CONNECT_RESPONSE_INVALID";
};

-- test: fonctions communes : erreur par statut, sans la phrase du service
-- en tant que: runner
{
    LET $refused = |$status: int| fn::connect_op_back_market_v0_order_changes_response({ input: {}, language: "fr", response: { status: $status, headers: {}, body: { detail: "phrase du service" } } });
    RETURN ($refused(401)).error.code = "CONNECT_REMOTE_AUTH_FAILED" AND ($refused(429)).error.code = "CONNECT_REMOTE_RATE_LIMITED"
        AND ($refused(503)).error.code = "CONNECT_REMOTE_UNAVAILABLE" AND ($refused(403)).error.code = "CONNECT_REMOTE_REJECTED"
        AND !string::contains(<string> $refused(403), "phrase");
};

-- test: erreurs : statut lu, phrase du service jamais recopiée
-- en tant que: runner
{
    LET $refused = |$status: int| fn::connect_op_back_market_v0_error({ language: "fr", response: { status: $status, headers: {}, body: { message: "phrase du service" } } });
    RETURN ($refused(401)).error.code = "CONNECT_REMOTE_AUTH_FAILED" AND ($refused(429)).error.code = "CONNECT_REMOTE_RATE_LIMITED"
        AND ($refused(503)).error.code = "CONNECT_REMOTE_UNAVAILABLE" AND ($refused(422)).error.code = "CONNECT_REMOTE_REJECTED"
        AND !string::contains(<string> $refused(422), "phrase");
};

-- test: dates : fuseau absent lu en temps universel, fuseau écrit respecté, texte illisible écarté
-- en tant que: runner
{
    RETURN fn::connect_op_back_market_v0_date("2026-01-02T10:00:00") = d"2026-01-02T10:00:00Z"
        AND fn::connect_op_back_market_v0_date("2026-01-02T10:00:00+02:00") = d"2026-01-02T08:00:00Z"
        AND fn::connect_op_back_market_v0_date("2026-13-01T10:00:00") IS NONE AND fn::connect_op_back_market_v0_date("2026-02-30T10:00:00Z") IS NONE
        AND fn::connect_op_back_market_v0_date("hier") IS NONE AND fn::connect_op_back_market_v0_date(NULL) IS NONE;
};
