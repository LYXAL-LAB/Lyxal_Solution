-- lyxal-test: assertions
-- Connecteur inqom (lot C7, comptabilité) : service déclaré, « qui suis-je » en fonction propre ;
-- chemins /v1 (comptabilité d'un dossier) et /provisioning (cabinets et dossiers) de l'API
-- d'Inqom, OAuth 2.0 par code, portée apidata, pages des lignes d'écriture demandées par
-- l'appelant.
-- connecteurs: inqom
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : en-tête, moyen, portées, débit, essai et « qui suis-je », services et opérations déclarées
-- en tant que: runner
{
    LET $pkg = fn::test_connector_inqom();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    RETURN $pkg.header.id = "inqom" AND $pkg.header.base_url = "https://{environment.api}"
        -- Production par défaut ; environnement de test : hôtes écrits dans le paquet
        AND $pkg.header.address_labels.environment == { source: "config", default: "production", hosts: { production: { api: "api.inqom.com", auth: "auth.inqom.com" }, sandbox: { api: "api-staging.inqom.com", auth: "auth-staging.inqom.com" } } }
        AND $pkg.header.hosts == { exact: ["api-staging.inqom.com", "api.inqom.com", "auth-staging.inqom.com", "auth.inqom.com"], suffixes: [] }
        AND $pkg.header.categories == ["accounting"]
        AND $pkg.header.auth.kind == ["oauth2_code"]
        AND $pkg.header.auth[0].authorize_url = "https://{environment.auth}/identity/connect/authorize" AND $pkg.header.auth[0].token_url = "https://{environment.auth}/identity/connect/token"
        AND $pkg.header.auth[0].pkce = "none" AND $pkg.header.auth[0].client_auth = "client_secret_post" AND $pkg.header.auth[0].revoke_url IS NONE
        AND $pkg.header.auth[0].default_scopes == ["openid", "email", "offline_access", "apidata", "accountingdocumentsapi"]
        AND $pkg.header.rate_limit == { per_second: 2, burst: 5, level: "app" }
        AND $pkg.header.test.operation = "user_internal_access_list" AND $pkg.header.whoami.operation = "user_whoami"
        AND array::sort($pkg.header.services.id) == ["accounting", "assignments", "companies", "documents", "entries", "folders", "references"]
        AND array::len($pkg.operations) = 70
        AND $pkg.operations.id CONTAINSALL ["dossier_account_list", "dossier_account_create", "dossier_journal_list", "dossier_accounting_period_list", "dossier_balance_list", "dossier_entry_bulk_create", "dossier_entry_line_list", "dossier_entry_line_change_list", "dossier_lettering_create", "company_folder_list", "company_folder_create", "folder_permanent_file_general_get", "company_user_create", "reference_naf_code_list", "user_internal_access_list"]
        -- API interne de l'application (hors périmètre), envois multipart et fichier du gabarit : absents
        AND array::all($pkg.operations, |$o| $o.id = "user_whoami" OR $o.http.path[0] INSIDE ["v1", "provisioning"])
        AND !($pkg.operations.id CONTAINSANY ["dossier_accounting_document_create", "company_bulk_import", "company_bulk_import_template_file_get"])
        AND array::all($pkg.operations, |$o| $o.id = "user_whoami" OR ($o.scopes == ["apidata"] AND $o.http.base_url IS NONE))
        -- Une seule liste paginée par le transport : la recherche des dossiers d'un cabinet (page, size)
        AND array::filter($pkg.operations, |$o| $o.pagination IS NOT NONE).id == ["company_folder_search"]
        AND ($op("company_folder_search")).pagination == { style: "page_number", param: "page" }
        -- Effets que la méthode ne dit pas : GET qui écrivent, POST qui calcule
        AND ($op("folder_unarchive")).http.method = "GET" AND ($op("folder_unarchive")).effect = "write"
        AND ($op("folder_archived_delete")).http.method = "GET" AND ($op("folder_archived_delete")).effect = "write"
        AND ($op("dossier_virtual_opening_entry_get")).http.method = "POST" AND ($op("dossier_virtual_opening_entry_get")).effect = "read"
        AND array::len(array::filter($pkg.operations, |$o| $o.effect = "read")) = 30
        AND ($op("dossier_entry_line_list")).output == { pointer: "/EntryLines", key: "entry_lines" }
        AND ($op("dossier_entry_line_list")).labels.fr = "Lister une page des lignes d'écriture d'un dossier sur une période";
};

-- test: opérations déclarées : page des lignes d'écriture, création d'un compte, entrées refusées, erreurs
-- en tant que: runner
{
    LET $op = |$id: string| array::find(fn::test_connector_inqom().operations, |$o| $o.id = $id);
    LET $lines = $op("dossier_entry_line_list");
    LET $entries = { dossier_id: 4521, start_date: "2026-01-01", end_date: "2026-12-31", page_number: 2, account_number: "401" };
    LET $request = fn::connect_declared_request($lines, { input: $entries, config: {}, account: {}, language: "fr" });
    LET $page = fn::connect_declared_response($lines, { response: { status: 200, headers: {}, body: { CurrentPage: 2, EntryLines: [{ Id: 1, AccountNumber: "401000", DebitAmount: 120.5 }] } }, input: $entries, language: "fr" });
    LET $account = { dossier_id: 4521, account_number: "401EXEMPLE", name: "Fournisseur Exemple", auxiliarize: true };
    LET $create = fn::connect_declared_request($op("dossier_account_create"), { input: $account, config: {}, account: {}, language: "fr" });
    LET $unarchive = fn::connect_declared_request($op("folder_unarchive"), { input: { accounting_folder_id: 4521 }, config: {}, account: {}, language: "fr" });
    LET $opening = fn::connect_declared_request($op("dossier_virtual_opening_entry_get"), { input: { dossier_id: 4521, begin_date: "2026-01-01" }, config: {}, account: {}, language: "fr" });
    LET $refused = fn::connect_declared_response($lines, { response: { status: 400, headers: {}, body: { Message: "Invalid date range" } }, input: $entries, language: "fr" });
    LET $limited = fn::connect_declared_response($lines, { response: { status: 429, headers: {}, body: {} }, input: $entries, language: "fr" });
    LET $expired = fn::connect_declared_response($lines, { response: { status: 401, headers: {}, body: {} }, input: $entries, language: "fr" });
    RETURN $request.method = "GET" AND $request.path == ["v1", "dossiers", "4521", "entry-lines"]
        AND $request.query.startDate = "2026-01-01" AND $request.query.endDate = "2026-12-31" AND $request.query.pageNumber = "2" AND $request.query.accountNumber = "401"
        AND fn::connect_input_check($entries, $lines.input).valid
        -- Période et page exigées ; clé inconnue refusée
        AND !fn::connect_input_check({ dossier_id: 4521, start_date: "2026-01-01", end_date: "2026-12-31" }, $lines.input).valid
        AND !fn::connect_input_check({ dossier_id: 4521, page_number: 1 }, $lines.input).valid
        AND !fn::connect_input_check(object::extend($entries, { inconnu: 1 }), $lines.input).valid
        AND $page.ok AND $page.data.output == { entry_lines: [{ Id: 1, AccountNumber: "401000", DebitAmount: 120.5 }] } AND $page.data.next IS NONE
        AND fn::connect_input_check($account, ($op("dossier_account_create")).input).valid
        AND !fn::connect_input_check({ account_number: "401EXEMPLE" }, ($op("dossier_account_create")).input).valid
        AND $create.method = "POST" AND $create.path == ["v1", "dossiers", "4521", "accounts"]
        AND $create.body.json.AccountNumber = "401EXEMPLE" AND $create.body.json.Name = "Fournisseur Exemple" AND $create.body.json.Auxiliarize = true
        AND $unarchive.method = "GET" AND $unarchive.path == ["provisioning", "accounting-folders", "4521", "unarchive"]
        AND $opening.method = "POST" AND $opening.path == ["v1", "dossier", "4521", "anouveaux", "virtual"] AND $opening.query.beginDate = "2026-01-01"
        AND !$refused.ok AND $refused.error.code = "CONNECT_REMOTE_REJECTED"
        AND $limited.error.code = "CONNECT_REMOTE_RATE_LIMITED"
        AND $expired.error.code = "CONNECT_REMOTE_AUTH_FAILED";
};

-- test: user_whoami : requête, compte, libellé de repli, réponses et erreurs sans contenu recopié
-- en tant que: runner
{
    LET $call = |$status: int, $headers: object, $body: any| fn::connect_op_inqom_v0_user_whoami_response({ response: { status: $status, headers: $headers, body: $body }, input: {}, config: {}, language: "fr" });
    LET $doc = |$id: any, $name: any| { sub: $id, email: $name };
    LET $whoami = array::find(fn::test_connector_inqom().operations, |$o| $o.id = "user_whoami");
    LET $asked = fn::connect_declared_request($whoami, { input: {}, config: {}, account: {}, language: "fr" });
    RETURN $whoami.effect = "read" AND $whoami.input == { fields: {}, unknown_keys: "reject" } AND $whoami.functions == { response: true }
        AND $whoami.http.base_url = "https://{environment.auth}" AND $asked.path == ["identity", "connect", "userinfo"] AND $whoami.scopes == ["openid", "email"]
        AND ($call(200, {}, $doc("p-1", "Atelier"))).data == { output: { account_id: "p-1", account_label: "Atelier" } }
        AND ($call(200, {}, $doc("p-1", NONE))).data.output.account_label = "p-1"
        AND ($call(200, {}, $doc("p-1", string::repeat("x", 201)))).data.output.account_label = "p-1"
        AND ($call(200, {}, $doc(NONE, "Atelier"))).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(200, {}, $doc(string::repeat("c", 129), "Atelier"))).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(200, {}, "")).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(401, {}, {})).error.code = "CONNECT_REMOTE_AUTH_FAILED" AND ($call(401, {}, {})).error.details == { status: 401 }
        AND ($call(403, {}, { message: "personne@exemple.test" })).error.details == { status: 403 }
        AND ($call(429, { "retry-after": "2" }, {})).error.details == { status: 429, retry_after: "2" }
        AND ($call(429, { "retry-after": "une attente trop longue" }, {})).error.details == { status: 429 }
        AND ($call(502, {}, "")).error.code = "CONNECT_REMOTE_UNAVAILABLE";
};

-- test: erreurs : classe et détails lus dans le statut, corps jamais recopié
-- en tant que: runner
{
    LET $err = |$status: int| fn::connect_op_inqom_v0_error({ response: { status: $status, headers: {}, body: { message: "personne@exemple.test" } }, language: "fr" }).error;
    RETURN ($err(429)).code = "CONNECT_REMOTE_RATE_LIMITED" AND ($err(429)).details == { status: 429 }
        AND ($err(401)).code = "CONNECT_REMOTE_AUTH_FAILED"
        AND ($err(503)).code = "CONNECT_REMOTE_UNAVAILABLE"
        AND ($err(422)).code = "CONNECT_REMOTE_REJECTED" AND ($err(422)).details == { status: 422 };
};
