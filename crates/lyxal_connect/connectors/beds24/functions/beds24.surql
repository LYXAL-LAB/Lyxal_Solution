-- Fonctions propres du connecteur beds24 (CONNECTORS.md §8) : account_whoami (« qui suis-je ») et
-- booking_changes, déclencheur par interrogation.
--
-- Documentation du fournisseur :
-- https://wiki.beds24.com/index.php/API_V2.0
-- https://api.beds24.com/v2/apiV2.yaml (GET /authentication/details, GET /bookings)
--
-- Fonctions pures seulement : ni écriture, ni lecture de table, ni http::*, ni secret
-- (liste blanche de ConnectorChecker, CONNECTORS.md).

DEFINE FUNCTION OVERWRITE fn::connect_op_beds24_v0_error($p: object) -> object {
    LET $language = $p.language ?? "fr";
    LET $status = $p.response.status;
    LET $details = { status: $status };
    IF $status = 429 { RETURN fn::error_result("CONNECT_REMOTE_RATE_LIMITED", $language, $details); };
    IF $status = 401 { RETURN fn::error_result("CONNECT_REMOTE_AUTH_FAILED", $language, $details); };
    IF $status >= 500 { RETURN fn::error_result("CONNECT_REMOTE_UNAVAILABLE", $language, $details); };
    RETURN fn::error_result("CONNECT_REMOTE_REJECTED", $language, $details);
} COMMENT "Beds24 : erreur d'une réponse refusée, lue dans le statut (débit en 429, jeton refusé en 401, indisponibilité, autre refus, dont « success » faux dans un 2xx) ; phrase du service jamais recopiée" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- account_whoami : essai et « qui suis-je »
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_beds24_v0_account_whoami_request($p: object) -> object {
    RETURN { method: "GET", path: ["authentication", "details"], auth: "default" };
} COMMENT "Beds24 GET authentication/details : construit la requête (aucune entrée)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_beds24_v0_account_whoami_response($p: object) -> object {
    LET $body = $p.response.body;
    IF $p.response.status != 200 { RETURN fn::connect_op_beds24_v0_error($p); };
    -- Un jeton refusé peut être annoncé dans un 200
    IF $body.validToken = false { RETURN fn::error_result("CONNECT_REMOTE_AUTH_FAILED", $p.language ?? "fr", { status: 200 }); };
    IF $body.success = false { RETURN fn::connect_op_beds24_v0_error($p); };
    LET $owner = $body.token.ownerId;
    IF !type::is_int($owner) { RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 }); };
    RETURN fn::result_ok({ output: { account_id: <string> $owner, account_label: <string> $owner, scopes: $body.token.scopes ?? [], only_property_id: $body.token.onlyPropertyId } });
} COMMENT "Beds24 GET authentication/details : lit la réponse (numéro du compte, seul libellé rendu par le service ; portées du jeton et établissement auquel il est limité ; aucune adresse IP)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- booking_changes (déclencheur bookings_polled)
-- ----------------------------------------------------------------------------
-- Réservations modifiées depuis 10 minutes avant le curseur, annulations comprises (le service ne les
-- rend pas sans les demander). Aucune borne de fin : une réservation modifiée pendant la lecture
-- resterait sinon hors des pages et ferait glisser les suivantes. L'ordre n'est pas documenté : le
-- curseur, modifiedTime le plus récent, n'est rendu qu'à la dernière page. Premier passage : depuis
-- la veille, pour le curseur seul. Page portée d'une lecture à l'autre : { number, start, top }.

DEFINE FUNCTION OVERWRITE fn::connect_op_beds24_v0_booking_changes_start($p: object) -> string {
    IF $p.page.start IS NOT NONE { RETURN $p.page.start; };
    LET $from = IF $p.input.cursor IS NONE { time::floor(time::now(), 1d) - 1d } ELSE { <datetime> ($p.input.cursor + "Z") - 10m };
    RETURN time::format($from, "%Y-%m-%dT%H:%M:%S");
} COMMENT "Beds24 : début de lecture des réservations modifiées (UTC, sans fuseau écrit) : celui de la page, sinon le curseur moins 10 minutes (premier passage : début de la veille)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_beds24_v0_booking_changes_request($p: object) -> object {
    LET $filter = {
        modifiedFrom: fn::connect_op_beds24_v0_booking_changes_start($p),
        status: ["confirmed", "request", "new", "cancelled", "inquiry"],
        page: <string> ($p.page.number ?? 1)
    };
    RETURN {
        method: "GET",
        path: ["bookings"],
        query: IF $p.input.property_ids IS NONE { $filter } ELSE { object::extend($filter, { propertyId: array::map($p.input.property_ids, |$id| <string> $id) }) },
        auth: "default"
    };
} COMMENT "Beds24 GET bookings : construit la requête ({ input : cursor (modifiedTime le plus récent vu ; absent : premier passage), property_ids facultatif ; page : { number, start, top } }) ; périodes bloquées non demandées" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_beds24_v0_booking_changes_response($p: object) -> object {
    LET $body = $p.response.body;
    IF $p.response.status != 200 OR $body.success = false { RETURN fn::connect_op_beds24_v0_error($p); };
    LET $rows = $body.data;
    IF !type::is_array($rows) OR !array::all($rows, |$r| type::is_int($r.id) AND type::is_string($r.modifiedTime) AND string::trim($r.modifiedTime) = $r.modifiedTime AND fn::validation_iso8601(IF string::ends_with($r.modifiedTime, "Z") { $r.modifiedTime } ELSE { $r.modifiedTime + "Z" }, true).valid) {
        RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 });
    };
    LET $start = fn::connect_op_beds24_v0_booking_changes_start($p);
    -- Dates à la même forme, donc comparables comme des textes : secondes entières, sans fuseau
    LET $dates = array::map($rows.modifiedTime, |$t| string::slice($t, 0, 19));
    LET $top = array::max(array::concat([$p.page.top ?? $p.input.cursor ?? $start], $dates));
    LET $items = IF $p.input.cursor IS NONE { [] } ELSE { array::map($rows, |$r| {
        key: <string> $r.id + "|" + $r.modifiedTime,
        type: IF $r.status = "cancelled" { "booking.cancelled" } ELSE { "booking.updated" },
        data: { id: $r.id, property_id: $r.propertyId, room_id: $r.roomId, unit_id: $r.unitId, master_id: $r.masterId, status: $r.status, sub_status: $r.subStatus, channel: $r.channel, arrival: $r.arrival, departure: $r.departure, booked_at: $r.bookingTime, updated_at: $r.modifiedTime, cancelled_at: $r.cancelTime }
    }) };
    IF $body.pages.nextPageExists = true AND array::len($rows) > 0 { RETURN fn::result_ok({ output: { items: $items }, next: { number: ($p.page.number ?? 1) + 1, start: $start, top: $top } }); };
    RETURN fn::result_ok({ output: { items: $items, cursor: $top } });
} COMMENT "Beds24 GET bookings : lit la réponse (clé = identifiant et date de modification ; identifiants, état et dates du séjour, ni voyageur, ni prix, ni message ; page suivante { number, start, top } ; curseur = modifiedTime le plus récent, à la dernière page seulement)" PERMISSIONS FULL;
