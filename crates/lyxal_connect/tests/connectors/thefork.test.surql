-- lyxal-test: assertions
-- Connecteur thefork (lot P10, caisse et restauration) : opérations déclarées, essai de la connexion
-- et interrogation des réservations modifiées en fonctions propres.
-- connecteurs: thefork
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : listes suivies jusqu'au total ou au dernier signal ; ni caisse, ni téléphonie, ni numéro dans l'adresse
-- en tant que: runner
{
    LET $pkg = fn::test_connector_thefork();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    LET $list = $op("reservation_list");
    LET $reviews = $op("review_list");
    RETURN $list.pagination.total = "/totalCount" AND $reviews.pagination.has_more = "/hasNext"
        AND !array::any($pkg.operations, |$o| string::contains(<string> $o.http.path, "phone") OR string::contains(<string> $o.http.path, "pos") OR string::contains(<string> $o.http.path, "callCenter"));
};

-- test: service_check : réservation introuvable = accès accepté ; tout autre refus reste une erreur
-- en tant que: runner
{
    LET $r = fn::connect_op_thefork_v0_service_check_request({ input: {} });
    LET $read = |$status: int, $body: any| fn::connect_op_thefork_v0_service_check_response({ response: { status: $status, headers: {}, body: $body }, language: "fr" });
    LET $good = $read(404, { data: { code: "RESERVATION_NOT_FOUND" } });
    LET $refused = |$status: int| fn::connect_op_thefork_v0_error({ language: "fr", response: { status: $status, headers: {}, body: { message: "phrase du service" } } });
    RETURN $r.method = "GET" AND $r.path[3] = "00000000-0000-0000-0000-000000000000"
        AND $good.data.output == { accepted: true }
        AND ($read(404, { message: "Not Found" })).error.code = "CONNECT_REMOTE_REJECTED"
        AND ($read(403, { message: "Forbidden" })).error.code = "CONNECT_REMOTE_REJECTED"
        AND ($read(401, {})).error.code = "CONNECT_REMOTE_AUTH_FAILED"
        AND ($read(200, {})).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($refused(429)).error.code = "CONNECT_REMOTE_RATE_LIMITED" AND ($refused(503)).error.code = "CONNECT_REMOTE_UNAVAILABLE"
        AND !string::contains(<string> $refused(404), "phrase");
};

-- test: reservation_changes : relecture au jour depuis le curseur ; premier passage sur aujourd'hui ; page suivante
-- en tant que: runner
{
    LET $ask = |$given: object, $page: any| fn::connect_op_thefork_v0_reservation_changes_request({ input: object::extend({ restaurant_id: "r1" }, $given), page: $page, config: {}, account: {}, language: "fr" });
    LET $today = time::format(time::now(), "%Y-%m-%d");
    LET $from = $ask({ cursor: "2026-01-02" }, NONE);
    LET $next = $ask({ cursor: "2026-01-02" }, { day: "2026-01-03", number: 2 });
    LET $first = $ask({}, NONE);
    RETURN $from.query == { restaurantUuid: "r1", startDate: "2026-01-02", endDate: "2026-01-02", filterBy: "updatedDate", limit: "500", page: "1" }
        AND $next.query.startDate = "2026-01-03" AND $next.query.endDate = "2026-01-03" AND $next.query.page = "2"
        AND $first.query.startDate = $today AND $first.query.endDate = $today;
};

-- test: reservation_changes : premier passage sans rien signaler ; pages puis jours suivants ; curseur au dernier jour lu
-- en tant que: runner
{
    LET $day = |$shift: duration| time::format(time::now() - $shift, "%Y-%m-%d");
    LET $today = $day(0s);
    LET $read = |$given: object, $page: any, $rows: any, $total: any| fn::connect_op_thefork_v0_reservation_changes_response({ response: { status: 200, headers: {}, body: { data: $rows, totalCount: $total } }, input: object::extend({ restaurant_id: "r1" }, $given), page: $page, language: "fr" });
    LET $first = $read({}, NONE, ["a"], 1);
    LET $full = $read({ cursor: $today }, NONE, ["a"], 501);
    LET $end = $read({ cursor: $today }, { day: $today, number: 2 }, ["b"], 501);
    LET $late = $read({ cursor: $day(1d) }, NONE, ["c"], 1);
    LET $empty = $read({ cursor: $today }, NONE, [], 0);
    RETURN $first.data.output == { items: [], cursor: $today }
        AND $full.data.next == { day: $today, number: 2 } AND $full.data.output.cursor IS NONE
        AND $end.data.output == { items: [{ key: "b|" + $today, type: "reservation.changed", data: { reservation_id: "b", restaurant_id: "r1", changed_on: $today } }], cursor: $today }
        AND $late.data.next == { day: $today, number: 1 } AND $late.data.output.items.key == ["c|" + $day(1d)]
        AND $empty.data.output == { items: [], cursor: $today }
        AND ($read({}, NONE, [{ id: 1 }], 1)).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($read({}, NONE, [], NONE)).error.code = "CONNECT_RESPONSE_INVALID";
};
