-- Fonctions propres du connecteur lightspeed_restaurant (CONNECTORS.md §8) : account_whoami (« qui
-- suis-je ») et sale_changes, déclencheur par interrogation.
--
-- Documentation du fournisseur : https://api-docs.lsk.lightspeed.app/ (« Get Businesses »,
-- « Get Sales » du service FinancialV2).
--
-- Fonctions pures seulement : ni écriture, ni lecture de table, ni http::*, ni secret
-- (liste blanche de ConnectorChecker, CONNECTORS.md).

DEFINE FUNCTION OVERWRITE fn::connect_op_lightspeed_restaurant_v0_error($p: object) -> object {
    LET $language = $p.language ?? "fr";
    LET $status = $p.response.status;
    LET $details = { status: $status };
    IF $status = 429 { RETURN fn::error_result("CONNECT_REMOTE_RATE_LIMITED", $language, $details); };
    IF $status = 401 { RETURN fn::error_result("CONNECT_REMOTE_AUTH_FAILED", $language, $details); };
    IF $status >= 500 { RETURN fn::error_result("CONNECT_REMOTE_UNAVAILABLE", $language, $details); };
    RETURN fn::error_result("CONNECT_REMOTE_REJECTED", $language, $details);
} COMMENT "Lightspeed Restaurant : erreur d'une réponse refusée, lue dans le statut (débit en 429, jeton refusé en 401, indisponibilité, autre refus) ; phrase du service jamais recopiée" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- account_whoami : essai et « qui suis-je »
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_lightspeed_restaurant_v0_account_whoami_request($p: object) -> object {
    RETURN { method: "GET", path: ["f", "data", "businesses"], query: { page: "0", size: "100" }, auth: "default" };
} COMMENT "Lightspeed Restaurant GET /f/data/businesses : construit la requête (aucune entrée)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_lightspeed_restaurant_v0_account_whoami_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_lightspeed_restaurant_v0_error($p); };
    LET $rows = $p.response.body._embedded.businessList;
    LET $main = $rows[0];
    IF !type::is_array($rows) OR !type::is_number($main.businessId) { RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 }); };
    LET $id = <string> <int> $main.businessId;
    LET $name = IF type::is_string($main.businessName) AND $main.businessName != "" { $main.businessName } ELSE { $id };
    LET $locations = array::map(array::flatten(array::map($rows, |$r| $r.businessLocations ?? [])), |$l| { id: <string> <int> ($l.blID ?? 0), name: $l.blName, timezone: $l.timezone });
    RETURN fn::result_ok({ output: { account_id: $id, account_label: $name, business_locations: $locations } });
} COMMENT "Lightspeed Restaurant GET /f/data/businesses : lit la réponse (première entreprise ouverte à la connexion : identifiant et nom ; établissements : identifiant, nom et fuseau, à recopier dans les autres opérations)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- sale_changes (déclencheur sales_polled)
-- ----------------------------------------------------------------------------
-- Curseur : date de clôture (timeClosed) la plus récente déjà vue. Relecture deux heures avant lui :
-- une tablette restée hors ligne envoie ses ventes en retard ; la clé écarte celles déjà signalées.
-- Le service refuse une période de plus de 365 jours : un curseur plus ancien repart à 364 jours.
-- Premier passage : les ventes de la veille, pour le curseur, rien signalé. Page : { token, top }.

DEFINE FUNCTION OVERWRITE fn::connect_op_lightspeed_restaurant_v0_sale_changes_request($p: object) -> object {
    LET $from = IF $p.input.cursor IS NONE { time::floor(time::now(), 1h) - 1d } ELSE { array::max([<datetime> $p.input.cursor - 2h, time::now() - 364d]) };
    LET $page = IF $p.page.token IS NONE { {} } ELSE { { nextPageToken: $p.page.token } };
    RETURN {
        method: "GET", path: ["f", "v2", "business-location", $p.input.business_location_id, "sales"],
        query: object::extend({ from: time::format($from, "%Y-%m-%dT%H:%M:%SZ"), pageSize: "100" }, $page), auth: "default"
    };
} COMMENT "Lightspeed Restaurant GET /f/v2/business-location/{id}/sales : construit la requête ({ input : business_location_id, cursor (timeClosed le plus récent vu ; absent : premier passage) ; page : { token, top } })" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_lightspeed_restaurant_v0_sale_changes_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_lightspeed_restaurant_v0_error($p); };
    LET $rows = $p.response.body.sales;
    IF !type::is_array($rows) OR !array::all($rows, |$r| type::is_string($r.accountFiscId) AND fn::validation_iso8601($r.timeClosed, true).valid AND string::trim($r.timeClosed) = $r.timeClosed AND string::ends_with($r.timeClosed, "Z")) {
        RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 });
    };
    LET $known = $p.page.top ?? $p.input.cursor;
    LET $top = array::max(array::concat(IF $known IS NONE { [] } ELSE { [$known] }, $rows.timeClosed));
    LET $items = IF $p.input.cursor IS NONE { [] } ELSE { array::map($rows, |$r| {
        key: $r.accountFiscId + "|" + ($r.type ?? "SALE") + "|" + $r.timeClosed,
        type: IF $r.type IS NONE OR $r.type = "SALE" { "sale.closed" } ELSE { "sale." + string::lowercase($r.type) },
        data: { account_reference: $r.accountReference, account_id: $r.accountFiscId, receipt_id: $r.receiptId, type: $r.type, cancelled: $r.cancelled, table_number: $r.tableNumber, order_profile_code: $r.accountProfileCode, covers: $r.nbCovers, dine_in: $r.dineIn, opened_at: $r.timeOfOpening, closed_at: $r.timeClosed }
    }) };
    LET $following = $p.response.body.nextPageToken;
    IF type::is_string($following) AND $following != "" AND !array::is_empty($rows) {
        IF $following = $p.page.token { RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 }); };
        RETURN fn::result_ok({ output: { items: $items }, next: { token: $following, top: $top } });
    };
    RETURN fn::result_ok({ output: { items: $items, cursor: $top ?? time::format(time::now() - 1d, "%Y-%m-%dT%H:%M:%SZ") } });
} COMMENT "Lightspeed Restaurant GET /f/v2/business-location/{id}/sales : lit la réponse (clé = addition, sorte et clôture ; identifiants, sorte, table, couverts et dates, ni client, ni nom d'équipier, ni montant ; page suivante { token, top } ; curseur = timeClosed le plus récent, à la dernière page)" PERMISSIONS FULL;
