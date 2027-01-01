-- lyxal-test: assertions
-- Connecteur smsmode (lot P12) : opérations déclarées, déclencheur par interrogation des réponses.
-- connecteurs: smsmode
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : clé en en-tête, adresses de rappel ni saisies ni rendues, simulation lue, total des listes
-- en tant que: runner
{
    LET $pkg = fn::test_connector_smsmode();
    LET $by_id = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    LET $list = $by_id("message_list");
    LET $read = |$size: int, $total: int, $page: any| fn::connect_declared_response($list, { response: { status: 200, headers: {}, body: { items: array::repeat({ messageId: "m" }, $size), totalCount: $total } }, input: { page_size: 10 }, page: $page, language: "fr" });
    RETURN $pkg.header.auth.kind == ["api_key_header"] AND $pkg.header.triggers.id == ["replies_polled"]
        AND ($by_id("message_send")).input.fields.callback_url_status IS NONE AND ($by_id("message_send")).effect = "write" AND ($by_id("message_simulate")).effect = "read"
        AND array::len(array::filter($pkg.operations, |$o| string::contains($o.id, "credential"))) = 0
        -- Une page courte n'est pas la dernière, une page pleine peut l'être
        AND ($read(3, 25, NONE)).data.next == { page: 2 } AND ($read(10, 20, { page: 2 })).data.next IS NONE;
};

-- test: reply_changes : lecture depuis une heure avant le curseur, pages jusqu'au total, premier passage sans rien signaler
-- en tant que: runner
{
    LET $request = |$input: any, $page: any| fn::connect_op_smsmode_v0_reply_changes_request({ input: $input, page: $page }).query;
    LET $read = |$rows: any, $total: any, $cursor: any, $page: any| fn::connect_op_smsmode_v0_reply_changes_response({ response: { status: 200, headers: {}, body: { items: $rows, totalCount: $total, startDate: "2026-12-20T08:00:00" } }, input: { cursor: $cursor }, page: $page, language: "fr" });
    LET $reply = |$id: string, $at: any| { messageId: $id, originMessageId: "o-" + $id, sentDate: $at, from: "33600000003", recipient: { to: "36034" }, body: { text: "Oui" }, channel: { channelId: "c1" } };
    LET $first = $read([$reply("a", "2026-12-30T09:00:00")], 40, NONE, NONE);
    LET $page = $read([$reply("a", "2026-12-30T09:00:00"), $reply("b", "2026-12-30T10:00:00")], 150, "2026-12-30T09:00:00", NONE);
    LET $last = $read([$reply("c", "2026-12-30T11:00:00")], 150, "2026-12-30T09:00:00", $page.data.next);
    RETURN $request({ cursor: "2026-12-30T09:00:00" }, { page: 2 }) == { page: "2", pageSize: "100", "searchBy[direction]": "MO", "sortBy[sentDate]": "ASC", startDate: "2026-12-30T08:00:00" }
        AND $request({}, NONE) == { page: "1", pageSize: "1", "searchBy[direction]": "MO", "sortBy[sentDate]": "DESC" }
        AND $first.data.output == { items: [], cursor: "2026-12-30T09:00:00" } AND $first.data.next IS NONE
        AND ($read([], 0, NONE, NONE)).data.output == { items: [], cursor: "2026-12-20T08:00:00" }
        AND $page.data.next == { page: 2, top: "2026-12-30T10:00:00" } AND $page.data.output.cursor IS NONE AND $page.data.output.items.key == ["a", "b"]
        AND $last.data.output.cursor = "2026-12-30T11:00:00" AND $last.data.output.items[0].data.text = "Oui" AND $last.data.next IS NONE
        -- Rien de nouveau : le curseur ne recule pas
        AND ($read([], 0, "2026-12-30T09:00:00", NONE)).data.output == { items: [], cursor: "2026-12-30T09:00:00" };
};

-- test: reply_changes : date ou total illisible refusés
-- en tant que: runner
{
    LET $read = |$row: any, $total: any| fn::connect_op_smsmode_v0_reply_changes_response({ response: { status: 200, headers: {}, body: { items: [$row], totalCount: $total } }, input: { cursor: "2026-12-30T09:00:00" }, page: NONE, language: "fr" }).error.code;
    RETURN $read({ messageId: "a", sentDate: "hier" }, 1) = "CONNECT_RESPONSE_INVALID" AND $read({ sentDate: "2026-12-30T09:00:00" }, 1) = "CONNECT_RESPONSE_INVALID"
        AND $read({ messageId: "a", sentDate: "2026-12-30T09:00:00" }, NONE) = "CONNECT_RESPONSE_INVALID" AND $read({ messageId: "a", sentDate: "2026-12-30T09:00:00" }, 1) IS NONE
        AND fn::connect_op_smsmode_v0_stamp("2026-02-31T09:00:00") IS NONE AND fn::connect_op_smsmode_v0_stamp("2026-02-01T09:00:00+01:00") = "2026-02-01T09:00:00";
};

-- test: erreurs : débit, clé refusée, service en panne, autre refus
-- en tant que: runner
{
    LET $code = |$status: int, $headers: object| fn::connect_op_smsmode_v0_error({ response: { status: $status, headers: $headers, body: { message: "texte" } }, language: "fr" }).error;
    RETURN ($code(429, { "retry-after": "5" })).details == { status: 429, retry_after: "5" }
        AND ($code(401, {})).code = "CONNECT_REMOTE_AUTH_FAILED" AND ($code(503, {})).code = "CONNECT_REMOTE_UNAVAILABLE"
        AND ($code(400, {})).code = "CONNECT_REMOTE_REJECTED";
};

-- test: reply_changes : une date impossible (mois 13) ou entourée d'espaces est une réponse refusée, jamais une erreur de la base
-- en tant que: runner
{
    LET $read = |$date: string| fn::connect_op_smsmode_v0_reply_changes_response({
        response: { status: 200, headers: {}, body: { page: 1, pageSize: 100, count: 1, totalCount: 1, items: [{ messageId: "67c15045-1067-4588-ba3c-737cc5051468", sentDate: $date, type: "SMS", direction: "MO", from: "33600000003" }] } },
        input: { cursor: "2026-12-30T09:00:00" }, page: {}, language: "fr"
    });
    RETURN ($read("2026-12-30T10:00:00")).ok
        AND ($read("2026-13-30T10:00:00")).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($read(" 2026-12-30T10:00:00")).error.code = "CONNECT_RESPONSE_INVALID";
};
