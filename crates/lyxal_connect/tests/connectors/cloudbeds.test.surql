-- lyxal-test: assertions
-- Connecteur cloudbeds (lot P9, hôtellerie) : opérations déclarées, « qui suis-je » et
-- interrogation des réservations modifiées en fonctions propres.
-- connecteurs: cloudbeds
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : ni jeton de carte, ni secret de webhook, ni serrure ; paiement déclaré en écriture, recherche en lecture ; secret de webhook tiré par Lyxal
-- en tant que: runner
{
    LET $pkg = fn::test_connector_cloudbeds();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    LET $charge = $op("charge_create");
    LET $booking = $op("reservation_create");
    LET $payment = $op("payment_create");
    LET $search = $op("transaction_search");
    LET $trigger = array::find($pkg.header.triggers, |$t| $t.id = "events");
    RETURN $charge.effect = "write" AND $charge.input.fields.card_token IS NONE AND $booking.input.fields.card_token IS NONE
        AND !string::contains(<string> $payment.input, "sdkToken") AND $search.effect = "read"
        AND $trigger.verification = "shared_token" AND $trigger.secret IS NONE AND $trigger.event_type = "/event"
        AND !array::any($pkg.operations.id, |$id| string::contains($id, "webhook") OR string::contains($id, "lock_key") OR $id = "credit_card_create");
};

-- test: account_whoami : l'établissement d'une clé simple, l'organisation d'une clé de groupe ; erreurs sans le texte du service
-- en tant que: runner
{
    LET $read = |$status: int, $body: any| fn::connect_op_cloudbeds_v0_account_whoami_response({ response: { status: $status, headers: {}, body: $body }, language: "fr" });
    LET $row = |$id: string| { propertyID: $id, organizationID: "77", propertyName: "Hôtel " + $id };
    LET $single = $read(200, { success: true, data: [$row("1")] });
    LET $many = $read(200, { success: true, data: [$row("1"), $row("2")] });
    RETURN $single.data.output == { account_id: "1", account_label: "Hôtel 1", organization_id: "77" }
        AND $many.data.output == { account_id: "77", account_label: "77", organization_id: "77" }
        AND ($read(200, { success: true, data: [] })).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($read(200, { success: false, message: "personne@exemple.test" })).error.details == { status: 200 }
        AND ($read(429, {})).error.code = "CONNECT_REMOTE_RATE_LIMITED" AND ($read(401, {})).error.code = "CONNECT_REMOTE_AUTH_FAILED"
        AND ($read(500, {})).error.code = "CONNECT_REMOTE_UNAVAILABLE";
};

-- test: reservation_changes : premier passage limité à une réservation ; suite par numéro de page, borne et établissements gardés
-- en tant que: runner
{
    LET $ask = |$given: object, $page: any| (fn::connect_op_cloudbeds_v0_reservation_changes_request({ input: $given, page: $page, config: {}, account: {}, language: "fr" })).query;
    RETURN $ask({}, NONE) == { sortByRecent: "true", pageSize: "1", pageNumber: "1" }
        AND $ask({ cursor: "2026-01-01 00:00:00", property_ids: "1,2" }, { number: 2, top: "2026-01-02 00:00:00" }) == { sortByRecent: "true", pageSize: "100", pageNumber: "2", modifiedFrom: "2026-01-01 00:00:00", propertyID: "1,2" };
};

-- test: reservation_changes : total annoncé : une page courte n'est pas la dernière, une page pleine peut l'être
-- en tant que: runner
{
    LET $row = { reservationID: "a", dateModified: "2026-01-04 00:00:00", status: "confirmed" };
    LET $read = |$size: int, $total: int, $page: any| (fn::connect_op_cloudbeds_v0_reservation_changes_response({ response: { status: 200, headers: {}, body: { success: true, data: array::repeat($row, $size), total: $total } }, input: { cursor: "2026-01-02 00:00:00" }, page: $page, language: "fr" })).data;
    RETURN ($read(97, 130, NONE)).next == { number: 2, top: "2026-01-04 00:00:00" }
        AND ($read(30, 130, { number: 2, top: "2026-01-04 00:00:00" })).next IS NONE
        AND ($read(100, 100, NONE)).next IS NONE AND ($read(100, 100, NONE)).output.cursor = "2026-01-04 00:00:00";
};

-- test: reservation_changes : premier passage sans rien signaler ; page pleine suivie en gardant la date la plus récente ; curseur à la dernière ; aucun nom
-- en tant que: runner
{
    LET $row = |$id: string, $on: string, $status: string| { reservationID: $id, dateModified: $on, status: $status, guestName: "Camille", balance: 10 };
    LET $read = |$given: object, $page: any, $rows: any| fn::connect_op_cloudbeds_v0_reservation_changes_response({ response: { status: 200, headers: {}, body: { success: true, data: $rows } }, input: $given, page: $page, language: "fr" });
    LET $from = { cursor: "2026-01-02 00:00:00" };
    LET $first = $read({}, NONE, [$row("a", "2026-01-05 00:00:00", "confirmed")]);
    LET $full = $read($from, NONE, array::map(array::range(0, 100), |$n| $row("r" + <string> $n, "2026-01-04 00:00:00", "confirmed")));
    LET $end = $read($from, $full.data.next, [$row("z", "2026-01-02 00:00:00", "canceled"), $row("y", "2026-01-01 00:00:00", "confirmed")]);
    LET $quiet = $read($from, NONE, []);
    RETURN $first.data.output == { items: [], cursor: "2026-01-05 00:00:00" } AND $first.data.next IS NONE
        AND $full.data.next == { number: 2, top: "2026-01-04 00:00:00" } AND $full.data.output.cursor IS NONE AND array::len($full.data.output.items) = 100
        AND $end.data.output.cursor = "2026-01-04 00:00:00" AND $end.data.output.items.key == ["z|2026-01-02 00:00:00"] AND $end.data.output.items.type == ["reservation.canceled"]
        AND $quiet.data.output == { items: [], cursor: "2026-01-02 00:00:00" }
        AND !string::contains(<string> $full.data.output, "Camille")
        AND ($read({}, NONE, [{ reservationID: "a" }])).error.code = "CONNECT_RESPONSE_INVALID";
};

-- test: fonctions communes : requête du « qui suis-je » sans entrée ; erreur par statut, sans la phrase du service
-- en tant que: runner
{
    LET $r = fn::connect_op_cloudbeds_v0_account_whoami_request({ input: {} });
    LET $refused = |$status: int| fn::connect_op_cloudbeds_v0_error({ language: "fr", response: { status: $status, headers: {}, body: { message: "phrase du service" } } });
    RETURN $r.method = "GET" AND $r.path = ["api", "v1.3", "getHotels"] AND $r.query = { pageSize: "2" }
        AND ($refused(401)).error.code = "CONNECT_REMOTE_AUTH_FAILED" AND ($refused(429)).error.code = "CONNECT_REMOTE_RATE_LIMITED"
        AND ($refused(503)).error.code = "CONNECT_REMOTE_UNAVAILABLE" AND ($refused(404)).error.code = "CONNECT_REMOTE_REJECTED"
        AND !string::contains(<string> $refused(404), "phrase");
};

-- test: reservation_changes : une date impossible (mois 13) ou entourée d'espaces est une réponse refusée, jamais une erreur de la base
-- en tant que: runner
{
    LET $read = |$date: string| fn::connect_op_cloudbeds_v0_reservation_changes_response({
        response: { status: 200, headers: {}, body: { success: true, data: [{ propertyID: "200934", reservationID: "3919229784633", dateCreated: "2026-01-01 09:00:00", dateModified: $date, status: "confirmed", guestID: "41", guestName: "Camille Exemple", startDate: "2026-02-01", endDate: "2026-02-03", adults: "2", children: "0", balance: 120.5, sourceName: "Site web", sourceID: "s-1" }], count: 1, total: 1 } },
        input: { cursor: "2026-01-01 00:00:00" }, page: {}, language: "fr"
    });
    RETURN ($read("2026-01-02 16:00:00")).ok
        AND ($read("2026-13-02 16:00:00")).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($read(" 2026-01-02 16:00:00")).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($read("2026-01-02 16:00:00 ")).error.code = "CONNECT_RESPONSE_INVALID";
};
