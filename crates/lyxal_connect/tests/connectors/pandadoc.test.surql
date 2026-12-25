-- lyxal-test: assertions
-- Connecteur PandaDoc (lot C12 a) : fonctions propres jouées sous l'identité sans droits des
-- fonctions de connecteurs (« qui suis-je », erreurs) ; opérations déclarées, champs secrets
-- retirés et opérations exclues.
-- connecteurs: pandadoc
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : en-tête, moyens, essai, opérations, exclusions, champs retirés
-- en tant que: runner
{
    LET $pkg = fn::test_connector_pandadoc();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    RETURN $pkg.header.id = "pandadoc" AND $pkg.header.version = "0.1.0"
        AND array::len($pkg.operations) = 100 AND array::len($pkg.header.services) = 12
        AND $pkg.header.test.operation = "user_whoami" AND $pkg.header.whoami.operation = "user_whoami"
        AND $pkg.header.auth.kind == ["bearer", "oauth2_code"] AND $pkg.header.auth[0].token_template = "API-Key {token}"
        AND $pkg.header.address_labels.region.hosts == { eu: { api: "api.pandadoc.eu", app: "app.pandadoc.eu" }, us: { api: "api.pandadoc.com", app: "app.pandadoc.com" } }
        AND $pkg.header.address_labels.region.default = NONE AND $pkg.header.hosts.suffixes == []
        AND $pkg.header.auth[1].authorize_url = "https://{region.app}/oauth2/authorize"
        AND $pkg.header.auth[1].token_url = "https://{region.api}/oauth2/access_token"
        AND $pkg.header.triggers = NONE
        AND ($op("document_detail_get")).output.redact CONTAINSALL ["shared_link", "passcode", "/fields/*/value/url"]
        AND ($op("document_send")).output.redact CONTAINS "shared_link"
        AND ($op("notarization_request_create")).output.redact CONTAINS "notarization_link"
        AND ($op("webhook_list")).output.redact CONTAINSALL ["shared_key", "/items/*/url"]
        AND ($op("document_list")).scopes == ["read"] AND ($op("document_send")).scopes == ["write"]
        AND array::len(array::filter($pkg.operations, |$o| $o.id = /download|session|token|api_key|webhook_create|api_log/)) = 0;
};

-- test: documents : tailles de page bornées au maximum documenté, suite demandée quand la page est pleine
-- en tant que: runner
{
    LET $op = |$id: string| array::find(fn::test_connector_pandadoc().operations, |$o| $o.id = $id);
    LET $list = $op("document_list");
    LET $checked = fn::connect_input_check({}, $list.input);
    LET $read = |$count: int| fn::connect_declared_response($list, { response: { status: 200, headers: {}, body: { results: array::repeat({ id: "abc" }, $count) } }, input: $checked.value, language: "fr" });
    RETURN $checked.value.count = 50 AND ($read(50)).data.next != NONE AND ($read(49)).ok AND ($read(49)).data.next = NONE
        AND !fn::connect_input_check({ count: 101 }, $list.input).valid
        AND !fn::connect_input_check({ count: 101 }, ($op("form_list")).input).valid
        AND !fn::connect_input_check({ count: 101 }, ($op("content_item_list")).input).valid
        AND !fn::connect_input_check({ count: 51 }, ($op("organization_user_list")).input).valid;
};

-- test: document_create : le code d'accès d'un destinataire est refusé
-- en tant que: runner
{
    LET $create = array::find(fn::test_connector_pandadoc().operations, |$o| $o.id = "document_create");
    LET $base = { email: "camille@exemple.test", role: "Client" };
    RETURN fn::connect_input_check({ template_uuid: "abc", name: "Contrat", recipients: [$base] }, $create.input).valid
        AND !fn::connect_input_check({ template_uuid: "abc", name: "Contrat", recipients: [object::extend($base, { verification_settings: { passcode_verification: { passcode: "code-exemple" } } })] }, $create.input).valid;
};

-- test: user_whoami : requête, personne, libellé de repli, aucune adresse rendue, erreurs
-- en tant que: runner
{
    LET $call = |$status: int, $body: any| fn::connect_op_pandadoc_v0_user_whoami_response({ response: { status: $status, headers: {}, body: $body }, input: {}, config: {}, language: "fr" });
    LET $doc = |$id: any, $first: any, $last: any| { user_id: $id, first_name: $first, last_name: $last, email: "camille@exemple.test" };
    RETURN fn::connect_op_pandadoc_v0_user_whoami_request({ input: {}, config: {}, account: {}, language: "fr" })
            == { method: "GET", path: ["public", "v1", "members", "current"], headers: { accept: "application/json" }, auth: "default" }
        AND ($call(200, $doc("abc", "Camille", "Exemple"))).data == { output: { account_id: "abc", account_label: "Camille Exemple" } }
        AND ($call(200, $doc("abc", "Camille", ""))).data.output.account_label = "Camille"
        AND ($call(200, $doc("abc", NONE, NONE))).data.output.account_label = "abc"
        AND ($call(200, $doc(NONE, "Camille", "Exemple"))).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(401, {})).error.code = "CONNECT_REMOTE_AUTH_FAILED";
};

-- test: erreurs : classe et détails lus dans le statut, corps jamais recopié
-- en tant que: runner
{
    LET $err = |$status: int, $headers: object| fn::connect_op_pandadoc_v0_error({ response: { status: $status, headers: $headers, body: { detail: "personne@exemple.test" } }, language: "fr" }).error;
    RETURN ($err(429, { "retry-after": "2" })).code = "CONNECT_REMOTE_RATE_LIMITED" AND ($err(429, { "retry-after": "2" })).details == { status: 429, retry_after: "2" }
        AND ($err(429, { "retry-after": "une attente trop longue" })).details == { status: 429 }
        AND ($err(503, {})).code = "CONNECT_REMOTE_UNAVAILABLE"
        AND ($err(422, {})).code = "CONNECT_REMOTE_REJECTED" AND ($err(422, {})).details == { status: 422 };
};
