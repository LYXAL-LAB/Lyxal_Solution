-- Fonctions propres du connecteur back_market (CONNECTORS.md §8) : order_changes, déclencheur par
-- interrogation.
--
-- Documentation du fournisseur : https://api.backmarket.dev/ (« Orders »).
--
-- Fonctions pures seulement : ni écriture, ni lecture de table, ni http::*, ni secret
-- (liste blanche de ConnectorChecker, CONNECTORS.md).

DEFINE FUNCTION OVERWRITE fn::connect_op_back_market_v0_error($p: object) -> object {
    LET $language = $p.language ?? "fr";
    LET $status = $p.response.status;
    LET $details = { status: $status };
    IF $status = 429 { RETURN fn::error_result("CONNECT_REMOTE_RATE_LIMITED", $language, $details); };
    IF $status = 401 { RETURN fn::error_result("CONNECT_REMOTE_AUTH_FAILED", $language, $details); };
    IF $status >= 500 { RETURN fn::error_result("CONNECT_REMOTE_UNAVAILABLE", $language, $details); };
    RETURN fn::error_result("CONNECT_REMOTE_REJECTED", $language, $details);
} COMMENT "Back Market : erreur d'une réponse refusée, lue dans le statut (débit en 429, jeton refusé en 401, indisponibilité, autre refus) ; phrase du service jamais recopiée" PERMISSIONS FULL;

-- Date de Back Market : fuseau écrit ou absent (temps universel alors), illisible : NONE
DEFINE FUNCTION OVERWRITE fn::connect_op_back_market_v0_date($text: any) -> option<datetime> {
    IF !type::is_string($text) OR !fn::validation_regex($text, "^[0-9]{4}-[0-9]{2}-[0-9]{2}T[0-9]{2}:[0-9]{2}:[0-9]{2}(\\.[0-9]{1,9})?(Z|[+-][0-9]{2}:[0-9]{2})?$").valid { RETURN NONE; };
    LET $zoned = fn::validation_regex($text, "(Z|[+-][0-9]{2}:[0-9]{2})$").valid;
    LET $date = fn::validation_iso8601(IF $zoned { $text } ELSE { $text + "Z" }, true);
    RETURN IF $date.valid { <datetime> $date.value } ELSE { NONE };
} COMMENT "Back Market : date d'une commande, en temps universel quand le fuseau manque ; NONE si elle est illisible" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- order_changes (déclencheur orders_polled)
-- ----------------------------------------------------------------------------
-- Curseur : date de modification la plus récente déjà vue. Relecture dix minutes avant lui ; la clé
-- (commande, état et date de modification) écarte ce qui a déjà été signalé. Premier passage : les
-- commandes modifiées depuis la veille, pour le curseur, rien signalé. L'ordre de la liste n'est pas
-- documenté : le curseur n'avance qu'à la dernière page. Page : { number, top }.

DEFINE FUNCTION OVERWRITE fn::connect_op_back_market_v0_order_changes_request($p: object) -> object {
    LET $from = IF $p.input.cursor IS NONE { time::floor(time::now(), 1h) - 1d } ELSE { <datetime> $p.input.cursor - 10m };
    RETURN {
        method: "GET", path: ["ws", "orders"],
        query: { date_modification: time::format($from, "%Y-%m-%dT%H:%M:%SZ"), "page-size": "50", page: <string> ($p.page.number ?? 1) },
        auth: "default"
    };
} COMMENT "Back Market GET /ws/orders : construit la requête ({ input : cursor (date de modification la plus récente vue ; absent : premier passage) ; page : { number, top } })" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_back_market_v0_order_changes_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_back_market_v0_error($p); };
    LET $rows = $p.response.body.results;
    IF !type::is_array($rows) OR !array::all($rows, |$r| type::is_int($r.order_id) AND type::is_int($r.state) AND fn::connect_op_back_market_v0_date($r.date_modification) IS NOT NONE) {
        RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 });
    };
    LET $known = $p.page.top ?? $p.input.cursor;
    LET $dates = array::concat(IF $known IS NONE { [] } ELSE { [<datetime> $known] }, array::map($rows, |$r| fn::connect_op_back_market_v0_date($r.date_modification)));
    LET $top = IF array::is_empty($dates) { NONE } ELSE { time::format(array::max($dates), "%Y-%m-%dT%H:%M:%S%.3fZ") };
    LET $items = IF $p.input.cursor IS NONE { [] } ELSE { array::map($rows, |$r| {
        key: <string> $r.order_id + "|" + <string> $r.state + "|" + $r.date_modification,
        type: "order.changed",
        data: { order_id: $r.order_id, state: $r.state, country_code: $r.country_code, price: $r.price, shipping_price: $r.shipping_price, currency: $r.currency, delivery_mode: $r.delivery_mode, created_at: $r.date_creation, updated_at: $r.date_modification }
    }) };
    LET $following = $p.response.body.next;
    IF type::is_string($following) AND $following != "" AND !array::is_empty($rows) {
        RETURN fn::result_ok({ output: { items: $items }, next: { number: ($p.page.number ?? 1) + 1, top: $top } });
    };
    RETURN fn::result_ok({ output: { items: $items, cursor: $top ?? time::format(time::now() - 1d, "%Y-%m-%dT%H:%M:%SZ") } });
} COMMENT "Back Market GET /ws/orders : lit la réponse (clé = commande, état et date de modification ; identifiant, état, prix et dates, ni client, ni adresse ; page suivante { number, top } ; curseur = date de modification la plus récente, à la dernière page)" PERMISSIONS FULL;
