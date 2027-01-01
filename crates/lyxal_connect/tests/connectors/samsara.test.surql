-- lyxal-test: assertions
-- Connecteur samsara (lot P6, terrain) : opérations déclarées, déclencheurs par interrogation des
-- tournées et des formulaires.
-- connecteurs: samsara
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : région du compte, moyens, secrets jamais rendus ni saisis
-- en tant que: runner
{
    LET $pkg = fn::test_connector_samsara();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    LET $driver = $op("driver_update");
    LET $route = $op("route_get");
    RETURN $pkg.header.base_url = "https://{region.api}" AND $pkg.header.auth.kind == ["bearer", "oauth2_code"]
        AND $pkg.header.triggers.id == ["routes_polled", "form_submissions_polled"]
        AND $driver.input.fields.password IS NONE AND "liveSharingUrl" IN $route.output.redact;
};

-- test: organization_whoami : organisation du jeton, identifiant absent refusé
-- en tant que: runner
{
    LET $read = |$data: any| fn::connect_op_samsara_v0_organization_whoami_response({ response: { status: 200, headers: {}, body: { data: $data } }, input: {}, language: "fr" });
    RETURN ($read({ id: "123", name: "Transports Exemple" })).data.output == { account_id: "123", account_label: "Transports Exemple" }
        AND ($read({ id: "123" })).data.output.account_label = "123" AND ($read({ name: "Sans identifiant" })).error.code = "CONNECT_RESPONSE_INVALID";
};

-- test: vehicle_list : page suivante par le curseur de la réponse
-- en tant que: runner
{
    LET $op = array::find(fn::test_connector_samsara().operations, |$o| $o.id = "vehicle_list");
    LET $read = |$more: bool| fn::connect_declared_response($op, { response: { status: 200, headers: {}, body: { data: [{ id: "1" }], pagination: { endCursor: "suite", hasNextPage: $more } } }, input: {}, language: "fr" });
    RETURN ($read(true)).data.next.after = "suite" AND ($read(false)).data.next IS NONE;
};

-- test: route_changes : premier passage, curseur, page suivante, clé stable, liens de suivi écartés
-- en tant que: runner
{
    LET $rows = [{ operation: "stop arrived", source: "automatic", time: "2026-12-02T09:30:00Z", route: { id: "5001", name: "Tournée 12" }, changes: { before: {}, after: { stops: [{ id: "9", state: "arrived", actualArrivalTime: "2026-12-02T09:29:00Z", liveSharingUrl: "https://suivi.exemple.test/arret" }] } } }];
    LET $read = |$body: any| fn::connect_op_samsara_v0_route_changes_response({ response: { status: 200, headers: {}, body: $body }, input: { cursor: "c1" }, language: "fr" });
    LET $page = $read({ data: $rows, pagination: { endCursor: "c2", hasNextPage: true } });
    LET $last = $read({ data: $rows, pagination: { endCursor: "c2", hasNextPage: false } });
    LET $empty = $read({ data: [], pagination: { endCursor: "", hasNextPage: false } });
    RETURN fn::connect_op_samsara_v0_route_changes_request({ input: {} }).query == { expand: "route" }
        AND fn::connect_op_samsara_v0_route_changes_request({ input: { cursor: "c1" } }).query.after = "c1"
        AND fn::connect_op_samsara_v0_route_changes_request({ input: { cursor: "c1" }, page: { after: "c2" } }).query.after = "c2"
        AND $page.data.next == { after: "c2" } AND $page.data.output.cursor IS NONE AND $last.data.output.cursor = "c2"
        AND $page.data.output.items[0].key = $last.data.output.items[0].key AND $last.data.output.items[0].type = "route.stop_arrived"
        AND $last.data.output.items[0].data.stops[0].arrived_at = "2026-12-02T09:29:00Z"
        AND !string::contains(<string> $last.data.output, "suivi.exemple.test")
        AND $empty.ok AND $empty.data.output.cursor IS NONE
        AND ($read({ data: [{ time: "hier" }] })).error.code = "CONNECT_RESPONSE_INVALID";
};

-- test: form_submission_changes : relecture depuis le curseur, plus grande date gardée de page en page
-- en tant que: runner
{
    LET $read = |$page: any, $more: bool| fn::connect_op_samsara_v0_form_submission_changes_response({ response: { status: 200, headers: {}, body: { data: [{ id: "f1", updatedAtTime: "2026-12-02T09:35:00Z", formTemplate: { id: "m1" } }], pagination: { endCursor: "suite", hasNextPage: $more } } }, input: { cursor: "2026-12-01T10:00:00Z" }, page: $page, language: "fr" });
    LET $request = fn::connect_op_samsara_v0_form_submission_changes_request({ input: { cursor: "2026-12-01T10:00:00Z", form_template_id: "m1" }, page: { after: "suite", top: "2026-12-02T09:35:00Z" } });
    LET $first = fn::connect_op_samsara_v0_form_submission_changes_response({ response: { status: 200, headers: {}, body: { data: [], pagination: { endCursor: "", hasNextPage: false } } }, input: {}, language: "fr" });
    RETURN $request.query == { startTime: "2026-12-01T10:00:00Z", formTemplateIds: "m1", after: "suite" }
        AND fn::connect_op_samsara_v0_form_submission_changes_request({ input: {} }).query.startTime IS NOT NONE
        AND ($read(NONE, true)).data.next == { after: "suite", top: "2026-12-02T09:35:00Z" }
        AND ($read({ after: "suite", top: "2026-12-03T00:00:00Z" }, false)).data.output.cursor = "2026-12-03T00:00:00Z"
        AND ($read(NONE, false)).data.output.items[0].key = "f1|2026-12-02T09:35:00Z"
        AND $first.data.output.items == [] AND <datetime> $first.data.output.cursor <= time::now();
};

-- test: erreurs : débit, jeton refusé, service en panne, autre refus
-- en tant que: runner
{
    LET $code = |$status: int, $headers: object| fn::connect_op_samsara_v0_error({ response: { status: $status, headers: $headers, body: { message: "texte" } }, language: "fr" }).error;
    LET $limited = $code(429, { "retry-after": "2" });
    RETURN $limited.code = "CONNECT_REMOTE_RATE_LIMITED" AND $limited.details == { status: 429, retry_after: "2" }
        AND ($code(401, {})).code = "CONNECT_REMOTE_AUTH_FAILED" AND ($code(503, {})).code = "CONNECT_REMOTE_UNAVAILABLE"
        AND ($code(403, {})).code = "CONNECT_REMOTE_REJECTED" AND ($code(403, {})).details == { status: 403 };
};

-- test: form_submission_changes : une date impossible (mois 13) ou entourée d'espaces est une réponse refusée, jamais une erreur de la base
-- en tant que: runner
{
    LET $read = |$date: string| fn::connect_op_samsara_v0_form_submission_changes_response({
        response: { status: 200, headers: {}, body: { data: [{ id: "form-1", status: "completed", title: "Bon de livraison", formTemplate: { id: "modele-1", revisionId: "r1" }, submittedBy: { type: "driver", id: "71" }, assignedTo: { type: "driver", id: "71" }, routeId: "5001", routeStopId: "9", submittedAtTime: "2026-12-02T09:35:00Z", createdAtTime: "2026-12-02T08:00:00Z", updatedAtTime: $date, fields: [] }], pagination: { endCursor: "curseur-9", hasNextPage: false } } },
        input: { cursor: "2026-12-01T10:00:00Z" }, page: {}, language: "fr"
    });
    RETURN ($read("2026-12-02T09:35:00Z")).ok
        AND ($read("2026-13-02T09:35:00Z")).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($read(" 2026-12-02T09:35:00Z")).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($read("2026-12-02T09:35:00Z ")).error.code = "CONNECT_RESPONSE_INVALID";
};
