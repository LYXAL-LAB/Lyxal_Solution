-- lyxal-test: assertions
-- Connecteur hostaway (lot P9, location saisonnière) : opérations déclarées, « qui suis-je » et
-- interrogation des réservations modifiées en fonctions propres.
-- connecteurs: hostaway
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : refus lu dans un 2xx ; codes d'accès et liens privés jamais rendus ni demandés ; ni carte ni webhook
-- en tant que: runner
{
    LET $pkg = fn::test_connector_hostaway();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    LET $create = $op("reservation_create");
    LET $listing = $op("listing_update");
    LET $list = $op("reservation_list");
    LET $price = $op("reservation_price_calculate");
    RETURN array::all($pkg.operations, |$o| $o.functions IS NOT NONE OR $o.errors.style = "success_code")
        AND $create.input.fields.door_code IS NONE AND $create.input.fields.cc_number IS NONE
        AND $listing.input.fields.door_security_code IS NONE AND $listing.input.fields.wifi_password IS NONE
        AND ["doorCode", "guestPortalUrl", "rentalAgreementFileUrl"] ALLINSIDE $list.output.redact
        AND "wifiPassword" IN $listing.output.redact AND $price.effect = "read"
        AND !array::any($pkg.operations.id, |$id| string::contains($id, "webhook") OR string::contains($id, "stripe") OR $id = "payment_card_create");
};

-- test: account_whoami : numéro du compte seul ; erreurs sans le texte du service
-- en tant que: runner
{
    LET $read = |$status: int, $body: any| fn::connect_op_hostaway_v0_account_whoami_response({ response: { status: $status, headers: {}, body: $body }, language: "fr" });
    LET $good = $read(200, { status: "success", result: [{ id: 1, accountId: 12, email: "personne@exemple.test" }] });
    RETURN $good.data.output == { account_id: "12", account_label: "12" }
        AND ($read(200, { status: "fail", result: "x" })).error.code = "CONNECT_REMOTE_REJECTED"
        AND ($read(200, { status: "success", result: [] })).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($read(429, {})).error.code = "CONNECT_REMOTE_RATE_LIMITED" AND ($read(401, {})).error.code = "CONNECT_REMOTE_AUTH_FAILED"
        AND ($read(500, {})).error.code = "CONNECT_REMOTE_UNAVAILABLE"
        AND ($read(403, { result: "personne@exemple.test" })).error.details == { status: 403 };
};

-- test: reservation_changes : premier passage limité à une réservation ; suite après la dernière lue ; logement choisi
-- en tant que: runner
{
    LET $ask = |$given: object, $page: any| (fn::connect_op_hostaway_v0_reservation_changes_request({ input: $given, page: $page, config: {}, account: {}, language: "fr" })).query;
    RETURN $ask({}, NONE) == { limit: "1" }
        AND $ask({ cursor: "2026-01-01 00:00:00", listing_id: 7 }, NONE) == { limit: "100", listingId: "7" }
        AND $ask({ cursor: "2026-01-01 00:00:00" }, { after: 9, top: "2026-01-02 00:00:00" }) == { limit: "100", afterId: "9" };
};

-- test: reservation_changes : premier passage sans rien signaler ; arrêt à la première plus ancienne ; curseur de la première page, rendu à la fin ; aucun voyageur
-- en tant que: runner
{
    LET $row = |$id: int, $on: string, $status: string| { id: $id, updatedOn: $on, status: $status, guestName: "Camille" };
    LET $read = |$given: object, $page: any, $rows: any| fn::connect_op_hostaway_v0_reservation_changes_response({ response: { status: 200, headers: {}, body: { status: "success", result: $rows } }, input: $given, page: $page, language: "fr" });
    LET $from = { cursor: "2026-01-02 00:00:00" };
    LET $first = $read({}, NONE, [$row(1, "2026-01-05 00:00:00", "new")]);
    LET $head = $read($from, NONE, [$row(3, "2026-01-05 00:00:00", "cancelled"), $row(2, "2026-01-04 00:00:00", "new")]);
    LET $tail = $read($from, $head.data.next, [$row(5, "2026-01-02 00:00:00", "new"), $row(4, "2026-01-01 00:00:00", "new")]);
    LET $quiet = $read($from, NONE, []);
    RETURN $first.data.output == { items: [], cursor: "2026-01-05 00:00:00" }
        AND $head.data.output.items.type == ["reservation.cancelled", "reservation.updated"] AND $head.data.output.cursor IS NONE
        AND $head.data.next == { after: 2, top: "2026-01-05 00:00:00" }
        AND $tail.data.output.items.key == ["5|2026-01-02 00:00:00"] AND $tail.data.output.cursor = "2026-01-05 00:00:00" AND $tail.data.next IS NONE
        AND $quiet.data.output == { items: [], cursor: "2026-01-02 00:00:00" }
        AND !string::contains(<string> $head.data.output, "Camille")
        AND ($read({}, NONE, [{ id: 1 }])).error.code = "CONNECT_RESPONSE_INVALID";
};

-- test: fonctions communes : requête du « qui suis-je » sans entrée ; erreur par statut, sans la phrase du service
-- en tant que: runner
{
    LET $r = fn::connect_op_hostaway_v0_account_whoami_request({ input: {} });
    LET $refused = |$status: int| fn::connect_op_hostaway_v0_error({ language: "fr", response: { status: $status, headers: {}, body: { message: "phrase du service" } } });
    RETURN $r.method = "GET" AND $r.path = ["users"] AND $r.query = { limit: "1" }
        AND ($refused(401)).error.code = "CONNECT_REMOTE_AUTH_FAILED" AND ($refused(429)).error.code = "CONNECT_REMOTE_RATE_LIMITED"
        AND ($refused(503)).error.code = "CONNECT_REMOTE_UNAVAILABLE" AND ($refused(404)).error.code = "CONNECT_REMOTE_REJECTED"
        AND !string::contains(<string> $refused(404), "phrase");
};

-- test: reservation_changes : une date impossible (mois 13) ou entourée d'espaces est une réponse refusée, jamais une erreur de la base
-- en tant que: runner
{
    LET $read = |$date: string| fn::connect_op_hostaway_v0_reservation_changes_response({
        response: { status: 200, headers: {}, body: { status: "success", count: 2, result: [{ id: 9002, listingMapId: 40001, channelId: 2018, channelName: "airbnbOfficial", status: "modified", arrivalDate: "2026-02-01", departureDate: "2026-02-03", reservationDate: "2026-01-01 09:00:00", cancellationDate: NULL, updatedOn: $date, guestName: "Camille Exemple" }, { id: 9001, listingMapId: 40001, channelId: 2018, channelName: "airbnbOfficial", status: "new", arrivalDate: "2026-02-01", departureDate: "2026-02-03", reservationDate: "2026-01-01 09:00:00", cancellationDate: NULL, updatedOn: $date, guestName: "Camille Exemple" }] } },
        input: { cursor: "2026-01-01 00:00:00" }, page: {}, language: "fr"
    });
    RETURN ($read("2026-01-02 16:00:00")).ok
        AND ($read("2026-13-02 16:00:00")).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($read(" 2026-01-02 16:00:00")).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($read("2026-01-02 16:00:00 ")).error.code = "CONNECT_RESPONSE_INVALID";
};
