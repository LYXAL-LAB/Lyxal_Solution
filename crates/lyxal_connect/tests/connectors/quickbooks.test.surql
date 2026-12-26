-- lyxal-test: assertions
-- Connecteur QuickBooks (lot C8 c) : fonctions propres jouées sous l'identité sans droits des
-- fonctions de connecteurs (« qui suis-je », erreurs) ; fiches
-- créées, modifiées et supprimées, listes par le langage de requête, liens de paiement et
-- identifiants fiscaux déclarés retirés, webhook signé.
-- connecteurs: quickbooks
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : en-tête, moyens, essai, services, opérations, exclusions, secrets retirés
-- en tant que: runner
{
    LET $pkg = fn::test_connector_quickbooks();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    RETURN $pkg.header.id = "quickbooks" AND $pkg.header.version = "0.1.0"
        AND array::len($pkg.operations) = 51 AND array::len($pkg.header.services) = 8
        AND array::len(array::filter($pkg.operations, |$o| $o.effect = "read")) = 18
        AND $pkg.header.test.operation = "company_info_get" AND $pkg.header.whoami.operation = "user_whoami"
        AND ($op("user_whoami")).functions == { response: true }
        AND $pkg.header.auth.kind == ["oauth2_code"] AND $pkg.header.auth[0].default_scopes == ["com.intuit.quickbooks.accounting", "openid", "email"]
        AND $pkg.header.base_url = "https://{environment.api}/v3/company/{realm_id}"
        -- Production par défaut ; environnement de test : hôtes écrits dans le paquet
        AND $pkg.header.address_labels.environment == { source: "config", default: "production", hosts: { production: { api: "quickbooks.api.intuit.com", userinfo: "accounts.platform.intuit.com" }, sandbox: { api: "sandbox-quickbooks.api.intuit.com", userinfo: "sandbox-accounts.platform.intuit.com" } } } AND $pkg.header.address_labels.realm_id.source = "config"
        AND $pkg.header.triggers[0].signature == { header: "intuit-signature", encoding: "base64" } AND $pkg.header.triggers[0].secret = "supplied"
        -- Lien de paiement, identifiants fiscaux, comptes bancaires, cartes, adresses temporaires
        AND array::all($pkg.operations, |$o| $o.id = "user_whoami" OR $o.output.redact CONTAINSALL ["InvoiceLink", "SSN", "TaxIdentifier", "BusinessNumber", "GSTIN", "EmployerId", "BankAccountNumber", "BankBranchIdentifier", "BankNum", "/**/CheckPayment/AcctNum", "/**/CheckDetail/AcctNum", "CreditChargeInfo", "TempDownloadUri"])
        AND $pkg.operations.id CONTAINSNONE ["invoice_send", "attachment_list"];
};

-- test: opérations déclarées : création, modification partielle, suppression, entrées et refus
-- en tant que: runner
{
    LET $op = |$id: string| array::find(fn::test_connector_quickbooks().operations, |$o| $o.id = $id);
    LET $ask = |$o: object, $input: object| fn::connect_declared_request($o, { input: $input, config: { realm_id: "9130355377388000" }, account: {}, language: "fr" });
    LET $create = $op("invoice_create");
    LET $new = { customer_ref: { value: "1" }, line: [{ Amount: 250.5, DetailType: "SalesItemLineDetail" }], bill_email: { Address: "personne@exemple.test" } };
    LET $sent = $ask($create, $new);
    LET $changed = $ask($op("customer_update"), { customer_id: "42", sync_token: "2", notes: "Rappeler" });
    LET $voided = $ask($op("invoice_void"), { invoice_id: "42", sync_token: "2" });
    LET $got = fn::connect_declared_response($create, { response: { status: 200, headers: {}, body: { Invoice: { Id: "42" }, time: "x" } }, input: {}, language: "fr" });
    LET $fault = { Fault: { Error: [{ Message: "personne@exemple.test", code: "2500" }], type: "ValidationFault" } };
    LET $refused = fn::connect_declared_response($create, { response: { status: 400, headers: {}, body: $fault }, input: {}, language: "fr" });
    LET $strange = fn::connect_declared_response($create, { response: { status: 200, headers: {}, body: $fault }, input: {}, language: "fr" });
    RETURN fn::connect_input_check($new, $create.input).valid
        AND $sent.path == ["invoice"] AND $sent.body.json == { CustomerRef: $new.customer_ref, Line: $new.line, BillEmail: $new.bill_email }
        AND $changed.path == ["customer"] AND $changed.body.json == { Id: "42", SyncToken: "2", sparse: true, Notes: "Rappeler" }
        AND $voided.query == { operation: "void" } AND $voided.body.json == { Id: "42", SyncToken: "2", sparse: true }
        AND !fn::connect_input_check({ customer_ref: { value: "1" } }, $create.input).valid
        AND !fn::connect_input_check(object::extend($new, { customer_ref: { inconnu: "1" } }), $create.input).valid
        AND !fn::connect_input_check({ customer_id: "42" }, ($op("customer_update")).input).valid
        AND !fn::connect_input_check({ invoice_id: "../1" }, ($op("invoice_get")).input).valid
        AND $got.data.output == { Id: "42" }
        AND $refused.error.details == { status: 400, provider_code: "2500" }
        -- Refus rendu dans une réponse 200 : jamais un succès
        AND !$strange.ok;
};

-- test: record_list : texte de la requête, page suivante, liste vide, entrées refusées, erreurs
-- en tant que: runner
{
    LET $schema = (array::find(fn::test_connector_quickbooks().operations, |$o| $o.id = "record_list")).input;
    LET $ask = |$input: object, $page: any| (fn::connect_op_quickbooks_v0_record_list_request({ input: $input, config: {}, account: {}, page: $page, language: "fr" })).query.query;
    LET $read = |$status: int, $body: any| fn::connect_op_quickbooks_v0_record_list_response({ response: { status: $status, headers: {}, body: $body }, input: { entity: "Invoice", limit: 2 }, language: "fr" });
    LET $page = $read(200, { QueryResponse: { Invoice: [{ Id: "1" }, { Id: "2" }] } });
    RETURN $ask({ entity: "Invoice", limit: 2 }, NONE) = "SELECT * FROM Invoice STARTPOSITION 1 MAXRESULTS 2"
        AND $ask({ entity: "Invoice", where: "Balance > '0'", order_by: "TxnDate DESC", limit: 2 }, $page.data.next) = "SELECT * FROM Invoice WHERE Balance > '0' ORDERBY TxnDate DESC STARTPOSITION 3 MAXRESULTS 2"
        AND $page.data == { output: { records: [{ Id: "1" }, { Id: "2" }] }, next: { start_position: 3 } }
        AND ($read(200, { QueryResponse: { Invoice: [{ Id: "1" }] } })).data == { output: { records: [{ Id: "1" }] } }
        AND ($read(200, { QueryResponse: {} })).data == { output: { records: [] } }
        AND ($read(200, { time: "x" })).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($read(400, { Fault: { Error: [{ code: "4001" }] } })).error.details == { status: 400, provider_code: "4001" }
        AND fn::connect_input_check({ entity: "Invoice", order_by: "TxnDate DESC, DocNumber" }, $schema).valid
        AND !fn::connect_input_check({ entity: "Attachable" }, $schema).valid
        AND !fn::connect_input_check({ entity: "Invoice", limit: 101 }, $schema).valid
        AND !fn::connect_input_check({ entity: "Invoice", order_by: "TxnDate; DELETE" }, $schema).valid;
};

-- test: user_whoami : requête, compte, libellés de repli, erreurs
-- en tant que: runner
{
    LET $call = |$status: int, $headers: object, $body: any| fn::connect_op_quickbooks_v0_user_whoami_response({ response: { status: $status, headers: $headers, body: $body }, input: {}, config: {}, language: "fr" });
    LET $doc = |$id: any, $name: any| { sub: $id, email: $name, givenName: "Camille" };
    LET $whoami = array::find(fn::test_connector_quickbooks().operations, |$o| $o.id = "user_whoami");
    RETURN $whoami.http.base_url = "https://{environment.userinfo}"
        AND fn::connect_declared_request($whoami, { input: {}, config: {}, account: {}, language: "fr" }).path == ["v1", "openid_connect", "userinfo"]
        AND ($call(200, {}, $doc("AAAA", "Camille Exemple"))).data == { output: { account_id: "AAAA", account_label: "Camille Exemple" } }
        AND ($call(200, {}, $doc("AAAA", NONE))).data.output.account_label = "AAAA"
        AND ($call(200, {}, $doc("AAAA", string::repeat("x", 201)))).data.output.account_label = "AAAA"
        AND ($call(200, {}, $doc(NONE, "Camille Exemple"))).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(200, {}, $doc(string::repeat("c", 129), "Camille Exemple"))).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(200, {}, "")).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(204, {}, "")).error.code = "CONNECT_REMOTE_REJECTED"
        AND ($call(401, {}, {})).error.details == { status: 401 }
        AND ($call(429, { "retry-after": "2" }, {})).error.details == { status: 429, retry_after: "2" }
        AND ($call(429, { "retry-after": "une attente trop longue" }, {})).error.details == { status: 429 }
        AND ($call(502, {}, "")).error.code = "CONNECT_REMOTE_UNAVAILABLE";
};

-- test: erreurs : classe et détails lus dans le statut, corps jamais recopié
-- en tant que: runner
{
    LET $err = |$status: int| fn::connect_op_quickbooks_v0_error({ response: { status: $status, headers: {}, body: { message: "personne@exemple.test" } }, language: "fr" }).error;
    RETURN ($err(429)).code = "CONNECT_REMOTE_RATE_LIMITED" AND ($err(429)).details == { status: 429 }
        AND ($err(401)).code = "CONNECT_REMOTE_AUTH_FAILED"
        AND ($err(503)).code = "CONNECT_REMOTE_UNAVAILABLE"
        AND ($err(422)).code = "CONNECT_REMOTE_REJECTED" AND ($err(422)).details == { status: 422 };
};
