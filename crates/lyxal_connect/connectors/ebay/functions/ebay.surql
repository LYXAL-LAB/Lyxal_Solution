-- Fonctions propres du connecteur ebay (CONNECTORS.md §8) : compte connecté, écritures de prix et de
-- quantité dont le refus est rendu dans un 200 ou un 207, et order_changes, déclencheur par
-- interrogation.
--
-- Documentation du fournisseur : https://developer.ebay.com/docs (« Identity API », « Inventory API »,
-- « Fulfillment API »).
--
-- Fonctions pures seulement : ni écriture, ni lecture de table, ni http::*, ni secret
-- (liste blanche de ConnectorChecker, CONNECTORS.md).

DEFINE FUNCTION OVERWRITE fn::connect_op_ebay_v0_error($p: object) -> object {
    LET $language = $p.language ?? "fr";
    LET $status = $p.response.status;
    LET $code = $p.response.body.errors[0].errorId;
    LET $details = IF fn::validation_integer($code).valid { { status: $status, provider_code: <string> $code } } ELSE { { status: $status } };
    IF $status = 429 { RETURN fn::error_result("CONNECT_REMOTE_RATE_LIMITED", $language, $details); };
    IF $status = 401 { RETURN fn::error_result("CONNECT_REMOTE_AUTH_FAILED", $language, $details); };
    IF $status >= 500 { RETURN fn::error_result("CONNECT_REMOTE_UNAVAILABLE", $language, $details); };
    RETURN fn::error_result("CONNECT_REMOTE_REJECTED", $language, $details);
} COMMENT "eBay : erreur d'une réponse refusée, lue dans le statut (débit en 429, jeton refusé en 401, indisponibilité, autre refus) et le numéro d'erreur du service ; phrase du service jamais recopiée" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_ebay_v0_user_whoami_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_ebay_v0_error($p); };
    LET $id = fn::validation_required_string($p.response.body.userId, 1, 128);
    IF !$id.valid { RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 }); };
    LET $name = fn::validation_required_string($p.response.body.username, 1, 200);
    RETURN fn::result_ok({ output: { account_id: $id.value, account_label: IF $name.valid { $name.value } ELSE { $id.value } } });
} COMMENT "eBay GET /commerce/identity/v1/user/ : lit la réponse (identifiant immuable du compte ; libellé : son pseudonyme, sinon l'identifiant ; ni nom, ni adresse, ni téléphone)" PERMISSIONS FULL;

-- Une offre ou un article par appel : une seule réponse attendue, et tout élément refusé est un refus.
DEFINE FUNCTION OVERWRITE fn::connect_op_ebay_v0_bulk_result($p: object) -> object {
    LET $status = $p.response.status;
    IF $status < 200 OR $status > 299 { RETURN fn::connect_op_ebay_v0_error($p); };
    LET $language = $p.language ?? "fr";
    LET $rows = $p.response.body.responses;
    IF !type::is_array($rows) OR array::is_empty($rows) OR !array::all($rows, |$r| type::is_int($r.statusCode)) {
        IF type::is_array($p.response.body.errors) { RETURN fn::connect_op_ebay_v0_error({ response: { status: 400, body: $p.response.body }, language: $language }); };
        RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $language, { status: $status });
    };
    LET $refused = array::find($rows, |$r| $r.statusCode < 200 OR $r.statusCode > 299 OR (type::is_array($r.errors) AND !array::is_empty($r.errors)));
    IF $refused IS NOT NONE {
        LET $code = $refused.errors[0].errorId;
        RETURN fn::error_result("CONNECT_REMOTE_REJECTED", $language, IF fn::validation_integer($code).valid { { status: $status, provider_code: <string> $code } } ELSE { { status: $status } });
    };
    RETURN fn::result_ok({ output: { offer_id: $rows[0].offerId ?? NULL, sku: $rows[0].sku } });
} COMMENT "eBay POST /sell/inventory/v1/bulk_update_price_quantity : lit la réponse d'un seul élément (refus rendu dans un 200 ou un 207 lu comme un refus, avec le numéro d'erreur du service)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_ebay_v0_price_quantity_update_response($p: object) -> object {
    RETURN fn::connect_op_ebay_v0_bulk_result($p);
} COMMENT "eBay POST /sell/inventory/v1/bulk_update_price_quantity : réponse de la modification du prix ou de la quantité d'une offre" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_ebay_v0_stock_quantity_update_response($p: object) -> object {
    RETURN fn::connect_op_ebay_v0_bulk_result($p);
} COMMENT "eBay POST /sell/inventory/v1/bulk_update_price_quantity : réponse de la modification de la quantité en stock d'un article" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- order_changes (déclencheur orders_polled)
-- ----------------------------------------------------------------------------
-- Curseur : date de modification la plus récente déjà vue. Relecture dix minutes avant lui ; la clé
-- (commande et date de modification) écarte ce qui a déjà été signalé. Premier passage : commandes
-- modifiées depuis la veille, pour le curseur, rien signalé. Page : { offset, top }.

DEFINE FUNCTION OVERWRITE fn::connect_op_ebay_v0_order_changes_request($p: object) -> object {
    LET $from = IF $p.input.cursor IS NONE { time::floor(time::now(), 1h) - 1d } ELSE { <datetime> $p.input.cursor - 10m };
    RETURN {
        method: "GET", path: ["sell", "fulfillment", "v1", "order"],
        query: {
            filter: "lastmodifieddate:[" + time::format($from, "%Y-%m-%dT%H:%M:%S%.3fZ") + "..]",
            limit: "200", offset: <string> ($p.page.offset ?? 0)
        },
        auth: "default"
    };
} COMMENT "eBay GET /sell/fulfillment/v1/order : construit la requête ({ input : cursor (date de modification la plus récente vue ; absent : premier passage) ; page : { offset, top } })" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_ebay_v0_order_changes_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_ebay_v0_error($p); };
    LET $rows = $p.response.body.orders ?? [];
    IF !type::is_array($rows) OR ($p.response.body.orders IS NONE AND $p.response.body.total != 0)
        OR !array::all($rows, |$r| type::is_string($r.orderId) AND type::is_string($r.lastModifiedDate) AND fn::validation_iso8601($r.lastModifiedDate, true).value = $r.lastModifiedDate AND string::ends_with($r.lastModifiedDate, "Z")) {
        RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 });
    };
    LET $known = $p.page.top ?? $p.input.cursor;
    LET $dates = array::concat(IF $known IS NONE { [] } ELSE { [<datetime> $known] }, array::map($rows, |$r| <datetime> $r.lastModifiedDate));
    LET $top = IF array::is_empty($dates) { NONE } ELSE { time::format(array::max($dates), "%Y-%m-%dT%H:%M:%S%.3fZ") };
    LET $items = IF $p.input.cursor IS NONE { [] } ELSE { array::map($rows, |$r| {
        key: $r.orderId + "|" + $r.lastModifiedDate,
        type: "order.changed",
        data: { order_id: $r.orderId, fulfillment_status: $r.orderFulfillmentStatus, payment_status: $r.orderPaymentStatus, cancel_state: $r.cancelStatus.cancelState, total: $r.pricingSummary.total.value, currency: $r.pricingSummary.total.currency, created_at: $r.creationDate, updated_at: $r.lastModifiedDate }
    }) };
    LET $following = $p.response.body.next;
    IF type::is_string($following) AND $following != "" AND !array::is_empty($rows) {
        RETURN fn::result_ok({ output: { items: $items }, next: { offset: ($p.page.offset ?? 0) + 200, top: $top } });
    };
    RETURN fn::result_ok({ output: { items: $items, cursor: $top ?? time::format(time::now() - 1d, "%Y-%m-%dT%H:%M:%S%.3fZ") } });
} COMMENT "eBay GET /sell/fulfillment/v1/order : lit la réponse (clé = commande et date de modification ; états, montant et dates, ni acheteur, ni adresse ; page suivante { offset, top } ; curseur = date de modification la plus récente, à la dernière page)" PERMISSIONS FULL;
