-- Fonctions propres du connecteur trustpilot (CONNECTORS.md §8), une opération de déclencheur par interrogation :
--
--   * review_changes : nouveaux avis de service d'une entreprise.
--
-- Documentation du fournisseur : https://developers.trustpilot.com/business-units-api/.
--
-- Fonctions pures seulement : ni écriture, ni lecture de table, ni http::*, ni secret
-- (liste blanche de ConnectorChecker, CONNECTORS.md).

-- ----------------------------------------------------------------------------
-- Aides : erreurs, dates
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_trustpilot_v0_error($p: object) -> object {
    LET $language = $p.language ?? "fr";
    LET $status = $p.response.status;
    IF $status = 429 {
        LET $wait = $p.response.headers["retry-after"];
        RETURN fn::error_result("CONNECT_REMOTE_RATE_LIMITED", $language, IF fn::validation_required_string($wait, 1, 12).valid { { status: $status, retry_after: $wait } } ELSE { { status: $status } });
    };
    IF $status = 401 { RETURN fn::error_result("CONNECT_REMOTE_AUTH_FAILED", $language, { status: $status }); };
    IF $status >= 500 { RETURN fn::error_result("CONNECT_REMOTE_UNAVAILABLE", $language, { status: $status }); };
    RETURN fn::error_result("CONNECT_REMOTE_REJECTED", $language, { status: $status });
} COMMENT "Trustpilot : erreur d'une réponse hors 200 (débit en 429, clé refusée, indisponibilité, autre refus ; jamais son texte)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_trustpilot_v0_date($date: any) -> option<string> {
    RETURN IF fn::validation_iso8601($date, true).valid AND string::trim($date) = $date { time::format(<datetime> $date, "%Y-%m-%dT%H:%M:%SZ") } ELSE { NONE };
} COMMENT "Trustpilot : date reçue, en UTC à la seconde ; NONE si ce n'est pas une date" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- Avis de service (déclencheur reviews_polled)
-- ----------------------------------------------------------------------------
-- Curseur : date de création la plus récente déjà vue, jamais comparée à l'heure de la passe. Liste rendue du plus
-- ancien au plus récent depuis startDateTime. Trustpilot ne dit pas le fuseau de ce filtre : chaque passe relit un
-- jour avant le curseur, et la clé (identifiant de l'avis) écarte ce qui a déjà été vu. Une page vide finit la liste
-- (documenté). Premier passage : le dernier avis seulement, rien signalé (l'an 2000 si aucun avis n'existe).

DEFINE FUNCTION OVERWRITE fn::connect_op_trustpilot_v0_review_changes_request($p: object) -> object {
    LET $first = $p.input.cursor IS NONE;
    RETURN {
        method: "GET",
        path: ["v1", "private", "business-units", $p.input.business_unit_id, "reviews"],
        query: IF $first { { page: "1", perPage: "1", orderBy: "createdat.desc" } } ELSE {
            { page: <string> ($p.page.number ?? 1), perPage: "100", orderBy: "createdat.asc", startDateTime: time::format(<datetime> $p.input.cursor - 1d, "%Y-%m-%dT%H:%M:%S") }
        },
        auth: "bearer"
    };
} COMMENT "Trustpilot GET /v1/private/business-units/<entreprise>/reviews : construit la requête ({ input : business_unit_id, cursor (date de création la plus récente vue ; absent : premier passage) ; page : { number, head, top } })" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_trustpilot_v0_review_changes_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_trustpilot_v0_error($p); };
    LET $language = $p.language ?? "fr";
    LET $list = $p.response.body.reviews;
    IF !type::is_array($list) { RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $language, { status: 200 }); };
    LET $rows = array::map($list, |$r| { review: $r, created: fn::connect_op_trustpilot_v0_date($r.createdAt) });
    IF !array::all($rows, |$r| $r.created IS NOT NONE AND fn::validation_required_string($r.review.id, 1, 128).valid) {
        RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $language, { status: 200 });
    };
    LET $top = array::max(array::concat([$p.page.top ?? $p.input.cursor ?? "2000-01-01T00:00:00Z"], $rows.created));
    IF $p.input.cursor IS NONE { RETURN fn::result_ok({ output: { items: [], cursor: $top } }); };
    IF array::len($rows) = 0 { RETURN fn::result_ok({ output: { items: [], cursor: $top } }); };
    LET $head = $rows[0].review.id;
    IF $head = $p.page.head { RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $language, { status: 200 }); };
    LET $items = array::map($rows, |$r| {
        key: $r.review.id,
        at: $r.created,
        type: "review.created",
        data: {
            review_id: $r.review.id, business_unit_id: $p.input.business_unit_id, stars: $r.review.stars ?? NULL, title: $r.review.title ?? NULL,
            text: $r.review.text ?? NULL, language: $r.review.language ?? NULL, status: $r.review.status ?? NULL,
            location_id: $r.review.location.id ?? NULL, created_at: $r.created
        }
    });
    RETURN fn::result_ok({ output: { items: $items }, next: { number: ($p.page.number ?? 1) + 1, head: $head, top: $top } });
} COMMENT "Trustpilot GET /v1/private/business-units/<entreprise>/reviews : lit la réponse (avis : clé = identifiant ; curseur = date de création la plus récente, sur la page vide qui finit la liste ; page suivante = { number, head, top }, refusée si elle redit la page lue ; premier passage : curseur seul ; jamais le nom, l'adresse ni la référence de commande de l'auteur)" PERMISSIONS FULL;
