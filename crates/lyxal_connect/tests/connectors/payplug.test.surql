-- lyxal-test: assertions
-- Connecteur payplug (lot P3, encaissement) : services déclarés, changements d'état à corps fixe et
-- paiements encaissés en fonction propre ; clé d'API en Bearer, version de l'API en en-tête, montants
-- en centimes.
-- connecteurs: payplug
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : moyen, version, montants, moyens de paiement sans donnée de carte, déclencheur
-- en tant que: runner
{
    LET $pkg = fn::test_connector_payplug();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    LET $create = $op("payment_create");
    LET $base = { amount: 3300, currency: "EUR", billing: { email: "client@exemple.test" }, shipping: { delivery_type: "BILLING" } };
    LET $with = |$x: object| fn::connect_input_check(object::extend($base, $x), $create.input).valid;
    RETURN $pkg.header.id = "payplug" AND $pkg.header.whoami IS NONE AND $pkg.header.test.operation = "service_check"
        AND $pkg.header.auth.kind == ["bearer"] AND $pkg.header.triggers[0].operation = "payment_changes"
        AND array::len($pkg.operations) = 16
        AND array::all($pkg.operations, |$o| $o.functions IS NOT NONE OR $o.http.headers["payplug-version"] = "2019-08-06")
        AND $with({}) AND $with({ payment_method: "bancontact" }) AND $with({ payment_method: "card_exemple1", initiator: "MERCHANT" })
        AND !$with({ payment_method: "apple_pay" }) AND !$with({ card: { number: "0000" } }) AND !$with({ amount: 33.5 })
        AND ($op("oney_simulation_get")).effect = "read" AND $op("accounting_report_get") IS NONE;
};

-- test: payment_capture, payment_abort et installment_plan_abort : corps fixe, refus sans le message
-- en tant que: runner
{
    LET $op = |$id: string| array::find(fn::test_connector_payplug().operations, |$o| $o.id = $id);
    LET $ask = |$id: string, $input: object| fn::connect_declared_request($op($id), { input: $input, config: {}, account: {}, language: "fr" });
    LET $capture = $ask("payment_capture", { payment_id: "pay_1" });
    LET $abort = $ask("payment_abort", { payment_id: "pay_1" });
    LET $plan = $ask("installment_plan_abort", { installment_plan_id: "inst_1" });
    LET $refused = fn::connect_declared_response($op("payment_capture"), { response: { status: 409, headers: {}, body: { object: "error", message: "personne", id: "1" } }, input: { payment_id: "pay_1" }, language: "fr" });
    RETURN $capture.method = "PATCH" AND $capture.path == ["v1", "payments", "pay_1"] AND $capture.body.json == { captured: true }
        AND $abort.body.json == { aborted: true }
        AND $plan.path == ["v1", "installment_plans", "inst_1"] AND $plan.body.json == { aborted: true }
        AND $refused.error.code = "CONNECT_REMOTE_REJECTED" AND !string::contains(<string> $refused, "personne");
};

-- test: payment_changes : encaissés depuis le curseur, pages, arrêt 15 jours avant le curseur, réponses invalides
-- en tant que: runner
{
    LET $read = |$p: object| fn::connect_op_payplug_v0_payment_changes_response($p);
    LET $now = time::unix(time::now());
    LET $pay = |$id: string, $age: int, $paid: any| { id: $id, created_at: $now - $age, is_paid: $paid IS NOT NONE, paid_at: $paid, amount: 3300, currency: "EUR", is_live: false, billing: { email: "personne" } };
    LET $rows = [$pay("pay_1", 60, $now - 30), $pay("pay_2", 90, NONE), $pay("pay_3", 90000, $now - 80000)];
    LET $reply = |$rows: any, $more: any, $page: object| { response: { status: 200, headers: {}, body: { data: $rows, has_more: $more } }, input: { cursor: <string> ($now - 100), page_size: 100 }, page: $page, language: "fr" };
    LET $error = |$status: int| { response: { status: $status, headers: { "retry-after": "3" }, body: "" }, input: { page_size: 100 }, page: {}, language: "fr" };
    LET $first = fn::connect_op_payplug_v0_payment_changes_request({ input: { page_size: 100 }, page: {} });
    LET $second = fn::connect_op_payplug_v0_payment_changes_request({ input: { page_size: 100, cursor: "1" }, page: { page: 1, top: 5 } });
    LET $last = $read($reply($rows, false, {}));
    LET $more = $read($reply($rows, true, {}));
    LET $old = $read($reply([$pay("pay_4", 1400000, $now - 1390000)], true, { page: 2, top: $now - 30 }));
    LET $start = $read({ response: { status: 200, headers: {}, body: { data: $rows, has_more: true } }, input: { page_size: 100 }, page: {}, language: "fr" });
    RETURN $first.query == { per_page: "100", page: "0" } AND $second.query.page = "1" AND $first.headers["payplug-version"] = "2019-08-06"
        AND $last.data.output.items.key == ["pay_1"] AND $last.data.output.cursor = <string> ($now - 30) AND !string::contains(<string> $last, "personne")
        AND $more.data.next == { page: 1, top: $now - 30 } AND $more.data.output.cursor IS NONE
        AND $old.data.next IS NONE AND $old.data.output == { items: [], cursor: <string> ($now - 30) }
        AND $start.data.output.items == [] AND <int> $start.data.output.cursor >= $now AND $start.data.next IS NONE
        AND ($read($reply([], false, {}))).data.output == { items: [], cursor: <string> ($now - 100) }
        AND ($read($reply([{ id: "pay_5", amount: 1 }], false, {}))).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($read($reply(NONE, false, {}))).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($read($error(401))).error.code = "CONNECT_REMOTE_AUTH_FAILED"
        AND ($read($error(403))).error.code = "CONNECT_REMOTE_REJECTED"
        AND ($read($error(429))).error.details == { status: 429, retry_after: "3" }
        AND ($read($error(503))).error.code = "CONNECT_REMOTE_UNAVAILABLE";
};

-- test: payment_changes : reprise après 20 jours d'interruption, page pleine de paiements créés il y a 16 à 19 jours
-- en tant que: runner
{
    LET $now = time::unix(time::now());
    LET $since = $now - 20 * 86400;
    LET $read = |$rows: any, $page: object| fn::connect_op_payplug_v0_payment_changes_response({ response: { status: 200, headers: {}, body: { data: $rows, has_more: true } }, input: { cursor: <string> $since, page_size: 100 }, page: $page, language: "fr" });
    LET $rows = array::map(array::range(0..100), |$i| { id: "pay_" + <string> $i, created_at: $now - 16 * 86400 - $i * 2592, is_paid: true, paid_at: $now - 16 * 86400 - $i * 2592 + 60, amount: 3300, currency: "EUR", is_live: false });
    LET $full = $read($rows, {});
    LET $before_limit = $read([{ id: "pay_a", created_at: $since - 600 - 15 * 86400, is_paid: false }], { page: 4, top: $since });
    LET $past_limit = $read([{ id: "pay_b", created_at: $since - 601 - 15 * 86400, is_paid: false }], { page: 5, top: $since });
    RETURN array::len($rows) = 100 AND $rows[99].created_at > $now - 19 * 86400
        AND array::len($full.data.output.items) = 100 AND $full.data.output.cursor IS NONE
        AND $full.data.next == { page: 1, top: $now - 16 * 86400 + 60 }
        AND $before_limit.data.next == { page: 5, top: $since }
        AND $past_limit.data.next IS NONE AND $past_limit.data.output.cursor = <string> $since;
};

-- test: erreurs communes : statut lu, corps jamais recopié
-- en tant que: runner
{
    LET $read = |$status: int| fn::connect_op_payplug_v0_error({ response: { status: $status, headers: { "retry-after": "2" }, body: { message: "texte du service" } }, language: "fr" });
    RETURN ($read(401)).error.code = "CONNECT_REMOTE_AUTH_FAILED" AND ($read(404)).error.details == { status: 404 }
        AND ($read(429)).error.details == { status: 429, retry_after: "2" } AND ($read(500)).error.code = "CONNECT_REMOTE_UNAVAILABLE"
        AND !string::contains(<string> $read(404), "texte du service");
};
