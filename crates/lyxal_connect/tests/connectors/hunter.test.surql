-- lyxal-test: assertions
-- Connecteur Hunter (lot C11 b) : fonctions propres jouées sous l'identité sans droits des
-- fonctions de connecteurs (« qui suis-je », erreurs) ; opérations déclarées, champs secrets
-- retirés et opérations exclues.
-- connecteurs: hunter
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : en-tête, moyen, essai, services, opérations, exclusions, secrets retirés
-- en tant que: runner
{
    LET $pkg = fn::test_connector_hunter();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    RETURN $pkg.header.id = "hunter" AND $pkg.header.version = "0.1.0"
        AND array::len($pkg.operations) = 90 AND array::len($pkg.header.services) = 8
        AND array::len(array::filter($pkg.operations, |$o| $o.effect = "read")) = 44
        AND $pkg.header.test.operation = "user_whoami" AND $pkg.header.whoami.operation = "user_whoami"
        AND $pkg.header.auth.kind == ["api_key_header"] AND $pkg.header.auth[0].header = "x-api-key"
        AND $pkg.header.triggers IS NONE
        AND ($op("account_get")).output.redact == ["email"]
        AND ($op("message_send")).effect = "write"
        AND array::len(array::filter($pkg.operations.id, |$id| string::starts_with($id, "api_key") OR string::starts_with($id, "webhook"))) = 0;
};

-- test: opérations déclarées : un seul destinataire par appel, destinataire écarté jamais annoncé ajouté
-- en tant que: runner
{
    LET $op = |$id: string| array::find(fn::test_connector_hunter().operations, |$o| $o.id = $id);
    LET $add = $op("sequence_recipient_add");
    LET $answer = |$added: int| fn::connect_declared_response($add, { response: { status: 201, headers: {}, body: { data: { recipients_added: $added, skipped_recipients: [] } } }, input: {}, language: "fr" });
    LET $refused = fn::connect_declared_response($op("lead_list"), { response: { status: 403, headers: {}, body: { errors: [{ id: "forbidden", code: 403, details: "personne@exemple.test" }] } }, input: {}, language: "fr" });
    RETURN fn::connect_input_check({ id: 1, emails: ["client@exemple.test"] }, $add.input).valid
        AND !fn::connect_input_check({ id: 1, emails: ["client@exemple.test", "autre@exemple.test"] }, $add.input).valid
        AND ($answer(1)).ok AND ($answer(0)).error.code = "CONNECT_REMOTE_REJECTED"
        AND $refused.error.code = "CONNECT_REMOTE_REJECTED" AND !string::contains(<string> $refused.error.details, "personne@exemple.test");
};

-- test: user_whoami : requête, compte (équipe), libellé de repli, aucune adresse rendue, erreurs
-- en tant que: runner
{
    LET $call = |$status: int, $body: any| fn::connect_op_hunter_v0_user_whoami_response({ response: { status: $status, headers: {}, body: $body }, input: {}, config: {}, language: "fr" });
    LET $doc = |$id: any, $first: any, $last: any| { data: { team_id: $id, first_name: $first, last_name: $last, email: "camille@exemple.test" } };
    RETURN fn::connect_op_hunter_v0_user_whoami_request({ input: {}, config: {}, account: {}, language: "fr" })
            == { method: "GET", path: ["account"], auth: "default" }
        AND ($call(200, $doc(7, "Camille", "Exemple"))).data == { output: { account_id: "7", account_label: "Camille Exemple" } }
        AND ($call(200, $doc(7, NONE, NONE))).data.output.account_label = "Hunter 7"
        AND ($call(200, $doc(NONE, "Camille", "Exemple"))).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(200, {})).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(401, {})).error.code = "CONNECT_REMOTE_AUTH_FAILED";
};

-- test: email_verify : résultat, vérification en cours à reprendre, serveur de courrier en échec
-- en tant que: runner
{
    LET $call = |$status: int, $body: any| fn::connect_op_hunter_v0_email_verify_response({ response: { status: $status, headers: {}, body: $body }, input: {}, config: {}, language: "fr" });
    RETURN ($call(200, { data: { status: "valid", score: 97 } })).data.output == { status: "valid", score: 97 }
        AND ($call(200, { data: {} })).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(202, { data: { status: "valid" } })).error.code = "CONNECT_REMOTE_UNAVAILABLE"
        AND ($call(202, {})).error.details == { status: 202, pending: true }
        AND ($call(222, {})).error.code = "CONNECT_REMOTE_REJECTED";
};

-- test: erreurs : classe et détails lus dans le statut, corps jamais recopié
-- en tant que: runner
{
    LET $err = |$status: int, $headers: object| fn::connect_op_hunter_v0_error({ response: { status: $status, headers: $headers, body: { message: "personne@exemple.test" } }, language: "fr" }).error;
    RETURN ($err(429, { "retry-after": "2" })).code = "CONNECT_REMOTE_RATE_LIMITED" AND ($err(429, { "retry-after": "2" })).details == { status: 429, retry_after: "2" }
        AND ($err(429, { "retry-after": "une attente trop longue" })).details == { status: 429 }
        AND ($err(401, {})).code = "CONNECT_REMOTE_AUTH_FAILED"
        AND ($err(503, {})).code = "CONNECT_REMOTE_UNAVAILABLE"
        AND ($err(422, {})).code = "CONNECT_REMOTE_REJECTED" AND ($err(422, {})).details == { status: 422 };
};
