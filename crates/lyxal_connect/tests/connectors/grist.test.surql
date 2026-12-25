-- lyxal-test: assertions
-- Connecteur Grist (lot C11 a) : fonctions propres jouées sous l'identité sans droits des
-- fonctions de connecteurs (« qui suis-je », erreurs) ; opérations déclarées, champs secrets
-- retirés et opérations exclues.
-- connecteurs: grist
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : en-tête, moyens, essai, services, opérations, exclusions, secrets retirés
-- en tant que: runner
{
    LET $pkg = fn::test_connector_grist();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    RETURN $pkg.header.id = "grist" AND $pkg.header.version = "0.1.0"
        AND array::len($pkg.operations) = 50 AND array::len($pkg.header.services) = 7
        AND array::len(array::filter($pkg.operations, |$o| $o.effect = "read")) = 25
        AND $pkg.header.test.operation = "user_whoami" AND $pkg.header.whoami.operation = "user_whoami"
        AND ($op("user_whoami")).functions == { request: true, response: true } AND ($op("user_whoami")).http IS NONE
        AND $pkg.header.auth.kind == ["bearer", "oauth2_code"] AND $pkg.header.auth[1].pkce = "S256" AND $pkg.header.auth[1].authorize_params == { prompt: "consent" }
        AND $pkg.header.address_labels.team.source = "config" AND $pkg.header.triggers IS NONE
        AND ($op("webhook_list")).output.redact CONTAINSALL ["unsubscribeKey", "url", "authorization"]
        AND $pkg.operations.id CONTAINSNONE ["webhook_create", "webhook_update", "attachment_token_create"];
};

-- test: opérations déclarées : requête SQL en lecture, noms de table contrôlés, refus
-- en tant que: runner
{
    LET $op = |$id: string| array::find(fn::test_connector_grist().operations, |$o| $o.id = $id);
    LET $sql = $op("sql_query");
    LET $sent = fn::connect_declared_request($sql, { input: { doc_id: "doc", sql: "select * from Clients where Ville = ?", args: ["Lyon"] }, config: {}, account: {}, language: "fr" });
    LET $list = $op("record_list");
    LET $refused = fn::connect_declared_response($list, { response: { status: 403, headers: {}, body: { error: "personne@exemple.test" } }, input: {}, language: "fr" });
    RETURN $sql.effect = "read" AND $sent.method = "POST" AND $sent.path == ["docs", "doc", "sql"]
        AND $sent.body.json == { sql: "select * from Clients where Ville = ?", args: ["Lyon"] }
        AND fn::connect_input_check({ doc_id: "doc", table_id: "Clients" }, $list.input).valid
        -- Type d'une colonne complété par une table ou un fuseau
        AND fn::connect_input_check({ doc_id: "doc", table_id: "Clients", columns: [{ id: "Commande", fields: { type: "Ref:Commandes" } }] }, ($op("column_create")).input).valid
        -- Tables internes du document (_grist_…) : jamais nommées par une opération
        AND !fn::connect_input_check({ doc_id: "doc", table_id: "_grist_Triggers" }, $list.input).valid
        AND $refused.error.code = "CONNECT_REMOTE_REJECTED" AND !string::contains(<string> $refused.error.details, "personne@exemple.test");
};

-- test: user_whoami : requête, compte, libellés de repli, erreurs
-- en tant que: runner
{
    LET $call = |$status: int, $headers: object, $body: any| fn::connect_op_grist_v0_user_whoami_response({ response: { status: $status, headers: $headers, body: $body }, input: {}, config: {}, language: "fr" });
    LET $doc = |$id: any, $name: any| { id: $id, name: $name, email: "camille@exemple.test" };
    RETURN fn::connect_op_grist_v0_user_whoami_request({ input: {}, config: {}, account: {}, language: "fr" })
            == { method: "GET", path: ["profile", "user"], auth: "default" }
        AND ($call(200, {}, $doc(101, "Camille Exemple"))).data == { output: { account_id: "101", account_label: "Camille Exemple" } }
        AND ($call(200, {}, $doc(101, NONE))).data.output.account_label = "101"
        AND ($call(200, {}, $doc(101, string::repeat("x", 201)))).data.output.account_label = "101"
        AND ($call(200, {}, $doc(NONE, "Camille Exemple"))).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(200, {}, {})).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(204, {}, "")).error.code = "CONNECT_REMOTE_REJECTED"
        AND ($call(401, {}, {})).error.details == { status: 401 }
        AND ($call(429, { "retry-after": "2" }, {})).error.details == { status: 429, retry_after: "2" }
        AND ($call(429, { "retry-after": "une attente trop longue" }, {})).error.details == { status: 429 }
        AND ($call(502, {}, "")).error.code = "CONNECT_REMOTE_UNAVAILABLE";
};

-- test: erreurs : classe et détails lus dans le statut, corps jamais recopié
-- en tant que: runner
{
    LET $err = |$status: int| fn::connect_op_grist_v0_error({ response: { status: $status, headers: {}, body: { message: "personne@exemple.test" } }, language: "fr" }).error;
    RETURN ($err(429)).code = "CONNECT_REMOTE_RATE_LIMITED" AND ($err(429)).details == { status: 429 }
        AND ($err(401)).code = "CONNECT_REMOTE_AUTH_FAILED"
        AND ($err(503)).code = "CONNECT_REMOTE_UNAVAILABLE"
        AND ($err(422)).code = "CONNECT_REMOTE_REJECTED" AND ($err(422)).details == { status: 422 };
};
