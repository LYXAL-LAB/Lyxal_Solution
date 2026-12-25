-- lyxal-test: assertions
-- Connecteur Attio (lot C12 a) : fonctions propres jouées sous l'identité sans droits des
-- fonctions de connecteurs (« qui suis-je », erreurs) ; opérations déclarées, champs secrets
-- retirés et opérations exclues.
-- connecteurs: attio
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : en-tête, moyens, essai, opérations, exclusions, champs retirés
-- en tant que: runner
{
    LET $pkg = fn::test_connector_attio();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    RETURN $pkg.header.id = "attio" AND $pkg.header.version = "0.1.0"
        AND array::len($pkg.operations) = 98 AND array::len($pkg.header.services) = 14
        AND $pkg.header.test.operation = "user_whoami" AND $pkg.header.whoami.operation = "user_whoami"
        AND $pkg.header.auth.kind == ["bearer", "oauth2_code"] AND $pkg.header.auth[1].offered_scopes == []
        AND $pkg.header.triggers.id == ["events"] AND $pkg.header.triggers[0].signature == { header: "attio-signature", content: "body", encoding: "hex" }
        AND $pkg.header.triggers[0].event_id_headers == ["idempotency-key"]
        AND ($op("webhook_list")).output.redact CONTAINS "target_url" AND ($op("webhook_get")).output.redact CONTAINS "target_url"
        AND ($op("call_recording_get")).output.redact CONTAINS "video_url"
        AND ($op("object_record_query")).effect = "read" AND ($op("object_record_merge")).effect = "write"
        AND ($op("note_create")).scopes CONTAINS "note:read-write"
        AND $pkg.operations.id CONTAINSNONE ["webhook_create", "webhook_update", "file_download", "sql_create"];
};

-- test: listes par rang : suite demandée quand la page est pleine, taille bornée au maximum documenté
-- en tant que: runner
{
    LET $list = array::find(fn::test_connector_attio().operations, |$o| $o.id = "note_list");
    LET $page = |$count: int| { data: array::repeat({ id: { note_id: "abc" } }, $count) };
    LET $checked = fn::connect_input_check({}, $list.input);
    LET $read = |$count: int| fn::connect_declared_response($list, { response: { status: 200, headers: {}, body: $page($count) }, input: $checked.value, language: "fr" });
    RETURN $checked.valid AND $checked.value.limit = 10
        AND ($read(10)).ok AND ($read(10)).data.next != NONE AND ($read(9)).ok AND ($read(9)).data.next = NONE
        AND fn::connect_input_check({ limit: 50 }, $list.input).valid AND !fn::connect_input_check({ limit: 51 }, $list.input).valid;
};

-- test: fiches liées à une tâche : adresses et domaines, ou objets ; nombre refusé
-- en tant que: runner
{
    LET $task = array::find(fn::test_connector_attio().operations, |$o| $o.id = "task_create");
    LET $check = |$links: any| fn::connect_input_check({ data: { content: "Rappeler", format: "plaintext", deadline_at: NULL, is_completed: false, linked_records: $links, assignees: [] } }, $task.input).valid;
    RETURN $check(["personne@exemple.test"]) AND $check([{ target_object: "people", target_record_id: "891dcbfc-9141-415d-9b2a-2238a6cc012d" }]) AND !$check([4]);
};

-- test: user_whoami : requête, espace de travail, jeton inactif jamais annoncé comme un succès
-- en tant que: runner
{
    LET $call = |$status: int, $body: any| fn::connect_op_attio_v0_user_whoami_response({ response: { status: $status, headers: {}, body: $body }, input: {}, config: {}, language: "fr" });
    LET $doc = |$id: any, $name: any| { active: true, workspace_id: $id, workspace_name: $name, authorized_by_workspace_member_id: "membre" };
    RETURN fn::connect_op_attio_v0_user_whoami_request({ input: {}, config: {}, account: {}, language: "fr" })
            == { method: "GET", path: ["v2", "self"], headers: { accept: "application/json" }, auth: "default" }
        AND ($call(200, $doc("abc", "Entreprise Exemple"))).data == { output: { account_id: "abc", account_label: "Entreprise Exemple" } }
        AND ($call(200, $doc("abc", NONE))).data.output.account_label = "abc"
        AND ($call(200, { active: false })).error.code = "CONNECT_REMOTE_AUTH_FAILED"
        AND ($call(200, $doc(NONE, "Entreprise Exemple"))).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(200, { workspace_id: "abc" })).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(401, {})).error.code = "CONNECT_REMOTE_AUTH_FAILED";
};

-- test: erreurs : classe et détails lus dans le statut, corps jamais recopié
-- en tant que: runner
{
    LET $err = |$status: int, $headers: object| fn::connect_op_attio_v0_error({ response: { status: $status, headers: $headers, body: { message: "personne@exemple.test" } }, language: "fr" }).error;
    RETURN ($err(429, { "retry-after": "2" })).code = "CONNECT_REMOTE_RATE_LIMITED" AND ($err(429, { "retry-after": "2" })).details == { status: 429, retry_after: "2" }
        AND ($err(429, { "retry-after": "une attente trop longue" })).details == { status: 429 }
        AND ($err(503, {})).code = "CONNECT_REMOTE_UNAVAILABLE"
        AND ($err(422, {})).code = "CONNECT_REMOTE_REJECTED" AND ($err(422, {})).details == { status: 422 };
};
