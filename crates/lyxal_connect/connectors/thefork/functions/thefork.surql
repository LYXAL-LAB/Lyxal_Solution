-- Fonctions propres du connecteur thefork (CONNECTORS.md §8) : service_check (essai d'une connexion)
-- et reservation_changes, déclencheur par interrogation.
--
-- Documentation du fournisseur : https://docs.thefork.io/B2B-API/introduction (« Reservations »).
--
-- Fonctions pures seulement : ni écriture, ni lecture de table, ni http::*, ni secret
-- (liste blanche de ConnectorChecker, CONNECTORS.md).

DEFINE FUNCTION OVERWRITE fn::connect_op_thefork_v0_error($p: object) -> object {
    LET $language = $p.language ?? "fr";
    LET $status = $p.response.status;
    LET $details = { status: $status };
    IF $status = 429 { RETURN fn::error_result("CONNECT_REMOTE_RATE_LIMITED", $language, $details); };
    IF $status = 401 { RETURN fn::error_result("CONNECT_REMOTE_AUTH_FAILED", $language, $details); };
    IF $status >= 500 { RETURN fn::error_result("CONNECT_REMOTE_UNAVAILABLE", $language, $details); };
    RETURN fn::error_result("CONNECT_REMOTE_REJECTED", $language, $details);
} COMMENT "TheFork : erreur d'une réponse refusée, lue dans le statut (débit en 429, jeton refusé en 401, indisponibilité, autre refus) ; phrase du service jamais recopiée" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- service_check : essai d'une connexion
-- ----------------------------------------------------------------------------
-- Aucune lecture du service ne se fait sans l'identifiant d'un restaurant, et aucune ne nomme le
-- compte : l'essai demande une réservation qui n'existe pas. « Réservation introuvable » prouve que
-- le jeton et sa portée sont acceptés ; un jeton refusé répond 401, une portée absente 403.

DEFINE FUNCTION OVERWRITE fn::connect_op_thefork_v0_service_check_request($p: object) -> object {
    RETURN { method: "GET", path: ["manager", "v1", "reservations", "00000000-0000-0000-0000-000000000000"], auth: "default" };
} COMMENT "TheFork GET /manager/v1/reservations/{id} : construit la requête (identifiant nul, aucune entrée)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_thefork_v0_service_check_response($p: object) -> object {
    IF $p.response.status = 404 AND $p.response.body.data.code = "RESERVATION_NOT_FOUND" { RETURN fn::result_ok({ output: { accepted: true } }); };
    IF $p.response.status = 200 { RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 }); };
    RETURN fn::connect_op_thefork_v0_error($p);
} COMMENT "TheFork GET /manager/v1/reservations/{id} : lit la réponse (réservation introuvable : accès accepté ; toute autre réponse est une erreur)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- reservation_changes (déclencheur reservations_polled)
-- ----------------------------------------------------------------------------
-- Le service ne filtre qu'au jour (UTC) et ne rend que des identifiants : la relecture va jour par
-- jour, du jour du curseur à aujourd'hui. Clé = réservation et jour : une réservation modifiée est
-- signalée une fois par jour de modification. Le jour du curseur est relu, car il peut se compléter.
-- Page : { day, number }.

DEFINE FUNCTION OVERWRITE fn::connect_op_thefork_v0_reservation_changes_request($p: object) -> object {
    LET $day = $p.page.day ?? $p.input.cursor ?? time::format(time::now(), "%Y-%m-%d");
    RETURN {
        method: "GET", path: ["manager", "v1", "reservations"],
        query: { restaurantUuid: $p.input.restaurant_id, startDate: $day, endDate: $day, filterBy: "updatedDate", limit: "500", page: <string> ($p.page.number ?? 1) }, auth: "default"
    };
} COMMENT "TheFork GET /manager/v1/reservations : construit la requête ({ input : restaurant_id, cursor (dernier jour lu ; absent : premier passage) ; page : { day, number } })" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_thefork_v0_reservation_changes_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_thefork_v0_error($p); };
    LET $rows = $p.response.body.data;
    LET $total = $p.response.body.totalCount;
    IF !type::is_array($rows) OR !type::is_number($total) OR !array::all($rows, |$r| type::is_string($r)) {
        RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 });
    };
    LET $today = time::format(time::now(), "%Y-%m-%d");
    LET $day = $p.page.day ?? $p.input.cursor ?? $today;
    LET $number = $p.page.number ?? 1;
    LET $items = IF $p.input.cursor IS NONE { [] } ELSE { array::map($rows, |$id| {
        key: $id + "|" + $day, type: "reservation.changed",
        data: { reservation_id: $id, restaurant_id: $p.input.restaurant_id, changed_on: $day }
    }) };
    IF !array::is_empty($rows) AND $number * 500 < $total { RETURN fn::result_ok({ output: { items: $items }, next: { day: $day, number: $number + 1 } }); };
    IF $day < $today { RETURN fn::result_ok({ output: { items: $items }, next: { day: time::format(<datetime> ($day + "T00:00:00Z") + 1d, "%Y-%m-%d"), number: 1 } }); };
    RETURN fn::result_ok({ output: { items: $items, cursor: $day } });
} COMMENT "TheFork GET /manager/v1/reservations : lit la réponse (identifiant et jour de chaque réservation, ni client ni table ; page suivante, puis jour suivant ; curseur = jour lu en dernier)" PERMISSIONS FULL;
