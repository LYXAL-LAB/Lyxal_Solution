-- lyxal-test: assertions
-- Connecteur Figma (lot C11 a) : fonctions propres jouées sous l'identité sans droits des
-- fonctions de connecteurs (« qui suis-je », erreurs) ; opérations déclarées, champs secrets
-- retirés et opérations exclues.
-- connecteurs: figma
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : en-tête, moyens, essai, services, opérations, exclusions, secrets retirés
-- en tant que: runner
{
    LET $pkg = fn::test_connector_figma();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    RETURN $pkg.header.id = "figma" AND $pkg.header.version = "0.1.0"
        AND array::len($pkg.operations) = 38 AND array::len($pkg.header.services) = 9
        AND array::len(array::filter($pkg.operations, |$o| $o.effect = "read")) = 31
        AND $pkg.header.test.operation = "user_whoami" AND $pkg.header.whoami.operation = "user_whoami"
        AND ($op("user_whoami")).functions == { request: true, response: true } AND ($op("user_whoami")).http IS NONE
        AND $pkg.header.auth.kind == ["api_key_header", "oauth2_code"] AND $pkg.header.auth[1].pkce = "S256"
        AND $pkg.header.triggers[0].signature == { pointer: "/passcode" } AND $pkg.header.triggers[0].secret = "supplied"
        -- Mot de passe et adresse d'un webhook, vignettes à adresse signée
        AND ($op("webhook_get")).output.redact CONTAINSALL ["passcode", "endpoint"]
        AND ($op("file_get")).output.redact CONTAINS "thumbnailUrl"
        AND $pkg.operations.id CONTAINSNONE ["webhook_create", "webhook_update", "image_render"];
};

-- test: opérations déclarées : lecture d'un fichier, commentaire, refus
-- en tant que: runner
{
    LET $op = |$id: string| array::find(fn::test_connector_figma().operations, |$o| $o.id = $id);
    LET $sent = fn::connect_declared_request($op("file_get"), { input: { file_key: "abc", depth: 1 }, config: {}, account: {}, language: "fr" });
    LET $refused = fn::connect_declared_response($op("file_get"), { response: { status: 404, headers: {}, body: { status: 404, err: "personne@exemple.test" } }, input: {}, language: "fr" });
    RETURN $sent.path == ["v1", "files", "abc"] AND $sent.query == { depth: "1" }
        AND $refused.error.code = "CONNECT_REMOTE_REJECTED" AND !string::contains(<string> $refused.error.details, "personne@exemple.test");
};

-- test: user_whoami : requête, compte, libellés de repli, erreurs
-- en tant que: runner
{
    LET $call = |$status: int, $headers: object, $body: any| fn::connect_op_figma_v0_user_whoami_response({ response: { status: $status, headers: $headers, body: $body }, input: {}, config: {}, language: "fr" });
    LET $doc = |$id: any, $name: any| { id: $id, handle: $name, email: "camille@exemple.test" };
    RETURN fn::connect_op_figma_v0_user_whoami_request({ input: {}, config: {}, account: {}, language: "fr" })
            == { method: "GET", path: ["v1", "me"], auth: "default" }
        AND ($call(200, {}, $doc("101", "Camille Exemple"))).data == { output: { account_id: "101", account_label: "Camille Exemple" } }
        AND ($call(200, {}, $doc("101", NONE))).data.output.account_label = "101"
        AND ($call(200, {}, $doc("101", string::repeat("x", 201)))).data.output.account_label = "101"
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
    LET $err = |$status: int| fn::connect_op_figma_v0_error({ response: { status: $status, headers: {}, body: { message: "personne@exemple.test" } }, language: "fr" }).error;
    RETURN ($err(429)).code = "CONNECT_REMOTE_RATE_LIMITED" AND ($err(429)).details == { status: 429 }
        AND ($err(401)).code = "CONNECT_REMOTE_AUTH_FAILED"
        AND ($err(503)).code = "CONNECT_REMOTE_UNAVAILABLE"
        AND ($err(422)).code = "CONNECT_REMOTE_REJECTED" AND ($err(422)).details == { status: 422 };
};
