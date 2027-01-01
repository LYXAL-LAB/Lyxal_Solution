-- lyxal-test: assertions
-- Connecteur kizeo_forms (lot P6, terrain) : opérations déclarées, utilisateur du jeton,
-- déclencheur par interrogation des saisies.
-- connecteurs: kizeo_forms
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : jeton tel quel dans Authorization, mot de passe jamais saisi, écriture refusée dans un 200
-- en tant que: runner
{
    LET $pkg = fn::test_connector_kizeo_forms();
    LET $update = array::find($pkg.operations, |$o| $o.id = "user_update");
    LET $read = |$status: string| fn::connect_declared_response($update, { response: { status: 200, headers: {}, body: { status: $status, message: "texte" } }, input: { user_id: 7, login: "camille" }, language: "fr" });
    RETURN $pkg.header.auth[0].token_template = "{token}" AND $pkg.header.triggers.id == ["form_data_polled"]
        AND $update.input.fields.password IS NONE AND ($read("ok")).ok
        AND ($read("error")).error.code = "CONNECT_REMOTE_REJECTED";
};

-- test: list_item_list : suite par décalage tant que la page est pleine
-- en tant que: runner
{
    LET $op = array::find(fn::test_connector_kizeo_forms().operations, |$o| $o.id = "list_item_list");
    LET $read = |$items: any| fn::connect_declared_response($op, { response: { status: 200, headers: {}, body: $items }, input: { list_id: 20, limit: 2 }, page: { offset: 2 }, language: "fr" });
    RETURN <int> ($read([{ id: "a" }, { id: "b" }])).data.next.offset = 4 AND ($read([{ id: "a" }])).data.next IS NONE;
};

-- test: user_whoami : utilisateur courant, sans lui réponse refusée
-- en tant que: runner
{
    LET $read = |$users: any| fn::connect_op_kizeo_forms_v0_user_whoami_response({ response: { status: 200, headers: {}, body: { status: "ok", data: { users: $users } } }, input: {}, language: "fr" });
    RETURN ($read([{ id: "6", is_current_user: false }, { id: 7, first_name: "Camille", last_name: "", is_current_user: true }])).data.output == { account_id: "7", account_label: "Camille" }
        AND ($read([{ id: "6", is_current_user: false }])).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($read(NONE)).error.code = "CONNECT_RESPONSE_INVALID";
};

-- test: form_data_changes : relecture depuis le curseur, premier passage sur une veille, plus de 500 saisies de même date lues en une passe
-- en tant que: runner
{
    LET $read = |$body: any, $cursor: any| fn::connect_op_kizeo_forms_v0_form_data_changes_response({ response: { status: 200, headers: {}, body: $body }, input: { form_id: 100, cursor: $cursor }, language: "fr" });
    LET $request = fn::connect_op_kizeo_forms_v0_form_data_changes_request({ input: { form_id: 100, cursor: "2026-12-01 08:00:00" } });
    LET $first = fn::connect_op_kizeo_forms_v0_form_data_changes_request({ input: { form_id: 100 } });
    LET $many = array::map(array::range(0, 501), |$n| { _id: <string> $n, _create_time: "2026-12-01 08:00:00", _update_time: IF $n = 0 { "2026-12-03 08:00:00" } ELSE { "2026-12-02 08:00:00" } });
    LET $page = $read({ status: "ok", data: $many }, "2026-12-01 08:00:00");
    LET $bare = $read([{ _id: 1, _create_time: "2026-12-02 09:00:00", _update_time: "2026-12-02 09:00:00" }], "2026-12-01 08:00:00");
    RETURN $request.body.json.filters[0].val = "2026-12-01 08:00:00" AND $request.path == ["v3", "forms", "100", "data", "advanced"]
        AND fn::validation_regex($first.body.json.filters[0].val, "^[0-9]{4}-[0-9]{2}-[0-9]{2} [0-9:]{8}$").valid
        AND array::len($page.data.output.items) = 501 AND array::last($page.data.output.items).key = "0|2026-12-03 08:00:00" AND $page.data.output.cursor = "2026-12-03 08:00:00"
        AND $bare.data.output.items[0].type = "form_data.created" AND $bare.data.output.items[0].key = "1|2026-12-02 09:00:00"
        AND ($read([], "2026-12-01 08:00:00")).data.output == { items: [], cursor: "2026-12-01 08:00:00" }
        AND ($read({ status: "ok", data: [{ _id: 1, _update_time: "hier" }] }, NONE)).error.code = "CONNECT_RESPONSE_INVALID";
};

-- test: erreurs : débit, jeton refusé, service en panne, autre refus
-- en tant que: runner
{
    LET $code = |$status: int, $headers: object| fn::connect_op_kizeo_forms_v0_error({ response: { status: $status, headers: $headers, body: {} }, language: "fr" }).error;
    RETURN ($code(429, { "retry-after": "5" })).details == { status: 429, retry_after: "5" }
        AND ($code(401, {})).code = "CONNECT_REMOTE_AUTH_FAILED" AND ($code(500, {})).code = "CONNECT_REMOTE_UNAVAILABLE"
        AND ($code(410, {})).code = "CONNECT_REMOTE_REJECTED";
};

-- test: form_data_changes : une création dite une seule fois : jamais « créé » pour une fiche déjà vue puis modifiée, « créé » pour une création modifiée entre deux passes
-- en tant que: runner
{
    LET $row = |$id: any, $made: any, $changed: any| { _id: $id, _form_id: "5", _create_time: $made, _update_time: $changed };
    LET $read = fn::connect_op_kizeo_forms_v0_form_data_changes_response({ response: { status: 200, headers: {}, body: { data: [$row("1", "2026-12-01 09:00:00", "2026-12-01 10:05:00"), $row("2", "2026-12-01 10:01:00", "2026-12-01 10:05:00"), $row("3", "2026-12-01 10:00:00", "2026-12-01 10:05:00"), $row("4", "2026-12-01 10:02:00", "2026-12-01 10:02:00")] } }, input: { form_id: 5, cursor: "2026-12-01 10:00:00" }, page: NONE, language: "fr" });
    LET $types = object::from_entries(array::map($read.data.output.items, |$i| [string::split($i.key, "|")[0], array::last(string::split($i.type, "."))]));
    -- 1 et 3 : créées avant le curseur ou à sa date ; 2 : créée après, modifiée depuis ; 4 : jamais modifiée
    RETURN $types == { "1": "updated", "2": "created", "3": "updated", "4": "created" };
};

-- test: form_data_changes : une date impossible (mois 13) ou entourée d'espaces est une réponse refusée, jamais une erreur de la base
-- en tant que: runner
{
    LET $read = |$date: string| fn::connect_op_kizeo_forms_v0_form_data_changes_response({
        response: { status: 200, headers: {}, body: { status: "ok", data: [{ _id: "9001", _record_number: "12", _form_id: "100", _user_id: "7", _recipient_id: NULL, _direction: "save", _create_time: "2026-12-01 08:00:00", _update_time: $date, _answer_time: "2026-12-01 08:00:00", client: "Atelier Exemple" }] } },
        input: { form_id: 100, cursor: "2026-11-30 10:00:00" }, page: {}, language: "fr"
    });
    RETURN ($read("2026-12-01 09:00:00")).ok
        AND ($read("2026-13-01 09:00:00")).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($read(" 2026-12-01 09:00:00")).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($read("2026-12-01 09:00:00 ")).error.code = "CONNECT_RESPONSE_INVALID";
};
