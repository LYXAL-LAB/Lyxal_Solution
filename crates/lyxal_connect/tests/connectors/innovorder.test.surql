-- lyxal-test: assertions
-- Connecteur innovorder (lot P10, caisse et restauration) : opérations déclarées, « qui suis-je » et
-- interrogation des commandes modifiées en fonctions propres.
-- connecteurs: innovorder
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : ni mot de passe, ni code de caisse, ni carte bancaire, ni remise à zéro des soldes ; stocks et clients suivis par curseur
-- en tant que: runner
{
    LET $pkg = fn::test_connector_innovorder();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    LET $stock = $op("stock_list");
    LET $changed = $op("changed_customer_list");
    LET $orders = $op("order_list");
    LET $made = $op("customer_create");
    RETURN $stock.pagination.next = "/data/nextCursor" AND $changed.pagination.has_more = "/metadata/pagination/hasMore"
        AND $orders.pagination.total = "/data/count"
        AND $made.input.fields.first_name IS NOT NONE AND !string::contains(<string> $made.input, "password")
        AND !array::any($pkg.operations, |$o| {
            LET $path = array::join($o.http.path ?? [], "/");
            RETURN string::contains($path, "pos_access") OR string::contains($path, "cards/v2") OR string::contains($path, "raz") OR string::contains($path, "reset") OR string::starts_with($path, "users");
        });
};

-- test: account_whoami : compte d'intégration, enseignes et restaurants ; ni personne ni adresse
-- en tant que: runner
{
    LET $read = |$status: int, $body: any| fn::connect_op_innovorder_v0_account_whoami_response({ response: { status: $status, headers: {}, body: $body }, language: "fr" });
    LET $person = { userId: 7, firstName: "Camille", email: "camille@example.com", role: "brand", brands: [{ brandId: 1, name: "Enseigne" }], restaurants: [{ restaurantId: 2, name: "Salle", brandId: 1 }] };
    LET $good = $read(200, { status: 200, data: $person });
    LET $place = $read(200, { data: object::extend($person, { role: "restaurant" }) });
    LET $bare = $read(200, { data: { userId: 7 } });
    RETURN $good.data.output == { account_id: "7", account_label: "Enseigne", role: "brand", brands: [{ id: 1, name: "Enseigne" }], restaurants: [{ id: 2, name: "Salle", brand_id: 1 }] }
        AND $place.data.output.account_label = "Salle" AND $bare.data.output.account_label = "7"
        AND !string::contains(<string> $good, "amille")
        AND ($read(200, {})).error.code = "CONNECT_RESPONSE_INVALID" AND ($read(401, {})).error.code = "CONNECT_REMOTE_AUTH_FAILED";
};

-- test: order_changes : premier passage sur la commande la plus récente ; relecture une heure avant le curseur ; page suivante au même départ, plus loin dans le rang
-- en tant que: runner
{
    LET $ask = |$given: object, $page: any| fn::connect_op_innovorder_v0_order_changes_request({ input: object::extend({ restaurant_id: "200" }, $given), page: $page, config: {}, account: {}, language: "fr" });
    LET $first = $ask({}, NONE);
    LET $from = $ask({ cursor: "2026-01-02T00:00:00.000Z" }, NONE);
    LET $next = $ask({ cursor: "2026-01-02T00:00:00.000Z" }, { from: "2026-01-03T00:00:00.000Z", offset: 100, top: "x" });
    RETURN $first.path = ["v1", "orders"] AND $first.query == { restaurantId: "200", order: "-lastUpdateDate", limit: "1" }
        AND $from.query == { restaurantId: "200", ticketStartDate: "2026-01-01T23:00:00.000Z", order: "lastUpdateDate", limit: "100", offset: "0" }
        AND $next.query.ticketStartDate = "2026-01-03T00:00:00.000Z" AND $next.query.offset = "100";
};

-- test: order_changes : premier passage sans rien signaler ; curseur au plus récent, sur la dernière page seulement ; suite selon data.count, même si une page réunit des versions ; ni client ni adresse
-- en tant que: runner
{
    LET $row = |$id: string, $on: string| { omnichannelOrderId: $id, status: "PAID", lastUpdateDate: $on, customer: { firstName: "Camille" }, deliveryAddress: { route: "Camille" } };
    LET $read = |$given: object, $page: any, $rows: any, $count: any| fn::connect_op_innovorder_v0_order_changes_response({ response: { status: 200, headers: {}, body: { data: { omnichannelOrders: $rows, count: $count } } }, input: $given, page: $page, language: "fr" });
    LET $from = { cursor: "2026-01-02T00:00:00.000Z" };
    LET $first = $read({}, NONE, [$row("a", "2026-01-05T00:00:00.000Z")], 9);
    LET $nothing = $read({}, NONE, [], 0);
    LET $short = $read($from, NONE, [$row("a", "2026-01-01T23:30:00.000Z"), $row("b", "2026-01-03T00:00:00.000Z")], 2);
    -- 201 lignes chez le service, versions d'une même commande réunies dans chaque page
    LET $page = $read($from, NONE, [$row("a", "2026-01-03T00:00:00.000Z")], 201);
    LET $bare = $read($from, $page.data.next, [], 201);
    LET $end = $read($from, $bare.data.next, [$row("c", "2026-01-04T00:00:00.000Z")], 201);
    LET $exact = $read($from, NONE, [$row("a", "2026-01-03T00:00:00.000Z")], 100);
    LET $quiet = $read($from, NONE, [], 0);
    RETURN $first.data.output == { items: [], cursor: "2026-01-05T00:00:00.000Z" }
        AND <datetime> $nothing.data.output.cursor > time::now() - 1m
        AND $short.data.output.cursor = "2026-01-03T00:00:00.000Z" AND $short.data.next IS NONE
        AND $short.data.output.items.key == ["a|2026-01-01T23:30:00.000Z", "b|2026-01-03T00:00:00.000Z"]
        AND $page.data.next == { from: "2026-01-01T23:00:00.000Z", offset: 100, top: "2026-01-03T00:00:00.000Z" } AND $page.data.output.cursor IS NONE
        AND $bare.data.next == { from: "2026-01-01T23:00:00.000Z", offset: 200, top: "2026-01-03T00:00:00.000Z" }
        AND $end.data.next IS NONE AND $end.data.output.cursor = "2026-01-04T00:00:00.000Z"
        AND $exact.data.next IS NONE AND $exact.data.output.cursor = "2026-01-03T00:00:00.000Z"
        AND $quiet.data.output == { items: [], cursor: "2026-01-02T00:00:00.000Z" }
        AND !string::contains(<string> $short, "Camille")
        AND ($read($from, NONE, [{ omnichannelOrderId: "a" }], 1)).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($read($from, NONE, NONE, 0)).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($read($from, NONE, [], NONE)).error.code = "CONNECT_RESPONSE_INVALID";
};

-- test: fonctions communes : requête du « qui suis-je » sans entrée ; erreur par statut, sans la phrase du service
-- en tant que: runner
{
    LET $r = fn::connect_op_innovorder_v0_account_whoami_request({ input: {} });
    LET $refused = |$status: int| fn::connect_op_innovorder_v0_error({ language: "fr", response: { status: $status, headers: {}, body: { message: "phrase du service" } } });
    RETURN $r.method = "GET" AND $r.path = ["oauth", "me"]
        AND ($refused(401)).error.code = "CONNECT_REMOTE_AUTH_FAILED" AND ($refused(429)).error.code = "CONNECT_REMOTE_RATE_LIMITED"
        AND ($refused(503)).error.code = "CONNECT_REMOTE_UNAVAILABLE" AND ($refused(404)).error.code = "CONNECT_REMOTE_REJECTED"
        AND !string::contains(<string> $refused(404), "phrase");
};

-- test: order_changes : une date impossible (mois 13) ou entourée d'espaces est une réponse refusée, jamais une erreur de la base
-- en tant que: runner
{
    LET $read = |$date: string| fn::connect_op_innovorder_v0_order_changes_response({
        response: { status: 200, headers: {}, body: { status: 200, code: "omnichannel_orders_succeed", data: { count: 1, omnichannelOrders: [{ omnichannelOrderId: "12345678", orderUuid: "a1b2c3d4-e5f6-4890-abcd-ef1234567890", brandId: 100, restaurantId: 200, status: "PAID", channelId: "2", consumptionModeId: 1, ticketNumber: "A042", currency: "EUR", startDate: "2026-01-02T10:30:00.000Z", lastUpdateDate: $date, totalPriceWithTaxIncluded: 1850, customer: { firstName: "Camille", lastName: "Exemple" } }] } } },
        input: { restaurant_id: "200", cursor: "2026-01-02T00:00:00.000Z" }, page: {}, language: "fr"
    });
    RETURN ($read("2026-01-02T10:32:00.000Z")).ok
        AND ($read("2026-13-02T10:32:00.000Z")).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($read(" 2026-01-02T10:32:00.000Z")).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($read("2026-01-02T10:32:00.000Z ")).error.code = "CONNECT_RESPONSE_INVALID";
};
