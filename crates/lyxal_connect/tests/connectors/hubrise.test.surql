-- lyxal-test: assertions
-- Connecteur hubrise (lot P10, caisse et restauration) : opérations déclarées, « qui suis-je » et
-- interrogation des commandes nouvelles en fonctions propres.
-- connecteurs: hubrise
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : suite des listes lue dans l'en-tête x-cursor-next ; ni point d'arrivée ni image en octets ; codes d'appel masqué ni reçus ni rendus
-- en tant que: runner
{
    LET $pkg = fn::test_connector_hubrise();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    LET $orders = $op("order_list");
    LET $one = $op("order_get");
    LET $made = $op("customer_create");
    RETURN $orders.pagination.next_header = "x-cursor-next" AND $orders.pagination.next IS NONE
        AND "phone_access_code" IN $one.output.redact AND "driver_phone_access_code" IN $one.output.redact
        AND $made.input.fields.phone IS NOT NONE AND $made.input.fields.phone_access_code IS NONE
        AND !array::any($pkg.operations, |$o| { LET $path = $o.http.path ?? []; RETURN "callback" IN $path OR "data" IN $path; });
};

-- test: account_whoami : établissement connecté
-- en tant que: runner
{
    LET $read = |$status: int, $body: any| fn::connect_op_hubrise_v0_account_whoami_response({ response: { status: $status, headers: {}, body: $body }, language: "fr" });
    LET $good = $read(200, { id: "a-1", name: "Paris", account: { id: "a", name: "Enseigne", currency: "EUR" }, timezone: { name: "Europe/Paris" } });
    LET $bare = $read(200, { id: "a-1" });
    RETURN $good.data.output == { account_id: "a-1", account_label: "Enseigne — Paris", hubrise_account_id: "a", currency: "EUR", timezone: "Europe/Paris" }
        AND $bare.data.output.account_label = "a-1"
        AND ($read(200, {})).error.code = "CONNECT_RESPONSE_INVALID" AND ($read(401, {})).error.code = "CONNECT_REMOTE_AUTH_FAILED";
};

-- test: order_changes : premier passage depuis la veille ; relecture dix minutes avant le curseur ; page suivante sur la même date de départ
-- en tant que: runner
{
    LET $ask = |$given: object, $page: any| fn::connect_op_hubrise_v0_order_changes_request({ input: $given, page: $page, config: {}, account: {}, language: "fr" });
    LET $first = $ask({}, NONE);
    LET $from = $ask({ cursor: "2026-01-02T00:00:00Z" }, NONE);
    LET $next = $ask({ cursor: "2026-01-02T00:00:00Z" }, { cursor: "suite", from: "2026-01-01T23:50:00Z", top: "x" });
    RETURN $first.path = ["location", "orders"] AND <datetime> $first.query.after < time::now() - 23h AND $first.query.cursor IS NONE
        AND $from.query == { after: "2026-01-01T23:50:00Z", count: "100" }
        AND $next.query == { after: "2026-01-01T23:50:00Z", count: "100", cursor: "suite" };
};

-- test: order_changes : premier passage sans rien signaler ; curseur au plus récent quel que soit le fuseau, sur la dernière page seulement ; page répétée refusée ; jamais le client
-- en tant que: runner
{
    LET $row = |$id: string, $on: string| { id: $id, status: "new", created_at: $on, customer: { first_name: "Camille" } };
    LET $read = |$given: object, $page: any, $rows: any, $following: any| fn::connect_op_hubrise_v0_order_changes_response({ response: { status: 200, headers: IF $following IS NONE { {} } ELSE { { "x-cursor-next": $following } }, body: $rows }, input: $given, page: $page, language: "fr" });
    LET $from = { cursor: "2026-01-02T00:00:00Z" };
    LET $first = $read({}, NONE, [$row("a", "2026-01-05T02:00:00+02:00")], NONE);
    LET $nothing = $read({}, NONE, [], NONE);
    LET $long = $read({}, NONE, [], "suite");
    LET $mixed = $read($from, NONE, [$row("b", "2026-01-03T01:00:00+02:00"), $row("a", "2026-01-03T00:30:00+00:00")], NONE);
    LET $page = $read($from, NONE, [$row("a", "2026-01-03T00:00:00Z")], "suite");
    LET $last = $read($from, $page.data.next, [], "");
    LET $quiet = $read($from, NONE, [], NONE);
    RETURN $first.data.output == { items: [], cursor: "2026-01-05T00:00:00Z" }
        AND <datetime> $nothing.data.output.cursor > time::now() - 1m
        AND $long.data.next.cursor = "suite" AND $long.data.next.top IS NONE AND $long.data.output == { items: [] }
        AND $mixed.data.output.items.key == ["b", "a"] AND $mixed.data.output.cursor = "2026-01-03T00:30:00Z"
        AND $page.data.next.cursor = "suite" AND $page.data.next.top = "2026-01-03T00:00:00Z" AND <datetime> $page.data.next.from = d"2026-01-01T23:50:00Z" AND $page.data.output.cursor IS NONE
        AND $last.data.output == { items: [], cursor: "2026-01-03T00:00:00Z" }
        AND $quiet.data.output == { items: [], cursor: "2026-01-02T00:00:00Z" }
        AND !string::contains(<string> $mixed, "Camille")
        AND ($read($from, { cursor: "suite" }, [], "suite")).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($read($from, NONE, [{ id: "a" }], NONE)).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($read($from, NONE, {}, NONE)).error.code = "CONNECT_RESPONSE_INVALID";
};

-- test: fonctions communes : requête du « qui suis-je » sans entrée ; erreur par statut, sans la phrase du service
-- en tant que: runner
{
    LET $r = fn::connect_op_hubrise_v0_account_whoami_request({ input: {} });
    LET $refused = |$status: int| fn::connect_op_hubrise_v0_error({ language: "fr", response: { status: $status, headers: {}, body: { message: "phrase du service" } } });
    RETURN $r.method = "GET" AND $r.path = ["location"]
        AND ($refused(401)).error.code = "CONNECT_REMOTE_AUTH_FAILED" AND ($refused(429)).error.code = "CONNECT_REMOTE_RATE_LIMITED"
        AND ($refused(503)).error.code = "CONNECT_REMOTE_UNAVAILABLE" AND ($refused(404)).error.code = "CONNECT_REMOTE_REJECTED"
        AND !string::contains(<string> $refused(404), "phrase");
};

-- test: order_changes : une date impossible (mois 13) ou entourée d'espaces est une réponse refusée, jamais une erreur de la base
-- en tant que: runner
{
    LET $read = |$date: string| fn::connect_op_hubrise_v0_order_changes_response({
        response: { status: 200, headers: {}, body: [{ id: "5dpm9", location_id: "3r4s3-1", ref: "17654321", private_ref: NULL, status: "new", service_type: "delivery", channel: "Site web", created_at: $date, created_by: "Site Exemple", expected_time: "2026-01-02T19:07:52+02:00", total: "17.10 EUR", customer: { first_name: "Camille", last_name: "Exemple" } }] },
        input: { cursor: "2026-01-02T00:00:00Z" }, page: {}, language: "fr"
    });
    RETURN ($read("2026-01-02T17:07:53+02:00")).ok
        AND ($read("2026-13-02T17:07:53+02:00")).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($read(" 2026-01-02T17:07:53+02:00")).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($read("2026-01-02T17:07:53+02:00 ")).error.code = "CONNECT_RESPONSE_INVALID";
};
