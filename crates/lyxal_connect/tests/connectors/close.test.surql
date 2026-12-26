-- lyxal-test: assertions
-- Connecteur Close (lot P2) : opérations déclarées, moyens, champs secrets retirés, entrées et
-- opérations exclues, pages. Aucune fonction propre.
-- connecteurs: close
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : en-tête, moyens, opérations, exclusions, champs retirés
-- en tant que: runner
{
    LET $pkg = fn::test_connector_close();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    RETURN $pkg.header.id = "close" AND $pkg.header.version = "0.1.0"
        AND array::len($pkg.operations) = 303 AND $pkg.header.test.operation = "me_get"
        AND $pkg.header.auth.kind == ["basic", "oauth2_code"] AND $pkg.header.auth[1].offered_scopes == []
        AND $pkg.header.auth[1].token_fields.account_id = "/organization_id"
        AND ($pkg.header.triggers ?? []) == []
        AND $pkg.operations.id CONTAINSNONE ["webhook_create", "files_upload_create", "export_lead_create", "export_opportunity_create", "lead_file_create"]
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
        AND (fn::connect_declared_request($create, { input: { body: $body }, config: {}, account: {}, language: "fr" })).body.json == $body
        AND (fn::connect_input_check({ date_created_gte: "2026-01-15" }, $calls.input)).valid
        AND (fn::connect_input_check({ date_created_gte: "2026-01-15T09:00:00Z" }, $calls.input)).valid
        AND !(fn::connect_input_check({ date_created_gte: "hier" }, $calls.input)).valid;
};
