-- lyxal-test: assertions
-- Connecteur guesty (lot P9, location saisonnière) : opérations déclarées, « qui suis-je » et
-- interrogation des réservations modifiées en fonctions propres.
-- connecteurs: guesty
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : accès Airbnb, codes et liens signés jamais rendus ; ni secret de webhook, ni jeton de carte, ni code de serrure
-- en tant que: runner
{
    LET $pkg = fn::test_connector_guesty();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    LET $integration = $op("integration_get");
    LET $listing = $op("listing_update");
    LET $search = $op("reservation_search");
    LET $statement = $op("owner_statement_list");
    LET $note = $op("reservation_note_update");
    LET $geocode = $op("address_geocode");
    RETURN ["accessToken", "refreshToken", "/airbnb2/credentials/code"] ALLINSIDE $integration.output.redact
        AND ["accessToken", "refreshToken"] ALLINSIDE $listing.output.redact AND $listing.input.fields.wifi_password IS NONE
        AND ["keyCode", "suggestedDoorCode"] ALLINSIDE $search.output.redact
        AND "pdfDownloadUrl" IN $statement.output.redact
        AND !string::contains(<string> $note.input, "keyCode") AND !string::contains(<string> $note.input, "key_code")
        AND $geocode.effect = "read"
        AND !array::any($pkg.operations.id, |$id| string::contains($id, "webhook") OR string::contains($id, "guest_code") OR $id = "payment_method_create");
};

-- test: account_whoami : identifiant, nom et fuseau du compte seulement ; erreurs sans le texte du service
-- en tant que: runner
{
    LET $read = |$status: int, $body: any| fn::connect_op_guesty_v0_account_whoami_response({ response: { status: $status, headers: {}, body: $body }, language: "fr" });
    LET $good = $read(200, { id: "a1", name: "Agence", email: "personne@exemple.test", timezone: "Europe/Paris" });
    LET $bare = $read(200, { _id: "a1" });
    RETURN $good.data.output == { account_id: "a1", account_label: "Agence", timezone: "Europe/Paris" }
        AND $bare.data.output.account_label = "a1"
        AND ($read(200, {})).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($read(429, {})).error.code = "CONNECT_REMOTE_RATE_LIMITED" AND ($read(401, {})).error.code = "CONNECT_REMOTE_AUTH_FAILED"
        AND ($read(500, {})).error.code = "CONNECT_REMOTE_UNAVAILABLE"
        AND ($read(403, { error: { message: "personne@exemple.test" } })).error.details == { status: 403 };
};

-- test: reservation_changes : premier passage limité à une réservation ; suite depuis la dernière date lue ; logement choisi
-- en tant que: runner
{
    LET $ask = |$given: object, $page: any| (fn::connect_op_guesty_v0_reservation_changes_request({ input: $given, page: $page, config: {}, account: {}, language: "fr" })).query;
    LET $next = $ask({ cursor: "2026-01-01T00:00:00.000Z", listing_id: "l1" }, { since: "2026-01-02T00:00:00.000Z", skip: 100 });
    RETURN $ask({}, NONE) == { sort: "-lastUpdatedAt", limit: "1" }
        AND $next == { sort: "lastUpdatedAt", limit: "100", skip: "100", "filter[lastUpdatedAt][gte]": "2026-01-02T00:00:00.000Z", "filter[listingId]": "l1" };
};

-- test: reservation_changes : premier passage sans rien signaler ; date suivante reprise à zéro, même date au rang suivant ; curseur à la fin ; aucune note
-- en tant que: runner
{
    LET $row = |$id: string, $on: string, $status: string| { reservationId: $id, lastUpdatedAt: $on, status: $status, notes: { guest: "Camille" } };
    LET $read = |$given: object, $page: any, $rows: any, $more: bool| fn::connect_op_guesty_v0_reservation_changes_response({ response: { status: 200, headers: {}, body: { results: $rows, pagination: { hasMore: $more } } }, input: $given, page: $page, language: "fr" });
    LET $from = { cursor: "2026-01-02T00:00:00.000Z" };
    LET $first = $read({}, NONE, [$row("a", "2026-01-05T00:00:00.000Z", "confirmed")], true);
    LET $same = $read($from, NONE, [$row("a", "2026-01-02T00:00:00.000Z", "canceled")], true);
    LET $later = $read($from, $same.data.next, [$row("b", "2026-01-02T00:00:00.000Z", "confirmed"), $row("c", "2026-01-03T00:00:00.000Z", "confirmed")], true);
    LET $end = $read($from, $later.data.next, [$row("c", "2026-01-03T00:00:00.000Z", "confirmed")], false);
    LET $quiet = $read($from, NONE, [], false);
    RETURN $first.data.output == { items: [], cursor: "2026-01-05T00:00:00.000Z" } AND $first.data.next IS NONE
        AND $same.data.next == { since: "2026-01-02T00:00:00.000Z", skip: 1 } AND $same.data.output.items.type == ["reservation.canceled"]
        AND $later.data.next == { since: "2026-01-03T00:00:00.000Z", skip: 0 } AND $later.data.output.cursor IS NONE
        AND $end.data.output.cursor = "2026-01-03T00:00:00.000Z" AND $end.data.output.items.key == ["c|2026-01-03T00:00:00.000Z"]
        AND $quiet.data.output == { items: [], cursor: "2026-01-02T00:00:00.000Z" }
        AND !string::contains(<string> $same.data.output, "Camille")
        AND ($read({}, NONE, [{ reservationId: "a" }], false)).error.code = "CONNECT_RESPONSE_INVALID";
};

-- test: reservation_changes : ordre ignoré une fois, lecture par rang jusqu'à la fin, même si une page suivante est rangée
-- en tant que: runner
{
    LET $row = |$id: string, $on: string| { reservationId: $id, lastUpdatedAt: $on, status: "confirmed" };
    LET $read = |$page: any, $rows: any, $more: bool| (fn::connect_op_guesty_v0_reservation_changes_response({ response: { status: 200, headers: {}, body: { results: $rows, pagination: { hasMore: $more } } }, input: { cursor: "2026-01-02T00:00:00.000Z" }, page: $page, language: "fr" })).data;
    LET $mixed = $read(NONE, [$row("a", "2026-01-06T00:00:00.000Z"), $row("b", "2026-01-03T00:00:00.000Z")], true);
    LET $tidy = $read($mixed.next, [$row("c", "2026-01-04T00:00:00.000Z"), $row("d", "2026-01-05T00:00:00.000Z")], true);
    LET $end = $read($tidy.next, [$row("e", "2026-01-03T00:00:00.000Z")], false);
    RETURN $mixed.next == { since: "2026-01-02T00:00:00.000Z", skip: 2, top: "2026-01-06T00:00:00.000Z", unordered: true }
        AND $tidy.next == { since: "2026-01-02T00:00:00.000Z", skip: 4, top: "2026-01-06T00:00:00.000Z", unordered: true }
        AND $end.next IS NONE AND $end.output.cursor = "2026-01-06T00:00:00.000Z";
};

-- test: fonctions communes : requête du « qui suis-je » sans entrée ; erreur par statut, sans la phrase du service
-- en tant que: runner
{
    LET $r = fn::connect_op_guesty_v0_account_whoami_request({ input: {} });
    LET $refused = |$status: int| fn::connect_op_guesty_v0_error({ language: "fr", response: { status: $status, headers: {}, body: { message: "phrase du service" } } });
    RETURN $r.method = "GET" AND $r.path = ["accounts", "me"] AND $r.query IS NONE
        AND ($refused(401)).error.code = "CONNECT_REMOTE_AUTH_FAILED" AND ($refused(429)).error.code = "CONNECT_REMOTE_RATE_LIMITED"
        AND ($refused(503)).error.code = "CONNECT_REMOTE_UNAVAILABLE" AND ($refused(404)).error.code = "CONNECT_REMOTE_REJECTED"
        AND !string::contains(<string> $refused(404), "phrase");
};

-- test: reservation_changes : une date impossible (mois 13) ou entourée d'espaces est une réponse refusée, jamais une erreur de la base
-- en tant que: runner
{
    LET $read = |$date: string| fn::connect_op_guesty_v0_reservation_changes_response({
        response: { status: 200, headers: {}, body: { results: [{ reservationId: "65aff36cbf774b59c718a0c7", status: "confirmed", guestId: "65aff36cbf774b59c718a0c8", checkInDateLocalized: "2026-02-01", checkOutDateLocalized: "2026-02-03", source: "manual", channel: "manual", createdAt: "2026-01-01T09:00:00.000Z", lastUpdatedAt: $date, stay: [{ unitId: "65aff36cbf774b59c718a0c9" }], notes: { guest: "Camille Exemple" } }], pagination: { skip: 0, limit: 100, hasMore: false } } },
        input: { cursor: "2026-01-01T00:00:00.000Z" }, page: {}, language: "fr"
    });
    RETURN ($read("2026-01-02T16:00:00.000Z")).ok
        AND ($read("2026-13-02T16:00:00.000Z")).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($read(" 2026-01-02T16:00:00.000Z")).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($read("2026-01-02T16:00:00.000Z ")).error.code = "CONNECT_RESPONSE_INVALID";
};
