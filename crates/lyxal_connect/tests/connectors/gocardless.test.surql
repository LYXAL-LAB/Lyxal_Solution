-- lyxal-test: assertions
-- Connecteur gocardless (lot P3, encaissement) : service déclaré, « qui suis-je » en fonction
-- propre ; API de GoCardless, jeton d'accès ou OAuth 2.0 par code, environnement production ou
-- bac à sable, listes par curseur, clé d'idempotence des créations, alertes signées.
-- connecteurs: gocardless
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : en-tête, environnements, moyens, essai, alerte, opérations déclarées
-- en tant que: runner
{
    LET $pkg = fn::test_connector_gocardless();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    RETURN $pkg.header.id = "gocardless" AND $pkg.header.base_url = "https://{environment.api}"
        AND $pkg.header.address_labels.environment.default = "production"
        AND $pkg.header.address_labels.environment.hosts.sandbox == { api: "api-sandbox.gocardless.com", connect: "connect-sandbox.gocardless.com" }
        AND $pkg.header.auth.kind == ["bearer", "oauth2_code"]
        AND $pkg.header.auth[1].default_scopes == ["read_write"] AND $pkg.header.auth[1].pkce = "none"
        AND $pkg.header.test.operation = "creditor_whoami" AND $pkg.header.whoami.operation = "creditor_whoami"
        AND $pkg.header.triggers[0].signature == { header: "webhook-signature" } AND $pkg.header.triggers[0].items = "/events"
        AND array::len($pkg.operations) = 119
        AND ($op("payment_list")).pagination == { style: "cursor_param", param: "after", next: "/meta/cursors/after", stop_on_empty: true }
        AND ($op("payment_create")).idempotency_header = "idempotency-key"
        AND ($op("refund_create")).idempotency_header = "idempotency-key" AND ($op("payment_cancel")).idempotency_header IS NONE
        -- Virement sortant : requête signée exigée, non offerte
        AND ($op("outbound_payment_create")) IS NONE
        AND ($op("customer_bank_account_get")).output.redact == ["bank_account_token"];
};

-- test: opérations déclarées : paiement en centimes, curseur, refus et débit
-- en tant que: runner
{
    LET $op = |$id: string| array::find(fn::test_connector_gocardless().operations, |$o| $o.id = $id);
    LET $pay = { payments: { amount: 1050, currency: "EUR", links: { mandate: "MD123" } } };
    LET $create = $op("payment_create");
    LET $sent = fn::connect_declared_request($create, { input: $pay, config: {}, account: {}, language: "fr" });
    LET $list = $op("payment_list");
    LET $page = fn::connect_declared_response($list, { response: { status: 200, headers: {}, body: { payments: [{ id: "PM1" }], meta: { cursors: { before: NULL, after: "PM1" }, limit: 1 } } } , input: { limit: 1 }, language: "fr" });
    LET $second = fn::connect_declared_request($list, { input: { limit: 1 }, config: {}, account: {}, page: $page.data.next, language: "fr" });
    LET $last = fn::connect_declared_response($list, { response: { status: 200, headers: {}, body: { payments: [], meta: { cursors: { before: NULL, after: NULL }, limit: 1 } } }, input: { limit: 1 }, page: $page.data.next, language: "fr" });
    LET $refused = fn::connect_declared_response($create, { response: { status: 409, headers: {}, body: { error: { message: "déjà créé", errors: [{ reason: "idempotent_creation_conflict" }], type: "invalid_state", code: 409 } } }, input: $pay, language: "fr" });
    LET $limited = fn::connect_declared_response($create, { response: { status: 429, headers: {}, body: {} }, input: $pay, language: "fr" });
    RETURN fn::connect_input_check($pay, $create.input).valid
        AND !fn::connect_input_check({ payments: { amount: "10,50", currency: "EUR", links: { mandate: "MD123" } } }, $create.input).valid
        AND !fn::connect_input_check({}, $create.input).valid
        AND !fn::connect_input_check({ limit: 501 }, $list.input).valid
        AND $sent.method = "POST" AND $sent.path == ["payments"] AND $sent.body.json == $pay AND $sent.headers["gocardless-version"] = "2015-07-06"
        AND $page.data.output == { payments: [{ id: "PM1" }] } AND $page.data.next == { after: "PM1" } AND $second.query.after = "PM1"
        AND $last.ok AND $last.data.next IS NONE
        AND $refused.error.code = "CONNECT_REMOTE_REJECTED" AND $refused.error.details.provider_code = "idempotent_creation_conflict"
        AND $limited.error.code = "CONNECT_REMOTE_RATE_LIMITED";
};

-- test: creditor_whoami : le plus ancien créancier, listes incomplètes ou illisibles refusées, erreurs sans contenu
-- en tant que: runner
{
    LET $call = |$status: int, $body: any| fn::connect_op_gocardless_v0_creditor_whoami_response({ response: { status: $status, headers: { "retry-after": "2" }, body: $body }, input: {}, config: {}, language: "fr" });
    LET $doc = |$creditors: array, $after: any| { creditors: $creditors, meta: { cursors: { after: $after } } };
    LET $old = { id: "CR1", name: "Atelier", created_at: "2014-01-01T12:00:00.000Z" };
    LET $new = { id: "CR2", name: "Boutique", created_at: "2026-01-01T12:00:00.000Z" };
    RETURN ($call(200, $doc([$old], NULL))).data == { output: { account_id: "CR1", account_label: "Atelier" } }
        AND ($call(200, $doc([$new, $old], NULL))).data.output == { account_id: "CR1", account_label: "Atelier (+1)" }
        AND ($call(200, $doc([{ id: "CR1", name: "", created_at: "2014-01-01T12:00:00.000Z" }], NULL))).data.output.account_label = "CR1"
        AND ($call(200, $doc([$old, { id: "CR3" }], NULL))).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(200, $doc([], NULL))).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(200, "")).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(200, $doc([$old], "CR1"))).error.code = "CONNECT_RESPONSE_TOO_LARGE"
        AND ($call(401, {})).error.details == { status: 401 } AND ($call(401, {})).error.code = "CONNECT_REMOTE_AUTH_FAILED"
        AND ($call(403, { error: { message: "personne@exemple.test" } })).error.details == { status: 403 }
        AND ($call(429, {})).error.details == { status: 429, retry_after: "2" }
        AND ($call(503, "")).error.code = "CONNECT_REMOTE_UNAVAILABLE";
};

-- test: erreurs communes : statut lu, corps jamais recopié
-- en tant que: runner
{
    LET $read = |$status: int| fn::connect_op_gocardless_v0_error({ response: { status: $status, headers: { "retry-after": "2" }, body: { message: "texte du service" } }, language: "fr" });
    RETURN ($read(401)).error.code = "CONNECT_REMOTE_AUTH_FAILED" AND ($read(404)).error.details == { status: 404 }
        AND ($read(429)).error.details == { status: 429, retry_after: "2" } AND ($read(500)).error.code = "CONNECT_REMOTE_UNAVAILABLE"
        AND !string::contains(<string> $read(404), "texte du service");
};
