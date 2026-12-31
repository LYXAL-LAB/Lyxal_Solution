-- Fonctions propres du connecteur lengow (CONNECTORS.md §8) : réponse de l'écriture d'un produit, dont le
-- refus est rendu dans un 207, et order_changes, déclencheur par interrogation.
--
-- Documentation du fournisseur : https://api.lengow.io/docs/ (« Orders », « Catalogues »).
--
-- Fonctions pures seulement : ni écriture, ni lecture de table, ni http::*, ni secret
-- (liste blanche de ConnectorChecker, CONNECTORS.md).

DEFINE FUNCTION OVERWRITE fn::connect_op_lengow_v0_error($p: object) -> object {
    LET $language = $p.language ?? "fr";
    LET $status = $p.response.status;
    LET $details = { status: $status };
    IF $status = 429 { RETURN fn::error_result("CONNECT_REMOTE_RATE_LIMITED", $language, $details); };
    IF $status = 401 { RETURN fn::error_result("CONNECT_REMOTE_AUTH_FAILED", $language, $details); };
    IF $status >= 500 { RETURN fn::error_result("CONNECT_REMOTE_UNAVAILABLE", $language, $details); };
    RETURN fn::error_result("CONNECT_REMOTE_REJECTED", $language, $details);
} COMMENT "Lengow : erreur d'une réponse refusée, lue dans le statut (débit en 429, jeton refusé en 401, indisponibilité, autre refus) ; phrase du service jamais recopiée" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_lengow_v0_product_upsert_response($p: object) -> object {
    LET $status = $p.response.status;
    IF $status < 200 OR $status > 299 { RETURN fn::connect_op_lengow_v0_error($p); };
    LET $body = $p.response.body;
    LET $row = IF type::is_array($body) { array::first($body) } ELSE { NONE };
    IF !type::is_string($row.status) { RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: $status }); };
    IF $row.status NOT IN ["created", "updated"] { RETURN fn::error_result("CONNECT_REMOTE_REJECTED", $p.language ?? "fr", { status: $status, provider_code: "PRODUCT_REJECTED" }); };
    RETURN fn::result_ok({ output: { product_id_value: $row.product_id_value, status: $row.status } });
} COMMENT "Lengow POST /v1.0/catalogues/{id}/products : lit la réponse (produit créé ou remplacé ; tout autre état rendu dans le 207 est un refus, sans recopier ses motifs)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- order_changes (déclencheur orders_polled)
-- ----------------------------------------------------------------------------
-- Curseur : date de mise à jour la plus récente déjà vue. Relecture dix minutes avant lui ; la clé
-- (place de marché, commande et date de mise à jour) écarte ce qui a déjà été signalé. Le service ne
-- rend par défaut que les commandes passées depuis sept jours : la date de commande est donc demandée
-- cent quatre-vingts jours en arrière. Premier passage : commandes mises à jour depuis la veille, pour
-- le curseur, rien signalé. Page : { number, top }.

DEFINE FUNCTION OVERWRITE fn::connect_op_lengow_v0_order_changes_request($p: object) -> object {
    LET $from = IF $p.input.cursor IS NONE { time::floor(time::now(), 1h) - 1d } ELSE { <datetime> $p.input.cursor - 10m };
    RETURN {
        method: "GET", path: ["v3.0", "orders"], trailing_slash: true,
        query: {
            account_id: <string> $p.input.account_id,
            updated_from: time::format($from, "%Y-%m-%dT%H:%M:%SZ"),
            marketplace_order_date_from: time::format($from - 180d, "%Y-%m-%dT%H:%M:%SZ"),
            page_size: "100", page: <string> ($p.page.number ?? 1)
        },
        auth: "default"
    };
} COMMENT "Lengow GET /v3.0/orders/ : construit la requête ({ input : account_id, cursor (date de mise à jour la plus récente vue ; absent : premier passage) ; page : { number, top } })" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_lengow_v0_order_changes_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_lengow_v0_error($p); };
    LET $rows = $p.response.body.results;
    IF !type::is_array($rows) OR !array::all($rows, |$r| type::is_string($r.marketplace) AND type::is_string($r.marketplace_order_id) AND fn::validation_regex($r.updated_at, "^[0-9]{4}-[0-9]{2}-[0-9]{2}T[0-9]{2}:[0-9]{2}:[0-9]{2}(\\.[0-9]{1,9})?(Z|[+-][0-9]{2}:[0-9]{2})$").valid) {
        RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 });
    };
    LET $known = $p.page.top ?? $p.input.cursor;
    LET $dates = array::concat(IF $known IS NONE { [] } ELSE { [<datetime> $known] }, array::map($rows, |$r| <datetime> $r.updated_at));
    LET $top = IF array::is_empty($dates) { NONE } ELSE { time::format(array::max($dates), "%Y-%m-%dT%H:%M:%S%.3fZ") };
    LET $items = IF $p.input.cursor IS NONE { [] } ELSE { array::map($rows, |$r| {
        key: $r.marketplace + "|" + $r.marketplace_order_id + "|" + $r.updated_at,
        type: "order.changed",
        data: { marketplace: $r.marketplace, marketplace_order_id: $r.marketplace_order_id, merchant_order_id: $r.merchant_order_id, lengow_status: $r.lengow_status, marketplace_status: $r.marketplace_status, total_order: $r.total_order, currency: $r.currency, ordered_at: $r.marketplace_order_date, updated_at: $r.updated_at }
    }) };
    LET $following = $p.response.body.next;
    IF type::is_string($following) AND $following != "" AND !array::is_empty($rows) {
        RETURN fn::result_ok({ output: { items: $items }, next: { number: ($p.page.number ?? 1) + 1, top: $top } });
    };
    RETURN fn::result_ok({ output: { items: $items, cursor: $top ?? time::format(time::now() - 1d, "%Y-%m-%dT%H:%M:%SZ") } });
} COMMENT "Lengow GET /v3.0/orders/ : lit la réponse (clé = place de marché, commande et date de mise à jour ; références, états, montant et dates, ni client, ni adresse ; page suivante { number, top } ; curseur = date de mise à jour la plus récente, à la dernière page)" PERMISSIONS FULL;
