-- lyxal-test: assertions
-- Connecteur BambooHR (lot C11 b) : fonctions propres jouées sous l'identité sans droits des
-- fonctions de connecteurs (« qui suis-je », erreurs) ; opérations déclarées, champs secrets
-- retirés et opérations exclues.
-- connecteurs: bamboohr
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : en-tête, moyen, essai, services, opérations, exclusions, secrets retirés
-- en tant que: runner
{
    LET $pkg = fn::test_connector_bamboohr();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    RETURN $pkg.header.id = "bamboohr" AND $pkg.header.version = "0.1.0"
        AND array::len($pkg.operations) = 81 AND array::len($pkg.header.services) = 7
        AND array::len(array::filter($pkg.operations, |$o| $o.effect = "read")) = 46
        AND $pkg.header.test.operation = "user_whoami" AND $pkg.header.whoami.operation = "user_whoami"
        AND $pkg.header.auth.kind == ["basic"] AND $pkg.header.address_labels.company.source = "config"
        AND $pkg.header.hosts == { exact: [], suffixes: ["bamboohr.com"] } AND $pkg.header.triggers IS NONE
        AND ($op("employee_get")).output.redact CONTAINSALL ["ssn", "sin", "nin", "nationalId", "payRate", "payType"]
        AND ($op("employee_list")).output.redact CONTAINS "photoUrl"
        AND array::len(array::filter($pkg.operations.id, |$id| string::starts_with($id, "webhook") OR string::starts_with($id, "pay") OR string::contains($id, "file") OR string::contains($id, "dependent"))) = 0;
};

-- test: fiches : liste fermée de champs professionnels, tableaux nommés seulement
-- en tant que: runner
{
    LET $op = |$id: string| array::find(fn::test_connector_bamboohr().operations, |$o| $o.id = $id);
    LET $get = $op("employee_get");
    LET $rows = $op("employee_table_row_list");
    LET $update = $op("employee_update");
    LET $refused = fn::connect_declared_response($get, { response: { status: 403, headers: {}, body: { message: "personne@exemple.test" } }, input: {}, language: "fr" });
    RETURN fn::connect_input_check({ id: "1", fields: "firstName,jobTitle" }, $get.input).valid
        AND !fn::connect_input_check({ id: "1", fields: "ssn" }, $get.input).valid
        AND !fn::connect_input_check({ id: "1", fields: "payRate" }, $get.input).valid
        AND !fn::connect_input_check({ id: "1", fields: "firstName,ssn" }, $get.input).valid
        AND fn::connect_input_check({ id: "1", table: "jobInfo" }, $rows.input).valid
        AND !fn::connect_input_check({ id: "1", table: "compensation" }, $rows.input).valid
        AND fn::connect_input_check({ id: "1", job_title: "Technicien" }, $update.input).valid
        AND !fn::connect_input_check({ id: "1", pay_rate: "10" }, $update.input).valid
        AND $refused.error.code = "CONNECT_REMOTE_REJECTED" AND !string::contains(<string> $refused.error.details, "personne@exemple.test");
};

-- test: user_whoami : requête, compte (entreprise), libellés de repli, erreurs
-- en tant que: runner
{
    LET $call = |$status: int, $body: any| fn::connect_op_bamboohr_v0_user_whoami_response({ response: { status: $status, headers: {}, body: $body }, input: {}, config: {}, language: "fr" });
    LET $doc = |$id: any, $name: any, $legal: any| { domain: $id, displayName: $name, legalName: $legal, phone: "0100000000" };
    RETURN fn::connect_op_bamboohr_v0_user_whoami_request({ input: {}, config: {}, account: {}, language: "fr" })
            == { method: "GET", path: ["api", "v1", "company_information"], headers: { accept: "application/json" }, auth: "default" }
        AND ($call(200, $doc("exemple", "Exemple", "Exemple SAS"))).data == { output: { account_id: "exemple", account_label: "Exemple" } }
        AND ($call(200, $doc("exemple", NONE, "Exemple SAS"))).data.output.account_label = "Exemple SAS"
        AND ($call(200, $doc("exemple", NONE, NONE))).data.output.account_label = "exemple"
        AND ($call(200, $doc(NONE, "Exemple", NONE))).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(401, {})).error.code = "CONNECT_REMOTE_AUTH_FAILED";
};

-- test: erreurs : classe et détails lus dans le statut, corps jamais recopié
-- en tant que: runner
{
    LET $err = |$status: int, $headers: object| fn::connect_op_bamboohr_v0_error({ response: { status: $status, headers: $headers, body: { message: "personne@exemple.test" } }, language: "fr" }).error;
    RETURN ($err(429, { "retry-after": "2" })).code = "CONNECT_REMOTE_RATE_LIMITED" AND ($err(429, { "retry-after": "2" })).details == { status: 429, retry_after: "2" }
        AND ($err(429, { "retry-after": "une attente trop longue" })).details == { status: 429 }
        AND ($err(401, {})).code = "CONNECT_REMOTE_AUTH_FAILED"
        AND ($err(503, {})).code = "CONNECT_REMOTE_UNAVAILABLE"
        AND ($err(422, {})).code = "CONNECT_REMOTE_REJECTED" AND ($err(422, {})).details == { status: 422 };
};
