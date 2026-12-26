-- lyxal-test: assertions
-- Connecteur noCRM.io (lot P2) : sous-domaine du compte, écritures faites en GET, champs secrets
-- retirés, listes par décalage, cases de prospection, erreurs.
-- connecteurs: nocrm
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: nocrm : paquet lu, secrets retirés, écritures en GET, exclusions
-- en tant que: runner
{
    LET $pkg = fn::test_connector_nocrm();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    RETURN $pkg.header.id = "nocrm" AND $pkg.header.version = "0.1.0"
        AND array::len($pkg.operations) = 72 AND $pkg.header.test.operation = "account_ping"
        AND $pkg.header.base_url = "https://{subdomain}.nocrm.io/api"
        AND $pkg.header.address_labels.subdomain.source = "config"
        AND $pkg.header.auth.kind == ["api_key_header"] AND $pkg.header.auth[0].header = "x-api-key"
        AND ($op("lead_get")).output.redact CONTAINSALL ["/**/attachments/*/url", "/**/attachments/*/permalink"]
        AND ($op("lead_attachment_list")).output.redact == ["url"]
        AND ($op("webhook_list")).output.redact == ["target"]
        AND ($op("webhook_event_get")).output.redact CONTAINSALL ["signature", "/data/**/attachments/*/url"]
        AND ($op("lead_random_assign")).effect = "write" AND ($op("lead_next_step_move")).effect = "write"
        AND ($op("user_activation_email_send")).effect = "write"
        AND $pkg.operations.id CONTAINSNONE ["webhook_create", "lead_bulk_delete", "lead_attachment_get", "business_card_get"]
        AND $pkg.header.triggers = NONE;
};

-- test: leads : filtres à virgules contrôlés, page suivante par le décalage, dernière page
-- en tant que: runner
{
    LET $list = array::find(fn::test_connector_nocrm().operations, |$o| $o.id = "lead_list");
    LET $ask = |$input: object, $page: option<object>| fn::connect_declared_request($list, { input: (fn::connect_input_check($input, $list.input)).value ?? $input, config: {}, account: {}, page: $page, language: "fr" });
    LET $read = |$input: object, $rows: array| fn::connect_declared_response($list, { response: { status: 200, headers: {}, body: $rows }, input: $input, language: "fr" });
    LET $full = $read({ limit: 2, offset: 4 }, [{ id: 1 }, { id: 2 }]);
    LET $last = $read({ limit: 2, offset: 4 }, [{ id: 3 }]);
    LET $empty = $read({ limit: 2, offset: 4 }, []);
    RETURN ($ask({ status: "todo,standby", limit: 2 }, NONE)).query == { limit: "2", status: "todo,standby" }
        AND ($ask({}, NONE)).query == { limit: "100" }
        AND $full.ok AND $full.data.next != NONE
        AND ($ask({ limit: 2, offset: 4 }, $full.data.next)).query.offset = "6"
        AND $last.ok AND $last.data.next = NONE AND $empty.ok AND $empty.data.next = NONE
        AND !(fn::connect_input_check({ status: "todo,archived" }, $list.input)).valid
        AND !(fn::connect_input_check({ limit: 101 }, $list.input)).valid
        AND !(fn::connect_input_check({ user_id: "a,b" }, $list.input)).valid;
};

-- test: prospects : cases vides admises ; membre retiré par un corps de DELETE ; code d'erreur
-- en tant que: runner
{
    LET $ops = fn::test_connector_nocrm().operations;
    LET $add = array::find($ops, |$o| $o.id = "prospect_add");
    LET $remove = array::find($ops, |$o| $o.id = "team_member_remove");
    LET $request = fn::connect_declared_request($remove, { input: { id: 15, user_id: "514" }, config: {}, account: {}, language: "fr" });
    LET $refused = fn::connect_declared_response($add, { response: { status: 400, headers: {}, body: { error: 400, message: "Trop de lignes", type: "max_lines_reached" } }, input: {}, language: "fr" });
    RETURN (fn::connect_input_check({ spreadsheet_id: 112, content: [["Exemple SA", "", 12]] }, $add.input)).valid
        AND !(fn::connect_input_check({ spreadsheet_id: 112, content: [] }, $add.input)).valid
        AND !(fn::connect_input_check({ spreadsheet_id: 112, content: ["Exemple SA"] }, $add.input)).valid
        AND $request.method = "DELETE" AND $request.path == ["v2", "teams", "15", "remove_member"]
        AND $refused.error.code = "CONNECT_REMOTE_REJECTED" AND $refused.error.details.provider_code = "max_lines_reached";
};
