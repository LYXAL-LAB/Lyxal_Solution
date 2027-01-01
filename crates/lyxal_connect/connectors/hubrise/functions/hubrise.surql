-- Fonctions propres du connecteur hubrise (CONNECTORS.md §8) : account_whoami (« qui suis-je ») et
-- order_changes, déclencheur par interrogation.
--
-- Documentation du fournisseur : https://www.hubrise.com/developers/api/general-concepts (« Locations, Accounts
-- and Users », « Orders »).
--
-- Fonctions pures seulement : ni écriture, ni lecture de table, ni http::*, ni secret
-- (liste blanche de ConnectorChecker, CONNECTORS.md).

DEFINE FUNCTION OVERWRITE fn::connect_op_hubrise_v0_error($p: object) -> object {
    LET $language = $p.language ?? "fr";
    LET $status = $p.response.status;
    LET $details = { status: $status };
    IF $status = 429 { RETURN fn::error_result("CONNECT_REMOTE_RATE_LIMITED", $language, $details); };
    IF $status = 401 { RETURN fn::error_result("CONNECT_REMOTE_AUTH_FAILED", $language, $details); };
    IF $status >= 500 { RETURN fn::error_result("CONNECT_REMOTE_UNAVAILABLE", $language, $details); };
    RETURN fn::error_result("CONNECT_REMOTE_REJECTED", $language, $details);
} COMMENT "HubRise : erreur d'une réponse refusée, lue dans le statut (débit en 429, jeton refusé en 401, indisponibilité, autre refus) ; phrase du service jamais recopiée" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- account_whoami : essai et « qui suis-je »
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_hubrise_v0_account_whoami_request($p: object) -> object {
    RETURN { method: "GET", path: ["location"], auth: "default" };
} COMMENT "HubRise GET /location : construit la requête (aucune entrée)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_hubrise_v0_account_whoami_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_hubrise_v0_error($p); };
    LET $place = $p.response.body;
    IF !type::is_string($place.id) { RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 }); };
    LET $names = array::filter([$place.account.name, $place.name], |$n| type::is_string($n) AND $n != "");
    RETURN fn::result_ok({ output: {
        account_id: $place.id, account_label: IF array::len($names) > 0 { array::join($names, " — ") } ELSE { $place.id },
        hubrise_account_id: $place.account.id, currency: $place.account.currency, timezone: $place.timezone.name
    } });
} COMMENT "HubRise GET /location : lit la réponse (établissement connecté : identifiant, « compte — établissement » pour nom, compte HubRise, devise et fuseau)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- order_changes (déclencheur orders_polled)
-- ----------------------------------------------------------------------------
-- Le service ne filtre que sur la date de création (« after », comprise) : le déclencheur signale les
-- commandes nouvelles, pas leurs changements d'état. Curseur : created_at le plus récent déjà vu, en
-- UTC. Relecture dix minutes avant lui ; la clé (identifiant de la commande) écarte ce qui est déjà
-- signalé. Premier passage : commandes de la veille, lues pour leur date seulement (l'ordre de la
-- liste n'est pas documenté). Page : { cursor (en-tête x-cursor-next), from, top }.

DEFINE FUNCTION OVERWRITE fn::connect_op_hubrise_v0_order_changes_request($p: object) -> object {
    LET $from = $p.page.from ?? IF $p.input.cursor IS NONE { time::floor(time::now(), 1h) - 1d } ELSE { <datetime> $p.input.cursor - 10m };
    LET $query = { after: time::format(<datetime> $from, "%Y-%m-%dT%H:%M:%SZ"), count: "100" };
    RETURN {
        method: "GET", path: ["location", "orders"], auth: "default",
        query: IF $p.page.cursor IS NONE { $query } ELSE { object::extend($query, { cursor: $p.page.cursor }) }
    };
} COMMENT "HubRise GET /location/orders : construit la requête ({ input : cursor (created_at le plus récent vu ; absent : premier passage) ; page : { cursor, from, top } })" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_hubrise_v0_order_changes_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_hubrise_v0_error($p); };
    LET $rows = $p.response.body;
    IF !type::is_array($rows) OR !array::all($rows, |$r| type::is_string($r.id) AND fn::validation_iso8601($r.created_at, true).valid AND string::trim($r.created_at) = $r.created_at) {
        RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 });
    };
    LET $known = $p.page.top ?? $p.input.cursor;
    LET $dates = array::map($rows, |$r| time::format(<datetime> $r.created_at, "%Y-%m-%dT%H:%M:%SZ"));
    LET $top = array::max(array::concat(IF $known IS NONE { [] } ELSE { [$known] }, $dates));
    LET $items = IF $p.input.cursor IS NONE { [] } ELSE { array::map($rows, |$r| {
        key: $r.id, type: "order.created",
        data: { order_id: $r.id, location_id: $r.location_id, ref: $r.ref, status: $r.status, service_type: $r.service_type, channel: $r.channel, created_by: $r.created_by, created_at: $r.created_at, expected_time: $r.expected_time, total: $r.total }
    }) };
    LET $following = $p.response.headers["x-cursor-next"];
    IF type::is_string($following) AND $following != "" {
        IF $following = $p.page.cursor { RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 }); };
        LET $from = $p.page.from ?? IF $p.input.cursor IS NONE { <string> (time::floor(time::now(), 1h) - 1d) } ELSE { <string> (<datetime> $p.input.cursor - 10m) };
        RETURN fn::result_ok({ output: { items: $items }, next: IF $top IS NONE { { cursor: $following, from: $from } } ELSE { { cursor: $following, from: $from, top: $top } } });
    };
    RETURN fn::result_ok({ output: { items: $items, cursor: $top ?? time::format(time::now(), "%Y-%m-%dT%H:%M:%SZ") } });
} COMMENT "HubRise GET /location/orders : lit la réponse (clé = commande ; identifiants, état, montant et dates, jamais le client ; page suivante { cursor, from, top } tant que x-cursor-next est rendu ; curseur = created_at le plus récent, à la dernière page)" PERMISSIONS FULL;
