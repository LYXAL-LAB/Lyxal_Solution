-- lyxal-test: assertions
-- Connecteur paypal (lot P3, encaissement) : services déclarés, transactions arrivées en fonction
-- propre ; API REST de PayPal, identifiants d'application, environnement en étiquette d'adresse,
-- montants en texte décimal, clé d'idempotence là où PayPal la déclare.
-- connecteurs: paypal
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : moyen, clé d'idempotence, moyens de paiement sans donnée de carte, déclencheur
-- en tant que: runner
{
    LET $pkg = fn::test_connector_paypal();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    LET $card = array::find(($op("order_capture")).input.fields.payment_source.pipeline, |$s| $s.rule = "object").options.schema.fields.card;
    LET $card_fields = array::find($card.pipeline, |$s| $s.rule = "object").options.schema.fields;
    RETURN $pkg.header.id = "paypal" AND $pkg.header.whoami IS NONE AND $pkg.header.test.operation = "webhook_list"
        AND $pkg.header.auth.kind == ["oauth2_client_credentials"] AND $pkg.header.auth[0].token_url = "https://{environment.api}/v1/oauth2/token"
        AND $pkg.header.address_labels.environment.hosts.sandbox.api = "api-m.sandbox.paypal.com"
        AND $pkg.header.triggers[0].operation = "transaction_changes" AND $pkg.header.triggers[0].dedup = "key"
        AND array::len($pkg.operations) = 137
        AND ($op("order_capture")).idempotency_header = "paypal-request-id" AND ($op("invoice_send")).idempotency_header IS NONE
        AND $card_fields.vault_id IS NOT NONE AND $card_fields.number IS NONE AND $card_fields.security_code IS NONE AND $card_fields.single_use_token IS NONE
        AND ($op("invoice_search")).effect = "read" AND "token" INSIDE ($op("order_get")).output.redact;
};

-- test: capture_refund : corps, refus traduit sans le message de PayPal
-- en tant que: runner
{
    LET $op = array::find(fn::test_connector_paypal().operations, |$o| $o.id = "capture_refund");
    LET $given = { capture_id: "2GG279541U471931P", amount: { currency_code: "EUR", value: "10.50" } };
    LET $sent = fn::connect_declared_request($op, { input: $given, config: {}, account: {}, language: "fr" });
    LET $refused = fn::connect_declared_response($op, { response: { status: 422, headers: {}, body: { name: "UNPROCESSABLE_ENTITY", message: "personne@exemple.test" } }, input: $given, language: "fr" });
    RETURN fn::connect_input_check($given, $op.input).valid
        AND !fn::connect_input_check({ capture_id: "2GG279541U471931P", amount: { currency_code: "EUR", value: 10.5 } }, $op.input).valid
        AND $sent.method = "POST" AND $sent.path == ["v2", "payments", "captures", "2GG279541U471931P", "refund"]
        AND $sent.body.json == { amount: { currency_code: "EUR", value: "10.50" } }
        AND $refused.error.code = "CONNECT_REMOTE_REJECTED" AND $refused.error.details.provider_code = "UNPROCESSABLE_ENTITY"
        AND !string::contains(<string> $refused, "personne");
};

-- test: transaction_changes : tranches lues, pages, curseur, réponses invalides, erreurs
-- en tant que: runner
{
    LET $ask = |$p: object| fn::connect_op_paypal_v0_transaction_changes_request($p);
    LET $read = |$p: object| fn::connect_op_paypal_v0_transaction_changes_response($p);
    LET $row = { transaction_info: { transaction_id: "T1", transaction_event_code: "T0006", transaction_status: "S", transaction_note: "personne" } };
    LET $body = { transaction_details: [$row], end_date: "2026-01-11T00:00:00Z", total_pages: 2 };
    LET $first = $ask({ input: { page_size: 500 }, page: {} });
    LET $old = $ask({ input: { cursor: "2026-01-10T00:00:00Z", page_size: 500 }, page: {} });
    LET $recent = time::format(time::now() - 3h - 10m, "%Y-%m-%dT%H:%M:%SZ");
    LET $near = $ask({ input: { cursor: $recent, page_size: 500 }, page: {} });
    LET $second = $ask({ input: { cursor: "2026-01-10T00:00:00Z", page_size: 500 }, page: { page: 2, end: "2026-01-11T00:00:00Z" } });
    LET $reply = |$status: int, $b: any| { response: { status: $status, headers: { "retry-after": "3" }, body: $b }, input: { cursor: "2026-01-10T00:00:00Z", page_size: 500 }, page: {}, language: "fr" };
    LET $page1 = $read($reply(200, $body));
    LET $page2 = $read(object::extend($reply(200, $body), { page: { page: 2, end: "2026-01-11T00:00:00Z" } }));
    LET $start = $read({ response: { status: 200, headers: {}, body: $body }, input: { page_size: 500 }, page: {}, language: "fr" });
    RETURN <datetime> $first.query.end_date - <datetime> $first.query.start_date = 1m
        AND $old.query.end_date = "2026-01-11T00:00:00Z" AND $old.query.page = "1" AND $old.headers["paypal-enforce-iso8601-format"] = "true"
        AND <datetime> $near.query.end_date <= time::now() - 3h AND <datetime> $near.query.end_date > <datetime> $recent
        AND $second.query.page = "2" AND $second.query.end_date = "2026-01-11T00:00:00Z"
        AND $page1.data.next == { page: 2, end: "2026-01-11T00:00:00Z" } AND $page1.data.output.cursor IS NONE
        AND $page1.data.output.items[0].key = "T1|T0006" AND !string::contains(<string> $page1, "personne")
        AND $page2.data.next IS NONE AND $page2.data.output.cursor = "2026-01-11T00:00:00Z"
        AND $start.data.output == { items: [], cursor: "2026-01-11T00:00:00Z" }
        AND ($read($reply(200, { end_date: "2026-01-09T00:00:00Z" }))).data.output == { items: [], cursor: "2026-01-10T00:00:00Z" }
        AND ($read($reply(200, { transaction_details: [] }))).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($read($reply(200, { transaction_details: [{}], end_date: "2026-01-11T00:00:00Z" }))).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($read($reply(200, "")) ).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($read($reply(403, { name: "NOT_AUTHORIZED" }))).error.details == { status: 403, provider_code: "NOT_AUTHORIZED" }
        AND ($read($reply(401, {}))).error.code = "CONNECT_REMOTE_AUTH_FAILED"
        AND ($read($reply(429, {}))).error.details == { status: 429, retry_after: "3" }
        AND ($read($reply(503, ""))).error.code = "CONNECT_REMOTE_UNAVAILABLE";
};

-- test: erreurs communes : statut lu, corps jamais recopié
-- en tant que: runner
{
    LET $read = |$status: int| fn::connect_op_paypal_v0_error({ response: { status: $status, headers: { "retry-after": "2" }, body: { message: "texte du service" } }, language: "fr" });
    RETURN ($read(401)).error.code = "CONNECT_REMOTE_AUTH_FAILED" AND ($read(404)).error.details == { status: 404 }
        AND ($read(429)).error.details == { status: 429, retry_after: "2" } AND ($read(500)).error.code = "CONNECT_REMOTE_UNAVAILABLE"
        AND !string::contains(<string> $read(404), "texte du service");
};

-- test: transaction_changes : une date impossible (mois 13) ou entourée d'espaces est une réponse refusée, jamais une erreur de la base
-- en tant que: runner
{
    LET $read = |$date: string| fn::connect_op_paypal_v0_transaction_changes_response({
        response: { status: 200, headers: {}, body: { transaction_details: [{ transaction_info: { transaction_id: "5TY05013RG002845M", transaction_event_code: "T0006", paypal_reference_id: "4NU12345AB6789012", paypal_reference_id_type: "ODR", transaction_initiation_date: "2026-01-10T10:15:00Z", transaction_amount: { currency_code: "EUR", value: "25.00" }, fee_amount: { currency_code: "EUR", value: "-1.08" }, transaction_status: "S", invoice_id: "FA-2026-001", transaction_note: "Merci" } }], start_date: "2026-01-10T00:00:00Z", end_date: $date, last_refreshed_datetime: "2026-01-12T00:00:00Z", page: 1, total_items: 1, total_pages: 1, links: [] } },
        input: { cursor: "2026-01-10T00:00:00Z" }, page: {}, language: "fr"
    });
    RETURN ($read("2026-01-11T00:00:00Z")).ok
        AND ($read("2026-13-11T00:00:00Z")).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($read(" 2026-01-11T00:00:00Z")).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($read("2026-01-11T00:00:00Z ")).error.code = "CONNECT_RESPONSE_INVALID";
};
