-- lyxal-test: assertions
-- Connecteur ebay (lot P11, places de marché) : opérations déclarées, compte connecté, écritures de
-- prix et de quantité et interrogation des commandes en fonctions propres.
-- connecteurs: ebay
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : page suivante par l'adresse rendue ; hôte propre du compte connecté ; une offre par appel ; aucun lot ni remboursement
-- en tant que: runner
{
    LET $pkg = fn::test_connector_ebay();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    LET $offers = $op("offer_list");
    LET $who = $op("user_whoami");
    LET $price = $op("price_quantity_update");
    RETURN $offers.pagination.style = "next_url" AND $offers.pagination.next = "/next"
        AND $who.http.base_url = "https://{environment.identity}" AND $who.http.trailing_slash = true
        AND $pkg.header.address_labels.environment.hosts.sandbox.api = "api.sandbox.ebay.com"
        AND array::len($price.http.body.json.requests) = 1 AND array::len($price.http.body.json.requests[0].offers) = 1
        AND ($op("offer_publish")).effect = "write" AND ($op("listing_recommendation_find")).effect = "read"
        AND $op("order_refund") IS NONE;
};

-- test: user_whoami : identifiant et pseudonyme seulement ; identifiant absent refusé
-- en tant que: runner
{
    LET $read = |$status: int, $body: any| fn::connect_op_ebay_v0_user_whoami_response({ response: { status: $status, headers: {}, body: $body }, language: "fr" });
    RETURN ($read(200, { userId: "u1", username: "boutique", businessAccount: { email: "camille@exemple.test" } })).data.output == { account_id: "u1", account_label: "boutique" }
        AND ($read(200, { userId: "u1" })).data.output.account_label = "u1"
        AND ($read(200, { username: "boutique" })).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($read(401, NONE)).error.code = "CONNECT_REMOTE_AUTH_FAILED";
};

-- test: prix et quantité : refus d'un élément lu comme un refus dans un 200 ou un 207, sans la phrase du service
-- en tant que: runner
{
    LET $read = |$status: int, $body: any| fn::connect_op_ebay_v0_price_quantity_update_response({ response: { status: $status, headers: {}, body: $body }, language: "fr" });
    LET $refused = $read(200, { responses: [{ statusCode: 400, offerId: "1", errors: [{ errorId: 25713, message: "phrase du service" }] }] });
    LET $mixed = $read(207, { responses: [{ statusCode: 200, offerId: "1" }, { statusCode: 500, offerId: "1" }] });
    LET $multi = $read(207, { errors: [{ errorId: 25001 }] });
    RETURN ($read(200, { responses: [{ statusCode: 200, offerId: "1", sku: "s", warnings: [{ errorId: 1 }] }] })).data.output == { offer_id: "1", sku: "s" }
        AND $refused.error.code = "CONNECT_REMOTE_REJECTED" AND $refused.error.details.provider_code = "25713" AND !string::contains(<string> $refused, "phrase")
        AND $mixed.error.code = "CONNECT_REMOTE_REJECTED" AND $multi.error.code = "CONNECT_REMOTE_REJECTED"
        AND ($read(200, { responses: [] })).error.code = "CONNECT_RESPONSE_INVALID" AND ($read(200, NONE)).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($read(429, NONE)).error.code = "CONNECT_REMOTE_RATE_LIMITED";
};

-- test: order_changes : relecture dix minutes avant le curseur ; page demandée ; premier passage sur la veille
-- en tant que: runner
{
    LET $ask = |$given: object, $page: any| fn::connect_op_ebay_v0_order_changes_request({ input: $given, page: $page, config: {}, account: {}, language: "fr" });
    LET $from = $ask({ cursor: "2026-01-02T00:00:00Z" }, NONE);
    LET $next = $ask({ cursor: "2026-01-02T00:00:00Z" }, { offset: 200, top: "x" });
    LET $first = $ask({}, NONE);
    RETURN $from.query == { filter: "lastmodifieddate:[2026-01-01T23:50:00.000Z..]", limit: "200", offset: "0" }
        AND $next.query.offset = "200"
        AND string::contains($first.query.filter, time::format(time::floor(time::now(), 1h) - 1d, "%Y-%m-%dT"));
};

-- test: order_changes : premier passage sans rien signaler ; curseur au plus récent, sur la dernière page seulement ; ni acheteur ni adresse
-- en tant que: runner
{
    LET $row = |$id: any, $on: any| { orderId: $id, lastModifiedDate: $on, orderPaymentStatus: "PAID", buyer: { username: "Camille" } };
    LET $read = |$given: object, $page: any, $body: any| fn::connect_op_ebay_v0_order_changes_response({ response: { status: 200, headers: {}, body: $body }, input: $given, page: $page, language: "fr" });
    LET $from = { cursor: "2026-01-02T00:00:00.000Z" };
    LET $first = $read({}, NONE, { total: 1, orders: [$row("1", "2026-01-05T00:00:00.000Z")] });
    LET $page = $read($from, NONE, { total: 201, orders: [$row("1", "2026-01-03T00:00:00.000Z")], next: "https://api.ebay.com/x?offset=200" });
    LET $end = $read($from, $page.data.next, { total: 201, orders: [$row("3", "2026-01-02T12:00:00.000Z")] });
    LET $quiet = $read($from, NONE, { total: 0 });
    RETURN $first.data.output == { items: [], cursor: "2026-01-05T00:00:00.000Z" }
        AND $page.data.next == { offset: 200, top: "2026-01-03T00:00:00.000Z" } AND $page.data.output.cursor IS NONE
        AND $page.data.output.items.key == ["1|2026-01-03T00:00:00.000Z"]
        AND $end.data.output.cursor = "2026-01-03T00:00:00.000Z"
        AND $quiet.data.output == { items: [], cursor: "2026-01-02T00:00:00.000Z" }
        AND !string::contains(<string> $page.data.output, "Camille")
        AND array::all(["hier", "2026-13-01T00:00:00Z", " 2026-01-02T00:00:00Z", "2026-01-02T00:00:00+01:00"], |$on| ($read($from, NONE, { total: 1, orders: [$row("1", $on)] })).error.code = "CONNECT_RESPONSE_INVALID")
        AND ($read($from, NONE, {})).error.code = "CONNECT_RESPONSE_INVALID";
};

-- test: stock et erreurs : réponse commune des écritures d'un élément ; statut et numéro d'erreur lus, phrase du service jamais recopiée
-- en tant que: runner
{
    LET $p = |$status: int, $body: any| { response: { status: $status, headers: {}, body: $body }, language: "fr" };
    LET $refused = |$status: int| fn::connect_op_ebay_v0_error($p($status, { errors: [{ errorId: 1100, message: "phrase du service" }] }));
    LET $ok = $p(200, { responses: [{ statusCode: 200, sku: "s" }] });
    RETURN (fn::connect_op_ebay_v0_stock_quantity_update_response($ok)).data.output == { offer_id: NULL, sku: "s" }
        AND fn::connect_op_ebay_v0_bulk_result($ok) == fn::connect_op_ebay_v0_stock_quantity_update_response($ok)
        AND ($refused(401)).error.code = "CONNECT_REMOTE_AUTH_FAILED" AND ($refused(429)).error.code = "CONNECT_REMOTE_RATE_LIMITED"
        AND ($refused(503)).error.code = "CONNECT_REMOTE_UNAVAILABLE" AND ($refused(403)).error.code = "CONNECT_REMOTE_REJECTED"
        AND ($refused(403)).error.details.provider_code = "1100" AND !string::contains(<string> $refused(403), "phrase");
};
