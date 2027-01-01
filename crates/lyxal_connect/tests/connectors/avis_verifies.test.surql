-- lyxal-test: assertions
-- Connecteur avis_verifies (lot P13) : opérations déclarées, déclencheurs des avis des produits et de la marque.
-- connecteurs: avis_verifies
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : un achat par appel, refus rendu dans un 206 lu comme un refus
-- en tant que: runner
{
    LET $pkg = fn::test_connector_avis_verifies();
    LET $send = array::find($pkg.operations, |$o| $o.id = "purchase_send");
    LET $read = |$row: object| fn::connect_declared_response($send, { response: { status: 206, headers: {}, body: [$row] }, input: {}, language: "fr" });
    RETURN $pkg.header.auth.kind == ["oauth2_client_credentials"] AND $send.effect = "write" AND type::is_array($send.http.body.json)
        AND ($read({ id: "a", purchase_event_status: "CREATED" })).ok
        AND ($read({ log_status: "not_ok", error_description: "Duplicated rows" })).error.code = "CONNECT_REMOTE_REJECTED";
};

-- test: product_review_changes : filtre par date, page suivante de l'en-tête Link, premier passage sans rien signaler
-- en tant que: runner
{
    LET $request = |$input: object, $page: any| fn::connect_op_avis_verifies_v0_product_review_changes_request({ input: $input, page: $page });
    LET $read = |$rows: any, $cursor: any, $page: any, $link: any| fn::connect_op_avis_verifies_v0_product_review_changes_response({ response: { status: 200, headers: { link: $link }, body: $rows }, input: { cursor: $cursor }, page: $page, language: "fr" });
    LET $review = |$id: string, $at: any| { review_id: $id, publish_date: $at, review_rate: 5, author_lastname: "Exemple" };
    LET $link = "<https://verified-reviews.api.skeepers.io/v2/published/products/reviews?cursor=p0>; rel=\"prev\", <https://verified-reviews.api.skeepers.io/v2/published/products/reviews?cursor=p2>; rel=\"next\"";
    LET $page = $read([$review("a", "2026-12-30T09:00:00Z"), $review("b", "2026-12-30T10:00:00.250+00:00")], "2026-12-30T09:00:00Z", NONE, $link);
    LET $last = $read([$review("c", "2026-12-30T09:30:00Z")], "2026-12-30T09:00:00Z", $page.data.next, NONE);
    RETURN ($request({}, NONE)).query == { sort: "publish_date", desc: "publish_date", limit: "1" }
        AND ($request({ cursor: "2026-12-30T09:00:00Z" }, NONE)).query == { sort: "publish_date", limit: "200", "publish_date.gte": "2026-12-30T09:00:00Z" }
        AND ($request({ cursor: "2026-12-30T09:00:00Z" }, $page.data.next)).url = "https://verified-reviews.api.skeepers.io/v2/published/products/reviews?cursor=p2"
        AND ($read([$review("a", "2026-12-30T09:00:00Z")], NONE, NONE, $link)).data == { output: { items: [], cursor: "2026-12-30T09:00:00Z" } }
        AND ($read([], NONE, NONE, NONE)).data.output.cursor = "2000-01-01T00:00:00Z"
        AND $page.data.next.top = "2026-12-30T10:00:00Z" AND $page.data.output.cursor IS NONE AND $page.data.output.items.key == ["a", "b"]
        AND $page.data.output.items[0].type = "product_review.published" AND !string::contains(<string> $page.data.output, "Exemple")
        AND $last.data.output.cursor = "2026-12-30T10:00:00Z" AND $last.data.next IS NONE
        -- Une suite qui n'avance pas est refusée
        AND ($read([$review("a", "2026-12-30T09:00:00Z")], "2026-12-30T09:00:00Z", $page.data.next, $link)).error.code = "CONNECT_RESPONSE_INVALID";
};

-- test: brand_review_changes : du plus récent au plus ancien, arrêt au curseur
-- en tant que: runner
{
    LET $read = |$rows: any, $link: any| fn::connect_op_avis_verifies_v0_brand_review_changes_response({ response: { status: 200, headers: { link: $link }, body: $rows }, input: { cursor: "2026-12-30T09:00:00Z" }, language: "fr" });
    LET $review = |$id: string, $at: any| { review_id: $id, publish_date: $at, shop_key: "B001" };
    LET $link = "<https://verified-reviews.api.skeepers.io/v2/published/brands/reviews?cursor=p2>; rel=\"next\"";
    LET $done = $read([$review("b", "2026-12-30T10:00:00Z"), $review("a", "2026-12-30T09:00:00Z"), $review("z", "2026-12-29T09:00:00Z")], $link);
    RETURN (fn::connect_op_avis_verifies_v0_brand_review_changes_request({ input: { cursor: "2026-12-30T09:00:00Z" } })).query == { sort: "publish_date", desc: "publish_date", limit: "200" }
        AND ($read([$review("b", "2026-12-30T10:00:00Z")], $link)).data.next IS NOT NONE
        AND $done.data.next IS NONE AND $done.data.output.items.key == ["b", "a"] AND $done.data.output.cursor = "2026-12-30T10:00:00Z";
};

-- test: brand_review_changes : ordre manqué une fois, liste lue jusqu'au bout même si une page suivante est rangée
-- en tant que: runner
{
    LET $read = |$rows: any, $page: any, $link: any| fn::connect_op_avis_verifies_v0_brand_review_changes_response({ response: { status: 200, headers: { link: $link }, body: $rows }, input: { cursor: "2026-12-30T09:00:00Z" }, page: $page, language: "fr" });
    LET $review = |$id: string, $at: any| { review_id: $id, publish_date: $at, shop_key: "B001" };
    LET $link = |$page: string| "<https://verified-reviews.api.skeepers.io/v2/published/brands/reviews?cursor=" + $page + ">; rel=\"next\"";
    LET $one = $read([$review("z", "2026-12-29T09:00:00Z"), $review("a", "2026-12-30T10:00:00Z")], {}, $link("p2"));
    LET $two = $read([$review("b", "2026-12-30T12:00:00Z"), $review("y", "2026-12-28T09:00:00Z")], $one.data.next, $link("p3"));
    LET $three = $read([$review("c", "2026-12-30T11:00:00Z")], $two.data.next, NONE);
    LET $newer = $read([$review("e", "2026-12-30T11:00:00Z"), $review("x", "2026-12-28T09:00:00Z")], { url: "https://verified-reviews.api.skeepers.io/p", last: "2026-12-30T10:00:00Z", unordered: false }, $link("p4"));
    RETURN $one.data.next.unordered = true AND $one.data.output.items.key == ["a"]
        AND $two.data.next.unordered = true AND $two.data.output.items.key == ["b"]
        AND $three.data.next IS NONE AND $three.data.output.items.key == ["c"] AND $three.data.output.cursor = "2026-12-30T12:00:00Z"
        AND $newer.data.next.unordered = true;
};

-- test: dates et identifiants illisibles refusés, erreurs du service
-- en tant que: runner
{
    LET $read = |$status: int, $body: any| fn::connect_op_avis_verifies_v0_brand_review_changes_response({ response: { status: $status, headers: { "retry-after": "30" }, body: $body }, input: { cursor: "2026-12-30T09:00:00Z" }, language: "fr" }).error;
    RETURN array::all([{}, [{ review_id: "a", publish_date: "2026-13-01T00:00:00Z" }], [{ review_id: "a", publish_date: " 2026-12-30T10:00:00Z" }], [{ review_id: 1, publish_date: "2026-12-30T10:00:00Z" }]], |$b| ($read(200, $b)).code = "CONNECT_RESPONSE_INVALID")
        AND ($read(400, { error: "Invalid Cursor" })).details.provider_code = "Invalid Cursor" AND ($read(401, {})).code = "CONNECT_REMOTE_AUTH_FAILED"
        AND ($read(429, {})).details.retry_after = "30" AND ($read(503, NONE)).code = "CONNECT_REMOTE_UNAVAILABLE";
};
