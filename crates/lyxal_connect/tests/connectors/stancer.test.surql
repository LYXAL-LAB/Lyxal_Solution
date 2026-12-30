-- lyxal-test: assertions
-- Connecteur stancer (lot P3, encaissement) : services déclarés, nouveaux paiements en fonction
-- propre ; API v2 de Stancer, clé d'API en Basic, montants en centimes, listes par rang, clé
-- d'idempotence des écritures.
-- connecteurs: stancer
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : en-tête, moyen, essai, déclencheur, opérations déclarées
-- en tant que: runner
{
    LET $pkg = fn::test_connector_stancer();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    LET $writes = array::filter($pkg.operations, |$o| $o.effect = "write");
    RETURN $pkg.header.id = "stancer" AND $pkg.header.base_url = "https://api.stancer.com"
        AND $pkg.header.auth.kind == ["basic"] AND $pkg.header.test.operation = "service_check" AND $pkg.header.whoami IS NONE
        AND $pkg.header.triggers[0].kind = "polling" AND $pkg.header.triggers[0].operation = "payment_changes" AND $pkg.header.triggers[0].dedup = "key"
        AND array::len($pkg.operations) = 66
        AND array::all($writes, |$o| $o.idempotency_header = "idempotency-key")
        AND ($op("payment_intent_list")).pagination.has_more = "/range/has_more"
        -- Numéro de carte, code de sécurité, jeton Apple Pay : jamais une entrée ; secret d'alerte retiré
        AND ($op("card_create")) IS NONE AND ($op("payment_create")).input.fields.wallet IS NONE
        AND ($op("disbursement_create")).input.fields.cvc IS NONE AND "secret" INSIDE ($op("webhook_get")).output.redact;
};

-- test: opérations déclarées : carte par identifiant seulement, rang suivant, refus sans texte et débit
-- en tant que: runner
{
    LET $op = |$id: string| array::find(fn::test_connector_stancer().operations, |$o| $o.id = $id);
    LET $create = $op("payment_create");
    LET $pay = { amount: 1050, currency: "eur", card: "card_yWYfCSzsUUhr9KwMv7vuLZHX" };
    LET $sent = fn::connect_declared_request($create, { input: $pay, config: {}, account: {}, language: "fr" });
    LET $list = $op("refund_list");
    LET $page = fn::connect_declared_response($list, { response: { status: 200, headers: {}, body: { range: { start: 0, end: 1, limit: 2, count: 3, has_more: true }, refunds: [{ id: "refd_1" }, { id: "refd_2" }] } }, input: { limit: 2 }, language: "fr" });
    LET $second = fn::connect_declared_request($list, { input: { limit: 2 }, config: {}, account: {}, page: $page.data.next, language: "fr" });
    LET $last = fn::connect_declared_response($list, { response: { status: 200, headers: {}, body: { range: { start: 2, end: 2, limit: 2, count: 3, has_more: false }, refunds: [{ id: "refd_3" }] } }, input: { limit: 2 }, page: $page.data.next, language: "fr" });
    LET $refused = fn::connect_declared_response($create, { response: { status: 409, headers: {}, body: { detail: "personne@exemple.test" } }, input: $pay, language: "fr" });
    LET $limited = fn::connect_declared_response($create, { response: { status: 429, headers: {}, body: {} }, input: $pay, language: "fr" });
    RETURN fn::connect_input_check($pay, $create.input).valid
        AND !fn::connect_input_check({ amount: 1050, card: { number: "4242424242424242", exp_month: 1, exp_year: 2030 } }, $create.input).valid
        AND !fn::connect_input_check({ amount: 10.5 }, $create.input).valid
        AND $sent.path == ["v2", "payments"] AND $sent.trailing_slash = true AND $sent.body.json == $pay
        AND $page.data.output == { refunds: [{ id: "refd_1" }, { id: "refd_2" }] } AND $second.query.start = "2"
        AND $last.ok AND $last.data.next IS NONE
        AND $refused.error.code = "CONNECT_REMOTE_REJECTED" AND $refused.error.details == { status: 409 }
        AND $limited.error.code = "CONNECT_REMOTE_RATE_LIMITED";
};

-- test: payment_changes : premier passage, passe depuis le curseur, date en secondes, réponse hors contrat, erreurs
-- en tant que: runner
{
    LET $send = |$input: object, $page: any| fn::connect_op_stancer_v0_payment_changes_request({ input: $input, page: $page, config: {}, account: {}, language: "fr" });
    LET $call = |$body: any, $cursor: any, $page: any| fn::connect_op_stancer_v0_payment_changes_response({ response: { status: 200, headers: {}, body: $body }, input: { cursor: $cursor }, page: $page, language: "fr" });
    LET $error = |$status: int| fn::connect_op_stancer_v0_payment_changes_response({ response: { status: $status, headers: {}, body: { error: "personne@exemple.test" } }, input: {}, language: "fr" });
    LET $pay = |$id: string, $created: any| { id: $id, created: $created, amount: 1050, currency: "eur", status: "captured", customer: { email: "personne@exemple.test" } };
    LET $first = $call({ range: { has_more: true }, payments: [$pay("paym_2", 1764583300), $pay("paym_1", 1764583200)] }, NONE, NONE);
    LET $page1 = $call({ range: { has_more: true }, payments: [$pay("paym_4", 1764583500), $pay("paym_3", 1764583400)] }, "1764583300", NONE);
    LET $page2 = $call({ range: { has_more: false }, payments: [$pay("paym_2", 1764583300)] }, "1764583300", $page1.data.next);
    RETURN ($send({ page_size: 100 }, NONE)) == { method: "GET", path: ["v2", "payments"], trailing_slash: true, query: { field: "created", order: "desc", limit: "100" }, auth: "basic" }
        AND ($send({ page_size: 2, cursor: "1764583300" }, $page1.data.next)).query == { field: "created", order: "desc", limit: "2", created: "1764583300", start: "2" }
        AND $first.data.output.cursor = "1764583300" AND $first.data.next IS NONE AND $first.data.output.items.key == ["paym_2", "paym_1"]
        AND $first.data.output.items[0].data.customer IS NONE
        AND $page1.data.next == { start: 2, top: "1764583500" } AND $page1.data.output.cursor IS NONE
        AND $page2.data.output.cursor = "1764583500" AND $page2.data.next IS NONE
        AND ($call({ range: { has_more: false }, payments: [] }, NONE, NONE)).data.output == { items: [], cursor: "0" }
        AND ($call({ range: { has_more: false }, payments: [] }, "5", NONE)).data.output.cursor = "5"
        AND ($call({ payments: [{ id: "paym_1" }] }, "5", NONE)).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call({ error: "x" }, "5", NONE)).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($error(401)).error.code = "CONNECT_REMOTE_AUTH_FAILED" AND ($error(422)).error.details == { status: 422 }
        AND ($error(429)).error.code = "CONNECT_REMOTE_RATE_LIMITED" AND ($error(503)).error.code = "CONNECT_REMOTE_UNAVAILABLE";
};

-- test: erreurs communes : statut lu, corps jamais recopié
-- en tant que: runner
{
    LET $read = |$status: int| fn::connect_op_stancer_v0_error({ response: { status: $status, headers: { "retry-after": "2" }, body: { message: "texte du service" } }, language: "fr" });
    RETURN ($read(401)).error.code = "CONNECT_REMOTE_AUTH_FAILED" AND ($read(404)).error.details == { status: 404 }
        AND ($read(429)).error.details == { status: 429, retry_after: "2" } AND ($read(500)).error.code = "CONNECT_REMOTE_UNAVAILABLE"
        AND !string::contains(<string> $read(404), "texte du service");
};
