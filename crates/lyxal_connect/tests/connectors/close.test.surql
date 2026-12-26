-- lyxal-test: assertions
-- Connecteur Close (lot P2) : opérations déclarées, moyens, champs secrets retirés, entrées et
-- opérations exclues, pages ; corps à champs personnalisés contrôlés par les fonctions propres.
-- connecteurs: close
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : en-tête, moyens, opérations, exclusions, champs retirés
-- en tant que: runner
{
    LET $pkg = fn::test_connector_close();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    RETURN $pkg.header.id = "close" AND $pkg.header.version = "0.1.0"
        AND array::len($pkg.operations) = 259 AND $pkg.header.test.operation = "me_get"
        AND $pkg.header.auth.kind == ["basic", "oauth2_code"] AND $pkg.header.auth[1].offered_scopes == []
        AND $pkg.header.auth[1].token_fields.account_id = "/organization_id"
        AND ($pkg.header.triggers ?? []) == []
        AND $pkg.operations.id CONTAINSNONE ["webhook_create", "files_upload_create", "export_lead_create", "export_opportunity_create", "lead_file_create", "role_create", "send_as_create", "bulk_action_delete_create", "sequence_create"]
        AND ($op("activity_call_get")).output.redact CONTAINSALL ["recording_url", "voicemail_url"]
        AND ($op("event_list")).output.redact CONTAINSALL ["recording_url", "voicemail_url", "conference_links", "/**/attachments/*/url"]
        AND ($op("activity_list")).output.redact CONTAINSALL ["recording_url", "voicemail_url", "conference_links", "/**/attachments/*/url"]
        AND ($op("webhook_list")).output.redact == ["signature_key", "url"]
        AND ($op("connected_account_get")).output.redact == ["imap", "smtp"]
        AND ($op("webhook_update")).input.fields.url = NONE AND ($op("webhook_update")).input.fields.verify_ssl = NONE
        AND ($op("activity_call_create")).input.fields.recording_url = NONE
        AND ($op("data_search")).effect = "read" AND ($op("report_activity")).effect = "read" AND ($op("lead_merge")).effect = "write";
};

-- test: listes par rang : suite tant que has_more est vrai, départ de l'appelant, taille bornée
-- en tant que: runner
{
    LET $list = array::find(fn::test_connector_close().operations, |$o| $o.id = "lead_list");
    LET $read = |$input: object, $page: any, $body: object| fn::connect_declared_response($list, { response: { status: 200, headers: {}, body: $body }, input: $input, page: $page, language: "fr" });
    RETURN (fn::connect_input_check({ limit: 200 }, $list.input)).valid AND !(fn::connect_input_check({ limit: 201 }, $list.input)).valid
        AND ($read({}, NONE, { data: [{ id: "a" }, { id: "b" }], has_more: true })).data.next == { "_skip": 2 }
        AND ($read({ skip: 10 }, NONE, { data: [{ id: "a" }], has_more: true })).data.next == { "_skip": 11 }
        AND ($read({}, { "_skip": 2 }, { data: [{ id: "c" }], has_more: true })).data.next == { "_skip": 3 }
        AND ($read({}, NONE, { data: [{ id: "a" }], has_more: false })).data.next = NONE
        AND ($read({}, NONE, { data: [], has_more: false })).data.output == { lead: [] };
};

-- test: listes par curseur : recherche (corps) et journal des événements (paramètre)
-- en tant que: runner
{
    LET $ops = fn::test_connector_close().operations;
    LET $search = array::find($ops, |$o| $o.id = "data_search");
    LET $events = array::find($ops, |$o| $o.id = "event_list");
    LET $input = { query: { type: "match_all" }, limit: 50 };
    LET $second = fn::connect_declared_request($search, { input: $input, page: { cursor: "suite" }, config: {}, account: {}, language: "fr" });
    RETURN $second.body.json == { "_limit": 50, cursor: "suite", query: { type: "match_all" } }
        AND (fn::connect_declared_response($search, { response: { status: 200, headers: {}, body: { data: [], cursor: "suite" } }, input: $input, language: "fr" })).data.next == { cursor: "suite" }
        AND (fn::connect_declared_response($search, { response: { status: 200, headers: {}, body: { data: [], cursor: NULL } }, input: $input, language: "fr" })).data.next = NONE
        AND (fn::connect_declared_response($events, { response: { status: 200, headers: {}, body: { data: [], cursor_next: "suite" } }, input: {}, language: "fr" })).data.next == { "_cursor": "suite" };
};

-- test: champs personnalisés à la racine du corps, dates avec ou sans heure
-- en tant que: runner
{
    LET $ops = fn::test_connector_close().operations;
    LET $create = array::find($ops, |$o| $o.id = "lead_create");
    LET $calls = array::find($ops, |$o| $o.id = "activity_call_list");
    LET $body = { name: "Atelier Exemple", "custom.cf_1": "or" };
    RETURN (fn::connect_input_check({ body: $body }, $create.input)).valid
        AND (fn::connect_input_check({ date_created_gte: "2026-01-15" }, $calls.input)).valid
        AND (fn::connect_input_check({ date_created_gte: "2026-01-15T09:00:00Z" }, $calls.input)).valid
        AND !(fn::connect_input_check({ date_created_gte: "hier" }, $calls.input)).valid;
};

-- test: corps à champs personnalisés : champ inconnu, valeur imbriquée et contact déjà présent refusés
-- en tant que: runner
{
    LET $new = |$b: object| fn::connect_op_close_v0_lead_create_request({ input: { body: $b } });
    LET $change = |$b: object| fn::connect_op_close_v0_lead_update_request({ input: { id: "lead_1", fields: "id", body: $b } });
    LET $good = {
        name: "Atelier Exemple", "custom.cf_1": "Bleu", "custom.cf_2.add": ["A", "B"], status_id: NULL,
        addresses: [{ city: "Paris" }],
        contacts: [{ name: "Camille Exemple", emails: [{ email: "camille@example.com", type: "office" }], phones: NULL }]
    };
    RETURN $new($good) == { method: "POST", path: ["lead"], trailing_slash: true, query: {}, body: { json: $good }, auth: "default" }
        AND $change($good) == { method: "PUT", path: ["lead", "lead_1"], trailing_slash: true, query: { "_fields": "id" }, body: { json: $good }, auth: "default" }
        AND array::all([
            { contacts: [{ id: "cont_1", name: "Changé" }] },
            { contacts: [{ name: "A", lead_id: "lead_2" }] },
            { contacts: [{ emails: [{ email: "a@example.com", id: 1 }] }] },
            { contacts: [{ name: { a: 1 } }] },
            { contacts: { name: "A" } },
            { opportunities: [{ value: 1 }] },
            { name: { a: 1 } },
            { "custom.cf_1": { id: "x" } },
            { "custom.cf_1": [{ id: "x" }] },
            { addresses: [{ city: ["Paris"] }] },
            { inconnu: "x" }
        ], |$b| ($change($b)).path == [NONE])
        AND (fn::connect_op_close_v0_contact_create_request({ input: { body: { name: "A", urls: [{ url: "https://example.com", type: "url" }] } } })).path == ["contact"]
        AND (fn::connect_op_close_v0_contact_update_request({ input: { id: "cont_1", body: { contacts: [{ name: "A" }] } } })).path == [NONE]
        AND (fn::connect_op_close_v0_opportunity_create_request({ input: { body: { lead_id: "lead_1", value: 100, "custom.cf_1": "x" } } })).path == ["opportunity"]
        AND (fn::connect_op_close_v0_opportunity_update_request({ input: { id: "oppo_1", body: { attachments: [{ url: "https://example.com/a" }] } } })).path == [NONE]
        AND (fn::connect_op_close_v0_activity_custom_create_request({ input: { body: { custom_activity_type_id: "actitype_1", lead_id: "lead_1", pinned: true } } })).path == ["activity", "custom"]
        AND (fn::connect_op_close_v0_activity_custom_update_request({ input: { id: "acti_1", body: { status: "draft" } } })).path == ["activity", "custom", "acti_1"]
        AND (fn::connect_op_close_v0_custom_object_create_request({ input: { body: { custom_object_type_id: "cotype_1", lead_id: "lead_1", name: "A", "custom.cf_1": 2 } } })).path == ["custom_object"]
        AND (fn::connect_op_close_v0_custom_object_update_request({ input: { id: "co_1", body: { lead_id: "lead_2" } } })).path == [NONE]
        AND (fn::connect_op_close_v0_task_create_request({ input: { body: { "_type": "lead", lead_id: "lead_1", text: "Rappeler" } } })).path == ["task"]
        AND (fn::connect_op_close_v0_task_create_request({ input: { body: { "_type": "lead", lead: { name: "A" } } } })).path == [NONE]
        AND (fn::connect_op_close_v0_write({ input: { body: { a: 1 } } }, "POST", ["lead"], ["a"], [])).path == ["lead"]
        AND fn::connect_op_close_v0_items(NONE, ["a"]) AND !fn::connect_op_close_v0_items("x", ["a"]) AND !fn::connect_op_close_v0_person("x")
        AND fn::connect_op_close_v0_plain({ a: 1 }, ["a"]) AND !fn::connect_op_close_v0_sound({ b: 1 }, ["a"], []);
};
