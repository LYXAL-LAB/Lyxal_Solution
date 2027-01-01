-- lyxal-test: assertions
-- Connecteur la_growth_machine (lot P12) : opérations déclarées, écritures d'une ligne, déclencheur par interrogation des réponses.
-- connecteurs: la_growth_machine
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : clé en Bearer, partages par code et webhooks non repris, listes au total du service
-- en tant que: runner
{
    LET $pkg = fn::test_connector_la_growth_machine();
    LET $by_id = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    LET $list = $by_id("lead_log_list");
    LET $read = |$size: int, $total: int, $page: any| fn::connect_declared_response($list, { response: { status: 200, headers: {}, body: { data: array::repeat({ id: "l" }, $size), total: $total } }, input: { limit: 25 }, page: $page, language: "fr" });
    RETURN $pkg.header.auth.kind == ["bearer"] AND $pkg.header.whoami.operation = "workspace_whoami" AND $pkg.header.triggers.id == ["replies_polled"]
        AND array::is_empty(array::filter($pkg.operations, |$o| string::contains($o.id, "webhook") OR string::contains($o.id, "share")))
        AND ($by_id("email_send")).effect = "write" AND ($by_id("lead_enrich")).input.fields.webhook_url IS NONE
        AND ($by_id("lead_save")).input.fields.custom_attribute20 IS NOT NONE
        AND ($read(10, 30, NONE)).data.next == { skip: 10 } AND ($read(20, 30, { skip: 10 })).data.next IS NONE;
};

-- test: workspace_whoami : l'espace de travail de la clé, pas un autre
-- en tant que: runner
{
    LET $read = |$body: any| fn::connect_op_la_growth_machine_v0_workspace_whoami_response({ response: { status: 200, headers: {}, body: $body }, language: "fr" });
    RETURN fn::connect_op_la_growth_machine_v0_workspace_whoami_request({ input: {} }) == { method: "GET", path: ["workspaces"], auth: "default" }
        AND ($read({ workspaces: [{ workspaceId: "w1", name: "Un", isCurrent: false }, { workspaceId: "w2", name: "Deux", isCurrent: true }] })).data.output == { account_id: "w2", account_label: "Deux" }
        AND ($read({ workspaces: [{ workspaceId: "w1", isCurrent: true }] })).data.output.account_label = "La Growth Machine w1"
        AND ($read({ workspaces: [] })).error.code = "CONNECT_RESPONSE_INVALID" AND ($read(NONE)).error.code = "CONNECT_RESPONSE_INVALID";
};

-- test: une ligne par appel : refus rendu dans une réponse 200, jamais annoncé comme un succès
-- en tant que: runner
{
    LET $reply = |$result: any| { response: { status: 200, headers: {}, body: { data: [{ value: "acme.test", result: $result }] } }, language: "fr" };
    RETURN fn::connect_op_la_growth_machine_v0_lead_unsubscribe_request({ input: { email: "contact@exemple.test", from: "member", member_id: "m1" } }).body.json == { leads: [{ email: "contact@exemple.test", from: "member" }], memberId: "m1" }
        AND fn::connect_op_la_growth_machine_v0_domains_body({ input: { domain: "acme.test" } }) == { domains: ["acme.test"] }
        AND fn::connect_op_la_growth_machine_v0_blacklist_company_add_request({ input: { domain: "acme.test" } }).path == ["company-blacklist"]
        AND fn::connect_op_la_growth_machine_v0_blacklist_company_remove_request({ input: { domain: "acme.test" } }).path == ["company-blacklist", "remove"]
        AND fn::connect_op_la_growth_machine_v0_lead_unsubscribe_response($reply("ALREADY_UNSUBSCRIBED")).ok
        AND fn::connect_op_la_growth_machine_v0_lead_unsubscribe_response($reply("NOT_FOUND")).error.details == { status: 200, provider_code: "NOT_FOUND" }
        AND fn::connect_op_la_growth_machine_v0_blacklist_company_add_response($reply("ADDED")).data.output.result = "ADDED"
        AND fn::connect_op_la_growth_machine_v0_blacklist_company_add_response($reply("REFUSED")).error.code = "CONNECT_REMOTE_REJECTED"
        AND fn::connect_op_la_growth_machine_v0_blacklist_company_remove_response($reply("NOT_FOUND")).ok
        AND fn::connect_op_la_growth_machine_v0_blacklist_company_remove_response($reply("INVALID")).error.code = "CONNECT_REMOTE_REJECTED"
        AND fn::connect_op_la_growth_machine_v0_row($reply(NONE), ["ADDED"]).error.code = "CONNECT_RESPONSE_INVALID";
};

-- test: conversation_changes : lecture depuis une heure avant le curseur, suite par jeton, premier passage sans rien signaler
-- en tant que: runner
{
    LET $request = |$input: any, $page: any| fn::connect_op_la_growth_machine_v0_conversation_changes_request({ input: $input, page: $page }).query;
    LET $read = |$rows: any, $more: any, $token: any, $cursor: any, $page: any| fn::connect_op_la_growth_machine_v0_conversation_changes_response({ response: { status: 200, headers: {}, body: { data: $rows, hasMore: $more, nextToken: $token } }, input: { cursor: $cursor }, page: $page, language: "fr" });
    LET $talk = |$id: string, $at: any| { id: $id, leadId: "lead-" + $id, identityId: "i1", lastMessageAt: $at, lastMessageStatus: "RECEIVED", lastMessageType: "EMAIL", status: "OPEN" };
    LET $page = $read([$talk("a", 1767090000000)], true, "suite", "1767089000000", NONE);
    LET $last = $read([], false, NONE, "1767089000000", $page.data.next);
    RETURN $request({}, NONE) == { limit: "1", sortDirection: "-1", lastMessageStatus: "RECEIVED", sortField: "lastMessageAt" }
        AND $request({ cursor: "1767089000000" }, { token: "suite", top: 1767090000000 }) == { limit: "100", sortDirection: "1", lastMessageAtFrom: "1767085400000", searchAfter: "suite", lastMessageStatus: "RECEIVED", sortField: "lastMessageAt" }
        AND ($request({ cursor: "0" }, NONE)).lastMessageAtFrom = "0"
        AND ($read([$talk("a", 1767090000000)], true, "suite", NONE, NONE)).data == { output: { items: [], cursor: "1767090000000" } }
        AND ($read([], false, NONE, NONE, NONE)).data.output == { items: [], cursor: "0" }
        AND $page.data.next == { token: "suite", top: 1767090000000 } AND $page.data.output.items.key == ["a:1767090000000"] AND $page.data.output.cursor IS NONE
        AND $last.data.output == { items: [], cursor: "1767090000000" };
};

-- test: conversation_changes : réponse incomplète ou suite qui n'avance pas refusées
-- en tant que: runner
{
    LET $read = |$body: any| fn::connect_op_la_growth_machine_v0_conversation_changes_response({ response: { status: 200, headers: {}, body: $body }, input: { cursor: "5" }, page: { token: "suite", top: 5 }, language: "fr" }).error.code;
    RETURN $read({ data: [], hasMore: true, nextToken: "suite" }) = "CONNECT_RESPONSE_INVALID" AND $read({ data: [], hasMore: true, nextToken: NONE }) = "CONNECT_RESPONSE_INVALID"
        AND $read({ data: [] }) = "CONNECT_RESPONSE_INVALID" AND $read({ data: [{ id: "a", lastMessageAt: "hier" }], hasMore: false }) = "CONNECT_RESPONSE_INVALID" AND $read({ data: [], hasMore: false }) IS NONE;
};

-- test: erreurs : débit, clé refusée, service en panne, autre refus
-- en tant que: runner
{
    LET $code = |$status: int, $headers: object| fn::connect_op_la_growth_machine_v0_error({ response: { status: $status, headers: $headers, body: { message: "texte" } }, language: "fr" }).error;
    RETURN ($code(429, { "retry-after": "5" })).details == { status: 429, retry_after: "5" }
        AND ($code(401, {})).code = "CONNECT_REMOTE_AUTH_FAILED" AND ($code(503, {})).code = "CONNECT_REMOTE_UNAVAILABLE"
        AND ($code(400, {})).code = "CONNECT_REMOTE_REJECTED";
};
