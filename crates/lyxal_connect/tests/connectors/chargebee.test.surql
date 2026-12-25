-- lyxal-test: assertions
-- Connecteur Chargebee (lot C10 b) : opérations déclarées jouées sous l'identité sans droits des
-- fonctions de connecteurs ; abonnement créé en formulaire à crochets, listes suivies par décalage,
-- moyens de paiement et pages hébergées absents ou retirés.
-- connecteurs: chargebee
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : en-tête, moyens, site, essai, services, exclusions, secrets retirés
-- en tant que: runner
{
    LET $pkg = fn::test_connector_chargebee();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    LET $roots = array::distinct(array::map(array::filter($pkg.operations, |$o| $o.http IS NOT NONE), |$o| $o.http.path[0]));
    RETURN $pkg.header.id = "chargebee" AND $pkg.header.version = "0.1.0"
        AND array::len($pkg.operations) = 377 AND array::len($pkg.header.services) = 16
        AND array::len(array::filter($pkg.operations, |$o| $o.effect = "read")) = 148
        AND $pkg.header.auth.kind == ["basic"] AND $pkg.header.test.operation = "configuration_list" AND !$pkg.header.whoami AND !$pkg.header.triggers
        AND $pkg.header.base_url = "https://{site}.chargebee.com/api/v2" AND $pkg.header.address_labels.site.source = "config"
        AND $roots CONTAINSNONE ["hosted_pages", "portal_sessions", "payment_sources", "cards", "payment_intents", "webhook_endpoints", "virtual_bank_accounts", "time_machines"]
        -- Carte et référence du moyen de paiement chez la passerelle ; contenu brut d'un événement
        AND array::all(["customer_list", "customer_get", "customer_create"], |$id| ($op($id)).output.redact CONTAINSALL ["card", "iin", "last4", "/**/payment_method/reference_id"])
        AND array::all(["event_list", "event_get"], |$id| ($op($id)).output.redact CONTAINSALL ["content", "webhooks"])
        AND !($op("customer_create")).input.fields.card AND !($op("customer_create")).input.fields.bank_account AND !($op("customer_create")).input.fields.payment_method;
};

-- test: customer_subscription_create : listes alignées du formulaire, clé d'idempotence, refus
-- en tant que: runner
{
    LET $create = array::find(fn::test_connector_chargebee().operations, |$o| $o.id = "customer_subscription_create");
    LET $given = { customer_id: "client-1", subscription_items: { item_price_id: ["formule-mensuelle", "option-support"], quantity: [2, 1] } };
    LET $sent = fn::connect_declared_request($create, { input: $given, config: { site: "exemple-test" }, account: {}, language: "fr" });
    LET $refused = fn::connect_declared_response($create, { response: { status: 400, headers: {}, body: { api_error_code: "resource_not_found", message: "personne@exemple.test" } }, input: $given, language: "fr" });
    RETURN fn::connect_input_check($given, $create.input).valid AND $create.idempotency_header = "chargebee-idempotency-key"
        AND $sent.method = "POST" AND $sent.path == ["customers", "client-1", "subscription_for_items"]
        AND $sent.body.encoder = "form_brackets" AND $sent.body.value.subscription_items == $given.subscription_items
        AND !fn::connect_input_check({ customer_id: "client-1", card: { number: "0" } }, $create.input).valid
        AND !fn::connect_input_check({}, $create.input).valid
        AND $refused.error.code = "CONNECT_REMOTE_REJECTED" AND $refused.error.details == { status: 400, provider_code: "resource_not_found" };
};

-- test: customer_list : décalage opaque suivi, filtre à plusieurs valeurs, débit refusé
-- en tant que: runner
{
    LET $list = array::find(fn::test_connector_chargebee().operations, |$o| $o.id = "customer_list");
    LET $asked = { limit: 2, id_in: "[\"client-1\",\"client-2\"]" };
    LET $answer = |$status: int, $body: any| fn::connect_declared_response($list, { response: { status: $status, headers: {}, body: $body }, input: $asked, language: "fr" });
    LET $page = $answer(200, { list: [{ customer: { id: "client-1" } }], next_offset: "[\"1\",\"2\"]" });
    LET $second = fn::connect_declared_request($list, { input: $asked, config: {}, account: {}, page: $page.data.next, language: "fr" });
    RETURN fn::connect_input_check($asked, $list.input).valid
        AND !fn::connect_input_check({ id_in: ["client-1"] }, $list.input).valid
        AND $page.data == { output: { customers: [{ customer: { id: "client-1" } }] }, next: { offset: "[\"1\",\"2\"]" } }
        AND $second.query == { limit: "2", "id[in]": "[\"client-1\",\"client-2\"]", offset: "[\"1\",\"2\"]" }
        AND !($answer(200, { list: [] })).data.next
        AND ($answer(429, { api_error_code: "api_request_limit_exceeded" })).error.code = "CONNECT_REMOTE_RATE_LIMITED";
};
