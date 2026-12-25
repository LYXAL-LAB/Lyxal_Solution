-- lyxal-test: assertions
-- Connecteur WooCommerce (lot C9 a) : opérations déclarées jouées sous l'identité sans droits des
-- fonctions de connecteurs : commande créée,
-- remboursée, page suivante par l'en-tête Link, clé d'une commande et lien de paiement déclarés
-- retirés, webhook signé.
-- connecteurs: woocommerce
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : en-tête, moyens, essai, services, opérations, exclusions, secrets retirés
-- en tant que: runner
{
    LET $pkg = fn::test_connector_woocommerce();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    RETURN $pkg.header.id = "woocommerce" AND $pkg.header.version = "0.1.0"
        AND array::len($pkg.operations) = 106 AND array::len($pkg.header.services) = 10
        AND array::len(array::filter($pkg.operations, |$o| $o.effect = "read")) = 54
        AND $pkg.header.auth == [{ kind: "basic", apply: "basic" }] AND $pkg.header.test.operation = "store_currency_get" AND !$pkg.header.whoami
        -- Boutique à l'adresse choisie par la personne : ni adresse ni hôte dans le paquet
        AND $pkg.header.destination = "user_chosen" AND !$pkg.header.base_url AND !$pkg.header.hosts
        AND $pkg.header.triggers == [{ id: "events", kind: "webhook_manual", verification: "hmac", signature: { header: "x-wc-webhook-signature", algorithm: "sha256", encoding: "base64", content: "body" }, secret: "supplied", handshake: "webhook_id_ping", event_id_headers: ["x-wc-webhook-delivery-id"], event_type_header: "x-wc-webhook-topic", labels: { name: "connect.woocommerce.events" } }]
        AND fn::connect_trigger_problems($pkg.header.triggers[0]) == []
        -- Clé d'une commande et lien de paiement, champs libres des extensions, réglages
        AND array::all(["order_list", "order_get", "order_create", "order_update"], |$id| ($op($id)).output.redact CONTAINSALL ["order_key", "payment_url", "meta_data"])
        AND array::all($pkg.operations, |$o| object::keys($o.input.fields) CONTAINSNONE ["password", "downloads", "settings"])
        AND $pkg.operations.id CONTAINSNONE ["webhook_create", "webhook_list", "payment_gateway_list", "setting_list", "system_status_get", "customer_download_list", "order_batch"];
};

-- test: opérations déclarées : commande lue, créée, remboursée, entrées et refus
-- en tant que: runner
{
    LET $op = |$id: string| array::find(fn::test_connector_woocommerce().operations, |$o| $o.id = $id);
    LET $ask = |$o: object, $given: object, $page: any| fn::connect_declared_request($o, { input: $given, config: {}, account: {}, page: $page, language: "fr" });
    LET $read = |$o: object, $given: object, $status: int, $headers: object, $body: any| fn::connect_declared_response($o, { response: { status: $status, headers: $headers, body: $body }, input: $given, language: "fr" });
    LET $list = $op("order_list");
    LET $page = $read($list, {}, 200, { link: '<https://boutique.example/wp-json/wc/v3/orders?page=2>; rel="next"' }, [{ id: 7 }]);
    LET $refund = $op("order_refund_create");
    LET $sent = $ask($refund, { order_id: 7, amount: "10.00", api_refund: false }, NONE);
    RETURN ($ask($list, { status: "processing,completed", per_page: 50 }, NONE)).query == { status: "processing,completed", per_page: "50" }
        AND $page.data == { output: [{ id: 7 }], next: { url: "https://boutique.example/wp-json/wc/v3/orders?page=2" } }
        AND !($read($list, {}, 200, {}, [])).data.next
        AND $sent.method = "POST" AND $sent.path == ["wp-json", "wc", "v3", "orders", "7", "refunds"] AND $sent.body.json == { amount: "10.00", api_refund: false }
        AND !fn::connect_input_check({ email: "personne@exemple.test", password: "x" }, ($op("customer_create")).input).valid
        AND !fn::connect_input_check({ id: "../1" }, ($op("order_get")).input).valid
        AND ($read($refund, {}, 400, {}, { code: "woocommerce_rest_invalid_order_refund_amount", message: "personne@exemple.test", data: { status: 400 } })).error.details == { status: 400, provider_code: "woocommerce_rest_invalid_order_refund_amount" }
        AND ($read($list, {}, 401, {}, { code: "woocommerce_rest_cannot_view" })).error.code = "CONNECT_REMOTE_AUTH_FAILED";
};
