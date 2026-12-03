-- lyxal-test: assertions
-- Connecteur stripe : cas enregistrés de chaque opération, joués sous l'identité sans droits des
-- fonctions de connecteurs : requêtes attendues (formulaires, métadonnées, pagination par
-- starting_after), réponses (succès, clé refusée, débit, paramètre refusé, indisponibilité).
-- connecteurs: stripe
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : opérations, écritures à en-tête d'idempotence, essai et « qui suis-je »
-- en tant que: runner
{
    LET $pkg = fn::test_connector_stripe();
    LET $data = object::extend($pkg.header, { operations: $pkg.operations });
    RETURN $data.id = "stripe" AND $data.version = "0.1.0"
        AND $data.operations.id == ["account_get", "customer_list", "payment_intent_list", "customer_create", "event_changes", "invoice_create"]
        AND array::filter($data.operations, |$o| $o.effect = "write").idempotency_header == ["idempotency-key", "idempotency-key"]
        AND $data.test.operation = "account_get" AND $data.whoami.operation = "account_get"
        AND $data.auth == [{ kind: "bearer", apply: "bearer" }] AND $data.hosts.exact == ["api.stripe.com"];
};

-- test: account_get : requête et compte extérieur ; clé refusée
-- en tant que: runner
RETURN fn::connect_op_stripe_v0_account_get_request({ input: {}, config: {}, account: {}, language: "fr" }) == { method: "GET", path: ["account"], auth: "default" }
    AND fn::connect_op_stripe_v0_account_get_response({ response: { status: 200, headers: {}, body: { id: "acct_1", country: "FR", email: "compta@dupont.fr", settings: { dashboard: { display_name: "Dupont BTP" } } } }, input: {}, language: "fr" }).data
        == { output: { account_id: "acct_1", account_label: "Dupont BTP", country: "FR" } }
    AND fn::connect_op_stripe_v0_account_get_response({ response: { status: 401, headers: {}, body: { error: { type: "invalid_request_error", message: "Invalid API Key" } } }, input: {}, language: "fr" }).error.details
        == { status: 401, provider_code: "invalid_request_error" };

-- test: customer_list : première page, filtre, page suivante
-- en tant que: runner
RETURN fn::connect_declared_request(array::find(fn::test_connector_stripe().operations, |$o| $o.id = "customer_list"), { input: { limit: 20 }, config: {}, account: {}, language: "fr" })
        == { method: "GET", path: ["customers"], query: { limit: "20" }, headers: {}, auth: "default" }
    AND fn::connect_declared_request(array::find(fn::test_connector_stripe().operations, |$o| $o.id = "customer_list"), { input: { limit: 5, email: "client@exemple.fr" }, config: {}, account: {}, page: { starting_after: "cus_9" }, language: "fr" }).query
        == { limit: "5", starting_after: "cus_9", email: "client@exemple.fr" };

-- test: customer_list : clients et page suivante (has_more), dernière page, réponse illisible, débit
-- en tant que: runner
{
    LET $call = |$status: int, $body: any| fn::connect_declared_response(array::find(fn::test_connector_stripe().operations, |$o| $o.id = "customer_list"), { response: { status: $status, headers: { "retry-after": "2" }, body: $body }, input: { limit: 2 }, language: "fr" });
    RETURN ($call(200, { object: "list", data: [{ id: "cus_1" }, { id: "cus_2" }], has_more: true })).data
            == { output: { customers: [{ id: "cus_1" }, { id: "cus_2" }] }, next: { starting_after: "cus_2" } }
        AND ($call(200, { object: "list", data: [{ id: "cus_3" }], has_more: false })).data == { output: { customers: [{ id: "cus_3" }] } }
        AND ($call(200, { object: "list" })).error.code == "CONNECT_RESPONSE_INVALID"
        AND ($call(429, { error: { type: "rate_limit_error" } })).error.details == { status: 429, provider_code: "rate_limit_error", retry_after: "2" };
};

-- test: payment_intent_list : requête par client, paiements, panne
-- en tant que: runner
RETURN fn::connect_declared_request(array::find(fn::test_connector_stripe().operations, |$o| $o.id = "payment_intent_list"), { input: { limit: 10, customer: "cus_1" }, config: {}, account: {}, language: "fr" })
        == { method: "GET", path: ["payment_intents"], query: { limit: "10", customer: "cus_1" }, headers: {}, auth: "default" }
    AND fn::connect_declared_response(array::find(fn::test_connector_stripe().operations, |$o| $o.id = "payment_intent_list"), { response: { status: 200, headers: {}, body: { data: [{ id: "pi_1", amount: 1000 }], has_more: false } }, input: {}, language: "fr" }).data
        == { output: { payment_intents: [{ id: "pi_1", amount: 1000 }] } }
    AND fn::connect_declared_response(array::find(fn::test_connector_stripe().operations, |$o| $o.id = "payment_intent_list"), { response: { status: 500, headers: {}, body: { error: { type: "api_error" } } }, input: {}, language: "fr" }).error.code == "CONNECT_REMOTE_UNAVAILABLE";

-- test: customer_create : formulaire (champs absents retirés, métadonnées metadata[clé])
-- en tant que: runner
RETURN fn::connect_op_stripe_v0_customer_create_request({ input: { email: "client@exemple.fr", name: "Client", metadata: { chantier: "C-12", lot: 3 } }, config: {}, account: {}, language: "fr" })
    == {
        method: "POST",
        path: ["customers"],
        body: { form: { email: "client@exemple.fr", name: "Client", "metadata[chantier]": "C-12", "metadata[lot]": "3" } },
        auth: "default"
    };

-- test: customer_create : client créé ; paramètre refusé ; carte refusée
-- en tant que: runner
{
    LET $call = |$status: int, $body: any| fn::connect_op_stripe_v0_customer_create_response({ response: { status: $status, headers: {}, body: $body }, input: { email: "client@exemple.fr" }, language: "fr" });
    RETURN ($call(200, { id: "cus_1", email: "client@exemple.fr", livemode: false })).data == { output: { id: "cus_1", email: "client@exemple.fr", livemode: false } }
        AND ($call(400, { error: { type: "invalid_request_error", code: "email_invalid", param: "email" } })).error
            .details == { status: 400, provider_code: "email_invalid", param: "email" }
        AND ($call(400, { error: { type: "invalid_request_error", code: "email_invalid", param: "email" } })).error.code == "CONNECT_INPUT_INVALID"
        AND ($call(402, { error: { type: "card_error", code: "card_declined" } })).error.code == "CONNECT_REMOTE_REJECTED";
};

-- test: invoice_create : facture brouillon jamais finalisée (auto_advance faux) ; réponse
-- en tant que: runner
RETURN fn::connect_op_stripe_v0_invoice_create_request({ input: { customer: "cus_1", days_until_due: 30, description: "Situation n°3" }, config: {}, account: {}, language: "fr" })
        == {
            method: "POST",
            path: ["invoices"],
            body: { form: { customer: "cus_1", auto_advance: "false", collection_method: "send_invoice", days_until_due: "30", description: "Situation n°3" } },
            auth: "default"
        }
    AND fn::connect_op_stripe_v0_invoice_create_response({ response: { status: 200, headers: {}, body: { id: "in_1", status: "draft", customer: "cus_1", livemode: false } }, input: {}, language: "fr" }).data
        == { output: { id: "in_1", status: "draft", customer: "cus_1", livemode: false } }
    AND fn::connect_op_stripe_v0_invoice_create_response({ response: { status: 404, headers: {}, body: { error: { type: "invalid_request_error", code: "resource_missing" } } }, input: {}, language: "fr" }).error.code == "CONNECT_REMOTE_REJECTED";

-- test: aides : métadonnées, erreurs
-- en tant que: runner
RETURN fn::connect_op_stripe_v0_metadata(NONE) == {}
    AND fn::connect_op_stripe_v0_metadata({ a: true }) == { "metadata[a]": "true" }
    AND fn::connect_op_stripe_v0_error({ response: { status: 503, headers: {}, body: "" }, language: "fr" }).error.code == "CONNECT_REMOTE_UNAVAILABLE";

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
