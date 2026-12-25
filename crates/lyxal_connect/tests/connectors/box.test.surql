-- lyxal-test: assertions
-- Connecteur Box (lot C10 a) : fonctions propres jouées sous l'identité sans droits des
-- fonctions de connecteurs (« qui suis-je », erreurs) ; dossier créé, listes suivies par rang et
-- par curseur, modification en JSON Patch, liens partagés jamais lus ni posés.
-- connecteurs: box
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : en-tête, moyens, essai, services, opérations, exclusions, secrets retirés
-- en tant que: runner
{
    LET $pkg = fn::test_connector_box();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    RETURN $pkg.header.id = "box" AND $pkg.header.version = "0.1.0"
        AND array::len($pkg.operations) = 198 AND array::len($pkg.header.services) = 11 AND array::len(array::filter($pkg.operations, |$o| $o.effect = "read")) = 89
        AND $pkg.header.test.operation = "user_whoami" AND $pkg.header.whoami.operation = "user_whoami"
        AND ($op("user_whoami")).functions == { request: true, response: true } AND ($op("user_whoami")).http IS NONE
        AND $pkg.header.auth.kind == ["oauth2_code"] AND $pkg.header.auth[0].default_scopes == ["root_readonly"] AND $pkg.header.auth[0].offered_scopes == []
        AND $pkg.header.base_url = "https://api.box.com/2.0" AND $pkg.header.triggers == [{ id: "events", kind: "webhook_manual", verification: "hmac", signature: { header: "box-signature-primary", encoding: "base64", timestamp_header: "box-delivery-timestamp", timestamp_unit: "iso8601", content: "body+timestamp" }, secret: "supplied", event_id: "/id", event_type: "/trigger", labels: { name: "connect.box.events" } }] AND fn::connect_trigger_problems($pkg.header.triggers[0]) == []
        AND ($op("file_get")).scopes == ["root_readonly"] AND ($op("file_update")).scopes == ["root_readwrite"] AND ($op("user_list")).scopes == ["manage_managed_users"] AND ($op("group_create")).scopes == ["manage_groups"] AND ($op("sign_request_create")).scopes == ["sign_requests.readwrite"]
        -- Liens partagés, adresses signées et mots de passe, à toute profondeur
        AND array::all(["file_get", "file_update", "folder_get", "folder_item_list", "content_search", "event_list", "recent_item_list"], |$id| ($op($id)).output.redact CONTAINSALL ["shared_link", "download_url", "vanity_url", "expiring_embed_link"])
        AND array::all(["sign_request_create", "sign_request_get", "sign_request_list"], |$id| ($op($id)).output.redact CONTAINSALL ["embed_url", "iframeable_embed_url", "prepare_url", "password"])
        AND array::all($pkg.operations, |$o| object::keys($o.input.fields) CONTAINSNONE ["shared_link", "password", "folder_upload_email", "boxapi", "usemarker"])
        AND array::all($pkg.operations, |$o| !string::contains($o.id, "webhook") AND !string::contains($o.id, "zip_download") AND !string::contains($o.id, "upload"));
};

-- test: opérations déclarées : requêtes, listes suivies, entrées et refus
-- en tant que: runner
{
    LET $op = |$id: string| array::find(fn::test_connector_box().operations, |$o| $o.id = $id);
    LET $ask = |$o: object, $given: object, $page: any| fn::connect_declared_request($o, { input: $given, config: {}, account: {}, page: $page, language: "fr" });
    LET $read = |$o: object, $given: object, $status: int, $body: any| fn::connect_declared_response($o, { response: { status: $status, headers: {}, body: $body }, input: $given, language: "fr" });
    LET $create = $op("folder_create");
    LET $given = { name: "Chantier 12", parent: { id: "0" } };
    LET $sent = $ask($create, $given, NONE);
    LET $items = $op("folder_item_list");
    LET $rank = $read($items, { folder_id: "0", limit: 1 }, 200, { entries: [{ id: "1" }], total_count: 2, limit: 1, offset: 0 });
    LET $hubs = $op("hub_list");
    LET $page = $read($hubs, {}, 200, { entries: [{ id: "1" }], next_marker: "suite" });
    LET $patch = $op("file_metadata_update");
    LET $changes = { file_id: "12", scope: "enterprise", template_key: "contrat", operations: [{ op: "replace", path: "/statut", value: "signé" }] };
    LET $patched = $ask($patch, $changes, NONE);
    RETURN fn::connect_input_check($given, $create.input).valid
        AND $sent.method = "POST" AND $sent.path == ["folders"] AND $sent.body.json == $given
        AND $rank.data.output == { items: [{ id: "1" }] } AND $rank.data.next
        AND !($read($items, { folder_id: "0", limit: 1 }, 200, { entries: [], total_count: 0, limit: 1, offset: 0 })).data.next
        AND $page.data.output == { hubs: [{ id: "1" }] } AND ($ask($hubs, {}, $page.data.next)).query.marker = "suite"
        AND !($read($hubs, {}, 200, { entries: [], next_marker: NULL })).data.next
        AND fn::connect_input_check($changes, $patch.input).valid AND $patched.method = "PUT" AND $patched.headers["content-type"] = "application/json-patch+json" AND $patched.body.json == $changes.operations
        AND !fn::connect_input_check({ file_id: "12", shared_link: { password: "x" } }, ($op("file_update")).input).valid
        AND ($read($create, $given, 409, { type: "error", status: 409, code: "item_name_in_use", message: "personne@exemple.test" })).error.details == { status: 409, provider_code: "item_name_in_use" };
};

-- test: user_whoami : requête, compte, libellés de repli, erreurs
-- en tant que: runner
{
    LET $call = |$status: int, $headers: object, $body: any| fn::connect_op_box_v0_user_whoami_response({ response: { status: $status, headers: $headers, body: $body }, input: {}, config: {}, language: "fr" });
    RETURN fn::connect_op_box_v0_user_whoami_request({ input: {}, config: {}, account: {}, language: "fr" })
            == { method: "GET", path: ["users", "me"], query: { fields: "id,name" }, auth: "default" }
        AND ($call(200, {}, { id: "12", name: "Camille Exemple", login: "camille@exemple.test" })).data == { output: { account_id: "12", account_label: "Camille Exemple" } }
        AND ($call(200, {}, { id: "12" })).data.output.account_label = "12"
        AND ($call(200, {}, { name: "Camille Exemple" })).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(200, {}, "")).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(204, {}, "")).error.code = "CONNECT_REMOTE_REJECTED"
        AND ($call(401, {}, {})).error.details == { status: 401 }
        AND ($call(429, { "retry-after": "2" }, {})).error.details == { status: 429, retry_after: "2" }
        AND ($call(429, { "retry-after": "une attente trop longue" }, {})).error.details == { status: 429 }
        AND ($call(502, {}, "")).error.code = "CONNECT_REMOTE_UNAVAILABLE";
};

-- test: erreurs : classe et détails lus dans le statut, corps jamais recopié
-- en tant que: runner
{
    LET $err = |$status: int| fn::connect_op_box_v0_error({ response: { status: $status, headers: {}, body: { message: "personne@exemple.test" } }, language: "fr" }).error;
    RETURN ($err(429)).code = "CONNECT_REMOTE_RATE_LIMITED" AND ($err(429)).details == { status: 429 }
        AND ($err(401)).code = "CONNECT_REMOTE_AUTH_FAILED"
        AND ($err(503)).code = "CONNECT_REMOTE_UNAVAILABLE"
        AND ($err(422)).code = "CONNECT_REMOTE_REJECTED" AND ($err(422)).details == { status: 422 };
};
