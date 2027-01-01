-- lyxal-test: assertions
-- Connecteur lengow (lot P11, places de marché) : opérations déclarées, écriture d'un produit et
-- interrogation des commandes en fonctions propres.
-- connecteurs: lengow
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : barre oblique finale gardée où le service l'exige ; aucun lot de produits ; un produit écrit dans une liste d'un élément
-- en tant que: runner
{
    LET $pkg = fn::test_connector_lengow();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    LET $orders = $op("order_list");
    LET $products = $op("product_list");
    LET $upsert = $op("product_upsert");
    RETURN $orders.http.trailing_slash = true AND $orders.pagination.style = "next_url"
        AND $products.http.trailing_slash IS NONE AND $products.pagination.style = "page_number"
        AND $upsert.http.body == { json: ["input.product"] };
};

-- test: product_upsert : créé ou remplacé rendu ; refus d'un 207 lu comme un refus, sans ses motifs
-- en tant que: runner
{
    LET $read = |$status: int, $body: any| fn::connect_op_lengow_v0_product_upsert_response({ response: { status: $status, headers: {}, body: $body }, language: "fr" });
    LET $done = $read(207, [{ product_id_value: "a", status: "updated", errors: NULL }]);
    LET $refused = $read(207, [{ product_id_value: "a", status: "rejected", errors: ["phrase du service"] }]);
    RETURN $done.data.output == { product_id_value: "a", status: "updated" }
        AND $refused.error.code = "CONNECT_REMOTE_REJECTED" AND !string::contains(<string> $refused, "phrase")
        AND ($read(207, [])).error.code = "CONNECT_RESPONSE_INVALID" AND ($read(200, {})).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($read(409, {})).error.code = "CONNECT_REMOTE_REJECTED" AND ($read(401, NONE)).error.code = "CONNECT_REMOTE_AUTH_FAILED";
};

-- test: order_changes : relecture dix minutes avant le curseur, commandes passées depuis cent quatre-vingts jours ; page demandée ; premier passage sur la veille
-- en tant que: runner
{
    LET $ask = |$given: object, $page: any| fn::connect_op_lengow_v0_order_changes_request({ input: object::extend({ account_id: 7 }, $given), page: $page, config: {}, account: {}, language: "fr" });
    LET $from = $ask({ cursor: "2026-01-02T00:00:00Z" }, NONE);
    LET $next = $ask({ cursor: "2026-01-02T00:00:00Z" }, { number: 3, top: "x" });
    LET $first = $ask({}, NONE);
    RETURN $from.path = ["v3.0", "orders"] AND $from.trailing_slash = true
        AND $from.query == { account_id: "7", updated_from: "2026-01-01T23:50:00Z", marketplace_order_date_from: "2025-07-05T23:50:00Z", page_size: "100", page: "1" }
        AND $next.query.page = "3"
        AND <datetime> $first.query.updated_from > time::now() - 26h AND <datetime> $first.query.updated_from < time::now() - 23h;
};

-- test: order_changes : premier passage sans rien signaler ; curseur au plus récent, sur la dernière page seulement ; ni client ni adresse
-- en tant que: runner
{
    LET $row = |$id: any, $on: any| { marketplace: "amazon_fr", marketplace_order_id: $id, updated_at: $on, lengow_status: "shipped", billing_address: { full_name: "Camille" } };
    LET $read = |$given: object, $page: any, $rows: any, $following: any| fn::connect_op_lengow_v0_order_changes_response({ response: { status: 200, headers: {}, body: { results: $rows, next: $following } }, input: $given, page: $page, language: "fr" });
    LET $from = { account_id: 7, cursor: "2026-01-02T00:00:00.000Z" };
    LET $first = $read({ account_id: 7 }, NONE, [$row("1", "2026-01-05T00:00:00Z")], NULL);
    LET $page = $read($from, NONE, [$row("1", "2026-01-03T00:00:00Z"), $row("2", "2026-01-03T01:00:00+02:00")], "https://api.lengow.io/v3.0/orders/?page=2");
    LET $end = $read($from, $page.data.next, [$row("3", "2026-01-02T12:00:00Z")], NULL);
    LET $quiet = $read($from, NONE, [], NULL);
    RETURN $first.data.output == { items: [], cursor: "2026-01-05T00:00:00.000Z" }
        AND $page.data.next == { number: 2, top: "2026-01-03T00:00:00.000Z" } AND $page.data.output.cursor IS NONE
        AND $page.data.output.items.key == ["amazon_fr|1|2026-01-03T00:00:00Z", "amazon_fr|2|2026-01-03T01:00:00+02:00"]
        AND $end.data.output.cursor = "2026-01-03T00:00:00.000Z"
        AND $quiet.data.output == { items: [], cursor: "2026-01-02T00:00:00.000Z" }
        AND !string::contains(<string> $page.data.output, "Camille")
        AND array::all(["hier", "2026-13-01T00:00:00Z", " 2026-01-02T00:00:00Z"], |$on| ($read($from, NONE, [$row("1", $on)], NULL)).error.code = "CONNECT_RESPONSE_INVALID")
        AND ($read($from, NONE, NONE, NULL)).error.code = "CONNECT_RESPONSE_INVALID";
};

-- test: erreurs : statut lu, phrase du service jamais recopiée
-- en tant que: runner
{
    LET $refused = |$status: int| fn::connect_op_lengow_v0_error({ language: "fr", response: { status: $status, headers: {}, body: { message: "phrase du service" } } });
    RETURN ($refused(401)).error.code = "CONNECT_REMOTE_AUTH_FAILED" AND ($refused(429)).error.code = "CONNECT_REMOTE_RATE_LIMITED"
        AND ($refused(503)).error.code = "CONNECT_REMOTE_UNAVAILABLE" AND ($refused(422)).error.code = "CONNECT_REMOTE_REJECTED"
        AND !string::contains(<string> $refused(422), "phrase");
};
