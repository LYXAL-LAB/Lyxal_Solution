-- lyxal-test: assertions
-- Connecteur miro (lot P5, travail d'équipe) : opérations déclarées, « qui suis-je » et
-- interrogation des tableaux en fonctions propres.
-- connecteurs: miro
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : moyens, portées, déclencheur, opérations écrites à la main
-- en tant que: runner
{
    LET $pkg = fn::test_connector_miro();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    RETURN $pkg.header.base_url = "https://api.miro.com" AND $pkg.header.auth.kind == ["oauth2_code", "bearer"]
        AND $pkg.header.auth[0].client_auth = "client_secret_post" AND $pkg.header.auth[0].default_scopes == ["boards:read"]
        AND $pkg.header.triggers.id == ["boards_polled"] AND $pkg.header.triggers[0].operation = "board_changes"
        AND array::len($pkg.operations) = 80
        AND ($op("board_sticky_note_create")).scopes == ["boards:write"] AND ($op("board_item_list")).scopes == ["boards:read"];
};

-- test: board_list : pages par décalage jusqu'au total ; nombre par page entier, borné à 50 ; code d'erreur au pointeur /code
-- en tant que: runner
{
    LET $op = array::find(fn::test_connector_miro().operations, |$o| $o.id = "board_list");
    LET $read = |$page: any, $total: int| fn::connect_declared_response($op, { response: { status: 200, headers: {}, body: { total: $total, data: [{ id: "a" }, { id: "b" }] } }, input: { limit: 2 }, page: $page, language: "fr" });
    LET $refused = fn::connect_declared_response($op, { response: { status: 403, headers: {}, body: { status: 403, code: "insufficientPermissions", message: "texte" } }, input: {}, language: "fr" });
    RETURN <int> ($read(NONE, 5)).data.next.offset = 2 AND ($read({ offset: 4 }, 6)).data.next IS NONE
        AND !(fn::connect_input_check({ limit: 51 }, $op.input)).valid AND (fn::connect_input_check({ limit: 50 }, $op.input)).valid
        AND $refused.error.code = "CONNECT_REMOTE_REJECTED" AND $refused.error.details.provider_code = "insufficientPermissions";
};

-- test: token_whoami : équipe et personne ; réponse sans équipe refusée
-- en tant que: runner
{
    LET $call = |$status: int, $body: any| fn::connect_op_miro_v0_token_whoami_response({ response: { status: $status, headers: {}, body: $body }, input: {}, language: "fr" });
    RETURN ($call(200, { user: { id: "2", name: "Camille" }, team: { id: "1", name: "Chantiers" } })).data.output == { account_id: "1:2", account_label: "Chantiers – Camille", team_id: "1" }
        AND ($call(200, { user: { id: "2" }, team: { id: "1" } })).data.output.account_label = "1:2"
        AND ($call(200, { user: { id: "2" } })).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(401, { code: "tokenNotProvided" })).error.details == { status: 401, provider_code: "tokenNotProvided" }
        AND ($call(429, { code: "tooManyRequests" })).error.code = "CONNECT_REMOTE_RATE_LIMITED";
};

-- test: board_changes : premier passage sans rien signaler, limite tirée du curseur même ancien, ordre de la liste sans effet
-- en tant que: runner
{
    LET $call = |$given: object, $page: any, $data: any| fn::connect_op_miro_v0_board_changes_response({ response: { status: 200, headers: {}, body: { data: $data } }, input: $given, page: $page, language: "fr" });
    LET $new = { id: "b", name: "Atelier", createdAt: "2024-03-01T07:00:00Z", modifiedAt: "2024-03-01T08:00:00Z" };
    LET $old = { id: "a", name: "Plan", createdAt: "2024-01-01T00:00:00Z", modifiedAt: "2024-02-01T00:00:00Z" };
    LET $given = { team_id: "1", cursor: "2024-02-29T23:59:59Z" };
    LET $read = $call($given, NONE, [$old, $new]);
    RETURN ($call({ team_id: "1" }, NONE, [$old, $new])).data == { output: { items: [], cursor: "2024-03-01T08:00:00Z" } }
        AND ($call({ team_id: "1" }, NONE, [])).data.output.cursor = "2000-01-01T00:00:00Z"
        AND $read.data.output.items.key == ["b|2024-03-01T08:00:00Z"] AND $read.data.output.items[0].type = "board.created"
        AND $read.data.output == ($call($given, NONE, [$new, $old])).data.output
        AND ($call($given, NONE, [$old])).data.output == { items: [], cursor: "2024-02-29T23:59:59Z" }
        AND ($call($given, NONE, [{ id: "a" }])).error.code = "CONNECT_RESPONSE_INVALID";
};

-- test: board_changes : page pleine suivie d'une autre, date la plus récente portée, 500 tableaux au plus
-- en tant que: runner
{
    LET $given = { team_id: "1", cursor: "2026-12-01T00:00:00Z" };
    LET $boards = array::map(array::range(0..50), |$i| { id: "t" + <string> $i, name: "T", createdAt: "2026-11-01T00:00:00Z", modifiedAt: "2026-12-02T00:00:00Z" });
    LET $call = |$page: any| fn::connect_op_miro_v0_board_changes_response({ response: { status: 200, headers: {}, body: { data: $boards } }, input: $given, page: $page, language: "fr" });
    RETURN ($call(NONE)).data.next == { offset: 50, top: "2026-12-02T00:00:00Z" } AND ($call(NONE)).data.output.cursor IS NONE
        AND ($call({ offset: 50, top: "2026-12-03T00:00:00Z" })).data.next == { offset: 100, top: "2026-12-03T00:00:00Z" }
        AND ($call({ offset: 450, top: "2026-12-03T00:00:00Z" })).data.next IS NONE
        AND ($call({ offset: 450, top: "2026-12-03T00:00:00Z" })).data.output.cursor = "2026-12-03T00:00:00Z"
        AND (fn::connect_op_miro_v0_board_changes_request({ input: $given, page: { offset: 50 }, config: {}, account: {}, language: "fr" })).query.offset = "50";
};

-- test: board_changes : total annoncé : une page courte n'est pas la dernière, une page pleine peut l'être
-- en tant que: runner
{
    LET $given = { team_id: "1", cursor: "2026-12-01T00:00:00Z" };
    LET $boards = array::map(array::range(0..50), |$i| { id: "t" + <string> $i, name: "T", createdAt: "2026-11-01T00:00:00Z", modifiedAt: "2026-12-02T00:00:00Z" });
    LET $call = |$data: any, $total: int, $page: any| (fn::connect_op_miro_v0_board_changes_response({ response: { status: 200, headers: {}, body: { data: $data, total: $total } }, input: $given, page: $page, language: "fr" })).data;
    RETURN ($call(array::slice($boards, 0, 48), 70, NONE)).next == { offset: 50, top: "2026-12-02T00:00:00Z" }
        AND ($call(array::slice($boards, 0, 20), 70, { offset: 50, top: "2026-12-02T00:00:00Z" })).next IS NONE
        AND ($call($boards, 50, NONE)).next IS NONE AND ($call($boards, 50, NONE)).output.cursor = "2026-12-02T00:00:00Z";
};

-- test: erreurs : classées, texte du service jamais recopié
-- en tant que: runner
{
    LET $err = |$status: int| fn::connect_op_miro_v0_error({ response: { status: $status, headers: { "retry-after": "2" }, body: { message: "personne@exemple.test" } }, language: "fr" }).error;
    RETURN ($err(429)).code = "CONNECT_REMOTE_RATE_LIMITED" AND ($err(429)).details.retry_after = "2"
        AND ($err(401)).code = "CONNECT_REMOTE_AUTH_FAILED" AND ($err(503)).code = "CONNECT_REMOTE_UNAVAILABLE"
        AND ($err(403)).code = "CONNECT_REMOTE_REJECTED" AND ($err(403)).details == { status: 403 };
};

-- test: board_changes : une création dite une seule fois : jamais « créé » pour une fiche déjà vue puis modifiée, « créé » pour une création modifiée entre deux passes
-- en tant que: runner
{
    LET $row = |$id: any, $made: any, $changed: any| { id: $id, name: "T", createdAt: $made, modifiedAt: $changed };
    LET $read = fn::connect_op_miro_v0_board_changes_response({ response: { status: 200, headers: {}, body: { data: [$row("1", "2026-12-01T09:00:00Z", "2026-12-01T10:05:00Z"), $row("2", "2026-12-01T10:01:00Z", "2026-12-01T10:05:00Z"), $row("3", "2026-12-01T10:00:00Z", "2026-12-01T10:05:00Z"), $row("4", "2026-12-01T10:02:00Z", "2026-12-01T10:02:00Z")] } }, input: { team_id: "1", cursor: "2026-12-01T10:00:00Z" }, page: NONE, language: "fr" });
    LET $types = object::from_entries(array::map($read.data.output.items, |$i| [string::split($i.key, "|")[0], array::last(string::split($i.type, "."))]));
    -- 1 et 3 : créées avant le curseur ou à sa date ; 2 : créée après, modifiée depuis ; 4 : jamais modifiée
    RETURN $types == { "1": "updated", "2": "created", "3": "updated", "4": "created" };
};

-- test: board_changes : une date impossible (mois 13) ou entourée d'espaces est une réponse refusée, jamais une erreur de la base
-- en tant que: runner
{
    LET $read = |$date: string| fn::connect_op_miro_v0_board_changes_response({
        response: { status: 200, headers: {}, body: { data: [{ id: "tableau-1", type: "board", name: "Plan du chantier", createdAt: "2026-11-02T08:00:00Z", modifiedAt: $date, viewLink: "https://miro.com/app/board/tableau-1" }, { id: "tableau-2", type: "board", name: "Atelier", createdAt: "2026-12-02T09:00:00Z", modifiedAt: $date, viewLink: "https://miro.com/app/board/tableau-2" }, { id: "tableau-3", type: "board", name: "Archives", createdAt: "2026-01-05T08:00:00Z", modifiedAt: $date, viewLink: "https://miro.com/app/board/tableau-3" }], total: 3, size: 3, offset: 0, limit: 50, type: "list" } },
        input: { team_id: "3074457345618265001" }, page: {}, language: "fr"
    });
    RETURN ($read("2026-12-02T09:30:00Z")).ok
        AND ($read("2026-13-02T09:30:00Z")).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($read(" 2026-12-02T09:30:00Z")).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($read("2026-12-02T09:30:00Z ")).error.code = "CONNECT_RESPONSE_INVALID";
};
