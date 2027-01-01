-- Fonctions propres du connecteur yuman (CONNECTORS.md §8), une opération :
--
--   * workorder_changes : déclencheur par interrogation des interventions créées ou modifiées.
--     Yuman ne documente aucun webhook.
--
-- Documentation du fournisseur : https://api.yuman.io/v1 (« Filter or search Workorders »).
--
-- Fonctions pures seulement : ni écriture, ni lecture de table, ni http::*, ni secret
-- (liste blanche de ConnectorChecker, CONNECTORS.md).

-- ----------------------------------------------------------------------------
-- Aide : erreurs
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_yuman_v0_error($p: object) -> object {
    LET $language = $p.language ?? "fr";
    LET $status = $p.response.status;
    LET $details = { status: $status };
    IF $status = 429 {
        LET $wait = $p.response.headers["retry-after"];
        RETURN fn::error_result("CONNECT_REMOTE_RATE_LIMITED", $language, IF fn::validation_required_string($wait, 1, 12).valid { object::extend($details, { retry_after: $wait }) } ELSE { $details });
    };
    IF $status = 401 { RETURN fn::error_result("CONNECT_REMOTE_AUTH_FAILED", $language, $details); };
    IF $status >= 500 { RETURN fn::error_result("CONNECT_REMOTE_UNAVAILABLE", $language, $details); };
    RETURN fn::error_result("CONNECT_REMOTE_REJECTED", $language, $details);
} COMMENT "Yuman : erreur d'une réponse hors 200 (débit en 429, jeton refusé, indisponibilité, autre refus ; jamais son texte)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- workorder_changes : interventions créées ou modifiées (déclencheur workorders_polled)
-- ----------------------------------------------------------------------------
-- Curseur : date de modification la plus récente déjà vue (UTC, à la seconde). Le filtre du service
-- ne connaît que des jours, sans dire leur fuseau : la lecture part de la veille du curseur, jamais
-- comparée à l'heure de la passe, de la plus récente à la plus ancienne, et s'arrête à la première
-- intervention plus ancienne que lui. La clé (intervention et date) écarte ce qui a déjà été vu.
-- `top`, date la plus récente de la première page, est gardé de page en page, même quand la suite est lue
-- à une passe suivante : une intervention modifiée entre-temps remonte en tête de liste, plus récente
-- que `top`, et la passe d'après la lit. Pages suivantes : ce qui est plus récent que `top` lui est laissé.
-- Premier passage : la seule intervention la plus récente, pour le curseur, rien signalé.

DEFINE FUNCTION OVERWRITE fn::connect_op_yuman_v0_workorder_changes_request($p: object) -> object {
    LET $first = $p.input.cursor IS NONE;
    LET $period = IF $first { { period: "updated_at" } } ELSE { { period: "updated_at", from: time::format(<datetime> $p.input.cursor - 1d, "%Y-%m-%d") } };
    RETURN {
        method: "POST",
        path: ["workorders", "filter"],
        query: { order: "updated_at", direction: "desc", per_page: IF $first { "1" } ELSE { "100" }, page: <string> ($p.page.page ?? 1) },
        body: { json: { filter: $period } },
        auth: "default"
    };
} COMMENT "Yuman POST /workorders/filter : construit la requête ({ input : cursor (date de modification la plus récente vue ; absent : premier passage) ; page : { page, top } })" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_yuman_v0_workorder_changes_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_yuman_v0_error($p); };
    LET $orders = $p.response.body.items;
    IF !type::is_array($orders) OR !array::all($orders, |$o| type::is_int($o.id) AND fn::validation_iso8601($o.updated_at, true).valid AND string::trim($o.updated_at) = $o.updated_at) {
        RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 });
    };
    LET $first = $p.input.cursor IS NONE;
    LET $since = <datetime> ($p.input.cursor ?? "2000-01-01T00:00:00Z");
    LET $fresh = IF $first { [] } ELSE { array::filter($orders, |$o| <datetime> $o.updated_at >= $since) };
    LET $top = $p.page.top ?? time::format(array::max(array::concat([$since], array::map($orders, |$o| <datetime> $o.updated_at))), "%Y-%m-%dT%H:%M:%SZ");
    LET $kept = IF $p.page.top IS NONE { $fresh } ELSE { array::filter($fresh, |$o| <datetime> $o.updated_at < <datetime> $top + 1s) };
    LET $items = array::map($kept, |$o| {
        key: <string> $o.id + "|" + $o.updated_at,
        at: $o.updated_at,
        type: IF fn::validation_iso8601($o.created_at, true).valid AND string::trim($o.created_at) = $o.created_at AND (time::floor(<datetime> $o.created_at, 1s) > $since OR $o.created_at = $o.updated_at) { "workorder.created" } ELSE { "workorder.updated" },
        data: { id: $o.id, number: $o.number, title: $o.title, status: $o.status, workorder_type: $o.workorder_type, client_id: $o.client_id, site_id: $o.site_id, technician_id: $o.technician_id, date_planned: $o.date_planned, created_at: $o.created_at, updated_at: $o.updated_at }
    });
    LET $pages = $p.response.body.total_pages;
    LET $page = $p.page.page ?? 1;
    IF !$first AND array::len($fresh) = array::len($orders) AND !array::is_empty($orders) AND type::is_int($pages) AND $page < $pages {
        RETURN fn::result_ok({ output: { items: $items }, next: { page: $page + 1, top: $top } });
    };
    RETURN fn::result_ok({ output: { items: $items, cursor: $top } });
} COMMENT "Yuman POST /workorders/filter : lit la réponse (interventions modifiées depuis le curseur : clé = intervention et date de modification, type workorder.created ou workorder.updated ; curseur = date la plus récente de la première page, rendue sur la dernière ; page suivante = { page, top } tant que toute la page est nouvelle ; premier passage : curseur seul)" PERMISSIONS FULL;
