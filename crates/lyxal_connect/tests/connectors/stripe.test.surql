-- lyxal-test: assertions
-- Connecteur stripe : fonctions propres jouées sous l'identité sans droits des fonctions de
-- connecteurs (« qui suis-je » du compte, déclencheur par interrogation des événements, erreurs
-- de Stripe) ; en-tête (clé secrète, version d'API fixée, abonnement de webhook) ; opérations
-- déclarées : formulaire à crochets, paramètres deepObject, pagination par starting_after et par
-- next_page de la recherche, erreurs au style stripe.
-- connecteurs: stripe
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : en-tête, moyen, essai et « qui suis-je », déclencheur, opérations déclarées
-- en tant que: runner
{
    LET $pkg = fn::test_connector_stripe();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    LET $writes = array::filter($pkg.operations, |$o| $o.effect = "write" AND $o.http IS NOT NONE);
    RETURN $pkg.header.id = "stripe" AND $pkg.header.base_url = "https://api.stripe.com/v1"
        AND $pkg.header.auth == [{ kind: "bearer", apply: "bearer" }] AND $pkg.header.hosts.exact == ["api.stripe.com"]
        AND $pkg.header.test.operation = "account_whoami" AND $pkg.header.whoami.operation = "account_whoami"
        AND array::len($pkg.operations) = 552
        AND $pkg.operations.id CONTAINSALL ["account_whoami", "account_get", "event_changes", "customer_list", "customer_create", "customer_search", "payment_intent_create", "invoice_create", "refund_create"]
        AND array::all($writes, |$o| $o.idempotency_header = "idempotency-key")
        AND array::all(array::filter($pkg.operations, |$o| $o.http IS NOT NONE), |$o| $o.http.headers["stripe-version"] = "2026-09-30.endive" AND $o.errors == { style: "stripe" })
        AND ($op("customer_list")).pagination == { style: "cursor_param", param: "starting_after", next: "/data/-1/id", has_more: "/has_more" }
        AND ($op("customer_search")).pagination == { style: "cursor_param", param: "page", next: "/next_page", has_more: "/has_more" }
        AND ($op("customer_search")).output.pointer = "/data" AND ($op("customer_search")).output.key = "customers"
        AND "client_secret" INSIDE ($op("payment_intent_create")).output.redact;
};

-- test: customer_list : paramètres deepObject (created[gte], expand[]), page suivante par starting_after
-- en tant que: runner
{
    LET $list = array::find(fn::test_connector_stripe().operations, |$o| $o.id = "customer_list");
    LET $request = fn::connect_declared_request($list, { input: { limit: 5, email: "client@exemple.fr", created_gte: 1764583200, expand: ["data.tax_ids"] }, config: {}, account: {}, page: { starting_after: "cus_9" }, language: "fr" });
    LET $call = |$status: int, $body: any| fn::connect_declared_response($list, { response: { status: $status, headers: { "retry-after": "2" }, body: $body }, input: { limit: 2 }, language: "fr" });
    RETURN $request.method = "GET" AND $request.path == ["customers"]
        AND $request.query == { limit: "5", email: "client@exemple.fr", "created[gte]": "1764583200", "expand[]": ["data.tax_ids"], starting_after: "cus_9" }
        AND ($call(200, { object: "list", data: [{ id: "cus_1" }, { id: "cus_2" }], has_more: true })).data
            == { output: { customers: [{ id: "cus_1" }, { id: "cus_2" }] }, next: { starting_after: "cus_2" } }
        AND ($call(200, { object: "list", data: [{ id: "cus_3" }], has_more: false })).data == { output: { customers: [{ id: "cus_3" }] } }
        AND ($call(429, { error: { type: "rate_limit_error" } })).error.code = "CONNECT_REMOTE_RATE_LIMITED"
        AND ($call(500, { error: { type: "api_error" } })).error.code = "CONNECT_REMOTE_UNAVAILABLE";
};

-- test: customer_search : page suivante par next_page tant que has_more
-- en tant que: runner
{
    LET $search = array::find(fn::test_connector_stripe().operations, |$o| $o.id = "customer_search");
    LET $call = |$body: any| fn::connect_declared_response($search, { response: { status: 200, headers: {}, body: $body }, input: { query: "email:'a@exemple.fr'" }, language: "fr" });
    RETURN fn::connect_declared_request($search, { input: { query: "email:'a@exemple.fr'" }, config: {}, account: {}, page: { page: "pg_2" }, language: "fr" }).query
            == { query: "email:'a@exemple.fr'", page: "pg_2" }
        AND ($call({ object: "search_result", data: [{ id: "cus_1" }], has_more: true, next_page: "pg_2" })).data
            == { output: { customers: [{ id: "cus_1" }] }, next: { page: "pg_2" } }
        AND ($call({ object: "search_result", data: [], has_more: false, next_page: NONE })).data == { output: { customers: [] } };
};

-- test: customer_create : corps à crochets (encodeur form_brackets), version d'API, en-tête d'idempotence ; paramètre refusé
-- en tant que: runner
{
    LET $create = array::find(fn::test_connector_stripe().operations, |$o| $o.id = "customer_create");
    LET $request = fn::connect_declared_request($create, { input: { email: "client@exemple.fr", metadata: { chantier: "C-12" }, preferred_locales: ["fr"] }, config: {}, account: {}, language: "fr" });
    LET $refused = fn::connect_declared_response($create, { response: { status: 400, headers: {}, body: { error: { type: "invalid_request_error", code: "email_invalid", param: "email" } } }, input: {}, language: "fr" });
    RETURN $request.method = "POST" AND $request.path == ["customers"] AND $request.headers == { "stripe-version": "2026-09-30.endive" }
        AND $request.body == { encoder: "form_brackets", value: { email: "client@exemple.fr", metadata: { chantier: "C-12" }, preferred_locales: ["fr"] } }
        AND $create.idempotency_header = "idempotency-key"
        AND $refused.error.code = "CONNECT_INPUT_INVALID" AND $refused.error.details == { status: 400, provider_code: "email_invalid", param: "email" };
};

-- test: account_whoami : requête et compte extérieur ; erreurs
-- en tant que: runner
{
    LET $call = |$status: int, $headers: object, $body: any| fn::connect_op_stripe_v0_account_whoami_response({ response: { status: $status, headers: $headers, body: $body }, input: {}, language: "fr" });
    RETURN fn::connect_op_stripe_v0_account_whoami_request({ input: {}, config: {}, account: {}, language: "fr" }) == { method: "GET", path: ["account"], auth: "default" }
        AND ($call(200, {}, { id: "acct_1", country: "FR", email: "compta@dupont.fr", settings: { dashboard: { display_name: "Dupont BTP" } } })).data
            == { output: { account_id: "acct_1", account_label: "Dupont BTP", country: "FR" } }
        AND ($call(200, {}, { id: "acct_1", email: "compta@dupont.fr" })).data.output.account_label = "compta@dupont.fr"
        AND ($call(401, {}, { error: { type: "invalid_request_error", message: "Invalid API Key" } })).error.details == { status: 401, provider_code: "invalid_request_error" }
        AND ($call(429, { "retry-after": "2" }, { error: { type: "rate_limit_error" } })).error.details == { status: 429, provider_code: "rate_limit_error", retry_after: "2" }
        AND ($call(400, {}, { error: { type: "invalid_request_error", code: "parameter_unknown", param: "x" } })).error.code == "CONNECT_INPUT_INVALID"
        AND ($call(402, {}, { error: { type: "card_error", code: "card_declined" } })).error.code == "CONNECT_REMOTE_REJECTED"
        AND fn::connect_op_stripe_v0_error({ response: { status: 503, headers: {}, body: "" }, language: "fr" }).error.code == "CONNECT_REMOTE_UNAVAILABLE";
};

-- test: déclencheur events_polled : interrogation des événements, déduplication par clé, types filtrés
-- en tant que: runner
{
    LET $trigger = array::find(fn::test_connector_stripe().header.triggers, |$t| $t.id = "events_polled");
    RETURN $trigger.kind = "polling" AND $trigger.operation = "event_changes" AND $trigger.dedup = "key" AND object::keys($trigger.config.fields) == ["types"];
};

-- test: event_changes : premier passage (une page), passe depuis le curseur, types, page suivante
-- en tant que: runner
RETURN fn::connect_op_stripe_v0_event_changes_request({ input: { page_size: 100 }, config: {}, account: {}, language: "fr" })
        == { method: "GET", path: ["events"], query: { limit: "100" }, auth: "default" }
    AND fn::connect_op_stripe_v0_event_changes_request({ input: { page_size: 50, cursor: "1764583200", types: ["invoice.paid"] }, config: {}, account: {}, language: "fr" })
        == { method: "GET", path: ["events"], query: { limit: "50", "types[]": ["invoice.paid"], "created[gte]": "1764583200" }, auth: "default" }
    AND fn::connect_op_stripe_v0_event_changes_request({ input: { page_size: 50, cursor: "1764583200" }, page: { starting_after: "evt_9", top: 1764583300 }, config: {}, account: {}, language: "fr" }).query
        == { limit: "50", "created[gte]": "1764583200", starting_after: "evt_9" };

-- test: event_changes : premier passage (curseur = plus récent, « 0 » sans événement), plus grand created porté de page en page, résumé borné, réponse hors contrat, clé refusée
-- en tant que: runner
{
    LET $call = |$body: any, $cursor: any, $page: any| fn::connect_op_stripe_v0_event_changes_response({ response: { status: 200, headers: {}, body: $body }, input: { cursor: $cursor }, page: $page, language: "fr" });
    LET $evt = |$id: string, $created: int| { id: $id, type: "invoice.paid", created: $created, data: { object: { id: "in_1", object: "invoice", lines: { data: [] } } } };
    LET $first = $call({ data: [$evt("evt_3", 300), $evt("evt_2", 200)], has_more: true }, NONE, NONE);
    LET $page1 = $call({ data: [$evt("evt_5", 500), $evt("evt_4", 400)], has_more: true }, "300", NONE);
    LET $page2 = $call({ data: [$evt("evt_3", 300)], has_more: false }, "300", $page1.data.next);
    RETURN $first.data.output.cursor = "300" AND $first.data.next IS NONE AND $first.data.output.items.key == ["evt_3", "evt_2"]
        AND ($call({ data: [], has_more: false }, NONE, NONE)).data.output == { items: [], cursor: "0" }
        AND $page1.data.next == { starting_after: "evt_4", top: 500 } AND $page1.data.output == { items: $page1.data.output.items }
        AND $page2.data.output.cursor = "500" AND $page2.data.next IS NONE
        AND $page1.data.output.items[0] == { key: "evt_5", type: "invoice.paid", data: { id: "evt_5", type: "invoice.paid", created: 500, livemode: false, api_version: NONE, object_id: "in_1", object_type: "invoice", request_id: NONE } }
        AND ($call({ data: [{ id: "evt_1" }] }, "1", NONE)).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call({ object: "list" }, "1", NONE)).error.code = "CONNECT_RESPONSE_INVALID"
        AND fn::connect_op_stripe_v0_event_changes_response({ response: { status: 401, headers: {}, body: { error: { type: "invalid_request_error" } } }, input: {}, language: "fr" }).error.code = "CONNECT_REMOTE_AUTH_FAILED";
};

-- test: liste de valeurs avec un texte vide : la valeur vide efface le réglage chez Stripe, une valeur inconnue reste refusée
-- en tant que: runner
{
    LET $op = array::find(fn::test_connector_stripe().operations, |$o| $o.id = "customer_update");
    LET $sent = { customer: "cus_exemple", tax_exempt: "" };
    LET $checked = fn::connect_input_check($sent, $op.input);
    LET $request = fn::connect_declared_request($op, { input: $checked.value, config: {}, account: {}, language: "fr" });
    RETURN $checked.valid AND $checked.value == $sent AND $request.path == ["customers", "cus_exemple"]
        AND $request.body.value == { tax_exempt: "" }
        AND fn::connect_input_check(object::extend($sent, { tax_exempt: "exempt" }), $op.input).valid
        AND !fn::connect_input_check(object::extend($sent, { tax_exempt: "autre" }), $op.input).valid;
};
