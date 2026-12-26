-- lyxal-test: assertions
-- Connecteur procore (lot C7, BTP) : service déclaré, « qui suis-je » en fonction propre ; API
-- REST de Procore dans le périmètre du cœur d'un chantier, OAuth 2.0 par code ou compte de service
-- en connexion d'application, entreprise de l'appel dans l'en-tête Procore-Company-Id, listes par
-- l'en-tête Link.
-- connecteurs: procore
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : en-tête, moyens, débit, essai et « qui suis-je », services et opérations déclarées
-- en tant que: runner
{
    LET $pkg = fn::test_connector_procore();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    RETURN $pkg.header.id = "procore" AND $pkg.header.base_url = "https://{environment.api}/rest"
        -- Production par défaut ; environnement de test : hôtes écrits dans le paquet
        AND $pkg.header.address_labels.environment == { source: "config", default: "production", hosts: { production: { api: "api.procore.com", login: "login.procore.com" }, sandbox: { api: "sandbox.procore.com", login: "login-sandbox.procore.com" } } }
        AND $pkg.header.hosts == { exact: ["api.procore.com", "login-sandbox.procore.com", "login.procore.com", "sandbox.procore.com"], suffixes: [] }
        AND $pkg.header.categories == ["construction"]
        AND $pkg.header.auth.kind == ["oauth2_code", "oauth2_client_credentials"]
        AND $pkg.header.auth[0].authorize_url = "https://{environment.login}/oauth/authorize" AND $pkg.header.auth[0].token_url = "https://{environment.login}/oauth/token"
        AND $pkg.header.auth[0].revoke_url = "https://{environment.login}/oauth/revoke" AND $pkg.header.auth[0].pkce = "none" AND $pkg.header.auth[0].client_auth = "client_secret_post"
        AND $pkg.header.auth[1].token_url = "https://{environment.login}/oauth/token" AND $pkg.header.auth[1].client_auth = "client_secret_post"
        AND $pkg.header.rate_limit == { per_second: 1, burst: 10, level: "app" }
        AND $pkg.header.test.operation = "user_whoami" AND $pkg.header.whoami.operation = "user_whoami"
        AND array::sort($pkg.header.services.id) == ["account", "budget", "company", "company_directory", "daily_logs", "documents", "drawings", "observations", "photos", "project_directory", "projects", "punch_list", "rfis", "tasks"]
        AND array::len($pkg.operations) = 575
        AND $pkg.operations.id CONTAINSALL ["me_get", "company_list", "project_list", "project_create", "company_user_list", "project_vendor_list", "folder_list", "file_get", "project_rfi_list", "project_rfi_create", "project_rfi_reply_create", "drawing_area_drawing_list", "observation_item_create", "punch_item_list", "punch_item_create", "project_manpower_log_create", "project_daily_log_weather_log_list", "image_list", "task_item_create", "budget_view_list", "project_budget_lock_create"]
        -- Hors du périmètre ou exclues : points OAuth, téléchargements par redirection, envois multipart
        AND !($pkg.operations.id CONTAINSANY ["oauth_token_create", "oauth_revoke_create", "project_rfi_id_pdf_get", "external_rfi_pdf_export_download", "external_rfi_attachments_download", "company_file_create", "project_drawing_upload_create"])
        AND array::all($pkg.operations, |$o| $o.http.base_url IS NONE AND $o.scopes IS NONE)
        -- Entreprise de l'appel : en-tête exigé partout, sauf la personne connectée et la liste des entreprises
        AND array::sort(array::filter($pkg.operations, |$o| $o.http.headers["procore-company-id"] IS NONE).id) == ["company_list", "me_get", "user_whoami"]
        AND array::all(array::filter($pkg.operations, |$o| $o.http.headers["procore-company-id"] IS NOT NONE), |$o| $o.http.headers["procore-company-id"] = "input.procore_company_id" AND $o.input.fields.procore_company_id.required = true)
        AND array::len(array::filter($pkg.operations, |$o| $o.pagination.style = "link_header")) = 154
        AND ($op("project_rfi_list")).pagination == { style: "link_header" }
        AND ($op("project_rfi_list")).effect = "read" AND ($op("project_rfi_create")).effect = "write" AND ($op("punch_item_delete")).effect = "write"
        AND ($op("me_get")).labels.fr = "Lire l'utilisateur connecté" AND ($op("punch_item_list")).labels.fr = "Lister les réserves";
};

-- test: opérations déclarées : liste des RFI par l'en-tête Link, création, en-tête de l'entreprise, entrées refusées, erreurs
-- en tant que: runner
{
    LET $op = |$id: string| array::find(fn::test_connector_procore().operations, |$o| $o.id = $id);
    LET $list = $op("project_rfi_list");
    LET $entries = { procore_company_id: 4201, project_id: 77, per_page: 2, filters_created_at: "2026-01-01...2026-01-31" };
    LET $request = fn::connect_declared_request($list, { input: $entries, config: {}, account: {}, language: "fr" });
    LET $more = fn::connect_declared_response($list, { response: { status: 200, headers: { link: "<https://api.procore.com/rest/v1.0/projects/77/rfis?page=2&per_page=2>; rel=\"next\", <https://api.procore.com/rest/v1.0/projects/77/rfis?page=3&per_page=2>; rel=\"last\"" }, body: [{ id: 1, subject: "Réservation en dalle" }, { id: 2, subject: "Cote du seuil" }] }, input: $entries, language: "fr" });
    LET $last = fn::connect_declared_response($list, { response: { status: 200, headers: {}, body: [{ id: 3 }] }, input: $entries, page: $more.data.next, language: "fr" });
    LET $rfi = { procore_company_id: 4201, project_id: 77, rfi: { subject: "Réservation en dalle", question: { body: "Diamètre du fourreau ?" }, rfi_manager_id: 12, assignee_ids: [34] } };
    LET $create = fn::connect_declared_request($op("project_rfi_create"), { input: $rfi, config: {}, account: {}, language: "fr" });
    LET $delete = fn::connect_declared_request($op("punch_item_delete"), { input: { procore_company_id: 4201, id: 9, project_id: 77 }, config: {}, account: {}, language: "fr" });
    LET $me = fn::connect_declared_request($op("me_get"), { input: {}, config: {}, account: {}, language: "fr" });
    LET $refused = fn::connect_declared_response($list, { response: { status: 403, headers: {}, body: { errors: "Forbidden" } }, input: $entries, language: "fr" });
    LET $limited = fn::connect_declared_response($list, { response: { status: 429, headers: { "retry-after": "30" }, body: {} }, input: $entries, language: "fr" });
    LET $expired = fn::connect_declared_response($list, { response: { status: 401, headers: {}, body: {} }, input: $entries, language: "fr" });
    RETURN $request.method = "GET" AND $request.path == ["v1.0", "projects", "77", "rfis"]
        AND $request.query.per_page = "2" AND $request.query["filters[created_at]"] = "2026-01-01...2026-01-31"
        AND $request.headers["procore-company-id"] = "4201"
        AND fn::connect_input_check($entries, $list.input).valid
        -- Entreprise de l'appel et projet exigés ; clé inconnue refusée
        AND !fn::connect_input_check({ project_id: 77 }, $list.input).valid
        AND !fn::connect_input_check({ procore_company_id: 4201 }, $list.input).valid
        AND !fn::connect_input_check({ procore_company_id: 4201, project_id: 77, inconnu: 1 }, $list.input).valid
        AND $more.ok AND array::len($more.data.output) = 2 AND $more.data.next == { url: "https://api.procore.com/rest/v1.0/projects/77/rfis?page=2&per_page=2" }
        AND $last.ok AND $last.data.next IS NONE
        AND fn::connect_input_check($rfi, ($op("project_rfi_create")).input).valid
        AND !fn::connect_input_check({ procore_company_id: 4201, project_id: 77, rfi: { question: { body: "Sans objet" } } }, ($op("project_rfi_create")).input).valid
        AND $create.method = "POST" AND $create.path == ["v1.0", "projects", "77", "rfis"] AND $create.headers["procore-company-id"] = "4201"
        AND $create.body.json.rfi.subject = "Réservation en dalle" AND $create.body.json.rfi.assignee_ids == [34]
        AND $delete.method = "DELETE" AND $delete.path == ["v1.1", "punch_items", "9"] AND $delete.query.project_id = "77"
        AND $me.method = "GET" AND $me.path == ["v1.0", "me"] AND $me.headers["procore-company-id"] IS NONE
        AND !$refused.ok AND $refused.error.code = "CONNECT_REMOTE_REJECTED"
        AND $limited.error.code = "CONNECT_REMOTE_RATE_LIMITED"
        AND $expired.error.code = "CONNECT_REMOTE_AUTH_FAILED";
};

-- test: user_whoami : requête, compte, libellé de repli, réponses et erreurs sans contenu recopié
-- en tant que: runner
{
    LET $call = |$status: int, $headers: object, $body: any| fn::connect_op_procore_v0_user_whoami_response({ response: { status: $status, headers: $headers, body: $body }, input: {}, config: {}, language: "fr" });
    LET $doc = |$id: any, $name: any| { id: $id, name: $name };
    LET $whoami = array::find(fn::test_connector_procore().operations, |$o| $o.id = "user_whoami");
    LET $asked = fn::connect_declared_request($whoami, { input: {}, config: {}, account: {}, language: "fr" });
    RETURN $whoami.effect = "read" AND $whoami.input == { fields: {}, unknown_keys: "reject" } AND $whoami.functions == { response: true }
        AND $asked.path == ["v1.0", "me"] AND $asked.headers["procore-company-id"] IS NONE
        AND ($call(200, {}, $doc(160586, "Atelier"))).data == { output: { account_id: "160586", account_label: "Atelier" } }
        AND ($call(200, {}, $doc(160586, NONE))).data.output.account_label = "160586"
        AND ($call(200, {}, $doc(160586, string::repeat("x", 201)))).data.output.account_label = "160586"
        AND ($call(200, {}, $doc(NONE, "Atelier"))).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(200, {}, $doc("160586", "Atelier"))).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(200, {}, "")).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(401, {}, {})).error.code = "CONNECT_REMOTE_AUTH_FAILED" AND ($call(401, {}, {})).error.details == { status: 401 }
        AND ($call(403, {}, { message: "personne@exemple.test" })).error.details == { status: 403 }
        AND ($call(429, { "retry-after": "2" }, {})).error.details == { status: 429, retry_after: "2" }
        AND ($call(429, { "retry-after": "une attente trop longue" }, {})).error.details == { status: 429 }
        AND ($call(502, {}, "")).error.code = "CONNECT_REMOTE_UNAVAILABLE"
        AND ($call(200, {}, { id: 7, login: "camille@exemple.test" })).data.output.account_label = "camille@exemple.test";
};

-- test: erreurs : classe et détails lus dans le statut, corps jamais recopié
-- en tant que: runner
{
    LET $err = |$status: int| fn::connect_op_procore_v0_error({ response: { status: $status, headers: {}, body: { message: "personne@exemple.test" } }, language: "fr" }).error;
    RETURN ($err(429)).code = "CONNECT_REMOTE_RATE_LIMITED" AND ($err(429)).details == { status: 429 }
        AND ($err(401)).code = "CONNECT_REMOTE_AUTH_FAILED"
        AND ($err(503)).code = "CONNECT_REMOTE_UNAVAILABLE"
        AND ($err(422)).code = "CONNECT_REMOTE_REJECTED" AND ($err(422)).details == { status: 422 };
};
