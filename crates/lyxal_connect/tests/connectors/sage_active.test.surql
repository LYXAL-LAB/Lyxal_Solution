-- lyxal-test: assertions
-- Connecteur sage_active (lot P4, comptabilité et facturation) : opérations GraphQL déclarées,
-- « qui suis-je », interrogation des fiches et envoi d'un document en fonctions propres.
-- connecteurs: sage_active
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : en-tête, région, clé d'abonnement jointe au jeton, déclencheur, entreprise de l'appel
-- en tant que: runner
{
    LET $pkg = fn::test_connector_sage_active();
    LET $ids = $pkg.operations.id;
    LET $free = array::filter($pkg.operations, |$o| $o.input.fields.organization_id IS NONE);
    LET $mail = array::find($pkg.operations, |$o| $o.id = "sales_document_email");
    RETURN $pkg.header.id = "sage_active" AND $pkg.header.base_url = "https://{region.api}"
        AND $pkg.header.address_labels.region.default = "fr" AND object::keys($pkg.header.address_labels.region.hosts) == ["de", "es", "fr"]
        AND $pkg.header.auth.kind == ["oauth2_code"] AND $pkg.header.auth[0].pkce = "none"
        AND $pkg.header.auth[0].default_scopes == ["RDSA", "WDSA", "offline_access"]
        AND $pkg.header.auth[0].parts == ["subscription_key"] AND $pkg.header.auth[0].headers[0].name = "x-api-key"
        AND $pkg.header.triggers.id == ["records_polled"] AND $pkg.header.triggers[0].operation = "record_changes"
        AND array::len($ids) = 202 AND array::len(array::distinct($ids)) = 202
        AND array::sort($free.id) == ["country_list", "currency_get", "currency_list", "document_type_list", "localized_enum_get", "localized_error_get", "organization_get", "organization_list", "unit_of_measurement_get", "unit_of_measurement_list", "user_profile_get", "user_whoami", "zip_code_list"]
        AND $mail.effect = "write" AND $mail.functions == { request: true };
};

-- test: customer_list : première page, suite par endCursor, refus dans un 200 rendu en erreur sans son texte
-- en tant que: runner
{
    LET $op = array::find(fn::test_connector_sage_active().operations, |$o| $o.id = "customer_list");
    LET $ask = { organization_id: "11111111-2222-4333-8444-555555555555", first: 2 };
    LET $checked = fn::connect_input_check($ask, $op.input);
    LET $sent = fn::connect_declared_request($op, { input: $checked.value, config: {}, account: {}, language: "fr" });
    LET $next_sent = fn::connect_declared_request($op, { input: $checked.value, config: {}, account: {}, page: { after: "Mg==" }, language: "fr" });
    LET $rows = [{ node: { id: "a" } }, { node: { id: "b" } }];
    LET $read = |$body: object| fn::connect_declared_response($op, { response: { status: 200, headers: {}, body: $body }, input: $checked.value, config: {}, account: {}, language: "fr" });
    LET $page = $read({ data: { customers: { edges: $rows, pageInfo: { hasNextPage: true, endCursor: "Mg==" } } } });
    LET $last = $read({ data: { customers: { edges: $rows, pageInfo: { hasNextPage: false, endCursor: "NA==" } } } });
    LET $refused = $read({ errors: [{ message: "texte du service" }], data: NONE });
    RETURN $checked.valid AND !fn::connect_input_check({ first: 2 }, $op.input).valid
        AND !fn::connect_input_check(object::extend($ask, { first: 501 }), $op.input).valid
        AND $sent.method = "POST" AND $sent.path == ["graphql"] AND $sent.headers["x-organizationid"] = $ask.organization_id
        AND $sent.body.json.variables == { first: 2 } AND string::contains($sent.body.json.query, "customers(first: $first, after: $after)")
        AND $next_sent.body.json.variables == { first: 2, after: "Mg==" }
        AND $page.data.next == { after: "Mg==" } AND $last.data.next IS NONE
        AND $refused.error.code = "CONNECT_REMOTE_REJECTED" AND !string::contains(<string> $refused, "texte du service");
};

-- test: écritures : entrées typées, champs de Sage dans le corps, champ inconnu refusé
-- en tant que: runner
{
    LET $op = |$id: string| array::find(fn::test_connector_sage_active().operations, |$o| $o.id = $id);
    LET $org = "11111111-2222-4333-8444-555555555555";
    LET $entry = { organization_id: $org, date: "2026-01-31", journal_type_id: $org, accounting_entry_lines: [{ subAccountId: $org, debitAmount: 120, creditAmount: 0 }, { subAccountId: $org, debitAmount: 0, creditAmount: 120 }] };
    LET $create = $op("accounting_entry_create");
    LET $checked = fn::connect_input_check($entry, $create.input);
    LET $sent = fn::connect_declared_request($create, { input: $checked.value, config: {}, account: {}, language: "fr" });
    LET $with = |$x: object| fn::connect_input_check(object::extend($entry, $x), $create.input).valid;
    LET $close = fn::connect_declared_request($op("sales_invoice_close"), { input: { organization_id: $org, sales_invoice_id: $org }, config: {}, account: {}, language: "fr" });
    RETURN $checked.valid AND $sent.body.json.variables.input == { date: "2026-01-31", journalTypeId: $org, accountingEntryLines: $entry.accounting_entry_lines }
        AND !$with({ accounting_entry_lines: [{ subAccountId: $org, debitAmount: 120, creditAmount: 0, inconnu: 1 }] })
        AND !$with({ accounting_entry_lines: [{ subAccountId: "411000", debitAmount: 120, creditAmount: 0 }] })
        AND !$with({ inconnu: 1 }) AND !$with({ date: "31/01/2026" })
        AND $create.effect = "write" AND string::starts_with($sent.body.json.query, "mutation ")
        AND $close.body.json.variables == { input: { salesInvoiceId: $org } };
};

-- test: user_whoami : identifiant et nom de la personne, jamais son adresse ; refus
-- en tant que: runner
{
    LET $read = |$status: int, $body: any| fn::connect_op_sage_active_v0_user_whoami_response({ response: { status: $status, headers: { "retry-after": "3" }, body: $body }, language: "fr" });
    LET $ok = $read(200, { data: { userProfile: { id: "u1", fullName: "Exemple", authenticationEmail: "client@exemple.test" } } });
    LET $refused = $read(200, { errors: [{ message: "texte du service", extensions: { code: "AUTH_NOT_AUTHORIZED" } }] });
    RETURN $ok.data.output == { account_id: "u1", account_label: "Exemple" }
        AND ($read(200, { data: { userProfile: { id: "u1" } } })).data.output.account_label = "u1"
        AND ($read(200, { data: { userProfile: {} } })).error.code = "CONNECT_RESPONSE_INVALID"
        AND $refused.error.code = "CONNECT_REMOTE_REJECTED" AND $refused.error.details == { status: 200, provider_code: "AUTH_NOT_AUTHORIZED" }
        AND ($read(401, { statusCode: 401, message: "Invalid JWT." })).error.code = "CONNECT_REMOTE_AUTH_FAILED"
        AND ($read(429, "")).error.details == { status: 429, retry_after: "3" }
        AND ($read(503, "")).error.code = "CONNECT_REMOTE_UNAVAILABLE"
        AND fn::connect_op_sage_active_v0_error({ response: { status: 400, headers: {}, body: NONE }, language: "fr" }).error.details == { status: 400 }
        AND fn::connect_op_sage_active_v0_refused({ response: { status: 200, body: { errors: [] } } }) = false
        AND fn::connect_op_sage_active_v0_refused({ response: { status: 200, body: { errors: [{}] } } });
};

-- test: record_changes : premier passage, reprise depuis le curseur, pages, réponses invalides
-- en tant que: runner
{
    LET $ask = |$x: object, $page: object| fn::connect_op_sage_active_v0_record_changes_request({ input: object::extend({ organization_id: "o1", resource: "salesInvoices" }, $x), page: $page });
    LET $first = $ask({}, {});
    LET $again = $ask({ cursor: "2026-12-01T08:00:00Z" }, {});
    LET $second = $ask({ cursor: "2026-12-01T08:00:00Z" }, { after: "MTAw" });
    LET $row = |$id: string, $at: string| { node: { id: $id, creationDate: "2026-11-30T09:00:00Z", modificationDate: $at, socialName: "personne" } };
    LET $read = |$x: object, $page: object, $edges: any, $more: bool| fn::connect_op_sage_active_v0_record_changes_response({ response: { status: 200, headers: {}, body: { data: { salesInvoices: { edges: $edges, pageInfo: { hasNextPage: $more, endCursor: "MTAw" } } } } }, input: object::extend({ organization_id: "o1", resource: "salesInvoices" }, $x), page: $page, language: "fr" });
    LET $since = { cursor: "2026-12-01T08:00:00Z" };
    LET $rows = [$row("a", "2026-12-01T09:00:00Z"), $row("b", "2026-12-01T10:00:00.5Z")];
    LET $start = $read({}, {}, [$row("a", "2026-12-01T09:00:00Z")], true);
    LET $page = $read($since, {}, $rows, true);
    LET $last = $read($since, { after: "MTAw", top: "2026-12-01T11:00:00Z" }, $rows, false);
    RETURN string::contains($first.body.json.query, "order: { modificationDate: DESC }, first: 1") AND $first.body.json.variables == {}
        AND $first.headers["x-organizationid"] = "o1" AND $first.path == ["graphql"]
        AND $again.body.json.variables == { since: "2026-12-01T08:00:00Z" } AND $second.body.json.variables == { since: "2026-12-01T08:00:00Z", after: "MTAw" }
        AND $start.data.next IS NONE AND $start.data.output.cursor = "2026-12-01T09:00:00Z"
        AND $page.data.next == { after: "MTAw", top: "2026-12-01T10:00:00Z" } AND $page.data.output.cursor IS NONE
        AND $page.data.output.items.key == ["a|2026-12-01T09:00:00Z", "b|2026-12-01T10:00:00.5Z"] AND $page.data.output.items[0].type = "salesInvoices"
        AND !string::contains(<string> $page, "personne")
        AND $last.data.output.cursor = "2026-12-01T11:00:00Z"
        AND ($read($since, {}, [], false)).data.output == { items: [], cursor: "2026-12-01T08:00:00Z" }
        AND ($read($since, {}, [{ node: { id: "a" } }], false)).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($read($since, {}, NONE, false)).error.code = "CONNECT_RESPONSE_INVALID";
};

-- test: sales_document_email : requête complète, entrées absentes non envoyées
-- en tant que: runner
{
    LET $sent = fn::connect_op_sage_active_v0_sales_document_email_request({ input: { organization_id: "o1", type: "SALES_INVOICE", id: "i1", email_from: "client@exemple.test", email_to: "client@exemple.test", send_email_copy: false } });
    RETURN $sent.method = "POST" AND $sent.headers["x-organizationid"] = "o1" AND string::starts_with($sent.body.json.query, "query LyxalSalesDocumentEmail")
        AND $sent.body.json.variables.input == { type: "SALES_INVOICE", id: "i1", emailFrom: "client@exemple.test", emailTo: "client@exemple.test", sendEmailCopy: false };
};

-- test: record_changes : une date impossible (mois 13) ou entourée d'espaces est une réponse refusée, jamais une erreur de la base
-- en tant que: runner
{
    LET $read = |$date: string| fn::connect_op_sage_active_v0_record_changes_response({
        response: { status: 200, headers: {}, body: { data: { salesInvoices: { edges: [{ node: { id: "99999999-8888-4777-8666-555555555555", creationDate: "2026-12-01T09:00:00.000Z", modificationDate: $date } }], pageInfo: { hasNextPage: false, endCursor: "MA==" } } } } },
        input: { organization_id: "11111111-2222-4333-8444-555555555555", resource: "salesInvoices", cursor: "2026-12-01T08:00:00Z" }, page: {}, language: "fr"
    });
    RETURN ($read("2026-12-01T10:15:30.123Z")).ok
        AND ($read("2026-13-01T10:15:30.123Z")).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($read(" 2026-12-01T10:15:30.123Z")).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($read("2026-12-01T10:15:30.123Z ")).error.code = "CONNECT_RESPONSE_INVALID";
};
