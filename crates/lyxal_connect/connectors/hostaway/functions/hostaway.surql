-- Fonctions propres du connecteur hostaway (CONNECTORS.md §8) : account_whoami (« qui suis-je »)
-- et reservation_changes, déclencheur par interrogation.
--
-- Documentation du fournisseur : https://api.hostaway.com/documentation (« Get Users list »,
-- « Retrieve a reservations list » : ordre par défaut updatedOn décroissant, curseur afterId).
--
-- Fonctions pures seulement : ni écriture, ni lecture de table, ni http::*, ni secret
-- (liste blanche de ConnectorChecker, CONNECTORS.md).

DEFINE FUNCTION OVERWRITE fn::connect_op_hostaway_v0_error($p: object) -> object {
    LET $language = $p.language ?? "fr";
    LET $status = $p.response.status;
    LET $details = { status: $status };
    IF $status = 429 { RETURN fn::error_result("CONNECT_REMOTE_RATE_LIMITED", $language, $details); };
    IF $status = 401 { RETURN fn::error_result("CONNECT_REMOTE_AUTH_FAILED", $language, $details); };
    IF $status >= 500 { RETURN fn::error_result("CONNECT_REMOTE_UNAVAILABLE", $language, $details); };
    RETURN fn::error_result("CONNECT_REMOTE_REJECTED", $language, $details);
} COMMENT "Hostaway : erreur d'une réponse refusée, lue dans le statut (débit en 429, jeton refusé en 401, indisponibilité, autre refus, dont « status: fail » dans un 2xx) ; phrase du service jamais recopiée" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- account_whoami : essai et « qui suis-je »
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_hostaway_v0_account_whoami_request($p: object) -> object {
    RETURN { method: "GET", path: ["users"], query: { limit: "1" }, auth: "default" };
} COMMENT "Hostaway GET /users : construit la requête (aucune entrée)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_hostaway_v0_account_whoami_response($p: object) -> object {
    LET $body = $p.response.body;
    IF $p.response.status != 200 OR $body.status = "fail" { RETURN fn::connect_op_hostaway_v0_error($p); };
    LET $account = $body.result[0].accountId;
    IF !type::is_int($account) { RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 }); };
    RETURN fn::result_ok({ output: { account_id: <string> $account, account_label: <string> $account } });
} COMMENT "Hostaway GET /users : lit la réponse (numéro du compte seul, aucun utilisateur ; le service ne rend pas le nom du compte)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- reservation_changes (déclencheur reservations_polled)
-- ----------------------------------------------------------------------------
-- Curseur : updatedOn le plus récent déjà vu (« AAAA-MM-JJ HH:MM:SS », heure du service, comparé à
-- lui-même seulement). Lecture de la réservation modifiée le plus récemment à la plus ancienne,
-- arrêtée à la première plus ancienne que le curseur. Une réservation modifiée pendant la lecture
-- remonte en tête, plus récente que `top` : la passe d'après la lit. Premier passage : la seule
-- réservation la plus récente, pour le curseur, rien signalé.

DEFINE FUNCTION OVERWRITE fn::connect_op_hostaway_v0_reservation_changes_request($p: object) -> object {
    LET $filter = { limit: IF $p.input.cursor IS NONE { "1" } ELSE { "100" } };
    LET $listed = IF $p.input.listing_id IS NONE { $filter } ELSE { object::extend($filter, { listingId: <string> $p.input.listing_id }) };
    RETURN {
        method: "GET",
        path: ["reservations"],
        query: IF $p.page.after IS NONE { $listed } ELSE { object::extend($listed, { afterId: <string> $p.page.after }) },
        auth: "default"
    };
} COMMENT "Hostaway GET /reservations : construit la requête ({ input : cursor (updatedOn le plus récent vu ; absent : premier passage), listing_id facultatif ; page : { after, top } })" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_hostaway_v0_reservation_changes_response($p: object) -> object {
    LET $body = $p.response.body;
    IF $p.response.status != 200 OR $body.status = "fail" { RETURN fn::connect_op_hostaway_v0_error($p); };
    LET $rows = $body.result;
    IF !type::is_array($rows) OR !array::all($rows, |$r| type::is_int($r.id) AND fn::validation_regex($r.updatedOn, "^[0-9]{4}-[0-9]{2}-[0-9]{2} [0-9]{2}:[0-9]{2}:[0-9]{2}$").valid AND string::trim($r.updatedOn) = $r.updatedOn AND fn::validation_iso8601(string::replace($r.updatedOn, " ", "T") + "Z", false).valid) {
        RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 });
    };
    LET $first = $p.input.cursor IS NONE;
    LET $since = $p.input.cursor ?? "2000-01-01 00:00:00";
    LET $top = $p.page.top ?? array::max(array::concat([$since], $rows.updatedOn));
    LET $fresh = IF $first { [] } ELSE { array::filter($rows, |$r| $r.updatedOn >= $since) };
    LET $items = array::map($fresh, |$r| {
        key: <string> $r.id + "|" + $r.updatedOn,
        type: IF $r.status = "cancelled" { "reservation.cancelled" } ELSE { "reservation.updated" },
        data: { id: $r.id, listing_id: $r.listingMapId, channel_id: $r.channelId, channel_name: $r.channelName, status: $r.status, arrival: $r.arrivalDate, departure: $r.departureDate, reserved_at: $r.reservationDate, cancelled_on: $r.cancellationDate, updated_at: $r.updatedOn }
    });
    IF !$first AND !array::is_empty($rows) AND array::len($fresh) = array::len($rows) {
        RETURN fn::result_ok({ output: { items: $items }, next: { after: array::last($rows).id, top: $top } });
    };
    RETURN fn::result_ok({ output: { items: $items, cursor: $top } });
} COMMENT "Hostaway GET /reservations : lit la réponse (réservations modifiées depuis le curseur : clé = identifiant et date de modification ; identifiants, état et dates du séjour, ni voyageur, ni prix ; page suivante { after, top } tant que toute la page est nouvelle ; curseur = date la plus récente de la première page, rendue à la dernière)" PERMISSIONS FULL;
