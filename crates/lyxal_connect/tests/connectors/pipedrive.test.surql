-- lyxal-test: assertions
-- Connecteur Pipedrive (lot C11 a) : fonctions propres jouées sous l'identité sans droits des
-- fonctions de connecteurs (« qui suis-je », erreurs) ; opérations déclarées, champs secrets
-- retirés et opérations exclues.
-- connecteurs: pipedrive
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : en-tête, moyens, essai, services, opérations, exclusions, secrets retirés
-- en tant que: runner
{
    LET $pkg = fn::test_connector_pipedrive();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    RETURN $pkg.header.id = "pipedrive" AND $pkg.header.version = "0.1.0"
        AND array::len($pkg.operations) = 262 AND array::len($pkg.header.services) = 18
        AND array::len(array::filter($pkg.operations, |$o| $o.effect = "read")) = 128
        AND $pkg.header.test.operation = "user_whoami" AND $pkg.header.whoami.operation = "user_whoami"
        AND ($op("user_whoami")).functions == { request: true, response: true } AND ($op("user_whoami")).http IS NONE
        AND $pkg.header.auth.kind == ["api_key_header", "oauth2_code"] AND $pkg.header.auth[1].pkce = "S256" AND $pkg.header.auth[1].default_scopes == ["base"]
        AND $pkg.header.address_labels.company.source = "config" AND $pkg.header.triggers[0].signature == { header: "authorization" }
        -- Identifiants d'un webhook, adresses de copie cachée d'une fiche, lien d'une réunion
        AND ($op("webhook_list")).output.redact CONTAINSALL ["http_auth_user", "http_auth_password", "subscription_url"]
        AND array::all(["deal_list", "deal_get", "person_get", "organization_get", "product_deal_list"], |$id| ($op($id)).output.redact CONTAINS "smart_bcc_email")
        AND ($op("activity_get")).output.redact CONTAINS "conference_meeting_url"
        AND $pkg.operations.id CONTAINSNONE ["webhook_create", "user_connection_list"];
};

-- test: opérations déclarées : filtre, page suivante des deux versions, refus dans un 200
-- en tant que: runner
{
    LET $op = |$id: string| array::find(fn::test_connector_pipedrive().operations, |$o| $o.id = $id);
    LET $list = $op("deal_list");
    LET $asked = { owner_id: 7, limit: 2 };
    LET $page = fn::connect_declared_response($list, { response: { status: 200, headers: {}, body: { success: true, data: [{ id: 1, title: "Vente", smart_bcc_email: "copie@exemple.test" }], additional_data: { next_cursor: "suite" } } }, input: $asked, language: "fr" });
    LET $second = fn::connect_declared_request($list, { input: $asked, config: {}, account: {}, page: $page.data.next, language: "fr" });
    LET $notes = fn::connect_declared_response($op("note_list"), { response: { status: 200, headers: {}, body: { success: true, data: [], additional_data: { pagination: { start: 0, limit: 1, more_items_in_collection: true, next_start: 1 } } } }, input: {}, language: "fr" });
    LET $last = fn::connect_declared_response($op("note_list"), { response: { status: 200, headers: {}, body: { success: true, data: [], additional_data: { pagination: { start: 1, limit: 1, more_items_in_collection: false } } } }, input: {}, language: "fr" });
    LET $refused = fn::connect_declared_response($op("deal_get"), { response: { status: 200, headers: {}, body: { success: false, error: "personne@exemple.test" } }, input: { id: 1 }, language: "fr" });
    RETURN $page.ok AND $second.path == ["v2", "deals"] AND $second.query == { owner_id: "7", limit: "2", cursor: "suite" }
        AND $notes.data.next == { start: "1" } AND !$last.data.next
        AND $refused.error.code = "CONNECT_REMOTE_REJECTED" AND !string::contains(<string> $refused.error.details, "personne@exemple.test");
};

-- test: user_whoami : requête, compte, libellés de repli, erreurs
-- en tant que: runner
{
    LET $call = |$status: int, $headers: object, $body: any| fn::connect_op_pipedrive_v0_user_whoami_response({ response: { status: $status, headers: $headers, body: $body }, input: {}, config: {}, language: "fr" });
    LET $doc = |$id: any, $name: any| { success: true, data: { id: $id, company_id: 42, name: $name } };
    RETURN fn::connect_op_pipedrive_v0_user_whoami_request({ input: {}, config: {}, account: {}, language: "fr" })
            == { method: "GET", path: ["v1", "users", "me"], auth: "default" }
        AND ($call(200, {}, $doc(7, "Camille Exemple"))).data == { output: { account_id: "42:7", account_label: "Camille Exemple" } }
        AND ($call(200, {}, $doc(7, NONE))).data.output.account_label = "42:7"
        AND ($call(200, {}, $doc(7, string::repeat("x", 201)))).data.output.account_label = "42:7"
        AND ($call(200, {}, $doc(NONE, "Camille Exemple"))).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(200, {}, { success: false, error: "personne@exemple.test" })).error == ($call(200, {}, {})).error
        AND ($call(200, {}, { success: false })).error.code = "CONNECT_REMOTE_REJECTED"
        AND ($call(204, {}, "")).error.code = "CONNECT_REMOTE_REJECTED"
        AND ($call(401, {}, {})).error.details == { status: 401 }
        AND ($call(429, { "retry-after": "2" }, {})).error.details == { status: 429, retry_after: "2" }
        AND ($call(429, { "retry-after": "une attente trop longue" }, {})).error.details == { status: 429 }
        AND ($call(502, {}, "")).error.code = "CONNECT_REMOTE_UNAVAILABLE";
};

-- test: erreurs : classe et détails lus dans le statut, corps jamais recopié
-- en tant que: runner
{
    LET $err = |$status: int| fn::connect_op_pipedrive_v0_error({ response: { status: $status, headers: {}, body: { message: "personne@exemple.test" } }, language: "fr" }).error;
    RETURN ($err(429)).code = "CONNECT_REMOTE_RATE_LIMITED" AND ($err(429)).details == { status: 429 }
        AND ($err(401)).code = "CONNECT_REMOTE_AUTH_FAILED"
        AND ($err(503)).code = "CONNECT_REMOTE_UNAVAILABLE"
        AND ($err(422)).code = "CONNECT_REMOTE_REJECTED" AND ($err(422)).details == { status: 422 };
};
