-- Fonctions propres du connecteur guesty (CONNECTORS.md §8) : account_whoami (« qui suis-je ») et
-- reservation_changes, déclencheur par interrogation.
--
-- Documentation du fournisseur : https://open-api-docs.guesty.com/reference (« Get account details »,
-- « Search Reservations », section « Incremental sync »).
--
-- Fonctions pures seulement : ni écriture, ni lecture de table, ni http::*, ni secret
-- (liste blanche de ConnectorChecker, CONNECTORS.md).

DEFINE FUNCTION OVERWRITE fn::connect_op_guesty_v0_error($p: object) -> object {
    LET $language = $p.language ?? "fr";
    LET $status = $p.response.status;
    LET $details = { status: $status };
    IF $status = 429 { RETURN fn::error_result("CONNECT_REMOTE_RATE_LIMITED", $language, $details); };
    IF $status = 401 { RETURN fn::error_result("CONNECT_REMOTE_AUTH_FAILED", $language, $details); };
    IF $status >= 500 { RETURN fn::error_result("CONNECT_REMOTE_UNAVAILABLE", $language, $details); };
    RETURN fn::error_result("CONNECT_REMOTE_REJECTED", $language, $details);
} COMMENT "Guesty : erreur d'une réponse refusée, lue dans le statut (débit en 429, jeton refusé en 401, indisponibilité, autre refus) ; phrase du service jamais recopiée" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- account_whoami : essai et « qui suis-je »
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_guesty_v0_account_whoami_request($p: object) -> object {
    RETURN { method: "GET", path: ["accounts", "me"], auth: "default" };
} COMMENT "Guesty GET /accounts/me : construit la requête (aucune entrée)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_guesty_v0_account_whoami_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_guesty_v0_error($p); };
    -- Le schéma publié dit « id », les autres objets du service portent « _id »
    LET $id = $p.response.body.id ?? $p.response.body._id;
    IF !type::is_string($id) OR $id = "" { RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 }); };
    LET $name = $p.response.body.name;
    RETURN fn::result_ok({ output: { account_id: $id, account_label: IF type::is_string($name) AND $name != "" { $name } ELSE { $id }, timezone: $p.response.body.timezone } });
} COMMENT "Guesty GET /accounts/me : lit la réponse (identifiant, nom et fuseau du compte seulement)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- reservation_changes (déclencheur reservations_polled)
-- ----------------------------------------------------------------------------
-- Curseur : lastUpdatedAt le plus récent déjà vu, relu inclus (« Incremental sync » de la
-- documentation). Lecture de la plus ancienne modification à la plus récente ; la page suivante
-- repart de la date de la dernière réservation lue, et non d'un rang : une réservation modifiée
-- pendant la lecture quitterait son rang et ferait sauter la suivante. Un rang ne sert qu'à l'intérieur
-- d'une même date, ou jusqu'à la fin de la passe dès qu'une page n'est pas dans l'ordre demandé.
-- Page : { since, skip }, et { top, unordered } dans ce dernier cas. Premier passage : la seule réservation modifiée le plus
-- récemment, pour le curseur, rien signalé.

DEFINE FUNCTION OVERWRITE fn::connect_op_guesty_v0_reservation_changes_request($p: object) -> object {
    LET $listing = IF $p.input.listing_id IS NONE { {} } ELSE { { "filter[listingId]": $p.input.listing_id } };
    LET $since = $p.page.since ?? $p.input.cursor;
    LET $read = IF $since IS NONE { { sort: "-lastUpdatedAt", limit: "1" } } ELSE {
        { sort: "lastUpdatedAt", limit: "100", skip: <string> ($p.page.skip ?? 0), "filter[lastUpdatedAt][gte]": $since }
    };
    RETURN { method: "GET", path: ["reservations-v3", "search"], query: object::extend($read, $listing), auth: "default" };
} COMMENT "Guesty GET /reservations-v3/search : construit la requête ({ input : cursor (lastUpdatedAt le plus récent vu ; absent : premier passage), listing_id facultatif ; page : { since, skip, top, unordered (ordre demandé ignoré par le service) } })" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_guesty_v0_reservation_changes_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_guesty_v0_error($p); };
    LET $rows = $p.response.body.results;
    IF !type::is_array($rows) OR !array::all($rows, |$r| type::is_string($r.reservationId) AND fn::validation_regex($r.lastUpdatedAt, "^[0-9]{4}-[0-9]{2}-[0-9]{2}T[0-9]{2}:[0-9]{2}:[0-9]{2}\\.[0-9]{3}Z$").valid AND fn::validation_iso8601($r.lastUpdatedAt, true).valid AND string::trim($r.lastUpdatedAt) = $r.lastUpdatedAt) {
        RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 });
    };
    LET $first = $p.input.cursor IS NONE;
    LET $since = $p.page.since ?? $p.input.cursor ?? "2000-01-01T00:00:00.000Z";
    LET $top = array::max(array::concat([$p.page.top ?? $since], $rows.lastUpdatedAt));
    LET $items = IF $first { [] } ELSE { array::map($rows, |$r| {
        key: $r.reservationId + "|" + $r.lastUpdatedAt,
        type: IF $r.status = "canceled" { "reservation.canceled" } ELSE { "reservation.updated" },
        data: { id: $r.reservationId, guest_id: $r.guestId, listing_id: $r.stay[0].unitId ?? $r.stay[0].unitTypeId, status: $r.status, source: $r.source, channel: $r.channel, check_in: $r.checkInDateLocalized, check_out: $r.checkOutDateLocalized, created_at: $r.createdAt, updated_at: $r.lastUpdatedAt }
    }) };
    IF !$first AND $p.response.body.pagination.hasMore = true AND !array::is_empty($rows) {
        -- Ordre ignoré une fois : par rang jusqu'à la fin de la passe, même si une page suivante est rangée
        IF $p.page.unordered = true OR $rows.lastUpdatedAt != array::sort($rows.lastUpdatedAt) {
            RETURN fn::result_ok({ output: { items: $items }, next: { since: $since, skip: ($p.page.skip ?? 0) + array::len($rows), top: $top, unordered: true } });
        };
        LET $skip = IF $top = $since { ($p.page.skip ?? 0) + array::len($rows) } ELSE { 0 };
        RETURN fn::result_ok({ output: { items: $items }, next: { since: $top, skip: $skip } });
    };
    RETURN fn::result_ok({ output: { items: $items, cursor: $top } });
} COMMENT "Guesty GET /reservations-v3/search : lit la réponse (clé = identifiant et date de modification ; identifiants, état et dates du séjour, ni nom de voyageur, ni prix, ni notes ; page suivante { since, skip } depuis la dernière date lue, ou par rang si l'ordre est ignoré ; curseur = lastUpdatedAt le plus récent, à la dernière page)" PERMISSIONS FULL;
