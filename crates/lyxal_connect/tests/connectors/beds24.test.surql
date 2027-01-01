-- lyxal-test: assertions
-- Connecteur beds24 (lot P9, location saisonnière) : opérations déclarées, « qui suis-je » et
-- interrogation des réservations modifiées en fonctions propres.
-- connecteurs: beds24
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : connexion en GET à secret en en-tête ; un élément par écriture et son refus lu ; carte, jeton de paiement et alerte absents
-- en tant que: runner
{
    LET $pkg = fn::test_connector_beds24();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    LET $login = array::find($pkg.header.auth, |$a| $a.kind = "session");
    LET $save = $op("booking_save");
    LET $property = $op("property_save");
    LET $list = $op("booking_list");
    LET $settings = $op("property_list");
    RETURN $login.login.method = "GET" AND $login.login.body IS NONE AND $login.login.headers == [{ name: "refreshtoken", template: "{refresh_token}" }]
        AND array::len($save.http.body.json) = 1 AND $save.errors.code = "/0/success"
        AND $save.input.fields.stripe_token IS NONE AND $save.input.fields.room_id.required IS NONE
        AND $property.input.fields.webhooks IS NONE AND $property.input.fields.payment_gateways IS NONE
        AND "stripeToken" IN $list.output.redact AND "webhooks" IN $settings.output.redact
        AND !array::any($pkg.operations.id, |$id| $id = "booking_delete" OR string::starts_with($id, "authentication"));
};

-- test: account_whoami : numéro du compte, sans adresse IP ; jeton refusé dans un 200 ; erreurs sans le texte du service
-- en tant que: runner
{
    LET $read = |$status: int, $body: any| fn::connect_op_beds24_v0_account_whoami_response({ response: { status: $status, headers: {}, body: $body }, language: "fr" });
    LET $good = $read(200, { validToken: true, token: { ownerId: 12, scopes: ["read:bookings"], whiteList: ["192.0.2.1"] }, diagnostics: { requestIp: "192.0.2.1" } });
    LET $asked = fn::connect_op_beds24_v0_account_whoami_request({ input: {}, config: {}, account: {}, language: "fr" });
    RETURN $asked.path == ["authentication", "details"]
        AND $good.data.output.account_id = "12" AND $good.data.output.scopes == ["read:bookings"]
        AND !string::contains(<string> $good.data, "192.0.2.1")
        AND ($read(200, { validToken: false })).error.code = "CONNECT_REMOTE_AUTH_FAILED"
        AND ($read(200, {})).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($read(200, { success: false })).error.code = "CONNECT_REMOTE_REJECTED"
        AND ($read(429, {})).error.code = "CONNECT_REMOTE_RATE_LIMITED" AND ($read(401, {})).error.code = "CONNECT_REMOTE_AUTH_FAILED"
        AND ($read(500, {})).error.code = "CONNECT_REMOTE_UNAVAILABLE"
        AND ($read(400, { error: "personne@exemple.test" })).error.details == { status: 400 };
};

-- test: booking_changes : premier passage depuis la veille, puis 10 minutes avant le curseur ; annulations demandées ; même début sur la page suivante
-- en tant que: runner
{
    LET $ask = |$given: object, $page: any| (fn::connect_op_beds24_v0_booking_changes_request({ input: $given, page: $page, config: {}, account: {}, language: "fr" })).query;
    LET $first = $ask({}, NONE);
    LET $next = $ask({ cursor: "2026-01-01T00:10:00", property_ids: [7, 8] }, NONE);
    LET $paged = $ask({ cursor: "2026-01-01T00:10:00" }, { number: 2, start: "2026-01-01T00:00:00", top: "2026-01-02T00:00:00" });
    RETURN <datetime> ($first.modifiedFrom + "Z") = time::floor(time::now(), 1d) - 1d AND $first.page = "1" AND "cancelled" IN $first.status AND $first.propertyId IS NONE
        AND $next.modifiedFrom = "2026-01-01T00:00:00" AND $next.propertyId == ["7", "8"]
        AND $paged.page = "2" AND $paged.modifiedFrom = "2026-01-01T00:00:00";
};

-- test: booking_changes : premier passage sans rien signaler ; curseur à la dernière page seulement, le plus récent même dans le désordre ; ni voyageur ni prix
-- en tant que: runner
{
    LET $row = |$id: int, $on: string, $status: string| { id: $id, modifiedTime: $on, status: $status, firstName: "Camille", price: 100 };
    LET $read = |$given: object, $page: any, $rows: any, $more: bool| fn::connect_op_beds24_v0_booking_changes_response({ response: { status: 200, headers: {}, body: { success: true, pages: { nextPageExists: $more }, data: $rows } }, input: $given, page: $page, language: "fr" });
    LET $from = { cursor: "2026-01-01T00:10:00" };
    LET $head = $read($from, NONE, [$row(1, "2026-01-05T00:00:00Z", "cancelled"), $row(2, "2026-01-03T00:00:00", "new")], true);
    LET $tail = $read($from, $head.data.next, [$row(3, "2026-01-04T00:00:00", "new")], false);
    LET $first = $read({}, NONE, [$row(1, "2099-01-01T00:00:00", "new")], false);
    LET $quiet = $read($from, NONE, [], false);
    RETURN $first.data.output == { items: [], cursor: "2099-01-01T00:00:00" }
        AND $head.data.output.items.type == ["booking.cancelled", "booking.updated"] AND $head.data.output.cursor IS NONE
        AND $head.data.next == { number: 2, start: "2026-01-01T00:00:00", top: "2026-01-05T00:00:00" }
        AND $tail.data.output.cursor = "2026-01-05T00:00:00" AND $tail.data.next IS NONE
        AND $quiet.data.output == { items: [], cursor: "2026-01-01T00:10:00" }
        AND !string::contains(<string> $head.data.output.items, "Camille")
        AND ($read({}, NONE, [{ id: 1 }], false)).error.code = "CONNECT_RESPONSE_INVALID";
};

-- test: fonctions communes : requête du « qui suis-je » sans entrée ; erreur par statut, sans la phrase du service
-- en tant que: runner
{
    LET $r = fn::connect_op_beds24_v0_account_whoami_request({ input: {} });
    LET $refused = |$status: int| fn::connect_op_beds24_v0_error({ language: "fr", response: { status: $status, headers: {}, body: { message: "phrase du service" } } });
    RETURN $r.method = "GET" AND $r.path = ["authentication", "details"] AND $r.query IS NONE
        AND ($refused(401)).error.code = "CONNECT_REMOTE_AUTH_FAILED" AND ($refused(429)).error.code = "CONNECT_REMOTE_RATE_LIMITED"
        AND ($refused(503)).error.code = "CONNECT_REMOTE_UNAVAILABLE" AND ($refused(404)).error.code = "CONNECT_REMOTE_REJECTED"
        AND !string::contains(<string> $refused(404), "phrase")
        AND fn::connect_op_beds24_v0_booking_changes_start({ input: { cursor: "2026-01-01T10:00:00" } }) = "2026-01-01T09:50:00";
};

-- test: booking_changes : une date impossible (mois 13) ou entourée d'espaces est une réponse refusée, jamais une erreur de la base
-- en tant que: runner
{
    LET $read = |$date: string| fn::connect_op_beds24_v0_booking_changes_response({
        response: { status: 200, headers: {}, body: { success: true, type: "booking", count: 1, pages: { nextPageExists: false }, data: [{ id: 7000001, propertyId: 1001, roomId: 2001, unitId: 1, masterId: NULL, status: "cancelled", subStatus: "cancelledByGuest", channel: "airbnb", arrival: "2026-02-01", departure: "2026-02-03", bookingTime: "2026-01-01T09:00:00", modifiedTime: $date, cancelTime: "2026-01-02T16:00:00", firstName: "Camille" }] } },
        input: { cursor: "2026-01-01T00:10:00" }, page: {}, language: "fr"
    });
    RETURN ($read("2026-01-02T16:00:00")).ok
        AND ($read("2026-13-02T16:00:00")).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($read(" 2026-01-02T16:00:00")).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($read("2026-01-02T16:00:00 ")).error.code = "CONNECT_RESPONSE_INVALID";
};
