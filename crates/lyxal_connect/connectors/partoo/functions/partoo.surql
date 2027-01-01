-- Fonctions propres du connecteur partoo (CONNECTORS.md §8), une opération de déclencheur par interrogation :
--
--   * review_changes : avis nouveaux ou modifiés.
--
-- Documentation du fournisseur : https://developers.partoo.co/guides/api/resources/reviews/retrieve-reviews.
--
-- Fonctions pures seulement : ni écriture, ni lecture de table, ni http::*, ni secret
-- (liste blanche de ConnectorChecker, CONNECTORS.md).

-- ----------------------------------------------------------------------------
-- Aides : erreurs, dates
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_partoo_v0_error($p: object) -> object {
    LET $language = $p.language ?? "fr";
    LET $status = $p.response.status;
    IF $status = 429 {
        LET $wait = $p.response.headers["retry-after"];
        RETURN fn::error_result("CONNECT_REMOTE_RATE_LIMITED", $language, IF fn::validation_required_string($wait, 1, 12).valid { { status: $status, retry_after: $wait } } ELSE { { status: $status } });
    };
    IF $status = 401 { RETURN fn::error_result("CONNECT_REMOTE_AUTH_FAILED", $language, { status: $status }); };
    IF $status >= 500 { RETURN fn::error_result("CONNECT_REMOTE_UNAVAILABLE", $language, { status: $status }); };
    RETURN fn::error_result("CONNECT_REMOTE_REJECTED", $language, { status: $status });
} COMMENT "Partoo : erreur d'une réponse hors 200 (débit en 429, clé refusée, indisponibilité, autre refus ; jamais son texte)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_partoo_v0_date($date: any) -> option<string> {
    RETURN IF fn::validation_iso8601($date, true).valid AND string::trim($date) = $date { time::format(<datetime> $date, "%Y-%m-%dT%H:%M:%S%.9fZ") } ELSE { NONE };
} COMMENT "Partoo : date reçue, en UTC avec toute sa fraction de seconde, toujours sur neuf chiffres (l'ordre des textes est celui des dates) ; NONE si ce n'est pas une date" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- Avis (déclencheur reviews_polled)
-- ----------------------------------------------------------------------------
-- Curseur : date de modification la plus récente déjà vue, jamais comparée à l'heure de la passe. Liste rendue
-- du plus récent au plus ancien, suivie par next_cursor. Partoo reçoit certains avis jusqu'à 24 heures après leur date, et ne dit pas
-- le fuseau de son filtre : chaque passe relit deux jours avant le curseur, et la clé (avis et date de
-- modification, fraction de seconde comprise) écarte ce qui a déjà été vu. Premier passage : le dernier avis
-- seulement, rien signalé (l'an 2000 si aucun avis n'existe).

DEFINE FUNCTION OVERWRITE fn::connect_op_partoo_v0_review_changes_request($p: object) -> object {
    LET $first = $p.input.cursor IS NONE;
    LET $query = { cursor: $p.page.cursor ?? "1", per_page: IF $first { "1" } ELSE { "100" }, with_count: "false" };
    RETURN {
        method: "GET",
        path: ["reviews"],
        query: IF $first { $query } ELSE { object::extend($query, { update_date__gte: time::format(<datetime> $p.input.cursor - 2d, "%Y-%m-%dT%H:%M:%S") }) },
        auth: "default"
    };
} COMMENT "Partoo GET /v2/reviews : construit la requête ({ input : cursor (date de modification la plus récente vue ; absent : premier passage) ; page : { cursor, top } })" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_partoo_v0_review_changes_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_partoo_v0_error($p); };
    LET $language = $p.language ?? "fr";
    LET $list = $p.response.body.reviews;
    IF !type::is_array($list) { RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $language, { status: 200 }); };
    LET $rows = array::map($list, |$r| { review: $r, created: fn::connect_op_partoo_v0_date($r.date), updated: fn::connect_op_partoo_v0_date($r.update_date) });
    IF !array::all($rows, |$r| $r.updated IS NOT NONE AND type::is_int($r.review.id)) {
        RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $language, { status: 200 });
    };
    LET $since = $p.input.cursor ?? "2000-01-01T00:00:00.000000000Z";
    LET $top = array::max(array::concat([$p.page.top ?? $since], $rows.updated));
    IF $p.input.cursor IS NONE { RETURN fn::result_ok({ output: { items: [], cursor: $top } }); };
    LET $items = array::map($rows, |$r| {
        key: <string> $r.review.id + "|" + $r.updated,
        at: $r.updated,
        type: IF $r.created IS NOT NONE AND ($r.created > $since OR $r.created = $r.updated) { "review.created" } ELSE { "review.updated" },
        data: {
            review_id: $r.review.id, business_id: $r.review.business_id ?? NULL, partner: $r.review.partner ?? NULL, rating: $r.review.rating ?? NULL,
            content: $r.review.content ?? NULL, state: $r.review.state ?? NULL, link: $r.review.link ?? NULL, created_at: $r.created ?? NULL, updated_at: $r.updated
        }
    });
    LET $next = $p.response.body.next_cursor;
    IF !fn::validation_required_string($next, 1, 2048).valid { RETURN fn::result_ok({ output: { items: $items, cursor: $top } }); };
    IF $next = ($p.page.cursor ?? "1") { RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $language, { status: 200 }); };
    RETURN fn::result_ok({ output: { items: $items }, next: { cursor: $next, top: $top } });
} COMMENT "Partoo GET /v2/reviews : lit la réponse (avis : clé = identifiant et date de modification, type created ou updated ; curseur = date la plus récente, sur la dernière page ; page suivante = { cursor, top } ; premier passage : curseur seul ; jamais le nom de l'auteur)" PERMISSIONS FULL;
