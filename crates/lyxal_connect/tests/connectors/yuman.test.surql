-- lyxal-test: assertions
-- Connecteur yuman (lot P6, terrain) : opérations déclarées et interrogation des interventions
-- en fonctions propres.
-- connecteurs: yuman
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : moyen, déclencheur, recherches lues comme des lectures
-- en tant que: runner
{
    LET $pkg = fn::test_connector_yuman();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    RETURN $pkg.header.base_url = "https://api.yuman.io/v1" AND $pkg.header.auth.kind == ["bearer"]
        AND $pkg.header.triggers.id == ["workorders_polled"] AND $pkg.header.triggers[0].operation = "workorder_changes"
        AND array::len($pkg.operations) = 152
        AND ($op("workorder_search")).effect = "read" AND ($op("workorder_create")).effect = "write";
};

-- test: client_list : page suivante tant que la page est pleine ; 100 clients par page au plus ; erreur sans le texte du service
-- en tant que: runner
{
    LET $op = array::find(fn::test_connector_yuman().operations, |$o| $o.id = "client_list");
    LET $read = |$items: any| fn::connect_declared_response($op, { response: { status: 200, headers: {}, body: { page: 1, total_pages: 2, total_entries: 3, items: $items } }, input: { per_page: 2 }, page: { page: 4 }, language: "fr" });
    LET $refused = fn::connect_declared_response($op, { response: { status: 403, headers: {}, body: { error: "Access denied" } }, input: {}, language: "fr" });
    RETURN <int> ($read([{ id: 1 }, { id: 2 }])).data.next.page = 5 AND ($read([{ id: 1 }])).data.next IS NONE
        AND !(fn::connect_input_check({ per_page: 101 }, $op.input)).valid AND (fn::connect_input_check({ per_page: 100 }, $op.input)).valid
        AND $refused.error.code = "CONNECT_REMOTE_REJECTED" AND $refused.error.details == { status: 403 };
};

-- test: workorder_changes : requête du premier passage puis depuis la veille du curseur, même ancien
-- en tant que: runner
{
    LET $call = |$given: object, $page: any| (fn::connect_op_yuman_v0_workorder_changes_request({ input: $given, page: $page, config: {}, account: {}, language: "fr" }));
    LET $first = $call({}, NONE);
    LET $next = $call({ cursor: "2024-03-01T08:00:00Z" }, { page: 3, top: "2024-03-02T08:00:00Z" });
    RETURN $first.query == { order: "updated_at", direction: "desc", per_page: "1", page: "1" } AND $first.body.json == { filter: { period: "updated_at" } }
        AND $next.query == { order: "updated_at", direction: "desc", per_page: "100", page: "3" }
        AND $next.body.json == { filter: { period: "updated_at", from: "2024-02-29" } };
};

-- test: workorder_changes : premier passage sans rien signaler, interventions déjà vues écartées, date la plus récente portée
-- en tant que: runner
{
    LET $call = |$given: object, $page: any, $pages: int, $items: any| fn::connect_op_yuman_v0_workorder_changes_response({ response: { status: 200, headers: {}, body: { page: 1, total_pages: $pages, items: $items } }, input: $given, page: $page, language: "fr" });
    LET $new = { id: 2, title: "Fuite", created_at: "2024-03-01T07:00:00Z", updated_at: "2024-03-01T08:00:00Z" };
    LET $old = { id: 1, title: "Révision", created_at: "2024-01-01T00:00:00Z", updated_at: "2024-02-01T00:00:00Z" };
    LET $given = { cursor: "2024-02-29T23:59:59Z" };
    RETURN ($call({}, NONE, 9, [$new])).data == { output: { items: [], cursor: "2024-03-01T08:00:00Z" } }
        AND ($call({}, NONE, 0, [])).data.output.cursor = "2000-01-01T00:00:00Z"
        AND ($call($given, NONE, 9, [$new, $old])).data.output.items.key == ["2|2024-03-01T08:00:00Z"]
        AND ($call($given, NONE, 9, [$new, $old])).data.output.items[0].type = "workorder.created"
        AND ($call($given, NONE, 9, [$new, $old])).data.next IS NONE
        AND ($call($given, NONE, 9, [$new])).data.next == { page: 2, top: "2024-03-01T08:00:00Z" }
        AND ($call($given, NONE, 9, [$new])).data.output.cursor IS NONE
        AND ($call($given, { page: 9, top: "2024-03-05T00:00:00Z" }, 9, [$new])).data.output.cursor = "2024-03-05T00:00:00Z"
        -- Modifiée pendant la lecture (plus récente que top) : laissée à la passe d'après
        AND ($call($given, { page: 9, top: "2024-03-01T00:00:00Z" }, 9, [$new])).data.output == { items: [], cursor: "2024-03-01T00:00:00Z" }
        AND ($call($given, NONE, 1, [])).data.output == { items: [], cursor: "2024-02-29T23:59:59Z" }
        AND ($call($given, NONE, 1, [{ id: 1 }])).error.code = "CONNECT_RESPONSE_INVALID";
};

-- test: erreurs : classées, texte du service jamais recopié
-- en tant que: runner
{
    LET $err = |$status: int| fn::connect_op_yuman_v0_error({ response: { status: $status, headers: { "retry-after": "2" }, body: { error: "personne@exemple.test" } }, language: "fr" }).error;
    RETURN ($err(429)).code = "CONNECT_REMOTE_RATE_LIMITED" AND ($err(429)).details.retry_after = "2"
        AND ($err(401)).code = "CONNECT_REMOTE_AUTH_FAILED" AND ($err(503)).code = "CONNECT_REMOTE_UNAVAILABLE"
        AND ($err(403)).code = "CONNECT_REMOTE_REJECTED" AND ($err(403)).details == { status: 403 };
};

-- test: workorder_changes : une création dite une seule fois : jamais « créé » pour une fiche déjà vue puis modifiée, « créé » pour une création modifiée entre deux passes
-- en tant que: runner
{
    LET $row = |$id: any, $made: any, $changed: any| { id: $id, title: "T", created_at: $made, updated_at: $changed };
    LET $read = fn::connect_op_yuman_v0_workorder_changes_response({ response: { status: 200, headers: {}, body: { items: [$row(1, "2026-12-01T09:00:00Z", "2026-12-01T10:05:00Z"), $row(2, "2026-12-01T10:01:00Z", "2026-12-01T10:05:00Z"), $row(3, "2026-12-01T10:00:00Z", "2026-12-01T10:05:00Z"), $row(4, "2026-12-01T10:02:00Z", "2026-12-01T10:02:00Z")], total_pages: 1 } }, input: { cursor: "2026-12-01T10:00:00Z" }, page: NONE, language: "fr" });
    LET $types = object::from_entries(array::map($read.data.output.items, |$i| [string::split($i.key, "|")[0], array::last(string::split($i.type, "."))]));
    -- 1 et 3 : créées avant le curseur ou à sa date ; 2 : créée après, modifiée depuis ; 4 : jamais modifiée
    RETURN $types == { "1": "updated", "2": "created", "3": "updated", "4": "created" };
};

-- test: workorder_changes : une date impossible (mois 13) ou entourée d'espaces est une réponse refusée, jamais une erreur de la base
-- en tant que: runner
{
    LET $read = |$date: string| fn::connect_op_yuman_v0_workorder_changes_response({
        response: { status: 200, headers: {}, body: { page: 1, total_pages: 2, total_entries: 2, items: [{ id: 501, number: "INT-501", title: "Révision de la chaudière", status: "Scheduled", workorder_type: "Preventive", client_id: 12, site_id: 34, technician_id: 7, date_planned: "2026-12-10T08:00:00.000+01:00", created_at: "2026-11-02T08:00:00.000Z", updated_at: $date, signature_url: "https://images.exemple.test/signature.png" }] } },
        input: {}, page: {}, language: "fr"
    });
    RETURN ($read("2026-12-02T09:30:00.000Z")).ok
        AND ($read("2026-13-02T09:30:00.000Z")).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($read(" 2026-12-02T09:30:00.000Z")).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($read("2026-12-02T09:30:00.000Z ")).error.code = "CONNECT_RESPONSE_INVALID";
};
