-- lyxal-test: assertions
-- Connecteur lightspeed_restaurant (lot P10, caisse et restauration) : opérations déclarées,
-- « qui suis-je » et interrogation des ventes closes en fonctions propres.
-- connecteurs: lightspeed_restaurant
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : ni webhook à mot de passe, ni clé du logiciel hôtelier, ni code personnel de caisse ; pages selon la famille d'appels
-- en tant que: runner
{
    LET $pkg = fn::test_connector_lightspeed_restaurant();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    LET $sales = $op("sale_list");
    LET $payments = $op("lightspeed_payment_list");
    LET $shifts = $op("shift_list");
    LET $user = $op("pos_user_create");
    LET $lookup = $op("item_availability_search");
    RETURN $sales.pagination.style = "page_token" AND $payments.pagination.next = "/nextOffset"
        AND $shifts.pagination.start = 1 AND $shifts.pagination.items = "/data/shifts"
        AND $lookup.effect = "read"
        AND $user.input.fields.username IS NOT NONE AND !string::contains(<string> $user, "pin")
        AND !array::any($pkg.operations.id, |$id| string::contains($id, "webhook") OR string::contains($id, "provider") OR string::contains($id, "reservation"));
};

-- test: account_whoami : première entreprise et établissements ; réponse sans entreprise refusée
-- en tant que: runner
{
    LET $read = |$status: int, $body: any| fn::connect_op_lightspeed_restaurant_v0_account_whoami_response({ response: { status: $status, headers: {}, body: $body }, language: "fr" });
    LET $good = $read(200, { _embedded: { businessList: [{ businessId: 12, businessName: "Restaurant", businessLocations: [{ blID: 34, blName: "Salle", timezone: "Europe/Paris", country: "FR" }] }, { businessId: 13 }] } });
    LET $bare = $read(200, { _embedded: { businessList: [{ businessId: 12 }] } });
    RETURN $good.data.output == { account_id: "12", account_label: "Restaurant", business_locations: [{ id: "34", name: "Salle", timezone: "Europe/Paris" }] }
        AND $bare.data.output == { account_id: "12", account_label: "12", business_locations: [] }
        AND ($read(200, { _embedded: { businessList: [] } })).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($read(200, {})).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($read(401, {})).error.code = "CONNECT_REMOTE_AUTH_FAILED";
};

-- test: sale_changes : relecture deux heures avant le curseur ; jeton de page ; premier passage sur la veille ; curseur de plus d'un an ramené à la période acceptée
-- en tant que: runner
{
    LET $ask = |$given: object, $page: any| fn::connect_op_lightspeed_restaurant_v0_sale_changes_request({ input: object::extend({ business_location_id: "34" }, $given), page: $page, config: {}, account: {}, language: "fr" });
    LET $recent = time::floor(time::now(), 1s) - 3d;
    LET $from = $ask({ cursor: time::format($recent, "%Y-%m-%dT%H:%M:%SZ") }, NONE);
    LET $next = $ask({ cursor: time::format($recent, "%Y-%m-%dT%H:%M:%SZ") }, { token: "t2", top: "x" });
    LET $first = $ask({}, NONE);
    LET $old = $ask({ cursor: "2020-01-01T00:00:00Z" }, NONE);
    RETURN $from.path = ["f", "v2", "business-location", "34", "sales"]
        AND $from.query == { from: time::format($recent - 2h, "%Y-%m-%dT%H:%M:%SZ"), pageSize: "100" }
        AND $next.query == object::extend($from.query, { nextPageToken: "t2" })
        AND <datetime> $first.query.from > time::now() - 26h AND <datetime> $first.query.from < time::now() - 23h
        AND <datetime> $old.query.from > time::now() - 365d;
};

-- test: sale_changes : premier passage sans rien signaler ; curseur au plus récent, sur la dernière page seulement ; jeton répété refusé ; ni client ni équipier nommé
-- en tant que: runner
{
    LET $row = |$id: string, $kind: any, $on: string| { accountFiscId: $id, type: $kind, timeClosed: $on, ownerName: "Camille", consumer: { name: "Camille" } };
    LET $read = |$given: object, $page: any, $rows: any, $following: any| fn::connect_op_lightspeed_restaurant_v0_sale_changes_response({ response: { status: 200, headers: {}, body: { sales: $rows, nextPageToken: $following } }, input: $given, page: $page, language: "fr" });
    LET $from = { cursor: "2026-01-02T00:00:00.000Z" };
    LET $first = $read({}, NONE, [$row("a", "SALE", "2026-01-05T00:00:00.000Z")], NONE);
    LET $nothing = $read({}, NONE, [], NONE);
    LET $page = $read($from, NONE, [$row("a", "SALE", "2026-01-01T23:00:00.000Z"), $row("b", "REFUND", "2026-01-03T00:00:00.000Z")], "t2");
    LET $end = $read($from, $page.data.next, [$row("c", NONE, "2026-01-02T12:00:00.000Z")], "");
    LET $quiet = $read($from, NONE, [], NONE);
    RETURN $first.data.output == { items: [], cursor: "2026-01-05T00:00:00.000Z" }
        AND <datetime> $nothing.data.output.cursor < time::now() - 23h
        AND $page.data.next == { token: "t2", top: "2026-01-03T00:00:00.000Z" } AND $page.data.output.cursor IS NONE
        AND $page.data.output.items.type == ["sale.closed", "sale.refund"]
        AND $end.data.output.cursor = "2026-01-03T00:00:00.000Z" AND $end.data.output.items.key == ["c|SALE|2026-01-02T12:00:00.000Z"]
        AND $quiet.data.output == { items: [], cursor: "2026-01-02T00:00:00.000Z" }
        AND !string::contains(<string> $page.data.output, "Camille")
        AND ($read($from, { token: "t2", top: "x" }, [$row("a", "SALE", "2026-01-03T00:00:00.000Z")], "t2")).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($read($from, NONE, [{ accountFiscId: "a" }], NONE)).error.code = "CONNECT_RESPONSE_INVALID";
};

-- test: fonctions communes : requête du « qui suis-je » sans entrée ; erreur par statut, sans la phrase du service
-- en tant que: runner
{
    LET $r = fn::connect_op_lightspeed_restaurant_v0_account_whoami_request({ input: {} });
    LET $refused = |$status: int| fn::connect_op_lightspeed_restaurant_v0_error({ language: "fr", response: { status: $status, headers: {}, body: { message: "phrase du service" } } });
    RETURN $r.method = "GET" AND $r.path = ["f", "data", "businesses"]
        AND ($refused(401)).error.code = "CONNECT_REMOTE_AUTH_FAILED" AND ($refused(429)).error.code = "CONNECT_REMOTE_RATE_LIMITED"
        AND ($refused(503)).error.code = "CONNECT_REMOTE_UNAVAILABLE" AND ($refused(404)).error.code = "CONNECT_REMOTE_REJECTED"
        AND !string::contains(<string> $refused(404), "phrase");
};

-- test: sale_changes : une date impossible (mois 13) ou entourée d'espaces est une réponse refusée, jamais une erreur de la base
-- en tant que: runner
{
    LET $read = |$date: string| fn::connect_op_lightspeed_restaurant_v0_sale_changes_response({
        response: { status: 200, headers: {}, body: { sales: [{ accountReference: "57X0j3hzTZ2oo9sdVWiUog", accountFiscId: "A65315.17", receiptId: "R65315.13", type: "SALE", cancelled: false, tableNumber: "1", tableName: "Salle, table 1", accountProfileCode: "SURPLACE", ownerName: "Camille Exemple", ownerId: 14670, nbCovers: 2.0, dineIn: true, timeOfOpening: "2036-01-02T15:00:00.000Z", timeClosed: $date }] } },
        input: { business_location_id: "1234567890", cursor: "2036-01-02T00:00:00.000Z" }, page: {}, language: "fr"
    });
    RETURN ($read("2036-01-02T16:00:00.250Z")).ok
        AND ($read("2036-13-02T16:00:00.250Z")).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($read(" 2036-01-02T16:00:00.250Z")).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($read("2036-01-02T16:00:00.250Z ")).error.code = "CONNECT_RESPONSE_INVALID";
};
