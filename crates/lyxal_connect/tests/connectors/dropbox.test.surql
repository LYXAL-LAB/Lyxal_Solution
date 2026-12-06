-- lyxal-test: assertions
-- Connecteur dropbox : fonctions propres jouées sous l'identité sans droits des fonctions de
-- connecteurs (« qui suis-je » du compte, routes de contenu avec l'en-tête Dropbox-API-Arg,
-- déclencheur par interrogation de files/list_folder, erreurs de Dropbox) ; opérations déclarées :
-- routes RPC, pagination par curseur, erreur au pointeur /error/.tag.
-- connecteurs: dropbox
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : en-tête, moyens, essai et « qui suis-je », déclencheurs, opérations déclarées
-- en tant que: runner
{
    LET $pkg = fn::test_connector_dropbox();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    RETURN $pkg.header.id = "dropbox" AND $pkg.header.base_url = "https://api.dropboxapi.com/2"
        AND $pkg.header.hosts.suffixes == ["dropboxapi.com"]
        AND $pkg.header.test.operation = "account_whoami" AND $pkg.header.whoami.operation = "account_whoami"
        AND $pkg.header.triggers.id == ["changes", "files"]
        AND $pkg.header.triggers[0].handshake = "dropbox_challenge" AND $pkg.header.triggers[0].secret = "supplied"
        AND $pkg.operations.id CONTAINSALL ["account_whoami", "files_upload", "files_download", "files_get_thumbnail", "files_changes", "files_list_folder", "sharing_remove_file_member"]
        AND ($op("files_list_folder")).http.method = "POST"
        AND ($op("files_list_folder_continue")).effect = "read";
};

-- test: opération déclarée : corps JSON, page suivante, erreur au pointeur /error/.tag
-- en tant que: runner
{
    LET $list = array::find(fn::test_connector_dropbox().operations, |$o| $o.id = "files_list_folder");
    LET $request = fn::connect_declared_request($list, { input: { path: "/Dossier", recursive: true }, config: {}, account: {}, language: "fr" });
    LET $refused = fn::connect_declared_response($list, { response: { status: 409, headers: {}, body: { error_summary: "path/not_found/..", error: { ".tag": "path", path: { ".tag": "not_found" } } } }, input: { path: "/absent" }, language: "fr" });
    RETURN $request.path == ["files", "list_folder"] AND $request.body.json.path = "/Dossier" AND $request.body.json.recursive = true
        AND $refused.error.code = "CONNECT_REMOTE_REJECTED" AND $refused.error.details.provider_code = "path";
};

-- test: account_whoami : requête, compte, erreurs (portée manquante, jeton, débit, indisponibilité, réponse hors contrat)
-- en tant que: runner
{
    LET $call = |$status: int, $headers: object, $body: any| fn::connect_op_dropbox_v0_account_whoami_response({ response: { status: $status, headers: $headers, body: $body }, input: {}, language: "fr" });
    RETURN fn::connect_op_dropbox_v0_account_whoami_request({ input: {}, config: {}, account: {}, language: "fr" })
            == { method: "POST", path: ["users", "get_current_account"], auth: "default" }
        AND ($call(200, {}, { account_id: "dbid:A1", name: { display_name: "Compte d'essai" }, account_type: { ".tag": "pro" } })).data
            == { output: { account_id: "dbid:A1", account_label: "Compte d'essai", account_type: "pro" } }
        AND ($call(200, {}, { account_id: "dbid:A1", name: { display_name: "" }, account_type: { ".tag": "basic" } })).data.output.account_label = "dbid:A1"
        AND ($call(200, {}, { name: {} })).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(401, {}, { error: { ".tag": "missing_scope", required_scope: "account_info.read" } })).error.code = "CONNECT_SCOPE_MISSING"
        AND ($call(401, {}, { error: { ".tag": "expired_access_token" } })).error.details == { status: 401, provider_code: "expired_access_token" }
        AND ($call(429, { "retry-after": "3" }, { error: { ".tag": "too_many_requests" } })).error.details == { status: 429, provider_code: "too_many_requests", retry_after: "3" }
        AND ($call(503, {}, "")).error.code = "CONNECT_REMOTE_UNAVAILABLE"
        AND fn::connect_op_dropbox_v0_compact({ a: 1, b: NONE }) == { a: 1 };
};

-- test: routes de contenu : envoi (modes), téléchargement, vignette, métadonnées absentes
-- en tant que: runner
{
    LET $add = fn::connect_op_dropbox_v0_files_upload_request({ input: { path: "/a.txt", content_base64: "QQ==" }, config: {}, account: {}, language: "fr" });
    LET $update = fn::connect_op_dropbox_v0_files_upload_request({ input: { path: "/a.txt", mode: "update", rev: "r1", mute: true, content_base64: "QQ==" }, config: {}, account: {}, language: "fr" });
    LET $download = fn::connect_op_dropbox_v0_files_download_request({ input: { path: "/a.txt" }, config: {}, account: {}, language: "fr" });
    LET $thumb = fn::connect_op_dropbox_v0_files_get_thumbnail_request({ input: { path: "/v.jpg", size: "w128h128" }, config: {}, account: {}, language: "fr" });
    LET $content = { size: 1, content_type: "application/octet-stream", content_base64: "QQ==" };
    LET $got = fn::connect_op_dropbox_v0_files_download_response({ response: { status: 200, headers: { "dropbox-api-result": "{\"name\":\"a.txt\"}" }, body: $content }, input: {}, language: "fr" });
    RETURN $add == { method: "POST", url: "https://content.dropboxapi.com/2/files/upload", json_headers: { "dropbox-api-arg": { path: "/a.txt", mode: "add" } }, body: { base64: "QQ==", content_type: "application/octet-stream" }, auth: "default" }
        AND $update.json_headers["dropbox-api-arg"] == { path: "/a.txt", mode: { ".tag": "update", update: "r1" }, mute: true }
        AND $download == { method: "POST", url: "https://content.dropboxapi.com/2/files/download", json_headers: { "dropbox-api-arg": { path: "/a.txt" } }, auth: "default" }
        AND $thumb.json_headers["dropbox-api-arg"] == { path: "/v.jpg", format: "jpeg", size: "w128h128", mode: "strict" }
        AND $thumb.url = "https://content.dropboxapi.com/2/files/get_thumbnail"
        AND $got.data == { output: { metadata_json: "{\"name\":\"a.txt\"}", content: $content } }
        AND fn::connect_op_dropbox_v0_files_get_thumbnail_response({ response: { status: 200, headers: {}, body: $content }, input: {}, language: "fr" }).error.code = "CONNECT_RESPONSE_INVALID"
        AND fn::connect_op_dropbox_v0_files_download_response({ response: { status: 409, headers: {}, body: { error: { ".tag": "path" } } }, input: {}, language: "fr" }).error.details == { status: 409, provider_code: "path" };
};

-- test: files_changes : requêtes, premier passage, éléments, page suivante, dernière page, curseur refusé
-- en tant que: runner
{
    LET $call = |$input: object, $page_arg: any, $status: int, $body: object| fn::connect_op_dropbox_v0_files_changes_response({ response: { status: $status, headers: {}, body: $body }, input: $input, page: $page_arg, language: "fr" });
    LET $file = { ".tag": "file", id: "id:f1", name: "a.txt", path_lower: "/a.txt", path_display: "/A.txt", rev: "r1", size: 3, server_modified: "2026-12-01T09:00:00Z", content_hash: "h1" };
    LET $entries = [$file, { ".tag": "folder", id: "id:d1", name: "D", path_lower: "/d", path_display: "/D" }, { ".tag": "deleted", name: "b.txt", path_lower: "/b.txt", path_display: "/b.txt" }];
    LET $first = $call({ path: "/D" }, NONE, 200, { cursor: "c1" });
    LET $more = $call({ cursor: "c1" }, NONE, 200, { entries: $entries, cursor: "c2", has_more: true });
    LET $last = $call({ cursor: "c1" }, { cursor: "c2" }, 200, { entries: [], cursor: "c3", has_more: false });
    RETURN fn::connect_op_dropbox_v0_files_changes_request({ input: {}, config: {}, account: {}, language: "fr" })
            == { method: "POST", path: ["files", "list_folder", "get_latest_cursor"], body: { json: { path: "", recursive: true, include_deleted: true, limit: 400 } }, auth: "default" }
        AND fn::connect_op_dropbox_v0_files_changes_request({ input: { cursor: "c1" }, config: {}, account: {}, page: { cursor: "c2" }, language: "fr" })
            == { method: "POST", path: ["files", "list_folder", "continue"], body: { json: { cursor: "c2" } }, auth: "default" }
        AND $first.data == { output: { items: [], cursor: "c1" } }
        AND $more.data.next == { cursor: "c2" } AND $more.data.output.cursor IS NONE
        AND $more.data.output.items.key == ["id:f1@r1", "id:d1@folder", "deleted:" + fn::utils_cache_hash({ key: "c1\n/b.txt" })]
        -- même chemin supprimé lu depuis un autre curseur : clé distincte ; page relue : même clé
        AND ($call({ cursor: "c9" }, NONE, 200, { entries: [$entries[2]], cursor: "c10" })).data.output.items[0].key != $more.data.output.items[2].key
        AND ($call({ cursor: "c1" }, NONE, 200, { entries: [$entries[2]], cursor: "c2" })).data.output.items[0].key == $more.data.output.items[2].key
        -- chemin long sans identifiant : empreinte, 256 caractères au plus
        AND string::starts_with(($call({ cursor: "c1" }, NONE, 200, { entries: [{ ".tag": "file", path_lower: "/" + string::repeat("a", 300), rev: "r1" }], cursor: "c2" })).data.output.items[0].key, "h:")
        AND $more.data.output.items[0].at = "2026-12-01T09:00:00Z" AND $more.data.output.items[0].data.size = 3
        AND $last.data == { output: { items: [], cursor: "c3" } }
        AND ($call({ cursor: "c0" }, NONE, 409, { error: { ".tag": "reset" } })).error.code = "CONNECT_POLL_CURSOR_INVALID"
        AND ($call({ cursor: "c0" }, NONE, 200, { entries: [{ name: "x" }], cursor: "c1" })).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call({ cursor: "c0" }, NONE, 200, { entries: [] })).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call({ cursor: "c0" }, NONE, 500, {})).error.code = "CONNECT_REMOTE_UNAVAILABLE";
};

-- test: error et content : erreurs classées (débit, portée, jeton, indisponibilité, refus), contenu et métadonnées
-- en tant que: runner
{
    LET $err = |$status: int, $tag: any, $headers: object| fn::connect_op_dropbox_v0_error({ response: { status: $status, headers: $headers, body: { error: { ".tag": $tag } } }, language: "fr" });
    RETURN ($err(429, "too_many_requests", { "retry-after": "3" })).error.details == { status: 429, provider_code: "too_many_requests", retry_after: "3" }
        AND ($err(401, "missing_scope", {})).error.code = "CONNECT_SCOPE_MISSING"
        AND ($err(401, "invalid_access_token", {})).error.code = "CONNECT_REMOTE_AUTH_FAILED"
        AND ($err(503, NONE, {})).error.code = "CONNECT_REMOTE_UNAVAILABLE"
        AND ($err(409, string::repeat("x", 65), {})).error.details == { status: 409 }
        AND fn::connect_op_dropbox_v0_content({ response: { status: 200, headers: { "dropbox-api-result": "{\"name\":\"a.txt\"}" }, body: "abc" }, language: "fr" }).data == { output: { metadata_json: "{\"name\":\"a.txt\"}", content: "abc" } }
        AND fn::connect_op_dropbox_v0_content({ response: { status: 200, headers: {}, body: "abc" }, language: "fr" }).error.code = "CONNECT_RESPONSE_INVALID"
        AND fn::connect_op_dropbox_v0_content({ response: { status: 409, headers: {}, body: { error: { ".tag": "path" } } }, language: "fr" }).error.code = "CONNECT_REMOTE_REJECTED";
};
