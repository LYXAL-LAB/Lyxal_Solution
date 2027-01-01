-- Fonctions propres du connecteur avis_verifies (CONNECTORS.md §8), deux opérations de déclencheurs par interrogation :
--
--   * product_review_changes : avis publiés sur les produits ;
--   * brand_review_changes : avis publiés sur la marque et ses boutiques.
--
-- Documentation du fournisseur : https://developers.skeepers.io/verified-reviews (« Periodic updates », « Pagination »).
--
-- Fonctions pures seulement : ni écriture, ni lecture de table, ni http::*, ni secret
-- (liste blanche de ConnectorChecker, CONNECTORS.md).

-- ----------------------------------------------------------------------------
-- Aides : erreurs, dates, page suivante
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_avis_verifies_v0_error($p: object) -> object {
    LET $language = $p.language ?? "fr";
    LET $status = $p.response.status;
    LET $code = $p.response.body.error;
    LET $details = IF fn::validation_required_string($code, 1, 128).valid { { status: $status, provider_code: $code } } ELSE { { status: $status } };
    IF $status = 429 {
        LET $wait = $p.response.headers["retry-after"];
        RETURN fn::error_result("CONNECT_REMOTE_RATE_LIMITED", $language, IF fn::validation_required_string($wait, 1, 12).valid { object::extend($details, { retry_after: $wait }) } ELSE { $details });
    };
    IF $status = 401 { RETURN fn::error_result("CONNECT_REMOTE_AUTH_FAILED", $language, $details); };
    IF $status >= 500 { RETURN fn::error_result("CONNECT_REMOTE_UNAVAILABLE", $language, $details); };
    RETURN fn::error_result("CONNECT_REMOTE_REJECTED", $language, $details);
} COMMENT "Avis Vérifiés : erreur d'une réponse hors 200 (code au pointeur /error, débit en 429, jeton refusé, indisponibilité, autre refus ; jamais son texte)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_avis_verifies_v0_date($date: any) -> option<string> {
    RETURN IF fn::validation_iso8601($date, true).valid AND string::trim($date) = $date { time::format(<datetime> $date, "%Y-%m-%dT%H:%M:%SZ") } ELSE { NONE };
} COMMENT "Avis Vérifiés : date reçue, en UTC à la seconde ; NONE si ce n'est pas une date" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_avis_verifies_v0_next_url($link: any) -> option<string> {
    IF !fn::validation_required_string($link, 1, 8192).valid { RETURN NONE; };
    LET $found = array::find(string::split($link, ","), |$part| string::contains($part, "rel=\"next\"") AND string::contains($part, "<") AND string::contains($part, ">"));
    RETURN IF $found IS NONE { NONE } ELSE { string::split(string::split($found, "<")[1], ">")[0] };
} COMMENT "Avis Vérifiés : adresse de la page suivante lue dans l'en-tête Link ; NONE sur la dernière page" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- Avis publiés (déclencheurs product_reviews_polled et brand_reviews_polled)
-- ----------------------------------------------------------------------------
-- Curseur : date de publication la plus récente déjà vue, jamais comparée à l'heure de la passe ; la clé
-- (identifiant de l'avis) écarte ce qui a déjà été vu à cette date. Avis des produits : filtrés par date,
-- du plus ancien au plus récent. Avis de la marque : le service n'offre pas ce filtre, la liste est lue du
-- plus récent au plus ancien jusqu'au curseur, comme Skeepers le conseille, ou jusqu'au bout si l'ordre n'est pas
-- respecté. Premier passage : le dernier
-- avis seulement, rien signalé (l'an 2000 si aucun avis n'est publié).

DEFINE FUNCTION OVERWRITE fn::connect_op_avis_verifies_v0_changes_request($p: object, $kind: string) -> object {
    IF $p.page.url IS NOT NONE { RETURN { method: "GET", url: $p.page.url, auth: "default" }; };
    LET $first = $p.input.cursor IS NONE;
    LET $query = { sort: "publish_date", limit: IF $first { "1" } ELSE { "200" } };
    RETURN {
        method: "GET",
        path: ["v2", "published", $kind, "reviews"],
        query: IF $first OR $kind = "brands" { object::extend($query, { desc: "publish_date" }) } ELSE { object::extend($query, { "publish_date.gte": $p.input.cursor }) },
        auth: "default"
    };
} COMMENT "Avis Vérifiés GET /v2/published/products/reviews ou /v2/published/brands/reviews : construit la requête ({ input : cursor (date de publication la plus récente vue ; absent : premier passage) ; page : { url, top, last (dernière date lue), unordered (ordre manqué pendant la passe) } })" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_avis_verifies_v0_changes_response($p: object, $kind: string) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_avis_verifies_v0_error($p); };
    LET $language = $p.language ?? "fr";
    LET $list = $p.response.body;
    IF !type::is_array($list) { RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $language, { status: 200 }); };
    LET $rows = array::map($list, |$r| { review: $r, at: fn::connect_op_avis_verifies_v0_date($r.publish_date) });
    IF !array::all($rows, |$r| $r.at IS NOT NONE AND fn::validation_required_string($r.review.review_id, 1, 128).valid) {
        RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $language, { status: 200 });
    };
    LET $since = $p.input.cursor ?? "2000-01-01T00:00:00Z";
    LET $top = array::max(array::concat([$p.page.top ?? $since], $rows.at));
    IF $p.input.cursor IS NONE { RETURN fn::result_ok({ output: { items: [], cursor: $top } }); };
    LET $items = array::map(array::filter($rows, |$r| $r.at >= $since), |$r| {
        key: $r.review.review_id,
        at: $r.at,
        type: IF $kind = "brands" { "brand_review.published" } ELSE { "product_review.published" },
        data: {
            review_id: $r.review.review_id, rate: $r.review.review_rate ?? NULL, content: $r.review.review_content ?? NULL, locale: $r.review.locale ?? NULL,
            is_verified: $r.review.is_verified ?? NULL, published_at: $r.at, order_reference: $r.review.order_reference ?? NULL,
            product_variation_id: $r.review.product_variation_id ?? NULL, product_name: $r.review.product_name ?? NULL,
            website_id: $r.review.website_id ?? NULL, shop_key: $r.review.shop_key ?? NULL
        }
    });
    -- Avis de la marque : tout ce qui suit un avis plus ancien que le curseur est déjà vu, tant que la liste respecte l'ordre
    -- demandé. Ordre manqué une fois : la liste est lue jusqu'au bout, même si une page suivante est rangée
    LET $mixed = $p.page.unordered = true OR $rows.at != array::sort::desc($rows.at) OR (!array::is_empty($rows) AND $rows[0].at > ($p.page.last ?? $rows[0].at));
    LET $next = IF $kind = "brands" AND !$mixed AND array::len($items) < array::len($rows) { NONE } ELSE { fn::connect_op_avis_verifies_v0_next_url($p.response.headers.link) };
    IF $next IS NOT NONE AND $next = $p.page.url { RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $language, { status: 200 }); };
    IF $next IS NONE { RETURN fn::result_ok({ output: { items: $items, cursor: $top } }); };
    RETURN fn::result_ok({ output: { items: $items }, next: IF $kind = "brands" { { url: $next, top: $top, last: array::last($rows.at) ?? $p.page.last, unordered: $mixed } } ELSE { { url: $next, top: $top } } });
} COMMENT "Avis Vérifiés GET /v2/published/products/reviews ou /v2/published/brands/reviews : lit la réponse (avis publiés depuis le curseur : clé = identifiant ; curseur = date la plus récente, sur la dernière page ; page suivante = { url, top }, et pour la marque { last, unordered } ; premier passage : curseur seul ; jamais le nom de l'auteur)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_avis_verifies_v0_product_review_changes_request($p: object) -> object {
    RETURN fn::connect_op_avis_verifies_v0_changes_request($p, "products");
} COMMENT "Avis Vérifiés GET /v2/published/products/reviews : construit la requête du déclencheur" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_avis_verifies_v0_product_review_changes_response($p: object) -> object {
    RETURN fn::connect_op_avis_verifies_v0_changes_response($p, "products");
} COMMENT "Avis Vérifiés GET /v2/published/products/reviews : lit la réponse du déclencheur" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_avis_verifies_v0_brand_review_changes_request($p: object) -> object {
    RETURN fn::connect_op_avis_verifies_v0_changes_request($p, "brands");
} COMMENT "Avis Vérifiés GET /v2/published/brands/reviews : construit la requête du déclencheur" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_avis_verifies_v0_brand_review_changes_response($p: object) -> object {
    RETURN fn::connect_op_avis_verifies_v0_changes_response($p, "brands");
} COMMENT "Avis Vérifiés GET /v2/published/brands/reviews : lit la réponse du déclencheur" PERMISSIONS FULL;
