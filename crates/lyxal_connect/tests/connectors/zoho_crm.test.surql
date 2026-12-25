-- lyxal-test: assertions
-- Connecteur Zoho CRM (lot C10 b) : fonctions propres jouées sous l'identité sans droits des
-- fonctions de connecteurs (« qui suis-je », erreurs) ; un seul enregistrement par écriture, refus
-- d'un enregistrement dans une réponse 2xx jamais annoncé comme un succès, listes suivies.
-- connecteurs: zoho_crm
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : en-tête, centres de données, portées, services, exclusions
-- en tant que: runner
{
    LET $pkg = fn::test_connector_zoho_crm();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    LET $moyen = $pkg.header.auth[0];
    LET $hosts = $pkg.header.address_labels.region.hosts;
    RETURN $pkg.header.id = "zoho_crm" AND $pkg.header.version = "0.1.0"
        AND array::len($pkg.operations) = 82 AND array::len($pkg.header.services) = 7
        AND array::len(array::filter($pkg.operations, |$o| $o.effect = "read")) = 55
        AND $pkg.header.test.operation = "organization_whoami" AND $pkg.header.whoami.operation = "organization_whoami"
        AND ($op("organization_whoami")).functions == { request: true, response: true } AND ($op("organization_whoami")).http IS NONE
        AND $pkg.header.auth.kind == ["oauth2_code"] AND $moyen.token_template = "Zoho-oauthtoken {token}" AND $moyen.default_scopes == ["ZohoCRM.org.READ"] AND $moyen.offered_scopes == []
        AND $pkg.header.base_url = "https://{region.api}/crm/v8" AND object::keys($hosts) == ["au", "cn", "eu", "in", "us"] AND !$pkg.header.address_labels.region.default
        AND $hosts.au == { accounts: "accounts.zoho.com.au", api: "www.zohoapis.com.au", login: "accounts.zoho.com" }
        AND $hosts.cn.login = "accounts.zoho.com.cn"
        AND !$pkg.header.triggers
        -- Écritures : le statut de l'élément est lu, jamais le seul statut HTTP
        AND array::all(array::filter($pkg.operations, |$o| $o.effect = "write"), |$o| $o.errors.style = "success_code")
        AND $pkg.operations.id CONTAINSNONE ["record_mass_update", "notification_enable", "variable_list", "webhook_list", "portal_list"];
};

-- test: record_create : un enregistrement par appel, succès, refus et réponse illisible
-- en tant que: runner
{
    LET $create = array::find(fn::test_connector_zoho_crm().operations, |$o| $o.id = "record_create");
    LET $given = { module: "Contacts", data: { Last_Name: "Durand", Champ_Propre: "valeur" } };
    LET $sent = fn::connect_declared_request($create, { input: $given, config: { region: "eu" }, account: {}, language: "fr" });
    LET $read = |$status: int, $body: any| fn::connect_declared_response($create, { response: { status: $status, headers: {}, body: $body }, input: $given, language: "fr" });
    LET $done = { code: "SUCCESS", details: { id: "1" }, message: "record added", status: "success" };
    LET $refused = $read(202, { data: [{ code: "MANDATORY_NOT_FOUND", details: { api_name: "Last_Name" }, message: "personne@exemple.test", status: "error" }] });
    RETURN fn::connect_input_check($given, $create.input).valid
        AND !fn::connect_input_check({ module: "Contacts", data: [$given.data] }, $create.input).valid
        AND $sent.method = "POST" AND $sent.path == ["Contacts"] AND $sent.body.json == { data: [$given.data] }
        AND ($read(201, { data: [$done] })).data == { output: { result: $done } }
        AND $refused.error.code = "CONNECT_REMOTE_REJECTED" AND $refused.error.details.provider_code = "MANDATORY_NOT_FOUND"
        AND !string::contains(<string> $refused.error.details, "personne@exemple.test")
        -- Aucun statut d'élément : jamais un succès
        AND ($read(200, { data: [] })).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($read(200, {})).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($read(400, { code: "INVALID_MODULE", message: "x", status: "error" })).error.code = "CONNECT_REMOTE_REJECTED";
};

-- test: toute écriture : un élément refusé dans un 2xx est une erreur, un corps sans statut aussi
-- en tant que: runner
{
    LET $writes = array::filter(fn::test_connector_zoho_crm().operations, |$o| $o.effect = "write");
    LET $read = |$o: object, $body: any| fn::connect_declared_response($o, { response: { status: 200, headers: {}, body: $body }, input: {}, language: "fr" });
    LET $no = { code: "INVALID_DATA", details: {}, message: "invalid data", status: "error" };
    LET $body = object::extend($no, { data: [$no], tags: [$no], contact_roles: [$no] });
    RETURN array::len($writes) = 27
        AND array::is_empty(array::filter($writes, |$o| ($read($o, $body)).ok OR ($read($o, {})).ok).id);
};

-- test: listes : suite par jeton ou par numéro, fin par more_records, liste vide sans corps
-- en tant que: runner
{
    LET $op = |$id: string| array::find(fn::test_connector_zoho_crm().operations, |$o| $o.id = $id);
    LET $list = $op("record_list");
    LET $asked = { module: "Leads", fields: "Last_Name,Email", ids: "1,2", per_page: 2 };
    LET $read = |$o: object, $given: object, $status: int, $body: any| fn::connect_declared_response($o, { response: { status: $status, headers: {}, body: $body }, input: $given, language: "fr" });
    LET $page = $read($list, $asked, 200, { data: [{ id: "1" }], info: { next_page_token: "suite", more_records: true } });
    LET $second = fn::connect_declared_request($list, { input: $asked, config: {}, account: {}, page: $page.data.next, language: "fr" });
    LET $search = $op("record_search");
    LET $query = { module: "Contacts", criteria: "(Last_Name:equals:Durand)", per_page: 1 };
    RETURN fn::connect_input_check($asked, $list.input).valid AND !fn::connect_input_check(object::extend($asked, { page: 2 }), $list.input).valid
        AND $page.data.next == { page_token: "suite" }
        AND $second.path == ["Leads"] AND $second.query == { fields: "Last_Name,Email", ids: "1,2", per_page: "2", page_token: "suite" }
        AND !($read($list, $asked, 200, { data: [{ id: "1" }], info: { next_page_token: NULL, more_records: false } })).data.next
        AND ($read($search, $query, 200, { data: [{ id: "1" }], info: { more_records: true } })).data.next == { page: 2 }
        AND !($read($search, $query, 200, { data: [{ id: "1" }], info: { more_records: false } })).data.next
        -- Aucun enregistrement : 204 sans corps
        AND ($read($list, $asked, 204, "")).ok AND !($read($list, $asked, 204, "")).data.next;
};

-- test: organization_whoami : requête, compte, libellés de repli, erreurs
-- en tant que: runner
{
    LET $call = |$status: int, $headers: object, $body: any| fn::connect_op_zoho_crm_v0_organization_whoami_response({ response: { status: $status, headers: $headers, body: $body }, input: {}, config: {}, language: "fr" });
    LET $org = |$id: any, $name: any| { org: [{ id: $id, company_name: $name, primary_email: "camille@exemple.test" }] };
    RETURN fn::connect_op_zoho_crm_v0_organization_whoami_request({ input: {}, config: {}, account: {}, language: "fr" })
            == { method: "GET", path: ["org"], auth: "default" }
        AND ($call(200, {}, $org("4150868", "Atelier Exemple"))).data == { output: { account_id: "4150868", account_label: "Atelier Exemple" } }
        AND ($call(200, {}, $org("4150868", NONE))).data.output.account_label = "4150868"
        AND ($call(200, {}, $org("4150868", string::repeat("x", 201)))).data.output.account_label = "4150868"
        AND ($call(200, {}, $org(NONE, "Atelier Exemple"))).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(200, {}, $org(string::repeat("1", 65), "Atelier Exemple"))).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(200, {}, { org: [] })).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(200, {}, "")).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(204, {}, "")).error.code = "CONNECT_REMOTE_REJECTED"
        AND ($call(401, {}, { code: "INVALID_TOKEN" })).error.code = "CONNECT_REMOTE_AUTH_FAILED"
        AND ($call(401, {}, { code: "OAUTH_SCOPE_MISMATCH" })).error.code = "CONNECT_SCOPE_MISSING"
        AND ($call(429, { "retry-after": "2" }, {})).error.details == { status: 429, retry_after: "2" }
        AND ($call(429, { "retry-after": "une attente trop longue" }, {})).error.details == { status: 429 }
        AND ($call(502, {}, "")).error.code = "CONNECT_REMOTE_UNAVAILABLE";
};

-- test: erreurs : classe et détails lus dans le statut et le code, message jamais recopié
-- en tant que: runner
{
    LET $err = |$status: int| fn::connect_op_zoho_crm_v0_error({ response: { status: $status, headers: {}, body: { code: "INVALID_DATA", message: "personne@exemple.test" } }, language: "fr" }).error;
    RETURN ($err(429)).code = "CONNECT_REMOTE_RATE_LIMITED" AND ($err(429)).details == { status: 429, provider_code: "INVALID_DATA" }
        AND ($err(401)).code = "CONNECT_REMOTE_AUTH_FAILED"
        AND ($err(503)).code = "CONNECT_REMOTE_UNAVAILABLE"
        AND ($err(400)).code = "CONNECT_REMOTE_REJECTED" AND ($err(400)).details == { status: 400, provider_code: "INVALID_DATA" };
};
