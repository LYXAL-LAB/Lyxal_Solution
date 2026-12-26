-- lyxal-test: assertions
-- Connecteur Crisp (lot P2) : espace de travail dans l'adresse, sorte de jeton, champs secrets
-- retirés, listes par numéro de page, contenu d'un message, erreurs.
-- connecteurs: crisp
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : en-tête, adresse, opérations, exclusions, champs retirés
-- en tant que: runner
{
    LET $pkg = fn::test_connector_crisp();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    RETURN $pkg.header.id = "crisp" AND $pkg.header.version = "0.1.0"
        AND array::len($pkg.operations) = 117 AND $pkg.header.test.operation = "website_get"
        AND $pkg.header.base_url = "https://api.crisp.chat/v1/website/{website_id}"
        AND $pkg.header.address_labels.website_id.source = "config"
        AND $pkg.header.auth.kind == ["basic"]
        AND array::len(array::filter($pkg.operations, |$o| $o.http.headers["x-crisp-tier"] != "website")) = 0
        AND ($op("operator_list")).output.redact CONTAINSALL ["identifier", "key"]
        AND ($op("helpdesk_settings_get")).output.redact CONTAINSALL ["password", "jwt_secret"]
        AND ($op("helpdesk_settings_update")).http.body.json.access.password = NONE
        AND ($op("analytics_generate")).effect = "read"
        AND $pkg.operations.id CONTAINSNONE ["verify_key_get", "browsing_session_list", "bucket_url_create", "call_create"]
        AND $pkg.header.triggers = NONE;
};

-- test: listes : page dans le chemin, première page par défaut, page demandée, page vide
-- en tant que: runner
{
    LET $list = array::find(fn::test_connector_crisp().operations, |$o| $o.id = "conversation_list");
    LET $ask = |$input: object| fn::connect_declared_request($list, { input: (fn::connect_input_check($input, $list.input)).value ?? $input, config: {}, account: {}, language: "fr" });
    LET $empty = fn::connect_declared_response($list, { response: { status: 206, headers: {}, body: { error: false, reason: "listed", data: [] } }, input: {}, language: "fr" });
    RETURN ($ask({ page_number: 3, per_page: 50 })).path == ["conversations", "3"]
        AND ($ask({ page_number: 3, per_page: 50 })).query == { per_page: "50" }
        AND $list.input.fields.page_number.default = 1
        AND $empty.ok AND $empty.data.output == { conversations: [] } AND $empty.data.next = NONE
        AND !(fn::connect_input_check({ per_page: 51 }, $list.input)).valid
        AND !(fn::connect_input_check({ page_number: 0 }, $list.input)).valid;
};

-- test: message : texte ou objet, session contrôlée ; erreur lue dans reason
-- en tant que: runner
{
    LET $send = array::find(fn::test_connector_crisp().operations, |$o| $o.id = "message_send");
    LET $base = { session_id: "session_3f2a1b4c-0000-4000-8000-000000000001", type: "text", from: "operator", origin: "chat" };
    LET $refused = fn::connect_declared_response($send, { response: { status: 402, headers: {}, body: { error: true, reason: "subscription_upgrade_required", data: {} } }, input: {}, language: "fr" });
    RETURN (fn::connect_input_check(object::extend($base, { content: "Bonjour" }), $send.input)).valid
        AND (fn::connect_input_check(object::extend($base, { type: "file", content: { name: "a.pdf", url: "https://exemple.test/a.pdf", type: "application/pdf" } }), $send.input)).valid
        AND (fn::connect_input_check(object::extend($base, { content: "Bonjour", origin: "urn:exemple:service" }), $send.input)).valid
        AND !(fn::connect_input_check(object::extend($base, { content: 12 }), $send.input)).valid
        AND !(fn::connect_input_check(object::extend($base, { content: "Bonjour", session_id: "../settings" }), $send.input)).valid
        AND $refused.error.code = "CONNECT_REMOTE_REJECTED" AND $refused.error.details.provider_code = "subscription_upgrade_required";
};
