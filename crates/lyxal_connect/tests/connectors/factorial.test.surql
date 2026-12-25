-- lyxal-test: assertions
-- Connecteur factorial (lot C5, social et paie) : service déclaré, « qui suis-je » en fonction
-- propre ; API 2026-10-01 de Factorial, OAuth 2.0 avec PKCE ou clé d'API dans l'en-tête x-api-key,
-- listes paginées par le curseur after_id de meta.
-- connecteurs: factorial
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : en-tête, moyens, essai et « qui suis-je », opérations déclarées
-- en tant que: runner
{
    LET $pkg = fn::test_connector_factorial();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    RETURN $pkg.header.id = "factorial" AND $pkg.header.base_url = "https://{environment.api}/api/2026-10-01/resources"
        -- Production par défaut ; environnement de test : hôtes écrits dans le paquet
        AND $pkg.header.address_labels.environment == { source: "config", default: "production", hosts: { production: { api: "api.factorialhr.com", oauth: "id.factorialhr.com" }, sandbox: { api: "api.eu2.demo.factorial.dev", oauth: "id.eu2.demo.factorial.dev" } } }
        AND $pkg.header.hosts == { exact: ["api.eu2.demo.factorial.dev", "api.factorialhr.com", "id.eu2.demo.factorial.dev", "id.factorialhr.com"], suffixes: [] }
        AND $pkg.header.auth.kind == ["oauth2_code", "api_key_header"]
        AND $pkg.header.auth[0].pkce = "S256" AND $pkg.header.auth[0].authorize_params == { resource_owner_type: "company" }
        AND $pkg.header.auth[1].header = "x-api-key"
        AND $pkg.header.test.operation = "company_whoami" AND $pkg.header.whoami.operation = "company_whoami"
        AND array::len($pkg.operations) = 602
        AND $pkg.operations.id CONTAINSALL ["api_public_credential_list", "employee_employee_list", "employee_employee_get", "employee_employee_terminate", "contract_contract_version_list", "timeoff_leave_list", "timeoff_leave_approve", "attendance_shift_list", "ats_candidate_list", "expense_expense_list", "payroll_supplement_list"]
        AND array::len(array::filter($pkg.operations.id, |$id| string::contains($id, "webhook_subscription"))) = 0
        AND $pkg.operations.id CONTAINSNONE ["document_document_create", "project_management_project_change_assignment"]
        AND array::all($pkg.operations, |$o| $o.http.base_url IS NONE)
        AND ($op("employee_employee_list")).pagination == { style: "cursor_param", param: "after_id", next: "/meta/end_cursor", has_more: "/meta/has_next_page" }
        AND ($op("employee_employee_list")).scopes == ["employees"]
        AND ($op("employee_employee_terminate")).effect = "write" AND ($op("employee_employee_list")).effect = "read";
};

-- test: opérations déclarées : liste des salariés, page suivante par after_id tant que has_next_page, fin de contrat, erreurs
-- en tant que: runner
{
    LET $op = |$id: string| array::find(fn::test_connector_factorial().operations, |$o| $o.id = $id);
    LET $list = $op("employee_employee_list");
    LET $entries = { only_active: true, only_managers: false, team_ids: ["3", "4"] };
    LET $request = fn::connect_declared_request($list, { input: $entries, config: {}, account: {}, language: "fr" });
    LET $second = fn::connect_declared_request($list, { input: $entries, config: {}, account: {}, page: { after_id: "MTAw" }, language: "fr" });
    LET $more = fn::connect_declared_response($list, { response: { status: 200, headers: {}, body: { data: [{ id: 1 }], meta: { has_next_page: true, end_cursor: "MTAw", limit: 100 } } }, input: $entries, language: "fr" });
    LET $last = fn::connect_declared_response($list, { response: { status: 200, headers: {}, body: { data: [{ id: 2 }], meta: { has_next_page: false, end_cursor: "MTAx", limit: 100 } } }, input: $entries, page: { after_id: "MTAw" }, language: "fr" });
    LET $terminate = fn::connect_declared_request($op("employee_employee_terminate"), { input: { id: 7, terminated_on: "2026-12-31" }, config: {}, account: {}, language: "fr" });
    LET $invalid = fn::connect_declared_response($op("employee_employee_get"), { response: { status: 422, headers: {}, body: { errors: ["invalide"] } }, input: {}, language: "fr" });
    LET $limited = fn::connect_declared_response($op("employee_employee_get"), { response: { status: 429, headers: {}, body: {} }, input: {}, language: "fr" });
    RETURN $request.method = "GET" AND $request.path == ["employees", "employees"] AND $request.query.only_active = "true" AND $request.query.only_managers = "false"
        AND $second.query.after_id = "MTAw"
        AND fn::connect_input_check($entries, $list.input).valid
        AND !fn::connect_input_check({ inconnu: 1 }, $list.input).valid
        AND $more.ok AND $more.data.output == { employees: [{ id: 1 }] } AND $more.data.next == { after_id: "MTAw" }
        AND $last.ok AND $last.data.next IS NONE
        AND $terminate.method = "POST" AND $terminate.path == ["employees", "employees", "terminate"] AND $terminate.body.json.id = 7
        AND !$invalid.ok AND $invalid.error.code = "CONNECT_REMOTE_REJECTED"
        AND $limited.error.code = "CONNECT_REMOTE_RATE_LIMITED";
};

-- test: company_whoami : requête, compte, libellé de repli, réponses et erreurs sans contenu recopié
-- en tant que: runner
{
    LET $call = |$status: int, $headers: object, $body: any| fn::connect_op_factorial_v0_company_whoami_response({ response: { status: $status, headers: $headers, body: $body }, input: {}, config: {}, language: "fr" });
    LET $doc = |$id: any, $name: any| { data: [{ company_id: $id, name: $name }] };
    LET $whoami = array::find(fn::test_connector_factorial().operations, |$o| $o.id = "company_whoami");
    LET $asked = fn::connect_declared_request($whoami, { input: {}, config: {}, account: {}, language: "fr" });
    RETURN $whoami.effect = "read" AND $whoami.input == { fields: {}, unknown_keys: "reject" } AND $whoami.functions == { response: true }
        AND $asked.path == ["api_public", "credentials"]
        AND ($call(200, {}, $doc("1042", "Atelier"))).data == { output: { account_id: "1042", account_label: "Atelier" } }
        AND ($call(200, {}, $doc("1042", NONE))).data.output.account_label = "1042"
        AND ($call(200, {}, $doc("1042", string::repeat("x", 201)))).data.output.account_label = "1042"
        AND ($call(200, {}, $doc(NONE, "Atelier"))).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(200, {}, $doc(1042, "Atelier"))).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(200, {}, "")).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(401, {}, {})).error.code = "CONNECT_REMOTE_AUTH_FAILED" AND ($call(401, {}, {})).error.details == { status: 401 }
        AND ($call(403, {}, { message: "personne@exemple.test" })).error.details == { status: 403 }
        AND ($call(429, { "retry-after": "2" }, {})).error.details == { status: 429, retry_after: "2" }
        AND ($call(429, { "retry-after": "une attente trop longue" }, {})).error.details == { status: 429 }
        AND ($call(502, {}, "")).error.code = "CONNECT_REMOTE_UNAVAILABLE"
        AND ($call(200, {}, { data: [{ company_id: "1042", legal_name: "Atelier SAS" }] })).data.output.account_label = "Atelier SAS"
        AND ($call(200, {}, { data: [] })).error.code = "CONNECT_RESPONSE_INVALID";
};

-- test: erreurs : classe et détails lus dans le statut, corps jamais recopié
-- en tant que: runner
{
    LET $err = |$status: int| fn::connect_op_factorial_v0_error({ response: { status: $status, headers: {}, body: { message: "personne@exemple.test" } }, language: "fr" }).error;
    RETURN ($err(429)).code = "CONNECT_REMOTE_RATE_LIMITED" AND ($err(429)).details == { status: 429 }
        AND ($err(401)).code = "CONNECT_REMOTE_AUTH_FAILED"
        AND ($err(503)).code = "CONNECT_REMOTE_UNAVAILABLE"
        AND ($err(422)).code = "CONNECT_REMOTE_REJECTED" AND ($err(422)).details == { status: 422 };
};
