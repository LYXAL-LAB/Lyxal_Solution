-- lyxal-test: assertions
-- Connecteur xero (lot P4, comptabilité et facturation) : services déclarés, « qui suis-je » en
-- fonction propre ; OAuth 2.0 par code et portées fines, organisation désignée à chaque appel,
-- pages comptées par leur nombre total, alertes signées en lots.
-- connecteurs: xero
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : en-tête, moyen, portées, déclencheur, organisation exigée, secret retiré
-- en tant que: runner
{
    LET $pkg = fn::test_connector_xero();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    LET $tenant = array::filter($pkg.operations, |$o| $o.input.fields.xero_tenant_id.required = true AND $o.http.headers["xero-tenant-id"] = "input.xero_tenant_id");
    LET $scopes = array::distinct(array::flatten(array::map($pkg.operations, |$o| $o.scopes ?? [])));
    RETURN $pkg.header.id = "xero" AND $pkg.header.base_url = "https://api.xero.com"
        AND $pkg.header.auth.kind == ["oauth2_code"] AND $pkg.header.auth[0].default_scopes == ["offline_access", "accounting.settings.read"]
        AND $pkg.header.triggers[0].signature == { header: "x-xero-signature", encoding: "base64" } AND $pkg.header.triggers[0].items = "/events"
        AND array::len($pkg.operations) = 256 AND array::len($tenant) = 253
        AND "accounting.transactions" NOT IN $scopes AND "accounting.reports.read" NOT IN $scopes
        AND ($op("invoice_list")).scopes_any == [["accounting.invoices.read"], ["accounting.invoices"]]
        AND ($op("payment_create")).scopes == ["accounting.payments"] AND ($op("bank_transfer_create")).scopes == ["accounting.banktransactions"]
        AND ($op("report_balance_sheet_get")).scopes == ["accounting.reports.balancesheet.read"]
        AND "APIKey" INSIDE ($op("organisation_list")).output.redact;
};

-- test: invoice_list : page et taille par défaut, suite tant que le total n'est pas atteint
-- en tant que: runner
{
    LET $op = array::find(fn::test_connector_xero().operations, |$o| $o.id = "invoice_list");
    LET $checked = fn::connect_input_check({ xero_tenant_id: "organisation-1", page_size: 2 }, $op.input);
    LET $sent = fn::connect_declared_request($op, { input: $checked.value, config: {}, account: {}, language: "fr" });
    LET $read = |$page: any, $total: int| fn::connect_declared_response($op, { response: { status: 200, headers: {}, body: { Status: "OK", pagination: { page: 1, pageSize: 2, itemCount: $total }, Invoices: [{ InvoiceNumber: "F-1" }, { InvoiceNumber: "F-2" }] } }, input: $checked.value, page: $page, language: "fr" });
    RETURN $checked.valid AND !(fn::connect_input_check({}, $op.input)).valid
        AND !(fn::connect_input_check({ xero_tenant_id: "organisation-1", page_size: 1001 }, $op.input)).valid
        AND $sent.path == ["api.xro", "2.0", "Invoices"] AND <int> $sent.query.page = 1 AND <int> $sent.query.pageSize = 2
        AND $sent.headers["xero-tenant-id"] = "organisation-1"
        AND array::len(($read(NONE, 5)).data.output.invoices) = 2 AND <int> ($read(NONE, 5)).data.next.page = 2
        AND ($read(NONE, 2)).data.next IS NONE AND ($read({ page: 2 }, 4)).data.next IS NONE;
};

-- test: invoice_create : corps, un élément refusé refuse la demande, refus traduit sans texte
-- en tant que: runner
{
    LET $op = array::find(fn::test_connector_xero().operations, |$o| $o.id = "invoice_create");
    LET $given = { xero_tenant_id: "organisation-1", invoices: [{ Type: "ACCREC", Reference: "Chantier", LineItems: [{ Description: "Pose", Quantity: 2, UnitAmount: 20.5, AccountCode: "200" }] }] };
    LET $checked = fn::connect_input_check($given, $op.input);
    LET $sent = fn::connect_declared_request($op, { input: $checked.value, config: {}, account: {}, language: "fr" });
    LET $refused = fn::connect_declared_response($op, { response: { status: 400, headers: {}, body: { ErrorNumber: 10, Type: "ValidationException", Message: "personne@exemple.test" } }, input: $checked.value, language: "fr" });
    RETURN $checked.valid AND $sent.method = "PUT" AND $sent.body.json == { Invoices: $given.invoices } AND <string> $sent.query.summarizeErrors = "true"
        AND $refused.error.code = "CONNECT_REMOTE_REJECTED" AND $refused.error.details.provider_code = "ValidationException"
        AND !string::contains(<string> $refused, "personne");
};

-- test: file_upload : envoi en plusieurs parties, contenu contrôlé
-- en tant que: runner
{
    LET $op = array::find(fn::test_connector_xero().operations, |$o| $o.id = "folder_file_upload");
    LET $given = { xero_tenant_id: "organisation-1", folder_id: "4ff1e5cc-9835-40d5-bb18-09fdb118db9c", filename: "devis.txt", content_type: "text/plain", content_base64: "Qm9uam91cg==" };
    LET $checked = fn::connect_input_check($given, $op.input);
    LET $sent = fn::connect_declared_request($op, { input: $checked.value, config: {}, account: {}, language: "fr" });
    RETURN $checked.valid AND $sent.path == ["files.xro", "1.0", "Files", "4ff1e5cc-9835-40d5-bb18-09fdb118db9c"]
        AND $sent.body.encoder = "multipart_form_data" AND $sent.body.value.file.field = "body" AND $sent.body.value.fields.mimeType = "text/plain"
        AND !(fn::connect_input_check(object::extend($given, { content_base64: "pas du base64 !" }), $op.input)).valid;
};

-- test: connection_whoami : première organisation reliée, sans nom, aucune organisation, erreurs
-- en tant que: runner
{
    LET $call = |$status: int, $body: any| fn::connect_op_xero_v0_connection_whoami_response({ response: { status: $status, headers: { "retry-after": "2" }, body: $body }, input: {}, language: "fr" });
    LET $new = { tenantId: "t-2", tenantName: "Atelier", createdDateUtc: "2026-11-02T10:00:00.0000000" };
    LET $old = { tenantId: "t-1", tenantName: "Boutique", createdDateUtc: "2026-10-15T09:00:00.0000000" };
    RETURN ($call(200, [$new, $old])).data == { output: { account_id: "t-1", account_label: "Boutique" } }
        AND ($call(200, [object::extend($new, { tenantName: "" })])).data.output.account_label = "t-2"
        AND ($call(200, [])).error.code = "CONNECT_RESPONSE_INVALID" AND ($call(200, "")).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(200, [{ tenantName: "Sans identifiant" }])).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(401, {})).error.code = "CONNECT_REMOTE_AUTH_FAILED" AND ($call(403, {})).error.details == { status: 403 }
        AND ($call(429, {})).error.details == { status: 429, retry_after: "2" } AND ($call(503, "")).error.code = "CONNECT_REMOTE_UNAVAILABLE";
};

-- test: erreurs communes : statut lu, corps jamais recopié
-- en tant que: runner
{
    LET $read = |$status: int| fn::connect_op_xero_v0_error({ response: { status: $status, headers: { "retry-after": "2" }, body: { Message: "texte du service" } }, language: "fr" });
    RETURN ($read(401)).error.code = "CONNECT_REMOTE_AUTH_FAILED" AND ($read(404)).error.details == { status: 404 }
        AND ($read(429)).error.details == { status: 429, retry_after: "2" } AND ($read(500)).error.code = "CONNECT_REMOTE_UNAVAILABLE"
        AND !string::contains(<string> $read(404), "texte du service");
};
