-- Fonctions propres du connecteur innovorder (CONNECTORS.md §8) : account_whoami (« qui suis-je ») et
-- order_changes, déclencheur par interrogation.
--
-- Documentation du fournisseur : https://developers.innovorder.io/ (« User Profile & Roles »,
-- « Retrieve Orders »).
--
-- Fonctions pures seulement : ni écriture, ni lecture de table, ni http::*, ni secret
-- (liste blanche de ConnectorChecker, CONNECTORS.md).

DEFINE FUNCTION OVERWRITE fn::connect_op_innovorder_v0_error($p: object) -> object {
    LET $language = $p.language ?? "fr";
    LET $status = $p.response.status;
    LET $details = { status: $status };
    IF $status = 429 { RETURN fn::error_result("CONNECT_REMOTE_RATE_LIMITED", $language, $details); };
    IF $status = 401 { RETURN fn::error_result("CONNECT_REMOTE_AUTH_FAILED", $language, $details); };
    IF $status >= 500 { RETURN fn::error_result("CONNECT_REMOTE_UNAVAILABLE", $language, $details); };
    RETURN fn::error_result("CONNECT_REMOTE_REJECTED", $language, $details);
} COMMENT "Innovorder : erreur d'une réponse refusée, lue dans le statut (débit en 429, jeton refusé en 401, indisponibilité, autre refus) ; phrase du service jamais recopiée" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- account_whoami : essai et « qui suis-je »
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_innovorder_v0_account_whoami_request($p: object) -> object {
    RETURN { method: "GET", path: ["oauth", "me"], auth: "default" };
} COMMENT "Innovorder GET /oauth/me : construit la requête (aucune entrée)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_innovorder_v0_account_whoami_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_innovorder_v0_error($p); };
    LET $data = $p.response.body.data;
    IF !type::is_number($data.userId) { RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 }); };
    LET $brands = array::map($data.brands ?? [], |$b| { id: $b.brandId, name: $b.name });
    LET $places = array::map($data.restaurants ?? [], |$r| { id: $r.restaurantId, name: $r.name, brand_id: $r.brandId });
    LET $main = IF $data.role = "restaurant" { $places[0].name } ELSE { $brands[0].name };
    LET $id = <string> <int> $data.userId;
    RETURN fn::result_ok({ output: {
        account_id: $id, account_label: IF type::is_string($main) AND $main != "" { $main } ELSE { $id },
        role: $data.role, brands: $brands, restaurants: $places
    } });
} COMMENT "Innovorder GET /oauth/me : lit la réponse (identifiant du compte d'intégration, première enseigne ou premier restaurant pour nom ; rôle, enseignes et restaurants ouverts au compte, à recopier dans les autres opérations ; ni nom ni adresse de la personne)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- order_changes (déclencheur orders_polled)
-- ----------------------------------------------------------------------------
-- Curseur : date de dernière modification (lastUpdateDate) la plus récente déjà vue ; borne inclusive.
-- Relecture une heure avant lui, pour une caisse restée hors ligne ; la clé (commande et date) écarte
-- ce qui est déjà signalé. Pages : même borne de départ pour toute la passe, tri du plus ancien au plus
-- récent (une commande modifiée pendant la passe vient à la fin), rang avancé de la taille demandée
-- jusqu'à data.count. Le service compte rang et total avant de réunir les versions d'une même commande :
-- une page peut donc rendre moins de 100 commandes, ou aucune, sans être la dernière (guide « Sales &
-- Catalog Sync »). Premier passage : la commande la plus récente, pour sa date.
-- Page : { from, offset, top }.

DEFINE FUNCTION OVERWRITE fn::connect_op_innovorder_v0_order_changes_request($p: object) -> object {
    LET $scope = { restaurantId: <string> $p.input.restaurant_id };
    LET $query = IF $p.input.cursor IS NONE { { order: "-lastUpdateDate", limit: "1" } } ELSE { {
        ticketStartDate: $p.page.from ?? time::format(<datetime> $p.input.cursor - 1h, "%Y-%m-%dT%H:%M:%S%.3fZ"),
        order: "lastUpdateDate", limit: "100", offset: <string> ($p.page.offset ?? 0)
    } };
    RETURN { method: "GET", path: ["v1", "orders"], query: object::extend($scope, $query), auth: "default" };
} COMMENT "Innovorder GET /v1/orders : construit la requête ({ input : restaurant_id, cursor (lastUpdateDate le plus récent vu ; absent : premier passage) ; page : { from, offset, top } })" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_innovorder_v0_order_changes_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_innovorder_v0_error($p); };
    LET $rows = $p.response.body.data.omnichannelOrders;
    IF !type::is_array($rows) OR !array::all($rows, |$r| (type::is_string($r.omnichannelOrderId) OR type::is_number($r.omnichannelOrderId)) AND fn::validation_iso8601($r.lastUpdateDate, true).valid AND string::trim($r.lastUpdateDate) = $r.lastUpdateDate AND string::ends_with($r.lastUpdateDate, "Z")) {
        RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 });
    };
    LET $count = $p.response.body.data.count;
    IF !type::is_number($count) { RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 }); };
    LET $known = $p.page.top ?? $p.input.cursor;
    LET $top = array::max(array::concat(IF $known IS NONE { [] } ELSE { [$known] }, $rows.lastUpdateDate));
    IF $p.input.cursor IS NONE {
        RETURN fn::result_ok({ output: { items: [], cursor: $top ?? time::format(time::now(), "%Y-%m-%dT%H:%M:%S%.3fZ") } });
    };
    LET $items = array::map($rows, |$r| {
        key: <string> $r.omnichannelOrderId + "|" + $r.lastUpdateDate, type: "order.changed",
        data: { order_id: <string> $r.omnichannelOrderId, order_uuid: $r.orderUuid, restaurant_id: $r.restaurantId, status: $r.status, ticket_number: $r.ticketNumber, channel_id: $r.channelId, consumption_mode_id: $r.consumptionModeId, currency: $r.currency, total: $r.totalPriceWithTaxIncluded, started_at: $r.startDate, changed_at: $r.lastUpdateDate }
    });
    LET $offset = ($p.page.offset ?? 0) + 100;
    IF $offset < $count {
        LET $from = $p.page.from ?? time::format(<datetime> $p.input.cursor - 1h, "%Y-%m-%dT%H:%M:%S%.3fZ");
        RETURN fn::result_ok({ output: { items: $items }, next: { from: $from, offset: $offset, top: $top } });
    };
    RETURN fn::result_ok({ output: { items: $items, cursor: $top } });
} COMMENT "Innovorder GET /v1/orders : lit la réponse (clé = commande et date de modification ; identifiants, état, montant et dates, jamais le client ni l'adresse ; page suivante { from, offset, top } ; curseur = lastUpdateDate le plus récent, à la dernière page)" PERMISSIONS FULL;
