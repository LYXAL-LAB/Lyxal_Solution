-- lyxal-test: assertions
-- Connecteur boxtal (lot C7 bis, logistique) : connecteur entièrement déclaré (aucune fonction
-- propre) ; API v3 de Boxtal (chemins /shipping/v3.1 et /shipping/v3.2), clés de l'application
-- en Basic, erreurs lues dans errors[0].code.
-- connecteurs: boxtal
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : en-tête, moyen, essai sans « qui suis-je », services et opérations déclarées
-- en tant que: runner
{
    LET $pkg = fn::test_connector_boxtal();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    RETURN $pkg.header.id = "boxtal" AND $pkg.header.base_url = "https://{environment.api}"
        -- Production par défaut ; environnement de test : hôtes écrits dans le paquet
        AND $pkg.header.address_labels.environment == { source: "config", default: "production", hosts: { production: { api: "api.boxtal.com" }, sandbox: { api: "api.boxtal.build" } } }
        AND $pkg.header.hosts == { exact: ["api.boxtal.build", "api.boxtal.com"], suffixes: [] }
        AND $pkg.header.categories == ["logistics"]
        AND $pkg.header.auth == [{ kind: "basic", apply: "basic" }]
        AND $pkg.header.test.operation = "content_category_list" AND $pkg.header.whoami IS NONE
        AND $pkg.header.triggers IS NONE
        AND array::sort($pkg.header.services.id) == ["parcel_points", "shipping_orders"]
        AND array::sort($pkg.operations.id) == ["content_category_list", "parcel_point_list_by_network", "parcel_point_list_by_offer", "shipping_order_cancel", "shipping_order_create", "shipping_order_get", "shipping_order_tracking_list"]
        -- Souscriptions aux webhooks (clé de validation en entrée et en sortie) et jeton : absents
        AND array::all($pkg.operations, |$o| $o.http.path[0] = "shipping" AND $o.errors == { style: "json_pointer", code: "/errors/0/code" })
        AND array::filter($pkg.operations, |$o| $o.effect = "write").id == ["shipping_order_create", "shipping_order_cancel"]
        AND ($op("shipping_order_cancel")).http.method = "DELETE"
        AND ($op("content_category_list")).output == { pointer: "/content", key: "content_category" };
};

-- test: opérations déclarées : catégories de contenu, annulation, entrées refusées, erreurs
-- en tant que: runner
{
    LET $op = |$id: string| array::find(fn::test_connector_boxtal().operations, |$o| $o.id = $id);
    LET $categories = $op("content_category_list");
    LET $request = fn::connect_declared_request($categories, { input: { language: "fr" }, config: {}, account: {}, language: "fr" });
    LET $page = fn::connect_declared_response($categories, { response: { status: 200, headers: {}, body: { status: 200, timestamp: "2026-01-15T10:00:00+0100", content: [{ id: "content:v1:10120", label: "Livres" }] } }, input: { language: "fr" }, language: "fr" });
    LET $cancel = fn::connect_declared_request($op("shipping_order_cancel"), { input: { id: "commande-123" }, config: {}, account: {}, language: "fr" });
    LET $refused = fn::connect_declared_response($op("shipping_order_cancel"), { response: { status: 422, headers: {}, body: { status: 422, errors: [{ code: "ValidationException", parameters: [] }] } }, input: { id: "commande-123" }, language: "fr" });
    LET $expired = fn::connect_declared_response($categories, { response: { status: 401, headers: {}, body: {} }, input: {}, language: "fr" });
    RETURN $request.method = "GET" AND $request.path == ["shipping", "v3.1", "content-category"] AND $request.query.language = "fr"
        AND fn::connect_input_check({}, $categories.input).valid
        AND !fn::connect_input_check({ inconnu: 1 }, $categories.input).valid
        AND $page.ok AND $page.data.output == { content_category: [{ id: "content:v1:10120", label: "Livres" }] }
        AND $cancel.method = "DELETE" AND $cancel.path == ["shipping", "v3.1", "shipping-order", "commande-123"]
        AND !fn::connect_input_check({}, ($op("shipping_order_cancel")).input).valid
        AND !$refused.ok AND $refused.error.code = "CONNECT_REMOTE_REJECTED" AND $refused.error.details.provider_code = "ValidationException"
        AND !$expired.ok AND $expired.error.code = "CONNECT_REMOTE_AUTH_FAILED";
};
