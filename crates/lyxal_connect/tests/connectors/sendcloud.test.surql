-- lyxal-test: assertions
-- Connecteur sendcloud (lot C7 bis, logistique) : connecteur entièrement déclaré (aucune fonction
-- propre) ; API v3 de Sendcloud, connexion d'application OAuth 2.0 ou clés en Basic, listes à
-- curseur par l'en-tête Link, déclencheur webhook signé en HMAC-SHA256.
-- connecteurs: sendcloud
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : en-tête, moyens, débit, essai sans « qui suis-je », services, opérations, déclencheur
-- en tant que: runner
{
    LET $pkg = fn::test_connector_sendcloud();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    RETURN $pkg.header.id = "sendcloud" AND $pkg.header.base_url = "https://panel.sendcloud.sc/api/v3"
        AND $pkg.header.hosts == { exact: ["account.sendcloud.com", "panel.sendcloud.sc"], suffixes: [] }
        AND $pkg.header.categories == ["logistics"]
        AND $pkg.header.auth.kind == ["oauth2_client_credentials", "basic"]
        AND $pkg.header.auth[0].token_url = "https://account.sendcloud.com/oauth2/token" AND $pkg.header.auth[0].client_auth = "client_secret_basic"
        AND $pkg.header.auth[0].default_scopes == ["api"] AND $pkg.header.auth[1].apply = "basic"
        AND $pkg.header.rate_limit == { per_second: 1, level: "connection" }
        AND $pkg.header.test.operation = "organization_get" AND $pkg.header.whoami IS NONE
        AND array::len($pkg.header.services) = 16
        AND array::len($pkg.operations) = 119
        AND $pkg.operations.id CONTAINSALL ["shipment_announce", "shipment_cancel", "shipment_list", "order_label_create_sync", "return_create", "pickup_create", "service_point_list", "shipping_option_list", "parcel_document_get", "support_ticket_list", "organization_get"]
        -- Secrets en entrée (contrats transporteurs, connexions de remise) et envois multipart : absents
        AND !($pkg.operations.id CONTAINSANY ["contract_create", "contract_update", "event_connection_create", "event_connection_update", "event_connection_authorization"])
        -- Aucune portée fine exigée (jeton demandé avec la portée « api »)
        AND array::all($pkg.operations, |$o| $o.scopes IS NONE OR $o.scopes == [])
        -- Listes à curseur par l'en-tête Link ; retours : adresses du corps jamais suivies
        AND ($op("shipment_list")).pagination == { style: "link_header" }
        AND ($op("return_list")).pagination IS NONE AND ($op("return_list")).output IS NONE
        -- POST qui ne font que lire
        AND ($op("shipping_option_list")).http.method = "POST" AND ($op("shipping_option_list")).effect = "read"
        AND ($op("address_validate")).effect = "read" AND ($op("return_validate")).effect = "read"
        AND array::len(array::filter($pkg.operations, |$o| $o.effect = "read")) = 66
        AND ($op("shipment_announce")).labels.fr = "Créer et annoncer une expédition"
        AND $pkg.header.triggers == [{ id: "events", kind: "webhook_manual", verification: "hmac", signature: { header: "sendcloud-signature" }, secret: "supplied", event_type: "/action", labels: { name: "connect.sendcloud.events" } }];
};

-- test: opérations déclarées : annulation d'une expédition, liste des expéditions, entrées refusées, erreurs
-- en tant que: runner
{
    LET $op = |$id: string| array::find(fn::test_connector_sendcloud().operations, |$o| $o.id = $id);
    LET $cancel = fn::connect_declared_request($op("shipment_cancel"), { input: { id: "exp-123" }, config: {}, account: {}, language: "fr" });
    LET $list = $op("shipment_list");
    LET $entries = { order_number: "CMD-1", page_size: 10 };
    LET $request = fn::connect_declared_request($list, { input: $entries, config: {}, account: {}, language: "fr" });
    LET $page = fn::connect_declared_response($list, { response: { status: 200, headers: {}, body: { data: [{ id: "exp-123" }] } }, input: $entries, language: "fr" });
    LET $document = fn::connect_declared_request($op("parcel_document_get"), { input: { id: 12, type: "label", paper_size: "A6" }, config: {}, account: {}, language: "fr" });
    LET $limited = fn::connect_declared_response($list, { response: { status: 429, headers: {}, body: {} }, input: $entries, language: "fr" });
    LET $expired = fn::connect_declared_response($list, { response: { status: 401, headers: {}, body: {} }, input: $entries, language: "fr" });
    LET $missing = fn::connect_declared_response($op("shipment_cancel"), { response: { status: 404, headers: {}, body: { errors: [{ code: "not_found" }] } }, input: { id: "exp-123" }, language: "fr" });
    RETURN $cancel.method = "POST" AND $cancel.path == ["shipments", "exp-123", "cancel"]
        AND fn::connect_input_check({ id: "exp-123" }, ($op("shipment_cancel")).input).valid
        AND !fn::connect_input_check({}, ($op("shipment_cancel")).input).valid
        AND !fn::connect_input_check({ id: "exp-123", inconnu: 1 }, ($op("shipment_cancel")).input).valid
        AND $request.method = "GET" AND $request.path == ["shipments"] AND $request.query.order_number = "CMD-1" AND $request.query.page_size = "10"
        AND fn::connect_input_check($entries, $list.input).valid
        AND $page.ok AND $page.data.output == { shipments: [{ id: "exp-123" }] }
        AND $document.method = "GET" AND $document.path == ["parcels", "12", "documents", "label"] AND $document.query.paper_size = "A6"
        AND !fn::connect_input_check({ id: 12, type: "facture" }, ($op("parcel_document_get")).input).valid
        AND !$limited.ok AND $limited.error.code = "CONNECT_REMOTE_RATE_LIMITED"
        AND !$expired.ok AND $expired.error.code = "CONNECT_REMOTE_AUTH_FAILED"
        AND !$missing.ok AND $missing.error.code = "CONNECT_REMOTE_REJECTED";
};
