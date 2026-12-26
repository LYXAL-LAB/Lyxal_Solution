-- lyxal-test: assertions
-- Connecteur Aircall (lot P2) : opérations déclarées, moyens, enregistrements et jetons retirés,
-- pages, refus rendu dans un succès, « qui suis-je », déclencheur à jeton.
-- connecteurs: aircall
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : en-tête, moyens, opérations, exclusions, champs retirés, déclencheur
-- en tant que: runner
{
    LET $pkg = fn::test_connector_aircall();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    LET $voice = ["recording", "voicemail", "asset", "recording_short_url", "voicemail_short_url"];
    RETURN $pkg.header.id = "aircall" AND $pkg.header.version = "0.1.0"
        AND array::len($pkg.operations) = 131 AND $pkg.header.test.operation = "company_get"
        AND $pkg.header.auth.kind == ["basic", "oauth2_code"] AND $pkg.header.auth[1].default_scopes == ["public_api"]
        AND $pkg.header.auth[1].whoami.operation = "account_whoami"
        AND ($op("call_list")).output.redact CONTAINSALL $voice AND ($op("call_search")).output.redact CONTAINSALL $voice
        AND ($op("call_get")).output.redact CONTAINSALL $voice AND ($op("call_archive")).output.redact CONTAINSALL $voice
        AND ($op("call_unarchive")).output.redact CONTAINSALL $voice
        AND ($op("call_list")).input.fields.fetch_short_urls = NONE AND ($op("call_get")).input.fields.fetch_short_urls = NONE
        AND ($op("webhook_list")).output.redact CONTAINSALL ["token", "url"] AND ($op("webhook_get")).output.redact CONTAINSALL ["token", "url"]
        AND ($op("number_message_configuration_get")).output.redact CONTAINSALL ["token", "callbackUrl"]
        AND $pkg.operations.id CONTAINSNONE ["webhook_create", "webhook_update", "number_message_configuration_create", "analytics_export_create", "campaign_contact_import_create"]
        AND ($op("integration_enable")).http.auth = "bearer"
        AND $pkg.header.triggers[0].verification = "shared_token" AND $pkg.header.triggers[0].signature.pointer = "/token";
};

-- test: listes : page suivante par adresse complète, dernière page nulle, page vide, taille bornée
-- en tant que: runner
{
    LET $list = array::find(fn::test_connector_aircall().operations, |$o| $o.id = "call_list");
    LET $read = |$body: object| fn::connect_declared_response($list, { response: { status: 200, headers: {}, body: $body }, input: {}, language: "fr" });
    LET $first = $read({ calls: [{ id: 1 }], meta: { next_page_link: "https://api.aircall.io/v1/calls?page=2&per_page=20" } });
    RETURN $first.data.output == { calls: [{ id: 1 }] }
        AND string::contains(<string> $first.data.next, "https://api.aircall.io/v1/calls?page=2&per_page=20")
        AND ($read({ calls: [{ id: 2 }], meta: { next_page_link: NULL } })).data.next = NONE
        AND ($read({ calls: [], meta: { next_page_link: NULL } })).data.output == { calls: [] }
        AND (fn::connect_input_check({ per_page: 50 }, $list.input)).valid AND !(fn::connect_input_check({ per_page: 51 }, $list.input)).valid;
};

-- test: autres suites : jeton de page des grilles, total des modèles de SMS
-- en tant que: runner
{
    LET $ops = fn::test_connector_aircall().operations;
    LET $cards = array::find($ops, |$o| $o.id = "scorecard_list");
    LET $sms = array::find($ops, |$o| $o.id = "sms_template_list");
    LET $read = |$op: object, $page: any, $body: object| fn::connect_declared_response($op, { response: { status: 200, headers: {}, body: $body }, input: { per_page: 100 }, page: $page, language: "fr" });
    RETURN ($read($cards, NONE, { items: [], page_info: { next_token: 21 } })).data.next == { token: "21" }
        AND ($read($cards, NONE, { items: [], page_info: { next_token: NULL } })).data.next = NONE
        AND ($read($sms, NONE, { templates: [{ id: 1 }], meta: { total: 150 } })).data.next == { page: 2 }
        AND ($read($sms, { page: 2 }, { templates: [{ id: 2 }], meta: { total: 150 } })).data.next = NONE;
};

-- test: contact d'une campagne : un seul par appel, refus rendu dans un 200
-- en tant que: runner
{
    LET $op = array::find(fn::test_connector_aircall().operations, |$o| $o.id = "campaign_contact_add");
    LET $id = "3f2a1b4c-0000-4000-8000-000000000001";
    LET $one = { phone_number: "+33123456789" };
    LET $read = |$status: int, $state: string| fn::connect_declared_response($op, { response: { status: $status, headers: {}, body: { queued_count: 0, rejected_count: 1, contacts: [{ status: $state, phone_number: "33123456789", reason: "already_in_campaign" }] } }, input: {}, language: "fr" });
    RETURN (fn::connect_input_check({ id: $id, country_code: "FR", contacts: [$one] }, $op.input)).valid
        AND !(fn::connect_input_check({ id: $id, country_code: "FR", contacts: [$one, $one] }, $op.input)).valid
        AND !(fn::connect_input_check({ id: $id, country_code: "FR", contacts: [] }, $op.input)).valid
        AND ($read(201, "queued")).ok
        AND ($read(200, "duplicate")).error.code = "CONNECT_REMOTE_REJECTED"
        AND !string::contains(<string> ($read(200, "duplicate")).error.details, "33123456789");
};

-- test: account_whoami : requête, entreprise, libellés de repli, erreurs
-- en tant que: runner
{
    LET $call = |$status: int, $headers: object, $body: any| fn::connect_op_aircall_v0_account_whoami_response({ response: { status: $status, headers: $headers, body: $body }, input: {}, config: {}, language: "fr" });
    LET $doc = |$id: any, $custom: any, $name: any| { integration: { company_id: $id, custom_name: $custom, name: $name } };
    RETURN fn::connect_op_aircall_v0_account_whoami_request({ input: {}, config: {}, account: {}, language: "fr" })
            == { method: "GET", path: ["v1", "integrations", "me"], auth: "default" }
        AND ($call(200, {}, $doc(456, "Atelier", "Lyxal"))).data == { output: { account_id: "456", account_label: "Atelier" } }
        AND ($call(200, {}, $doc(456, NONE, "Lyxal"))).data.output.account_label = "Lyxal"
        AND ($call(200, {}, $doc(456, NONE, NONE))).data.output.account_label = "456"
        AND ($call(200, {}, $doc(NONE, NONE, "Lyxal"))).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(200, {}, "")).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(401, {}, {})).error.details == { status: 401 }
        AND ($call(429, { "retry-after": "2" }, {})).error.details == { status: 429, retry_after: "2" }
        AND ($call(429, { "retry-after": "une attente trop longue" }, {})).error.details == { status: 429 }
        AND ($call(502, {}, "")).error.code = "CONNECT_REMOTE_UNAVAILABLE"
        AND fn::connect_op_aircall_v0_error({ response: { status: 403, headers: {}, body: {} }, language: "fr" }).error.code = "CONNECT_REMOTE_REJECTED";
};
