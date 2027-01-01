-- Fonctions propres du connecteur cloudbeds (CONNECTORS.md §8) : account_whoami (« qui suis-je »)
-- et reservation_changes, déclencheur par interrogation.
--
-- Documentation du fournisseur : https://developers.cloudbeds.com/reference (getHotels,
-- getReservations : filtre modifiedFrom, ordre sortByRecent, 100 réservations au plus par page).
--
-- Fonctions pures seulement : ni écriture, ni lecture de table, ni http::*, ni secret
-- (liste blanche de ConnectorChecker, CONNECTORS.md).

DEFINE FUNCTION OVERWRITE fn::connect_op_cloudbeds_v0_error($p: object) -> object {
    LET $language = $p.language ?? "fr";
    LET $status = $p.response.status;
    LET $details = { status: $status };
    IF $status = 429 { RETURN fn::error_result("CONNECT_REMOTE_RATE_LIMITED", $language, $details); };
    IF $status = 401 { RETURN fn::error_result("CONNECT_REMOTE_AUTH_FAILED", $language, $details); };
    IF $status >= 500 { RETURN fn::error_result("CONNECT_REMOTE_UNAVAILABLE", $language, $details); };
    RETURN fn::error_result("CONNECT_REMOTE_REJECTED", $language, $details);
} COMMENT "Cloudbeds : erreur d'une réponse refusée, lue dans le statut (débit en 429, jeton refusé en 401, indisponibilité, autre refus, dont « success: false » dans un 2xx) ; phrase du service jamais recopiée" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- account_whoami : essai et « qui suis-je »
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_cloudbeds_v0_account_whoami_request($p: object) -> object {
    RETURN { method: "GET", path: ["api", "v1.3", "getHotels"], query: { pageSize: "2" }, auth: "default" };
} COMMENT "Cloudbeds GET /getHotels : construit la requête (aucune entrée ; deux établissements au plus, pour distinguer la clé d'un établissement de celle d'un groupe)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_cloudbeds_v0_account_whoami_response($p: object) -> object {
    LET $body = $p.response.body;
    IF $p.response.status != 200 OR $body.success = false { RETURN fn::connect_op_cloudbeds_v0_error($p); };
    LET $rows = $body.data;
    LET $first = $rows[0];
    LET $single = array::len($rows ?? []) = 1;
    LET $account = IF $single { $first.propertyID } ELSE { $first.organizationID };
    IF !fn::validation_required_string($account, 1, 64).valid {
        RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 });
    };
    LET $label = IF $single AND fn::validation_required_string($first.propertyName, 1, 200).valid { $first.propertyName } ELSE { $account };
    RETURN fn::result_ok({ output: { account_id: $account, account_label: $label, organization_id: $first.organizationID } });
} COMMENT "Cloudbeds GET /getHotels : lit la réponse (l'établissement de la clé, ou l'organisation quand la clé en ouvre plusieurs)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- reservation_changes (déclencheur reservations_polled)
-- ----------------------------------------------------------------------------
-- Curseur : dateModified le plus récent déjà vu (« AAAA-MM-JJ HH:MM:SS », heure du service, comparé
-- à lui-même seulement), rendu en borne basse incluse. Lecture de la modification la plus récente à
-- la plus ancienne, page après page ; `top` garde la date la plus récente rencontrée. Une réservation
-- modifiée pendant la lecture remonte en tête et décale les autres vers la suite : aucune n'est
-- sautée, une relue est reconnue par sa clé. Premier passage : la seule réservation la plus récente,
-- pour le curseur, rien signalé.

DEFINE FUNCTION OVERWRITE fn::connect_op_cloudbeds_v0_reservation_changes_request($p: object) -> object {
    LET $first = $p.input.cursor IS NONE;
    LET $base = { sortByRecent: "true", pageSize: IF $first { "1" } ELSE { "100" }, pageNumber: <string> ($p.page.number ?? 1) };
    LET $since = IF $first { $base } ELSE { object::extend($base, { modifiedFrom: $p.input.cursor }) };
    RETURN {
        method: "GET",
        path: ["api", "v1.3", "getReservations"],
        query: IF $p.input.property_ids IS NONE { $since } ELSE { object::extend($since, { propertyID: $p.input.property_ids }) },
        auth: "default"
    };
} COMMENT "Cloudbeds GET /getReservations : construit la requête ({ input : cursor (dateModified le plus récent vu ; absent : premier passage), property_ids facultatif ; page : { number, top } })" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_cloudbeds_v0_reservation_changes_response($p: object) -> object {
    LET $body = $p.response.body;
    IF $p.response.status != 200 OR $body.success = false { RETURN fn::connect_op_cloudbeds_v0_error($p); };
    LET $rows = $body.data;
    IF !type::is_array($rows) OR !array::all($rows, |$r| type::is_string($r.reservationID) AND fn::validation_regex($r.dateModified, "^[0-9]{4}-[0-9]{2}-[0-9]{2} [0-9]{2}:[0-9]{2}:[0-9]{2}$").valid AND string::trim($r.dateModified) = $r.dateModified AND fn::validation_iso8601(string::replace($r.dateModified, " ", "T") + "Z", false).valid) {
        RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 });
    };
    LET $first = $p.input.cursor IS NONE;
    LET $since = $p.input.cursor ?? "2000-01-01 00:00:00";
    LET $top = array::max(array::concat([$p.page.top ?? $since], $rows.dateModified));
    LET $fresh = IF $first { [] } ELSE { array::filter($rows, |$r| $r.dateModified >= $since) };
    LET $items = array::map($fresh, |$r| {
        key: $r.reservationID + "|" + $r.dateModified,
        type: IF $r.status = "canceled" { "reservation.canceled" } ELSE { "reservation.updated" },
        data: { id: $r.reservationID, property_id: $r.propertyID, guest_id: $r.guestID, status: $r.status, start_date: $r.startDate, end_date: $r.endDate, source_id: $r.sourceID, source_name: $r.sourceName, created_at: $r.dateCreated, updated_at: $r.dateModified }
    });
    -- Le total du service finit la liste, une page peut être courte
    LET $more = IF type::is_int($body.total) { ($p.page.number ?? 1) * 100 < $body.total } ELSE { array::len($rows) >= 100 };
    IF !$first AND $more {
        RETURN fn::result_ok({ output: { items: $items }, next: { number: ($p.page.number ?? 1) + 1, top: $top } });
    };
    RETURN fn::result_ok({ output: { items: $items, cursor: $top } });
} COMMENT "Cloudbeds GET /getReservations : lit la réponse (réservations modifiées depuis le curseur : clé = identifiant et date de modification ; identifiants, état et dates du séjour, ni nom, ni solde ; page suivante tant que total n'est pas atteint ; curseur = date la plus récente rencontrée, rendue à la dernière)" PERMISSIONS FULL;
