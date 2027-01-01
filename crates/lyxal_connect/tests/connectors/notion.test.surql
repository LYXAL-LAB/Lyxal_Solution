-- lyxal-test: assertions
-- Connecteur notion : fonctions propres jouées sous l'identité sans droits des fonctions de
-- connecteurs (« qui suis-je » de l'espace de travail, déclencheurs par interrogation des pages et
-- des entrées d'une source de données, erreurs de Notion) ; opérations déclarées : en-tête
-- Notion-Version, pagination par start_cursor, envoi d'un fichier en multipart/form-data.
-- connecteurs: notion
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : en-tête, moyens, essai et « qui suis-je », déclencheurs, opérations déclarées
-- en tant que: runner
{
    LET $pkg = fn::test_connector_notion();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    RETURN $pkg.header.id = "notion" AND $pkg.header.base_url = "https://api.notion.com"
        AND $pkg.header.test.operation = "user_me" AND $pkg.header.whoami.operation = "workspace_whoami"
        AND $pkg.header.auth.kind == ["bearer", "oauth2_code"]
        AND $pkg.header.triggers.id == ["events", "pages", "entries"]
        AND $pkg.header.triggers[0].handshake = "notion_verification_token" AND $pkg.header.triggers[0].secret = "handshake"
        AND $pkg.operations.id CONTAINSALL ["workspace_whoami", "file_upload_send", "skill_upload", "page_changes", "data_source_changes", "session_message_send"]
        AND ($op("block_children_list")).http.headers == { "notion-version": "2026-12-01" }
        AND ($op("block_children_list")).pagination == { style: "cursor_param", param: "start_cursor", next: "/next_cursor", has_more: "/has_more" }
        AND ($op("search")).effect = "read" AND ($op("search")).pagination.style = "body_cursor"
        AND ($op("file_upload_send")).http.body.encoder = "multipart_form_data";
};

-- test: opérations déclarées : envoi d'un fichier (formulaire), page suivante d'une liste, erreur au pointeur /code
-- en tant que: runner
{
    LET $ops = fn::test_connector_notion().operations;
    LET $send = array::find($ops, |$o| $o.id = "file_upload_send");
    LET $list = array::find($ops, |$o| $o.id = "comment_list");
    LET $request = fn::connect_declared_request($send, { input: { file_upload_id: "0190a2b4-7c1e-7d3a-9f00-1234567890ab", filename: "note.txt", content_type: "text/plain", content_base64: "Qm9uam91ciAhCg==" }, config: {}, account: {}, language: "fr" });
    LET $listed = fn::connect_declared_response($list, { response: { status: 200, headers: {}, body: { object: "list", results: [{ id: "c1" }], has_more: true, next_cursor: "c2" } }, input: { block_id: "b1" }, language: "fr" }).data;
    LET $refused = fn::connect_declared_response($list, { response: { status: 400, headers: {}, body: { object: "error", status: 400, code: "validation_error", message: "body failed validation" } }, input: { block_id: "b1" }, language: "fr" });
    RETURN $request.path == ["v1", "file_uploads", "0190a2b4-7c1e-7d3a-9f00-1234567890ab", "send"]
        AND $request.body == { encoder: "multipart_form_data", value: { file: { field: "file", filename: "note.txt", content_type: "text/plain", content_base64: "Qm9uam91ciAhCg==" } } }
        AND $listed.next == { start_cursor: "c2" }
        AND $refused.error.code = "CONNECT_REMOTE_REJECTED" AND $refused.error.details.provider_code = "validation_error";
};

-- test: workspace_whoami : requête, espace de travail, utilisateur personne, erreurs (jeton, débit, indisponibilité)
-- en tant que: runner
{
    LET $call = |$status: int, $headers: object, $body: any| fn::connect_op_notion_v0_workspace_whoami_response({ response: { status: $status, headers: $headers, body: $body }, input: {}, language: "fr" });
    LET $bot = { object: "user", id: "u1", type: "bot", bot: { owner: { type: "user", user: { object: "user", id: "u2" } }, workspace_id: "w1", workspace_name: "Espace d'essai" } };
    RETURN fn::connect_op_notion_v0_workspace_whoami_request({ input: {}, config: {}, account: {}, language: "fr" })
            == { method: "GET", path: ["v1", "users", "me"], headers: { "notion-version": "2026-12-01" }, auth: "default" }
        AND ($call(200, {}, $bot)).data == { output: { account_id: "w1", account_label: "Espace d'essai", owner_type: "user" } }
        AND ($call(200, {}, { object: "user", id: "u3", type: "person", person: {} })).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(401, {}, { object: "error", code: "unauthorized" })).error.details == { status: 401, provider_code: "unauthorized" }
        AND ($call(429, { "retry-after": "2" }, { object: "error", code: "rate_limited" })).error.details == { status: 429, provider_code: "rate_limited", retry_after: "2" }
        AND ($call(529, {}, {})).error.code = "CONNECT_REMOTE_UNAVAILABLE"
        AND ($call(404, {}, { code: "object_not_found" })).error.code = "CONNECT_REMOTE_REJECTED";
};

-- test: aides : heure arrondie à la minute, résultats hors contrat
-- en tant que: runner
{
    LET $minute = fn::connect_op_notion_v0_minute();
    RETURN string::ends_with($minute, ":00.000Z") AND string::len($minute) = 24
        AND fn::connect_op_notion_v0_items({ response: { status: 200, headers: {}, body: { results: [{ id: "p1" }] } } }) IS NONE
        AND fn::connect_op_notion_v0_items({ response: { status: 200, headers: {}, body: {} } }) IS NONE
        AND fn::connect_op_notion_v0_items({ response: { status: 200, headers: {}, body: { results: [] } } }) == [];
};

-- test: page_changes : requête (page suivante par start_cursor), premier passage, page entièrement nouvelle, dernière page, passe sans résultat
-- en tant que: runner
{
    LET $page = |$id: string, $at: string| { object: "page", id: $id, url: "https://www.notion.so/" + $id, created_time: "2026-11-20T08:00:00.000Z", last_edited_time: $at, in_trash: false, parent: { type: "workspace", workspace: true }, properties: {} };
    LET $call = |$input: object, $page_arg: any, $body: object| fn::connect_op_notion_v0_page_changes_response({ response: { status: 200, headers: {}, body: $body }, input: $input, page: $page_arg, language: "fr" });
    LET $first = $call({}, NONE, { results: [$page("p1", "2026-12-01T09:00:00.000Z")], has_more: true, next_cursor: "n1" });
    LET $all_new = $call({ cursor: "2026-12-01T08:00:00.000Z" }, NONE, { results: [$page("p2", "2026-12-01T10:00:00.000Z"), $page("p1", "2026-12-01T09:00:00.000Z")], has_more: true, next_cursor: "n1" });
    LET $last = $call({ cursor: "2026-12-01T08:00:00.000Z" }, { start_cursor: "n1", top: "2026-12-01T10:00:00.000Z" }, { results: [$page("p3", "2026-12-01T08:00:00.000Z"), $page("p4", "2026-12-01T07:00:00.000Z")], has_more: true, next_cursor: "n2" });
    LET $empty = $call({}, NONE, { results: [], has_more: false, next_cursor: NONE });
    RETURN fn::connect_op_notion_v0_page_changes_request({ input: {}, config: {}, account: {}, language: "fr" }).body.json
            == { filter: { property: "object", value: "page" }, sort: { timestamp: "last_edited_time", direction: "descending" }, page_size: 100 }
        AND fn::connect_op_notion_v0_page_changes_request({ input: { cursor: "2026-12-01T08:00:00.000Z" }, config: {}, account: {}, page: { start_cursor: "n1", top: "2026-12-01T10:00:00.000Z" }, language: "fr" }).body.json.start_cursor = "n1"
        AND $first.data == { output: { items: [], cursor: "2026-12-01T09:00:00.000Z" } }
        AND $all_new.data.next == { start_cursor: "n1", top: "2026-12-01T10:00:00.000Z" } AND $all_new.data.output.items.key == ["p2@2026-12-01T10:00:00.000Z", "p1@2026-12-01T09:00:00.000Z"]
        AND $last.data.output == { items: [{ key: "p3@2026-12-01T08:00:00.000Z", at: "2026-12-01T08:00:00.000Z", type: "page", data: { id: "p3", object: "page", url: "https://www.notion.so/p3", created_time: "2026-11-20T08:00:00.000Z", last_edited_time: "2026-12-01T08:00:00.000Z", in_trash: false, parent: { type: "workspace", workspace: true } } }], cursor: "2026-12-01T10:00:00.000Z" }
        AND $last.data.next IS NONE
        AND string::ends_with($empty.data.output.cursor, ":00.000Z")
        AND fn::connect_op_notion_v0_page_changes_response({ response: { status: 200, headers: {}, body: { results: [{ id: "p1" }] } }, input: {}, language: "fr" }).error.code = "CONNECT_RESPONSE_INVALID"
        AND fn::connect_op_notion_v0_page_changes_response({ response: { status: 503, headers: {}, body: { code: "service_unavailable" } }, input: {}, language: "fr" }).error.code = "CONNECT_REMOTE_UNAVAILABLE";
};

-- test: data_source_changes : requête filtrée par le curseur, page suivante, réponse et erreurs
-- en tant que: runner
{
    LET $entry = { object: "page", id: "e1", url: "https://www.notion.so/e1", created_time: "2026-11-20T08:00:00.000Z", last_edited_time: "2026-12-01T10:15:00.000Z", in_trash: false, parent: { type: "data_source_id", data_source_id: "s1" }, properties: {} };
    LET $request = fn::connect_op_notion_v0_data_source_changes_request({ input: { data_source_id: "s1", cursor: "2026-12-01T08:00:00.000Z" }, config: {}, account: {}, page: { start_cursor: "n1", top: "2026-12-01T10:15:00.000Z" }, language: "fr" });
    LET $done = fn::connect_op_notion_v0_data_source_changes_response({ response: { status: 200, headers: {}, body: { results: [$entry], has_more: false, next_cursor: NONE } }, input: { data_source_id: "s1", cursor: "2026-12-01T08:00:00.000Z" }, language: "fr" });
    RETURN $request.method = "POST" AND $request.path == ["v1", "data_sources", "s1", "query"]
        AND $request.body.json == { sorts: [{ timestamp: "last_edited_time", direction: "descending" }], page_size: 100, filter: { timestamp: "last_edited_time", last_edited_time: { on_or_after: "2026-12-01T08:00:00.000Z" } }, start_cursor: "n1" }
        AND fn::connect_op_notion_v0_data_source_changes_request({ input: { data_source_id: "s1" }, config: {}, account: {}, language: "fr" }).body.json.filter IS NONE
        AND $done.data.output.cursor = "2026-12-01T10:15:00.000Z" AND $done.data.output.items[0].key = "e1@2026-12-01T10:15:00.000Z"
        AND fn::connect_op_notion_v0_data_source_changes_response({ response: { status: 404, headers: {}, body: { code: "object_not_found" } }, input: { data_source_id: "s1" }, language: "fr" }).error.details == { status: 404, provider_code: "object_not_found" }
        AND fn::connect_op_notion_v0_data_source_changes_response({ response: { status: 200, headers: {}, body: { results: "x" } }, input: { data_source_id: "s1" }, language: "fr" }).error.code = "CONNECT_RESPONSE_INVALID";
};

-- test: error : code de Notion trop long écarté des détails
-- en tant que: runner
RETURN fn::connect_op_notion_v0_error({ response: { status: 409, headers: {}, body: { code: string::repeat("x", 65) } }, language: "fr" }).error.details == { status: 409 };

-- test: changes : premier passage sans élément, éléments récents gardés, page suivante si toute la page est nouvelle
-- en tant que: runner
{
    LET $r = |$id: string, $at: string| { id: $id, object: "page", last_edited_time: $at };
    LET $first = fn::connect_op_notion_v0_changes({ input: {}, response: { body: { has_more: false } } }, [$r("p1", "2026-12-01T10:00:00.000Z")]);
    LET $partial = fn::connect_op_notion_v0_changes({ input: { cursor: "2026-12-01T09:00:00.000Z" }, response: { body: { has_more: true, next_cursor: "n1" } } }, [$r("p2", "2026-12-01T10:00:00.000Z"), $r("p1", "2026-12-01T08:00:00.000Z")]);
    LET $full = fn::connect_op_notion_v0_changes({ input: { cursor: "2026-12-01T09:00:00.000Z" }, response: { body: { has_more: true, next_cursor: "n1" } } }, [$r("p2", "2026-12-01T10:00:00.000Z")]);
    RETURN $first.data == { output: { items: [], cursor: "2026-12-01T10:00:00.000Z" } }
        AND $partial.data.output.items.key == ["p2@2026-12-01T10:00:00.000Z"] AND $partial.data.output.cursor = "2026-12-01T10:00:00.000Z" AND $partial.data.next IS NONE
        AND $full.data.next == { start_cursor: "n1", top: "2026-12-01T10:00:00.000Z" } AND $full.data.output.cursor IS NONE;
};

-- test: page_changes : une date impossible (mois 13) ou entourée d'espaces est une réponse refusée, jamais une erreur de la base
-- en tant que: runner
{
    LET $read = |$date: string| fn::connect_op_notion_v0_page_changes_response({
        response: { status: 200, headers: {}, body: { object: "list", type: "page_or_data_source", page_or_data_source: {}, results: [{ object: "page", id: "0190a2b4-7c1e-7d3a-9f00-1234567890ab", created_time: "2026-11-20T08:00:00.000Z", last_edited_time: $date, in_trash: false, url: "https://www.notion.so/exemple-0190a2b47c1e7d3a9f001234567890ab", parent: { type: "workspace", workspace: true }, properties: { title: { id: "title", type: "title", title: [] } } }, { object: "page", id: "0190a2b4-7c1e-7d3a-9f00-1234567890ac", created_time: "2026-11-20T08:00:00.000Z", last_edited_time: $date, in_trash: false, url: "https://www.notion.so/exemple-0190a2b47c1e7d3a9f001234567890ac", parent: { type: "data_source_id", data_source_id: "0190a2b4-7c1e-7d3a-9f00-0000000000a1" }, properties: { title: { id: "title", type: "title", title: [] } } }], has_more: true, next_cursor: "0190a2b4-7c1e-7d3a-9f00-1234567890ad" } },
        input: { cursor: "2026-12-01T08:00:00.000Z" }, page: {}, language: "fr"
    });
    RETURN ($read("2026-12-01T09:30:00.000Z")).ok
        AND ($read("2026-13-01T09:30:00.000Z")).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($read(" 2026-12-01T09:30:00.000Z")).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($read("2026-12-01T09:30:00.000Z ")).error.code = "CONNECT_RESPONSE_INVALID";
};

-- test: data_source_changes : une date impossible (mois 13) ou entourée d'espaces est une réponse refusée, jamais une erreur de la base
-- en tant que: runner
{
    LET $read = |$date: string| fn::connect_op_notion_v0_data_source_changes_response({
        response: { status: 200, headers: {}, body: { object: "list", type: "page_or_data_source", page_or_data_source: {}, results: [{ object: "page", id: "0190a2b4-7c1e-7d3a-9f00-1234567890ad", created_time: "2026-11-20T08:00:00.000Z", last_edited_time: $date, in_trash: false, url: "https://www.notion.so/exemple-0190a2b47c1e7d3a9f001234567890ad", parent: { type: "data_source_id", data_source_id: "0190a2b4-7c1e-7d3a-9f00-0000000000a1" }, properties: { title: { id: "title", type: "title", title: [] } } }], has_more: false, next_cursor: NULL } },
        input: { data_source_id: "0190a2b4-7c1e-7d3a-9f00-0000000000a1", cursor: "2026-12-01T08:00:00.000Z" }, page: {}, language: "fr"
    });
    RETURN ($read("2026-12-01T10:15:00.000Z")).ok
        AND ($read("2026-13-01T10:15:00.000Z")).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($read(" 2026-12-01T10:15:00.000Z")).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($read("2026-12-01T10:15:00.000Z ")).error.code = "CONNECT_RESPONSE_INVALID";
};
