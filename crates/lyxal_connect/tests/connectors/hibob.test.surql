-- lyxal-test: assertions
-- Connecteur hibob (lot P8, ressources humaines) : opérations déclarées, interrogation des
-- demandes d'absence en fonctions propres.
-- connecteurs: hibob
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : identifiant et jeton en Basic, recherches lues comme des lectures, adresses de téléchargement retirées, écritures de paie sensibles
-- en tant que: runner
{
    LET $pkg = fn::test_connector_hibob();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    RETURN $pkg.header.auth.kind == ["basic"] AND $pkg.header.triggers.id == ["time_off_requests_polled"]
        AND ($op("employee_search")).effect = "read" AND ($op("salary_create")).effect = "write"
        AND "downloadLink" IN ($op("document_list")).output.redact;
};

-- test: candidate_search : curseur rendu dans le corps de la page suivante, « null » en fin de liste
-- en tant que: runner
{
    LET $op = array::find(fn::test_connector_hibob().operations, |$o| $o.id = "candidate_search");
    LET $read = |$next: any| fn::connect_declared_response($op, { response: { status: 200, headers: {}, body: { items: [{ "/candidate/id": 1 }], response_metadata: { next_cursor: $next } } }, input: {}, language: "fr" });
    RETURN ($read("abc")).data.next != NONE AND ($read(NULL)).data.next IS NONE AND ($read(NULL)).data.output.candidates[0] != NONE;
};

-- test: time_off_request_changes : premier passage depuis la veille, puis la veille du curseur ; jamais plus de six mois
-- en tant que: runner
{
    LET $call = |$given: object| (fn::connect_op_hibob_v0_time_off_request_changes_request({ input: $given, page: NONE, config: {}, account: {}, language: "fr" }));
    LET $recent = time::now() - 3d;
    LET $since = |$given: object| <datetime> ($call($given)).query.since;
    RETURN ($call({})).path == ["timeoff", "requests", "changes"] AND ($call({})).query.includePending = "true"
        AND $since({}) > time::now() - 25h AND $since({}) < time::now() - 23h
        AND ($call({ cursor: time::format($recent, "%Y-%m-%dT%H:%M:%S") })).query.since = time::format($recent - 1d, "%Y-%m-%dT%H:%M:%SZ")
        AND $since({ cursor: "2024-03-01T08:00:00" }) > time::now() - 181d AND $since({ cursor: "2024-03-01T08:00:00" }) < time::now() - 179d;
};

-- test: time_off_request_changes : premier passage sans rien signaler, tranches de 500, repère gardé, ni nom ni motif
-- en tant que: runner
{
    LET $row = |$id: int, $on: string| { requestId: $id, changeType: "Canceled", createdOn: $on, employeeId: "12", employeeDisplayName: "Personne Exemple", policyTypeDisplayName: "Maladie", changeReason: "Motif" };
    LET $read = |$given: object, $page: any, $rows: any| fn::connect_op_hibob_v0_time_off_request_changes_response({ response: { status: 200, headers: {}, body: { changes: $rows } }, input: $given, page: $page, language: "fr" });
    LET $given = { cursor: "2026-12-01T09:00:00" };
    LET $one = $row(7, "2026-12-01T10:00:00.5");
    LET $many = array::map(array::range(1, 602), |$i| $row($i, "2026-12-01T10:00:00"));
    LET $head = $read($given, NONE, $many);
    LET $tail = $read($given, $head.data.next, array::concat($many, [$row(900, "2026-12-01T11:00:00")]));
    RETURN ($read({}, NONE, [$one])).data.output.items == [] AND string::len(($read({}, NONE, [])).data.output.cursor) = 19
        AND ($read($given, NONE, [$one])).data.output.cursor = "2026-12-01T10:00:00.5"
        AND ($read($given, NONE, [$one])).data.output.items[0].key = "7|Canceled|2026-12-01T10:00:00.5"
        AND ($read($given, NONE, [$one])).data.output.items[0].type = "time_off_request.canceled"
        AND !string::contains(<string> ($read($given, NONE, [$one])).data.output.items[0].data, "Exemple")
        AND !string::contains(<string> ($read($given, NONE, [$one])).data.output.items[0].data, "Maladie")
        AND array::len($head.data.output.items) = 500 AND $head.data.output.cursor IS NONE AND $head.data.next == { offset: 500, top: "2026-12-01T10:00:00" }
        AND array::len($tail.data.output.items) = array::len($many) - 500 AND $tail.data.output.cursor = "2026-12-01T10:00:00"
        AND ($read($given, NONE, [{ requestId: 1 }])).error.code = "CONNECT_RESPONSE_INVALID";
};

-- test: erreurs : code du service gardé, texte jamais recopié
-- en tant que: runner
{
    LET $err = |$status: int| fn::connect_op_hibob_v0_error({ response: { status: $status, headers: { "retry-after": "2" }, body: { key: "validations.forbidden", error: "personne@exemple.test" } }, language: "fr" }).error;
    RETURN ($err(429)).code = "CONNECT_REMOTE_RATE_LIMITED" AND ($err(429)).details.retry_after = "2"
        AND ($err(401)).code = "CONNECT_REMOTE_AUTH_FAILED" AND ($err(503)).code = "CONNECT_REMOTE_UNAVAILABLE"
        AND ($err(403)).code = "CONNECT_REMOTE_REJECTED" AND ($err(403)).details == { status: 403, provider_code: "validations.forbidden" };
};

-- test: time_off_request_changes : une date impossible (mois 13) ou entourée d'espaces est une réponse refusée, jamais une erreur de la base
-- en tant que: runner
{
    LET $read = |$date: string| fn::connect_op_hibob_v0_time_off_request_changes_response({
        response: { status: 200, headers: {}, body: { changes: [{ changeType: "Created", employeeId: "2834366722494955760", employeeDisplayName: "Personne Exemple", employeeEmail: "personne@exemple.test", requestId: 42, originalRequestId: NULL, previousRequestId: NULL, policyTypeDisplayName: "Congés", type: "days", createdOn: $date, durationUnit: "days", totalDuration: 2, totalCost: 2, startDate: "2036-12-21", endDate: "2036-12-22", startPortion: "all_day", endPortion: "all_day" }] } },
        input: { cursor: "2036-12-01T09:30:00.5" }, page: {}, language: "fr"
    });
    RETURN ($read("2036-12-01T10:00:00.25")).ok
        AND ($read("2036-13-01T10:00:00.25")).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($read(" 2036-12-01T10:00:00.25")).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($read("2036-12-01T10:00:00.25 ")).error.code = "CONNECT_RESPONSE_INVALID";
};
