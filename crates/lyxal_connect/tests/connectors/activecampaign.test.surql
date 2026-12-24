-- lyxal-test: assertions
-- Connecteur ActiveCampaign (lot C8 c) : fonctions propres jouées sous l'identité sans droits des
-- fonctions de connecteurs (« qui suis-je », erreurs) ; contact créé,
-- page suivante par décalage, message HTML long, empreintes et jetons déclarés retirés.
-- connecteurs: activecampaign
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : en-tête, moyens, essai, services, opérations, exclusions, secrets retirés
-- en tant que: runner
{
    LET $pkg = fn::test_connector_activecampaign();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    RETURN $pkg.header.id = "activecampaign" AND $pkg.header.version = "0.1.0"
        AND array::len($pkg.operations) = 197 AND array::len($pkg.header.services) = 11
        AND array::len(array::filter($pkg.operations, |$o| $o.effect = "read")) = 97
        AND $pkg.header.test.operation = "user_whoami" AND $pkg.header.whoami.operation = "user_whoami"
        AND ($op("user_whoami")).functions == { request: true, response: true } AND ($op("user_whoami")).http IS NONE
        AND $pkg.header.auth == [{ kind: "api_key_header", apply: "api_key_header", header: "api-token" }]
        AND $pkg.header.base_url = "https://{account}.api-us1.com/api/3" AND $pkg.header.address_labels.account.source = "config"
        AND $pkg.header.hosts == { exact: [], suffixes: ["api-us1.com"] } AND !$pkg.header.triggers
        -- Empreinte des liens personnels d'un contact, jetons d'un compte de réseau social
        AND array::all(["contact_get", "contact_list"], |$id| ($op($id)).output.redact CONTAINS "hash")
        AND array::all(["list_list", "list_get", "list_update"], |$id| ($op($id)).output.redact CONTAINSALL ["twitter_token", "twitter_token_secret"])
        -- Page de confirmation d'une commande : adresse personnelle de l'acheteur
        AND array::all(["order_list", "order_get"], |$id| ($op($id)).output.redact CONTAINS "orderUrl")
        AND $pkg.operations.id CONTAINSNONE ["webhook_create", "webhook_list", "webhook_get", "user_create"];
};

-- test: opérations déclarées : contact créé, page suivante, message long, entrées et refus
-- en tant que: runner
{
    LET $op = |$id: string| array::find(fn::test_connector_activecampaign().operations, |$o| $o.id = $id);
    LET $create = $op("contact_create");
    LET $contact = { contact: { email: "personne@exemple.test", firstName: "Camille", phone: "01 23 45 67 89 poste 4" } };
    LET $sent = fn::connect_declared_request($create, { input: $contact, config: {}, account: {}, language: "fr" });
    LET $list = $op("contact_list");
    LET $asked = { limit: 2 };
    LET $answer = |$items: array| fn::connect_declared_response($list, { response: { status: 200, headers: {}, body: { contacts: $items, meta: { total: "3" } } }, input: $asked, language: "fr" });
    LET $page = $answer([{ id: "1" }, { id: "2" }]);
    LET $second = fn::connect_declared_request($list, { input: $asked, config: {}, account: {}, page: $page.data.next, language: "fr" });
    LET $refused = fn::connect_declared_response($create, { response: { status: 422, headers: {}, body: { errors: [{ title: "personne@exemple.test", code: "duplicate" }] } }, input: {}, language: "fr" });
    RETURN fn::connect_input_check($contact, $create.input).valid
        AND $sent.method = "POST" AND $sent.path == ["contacts"] AND $sent.body.json == $contact
        AND $page.data.next == { offset: 2 } AND $second.query == { limit: "2", offset: "2" }
        AND !($answer([{ id: "3" }])).data.next
        AND !fn::connect_input_check({ limit: 101 }, $list.input).valid
        AND !fn::connect_input_check({ inconnu: true }, $create.input).valid
        AND $refused.error.details == { status: 422, provider_code: "duplicate" };
};

-- test: deal_list : filtres à plusieurs valeurs écrits à crochets, une valeur seule refusée hors liste
-- en tant que: runner
{
    LET $list = array::find(fn::test_connector_activecampaign().operations, |$o| $o.id = "deal_list");
    LET $asked = { filters_stage: [4, 5], filters_status: [0], limit: 1 };
    LET $sent = fn::connect_declared_request($list, { input: $asked, config: {}, account: {}, language: "fr" });
    RETURN fn::connect_input_check($asked, $list.input).valid
        AND $sent.query["filters[stage][]"] == ["4", "5"] AND $sent.query["filters[status][]"] == ["0"]
        AND !fn::connect_input_check({ filters_stage: 4 }, $list.input).valid;
};

-- test: user_whoami : requête, compte, libellés de repli, erreurs
-- en tant que: runner
{
    LET $call = |$status: int, $headers: object, $body: any| fn::connect_op_activecampaign_v0_user_whoami_response({ response: { status: $status, headers: $headers, body: $body }, input: {}, config: {}, language: "fr" });
    LET $doc = |$id: any, $name: any| { user: { id: $id, email: $name, username: "camille" } };
    RETURN fn::connect_op_activecampaign_v0_user_whoami_request({ input: {}, config: {}, account: {}, language: "fr" })
            == { method: "GET", path: ["users", "me"], auth: "default" }
        AND ($call(200, {}, $doc("AAAA", "Camille Exemple"))).data == { output: { account_id: "AAAA", account_label: "Camille Exemple" } }
        AND ($call(200, {}, $doc("AAAA", NONE))).data.output.account_label = "AAAA"
        AND ($call(200, {}, $doc("AAAA", string::repeat("x", 201)))).data.output.account_label = "AAAA"
        AND ($call(200, {}, $doc(NONE, "Camille Exemple"))).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(200, {}, $doc(string::repeat("c", 33), "Camille Exemple"))).error.code = "CONNECT_RESPONSE_INVALID"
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
    LET $err = |$status: int| fn::connect_op_activecampaign_v0_error({ response: { status: $status, headers: {}, body: { message: "personne@exemple.test" } }, language: "fr" }).error;
    RETURN ($err(429)).code = "CONNECT_REMOTE_RATE_LIMITED" AND ($err(429)).details == { status: 429 }
        AND ($err(401)).code = "CONNECT_REMOTE_AUTH_FAILED"
        AND ($err(503)).code = "CONNECT_REMOTE_UNAVAILABLE"
        AND ($err(422)).code = "CONNECT_REMOTE_REJECTED" AND ($err(422)).details == { status: 422 };
};
