-- Fonctions propres du connecteur lightspeed_retail (CONNECTORS.md §8) : account_whoami (« qui
-- suis-je ») et sale_changes, déclencheur par interrogation.
--
-- Documentation du fournisseur : https://x-series-api.lightspeedhq.com/reference (« Get information
-- about this retailer », « List Sales », « Search for resources ») et https://x-series-api.lightspeedhq.com/docs/pagination.
--
-- Fonctions pures seulement : ni écriture, ni lecture de table, ni http::*, ni secret
-- (liste blanche de ConnectorChecker, CONNECTORS.md).

DEFINE FUNCTION OVERWRITE fn::connect_op_lightspeed_retail_v0_error($p: object) -> object {
    LET $language = $p.language ?? "fr";
    LET $status = $p.response.status;
    LET $details = { status: $status };
    IF $status = 429 { RETURN fn::error_result("CONNECT_REMOTE_RATE_LIMITED", $language, $details); };
    IF $status = 401 { RETURN fn::error_result("CONNECT_REMOTE_AUTH_FAILED", $language, $details); };
    IF $status >= 500 { RETURN fn::error_result("CONNECT_REMOTE_UNAVAILABLE", $language, $details); };
    RETURN fn::error_result("CONNECT_REMOTE_REJECTED", $language, $details);
} COMMENT "Lightspeed Retail : erreur d'une réponse refusée, lue dans le statut (débit en 429, jeton refusé en 401, indisponibilité, autre refus) ; phrase du service jamais recopiée" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- account_whoami : essai et « qui suis-je »
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_lightspeed_retail_v0_account_whoami_request($p: object) -> object {
    RETURN { method: "GET", path: ["retailer"], auth: "default" };
} COMMENT "Lightspeed Retail GET /retailer : construit la requête (aucune entrée)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_lightspeed_retail_v0_account_whoami_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_lightspeed_retail_v0_error($p); };
    LET $data = $p.response.body.data;
    IF !type::is_string($data.id) OR $data.id = "" { RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 }); };
    LET $label = IF type::is_string($data.name) AND $data.name != "" { $data.name } ELSE { $data.domain_prefix ?? $data.id };
    RETURN fn::result_ok({ output: { account_id: $data.id, account_label: $label, domain_prefix: $data.domain_prefix, currency: $data.currency.code, timezone: $data.timezone, country: $data.country } });
} COMMENT "Lightspeed Retail GET /retailer : lit la réponse (identifiant, nom, préfixe, devise, fuseau et pays de l'entreprise seulement)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- sale_changes (déclencheur sales_polled)
-- ----------------------------------------------------------------------------
-- Curseur : « version » la plus haute déjà vue. Ce compteur unique du service monte à chaque
-- modification : les ventes lues ensuite (after) sont exactement celles qui ont changé depuis.
-- Premier passage : une seule vente rendue par la recherche, pour le curseur ; la seconde lecture,
-- silencieuse elle aussi, avance jusqu'à la dernière version. Fin : page vide.

DEFINE FUNCTION OVERWRITE fn::connect_op_lightspeed_retail_v0_sale_changes_request($p: object) -> object {
    LET $outlet = IF $p.input.outlet_id IS NONE { {} } ELSE { { outlet_id: $p.input.outlet_id } };
    IF $p.input.cursor IS NONE {
        RETURN { method: "GET", path: ["search"], query: object::extend({ type: "sales", page_size: "1", deleted: "1" }, $outlet), auth: "default" };
    };
    RETURN { method: "GET", path: ["sales"], query: object::extend({ after: $p.page.after ?? $p.input.cursor, page_size: "200" }, $outlet), auth: "default" };
} COMMENT "Lightspeed Retail GET /sales : construit la requête ({ input : cursor (version la plus haute vue ; absent : premier passage, GET /search), outlet_id facultatif ; page : { after } })" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_lightspeed_retail_v0_sale_changes_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_lightspeed_retail_v0_error($p); };
    LET $rows = $p.response.body.data;
    IF !type::is_array($rows) OR !array::all($rows, |$r| type::is_string($r.id) AND type::is_int($r._metadata.version)) {
        RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 });
    };
    LET $since = $p.page.after ?? $p.input.cursor;
    IF array::is_empty($rows) { RETURN fn::result_ok({ output: { items: [], cursor: $since ?? "0" } }); };
    LET $top = <string> array::max($rows._metadata.version);
    IF $p.input.cursor IS NONE { RETURN fn::result_ok({ output: { items: [], cursor: $top } }); };
    -- Une page qui n'avance pas se relirait sans fin
    IF <int> $top <= <int> $since { RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 }); };
    LET $items = array::map($rows, |$r| {
        key: $r.id + "|" + <string> $r._metadata.version,
        type: IF $r.deleted_at IS NOT NONE AND $r.deleted_at IS NOT NULL { "sale.deleted" } ELSE IF $r.state IN ["closed", "parked", "pending", "voided"] { "sale." + $r.state } ELSE { "sale.updated" },
        data: { id: $r.id, state: $r.state, attributes: $r.attributes, is_return: $r.return.is_return, original_sale_id: $r.return.original_sale_id, customer_id: $r.customer_id, outlet_id: $r.source.outlet_id, register_id: $r.source.register_id, total: $r.totals.price_incl_tax, date: $r.date, created_at: $r.created_at, updated_at: $r.updated_at }
    });
    RETURN fn::result_ok({ output: { items: $items }, next: { after: $top } });
} COMMENT "Lightspeed Retail GET /sales : lit la réponse (clé = identifiant et version ; identifiants, état, total et dates de la vente, ni nom de client, ni note, ni paiement ; page suivante { after } ; curseur = version la plus haute, sur la page vide qui termine)" PERMISSIONS FULL;
