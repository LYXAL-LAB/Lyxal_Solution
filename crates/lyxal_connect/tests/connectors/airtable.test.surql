-- lyxal-test: assertions
-- Connecteur Airtable (lot C8 c) : fonctions propres jouées sous l'identité sans droits des
-- fonctions de connecteurs (« qui suis-je », erreurs) ; enregistrements
-- lus et écrits, page suivante par le curseur offset, adresses signées des pièces jointes et
-- adresse de rappel d'un webhook déclarées retirées.
-- connecteurs: airtable
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : en-tête, moyens, essai, services, opérations, exclusions, secrets retirés
-- en tant que: runner
{
    LET $pkg = fn::test_connector_airtable();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    RETURN $pkg.header.id = "airtable" AND $pkg.header.version = "0.1.0"
        AND array::len($pkg.operations) = 56 AND array::len($pkg.header.services) = 7
        AND array::len(array::filter($pkg.operations, |$o| $o.effect = "read")) = 15
        AND $pkg.header.test.operation = "user_whoami" AND $pkg.header.whoami.operation = "user_whoami"
        AND ($op("user_whoami")).functions == { request: true, response: true } AND ($op("user_whoami")).http IS NONE
        AND $pkg.header.auth.kind == ["bearer", "oauth2_code"] AND $pkg.header.auth[1].pkce = "S256" AND $pkg.header.auth[1].default_scopes == ["schema.bases:read"]
        AND !$pkg.header.triggers
        -- Adresses signées des pièces jointes : à la racine d'un enregistrement ou dans une liste
        AND ($op("record_get")).output.redact CONTAINS "/fields/*/*/url"
        AND ($op("record_list")).output.redact CONTAINS "/records/*/fields/*/*/url"
        AND ($op("webhook_list")).output.redact CONTAINS "notificationUrl"
        -- Pièces jointes en texte (cellFormat = string) : l'adresse signée y serait écrite
        AND array::all($pkg.operations, |$o| object::keys($o.input.fields) CONTAINSNONE ["cell_format"])
        -- Secret MAC d'un webhook, partages publics, révocation d'une clé
        AND $pkg.operations.id CONTAINSNONE ["webhook_create", "share_list", "attachment_upload"];
};

-- test: opérations déclarées : enregistrements lus page par page, créés, entrées et refus
-- en tant que: runner
{
    LET $op = |$id: string| array::find(fn::test_connector_airtable().operations, |$o| $o.id = $id);
    LET $list = $op("record_list");
    LET $asked = { base_id: "app1", table_id_or_name: "Clients", page_size: 1, filter_by_formula: "{Actif}", sort: [{ field: "Nom", direction: "asc" }] };
    LET $sent = fn::connect_declared_request($list, { input: $asked, config: {}, account: {}, language: "fr" });
    LET $page = fn::connect_declared_response($list, { response: { status: 200, headers: {}, body: { records: [{ id: "rec1" }], offset: "suite" } }, input: $asked, language: "fr" });
    LET $second = fn::connect_declared_request($list, { input: $asked, config: {}, account: {}, page: $page.data.next, language: "fr" });
    LET $last = fn::connect_declared_response($list, { response: { status: 200, headers: {}, body: { records: [] } }, input: $asked, language: "fr" });
    LET $create = $op("record_create");
    LET $refused = fn::connect_declared_response($create, { response: { status: 422, headers: {}, body: { error: { type: "INVALID_REQUEST_UNKNOWN", message: "personne@exemple.test" } } }, input: {}, language: "fr" });
    RETURN fn::connect_input_check($asked, $list.input).valid
        AND $sent.method = "POST" AND $sent.path == ["v0", "app1", "Clients", "listRecords"]
        AND $sent.body.json == { pageSize: 1, filterByFormula: "{Actif}", sort: [{ field: "Nom", direction: "asc" }] }
        AND $page.data.next == { offset: "suite" } AND $second.body.json.offset = "suite" AND !$last.data.next
        AND !fn::connect_input_check(object::extend($asked, { page_size: 101 }), $list.input).valid
        AND !fn::connect_input_check(object::extend($asked, { sort: [{ field: "Nom", direction: "haut" }] }), $list.input).valid
        AND !fn::connect_input_check(object::extend($asked, { cell_format: "string" }), $list.input).valid
        AND $refused.error.details == { status: 422, provider_code: "INVALID_REQUEST_UNKNOWN" };
};

-- test: user_whoami : requête, compte, libellés de repli, erreurs
-- en tant que: runner
{
    LET $call = |$status: int, $headers: object, $body: any| fn::connect_op_airtable_v0_user_whoami_response({ response: { status: $status, headers: $headers, body: $body }, input: {}, config: {}, language: "fr" });
    LET $doc = |$id: any, $name: any| { id: $id, email: $name, scopes: [] };
    RETURN fn::connect_op_airtable_v0_user_whoami_request({ input: {}, config: {}, account: {}, language: "fr" })
            == { method: "GET", path: ["v0", "meta", "whoami"], auth: "default" }
        AND ($call(200, {}, $doc("AAAA", "Camille Exemple"))).data == { output: { account_id: "AAAA", account_label: "Camille Exemple" } }
        AND ($call(200, {}, $doc("AAAA", NONE))).data.output.account_label = "AAAA"
        AND ($call(200, {}, $doc("AAAA", string::repeat("x", 201)))).data.output.account_label = "AAAA"
        AND ($call(200, {}, $doc(NONE, "Camille Exemple"))).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(200, {}, $doc(string::repeat("c", 65), "Camille Exemple"))).error.code = "CONNECT_RESPONSE_INVALID"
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
    LET $err = |$status: int| fn::connect_op_airtable_v0_error({ response: { status: $status, headers: {}, body: { message: "personne@exemple.test" } }, language: "fr" }).error;
    RETURN ($err(429)).code = "CONNECT_REMOTE_RATE_LIMITED" AND ($err(429)).details == { status: 429 }
        AND ($err(401)).code = "CONNECT_REMOTE_AUTH_FAILED"
        AND ($err(503)).code = "CONNECT_REMOTE_UNAVAILABLE"
        AND ($err(422)).code = "CONNECT_REMOTE_REJECTED" AND ($err(422)).details == { status: 422 };
};
