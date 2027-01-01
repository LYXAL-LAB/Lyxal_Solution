-- Fonctions propres du connecteur confluence (CONNECTORS.md §6) :
--
--   * user_whoami : essai et « qui suis-je » (GET /wiki/rest/api/user/current).
--   * page_changes : déclencheur par interrogation des pages créées ou modifiées. Confluence n'offre de
--     webhooks qu'aux applications Connect et Forge.
--   * aides des listes à curseur (functions/confluence_lists.surql).
--
-- Documentation du fournisseur : https://developer.atlassian.com/cloud/confluence/rest/v2/intro/
-- (« Get pages », « Pagination »).
--
-- Fonctions pures seulement : ni écriture, ni lecture de table, ni http::*, ni secret
-- (liste blanche de ConnectorChecker, CONNECTORS.md §7).

-- ----------------------------------------------------------------------------
-- Aides : erreurs, curseur, page d'une liste
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_confluence_v0_error($p: object) -> object {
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
} COMMENT "Confluence : erreur d'une réponse hors 200 (débit en 429, jeton refusé, indisponibilité, autre refus ; son texte n'est jamais recopié)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_confluence_v0_cursor($link: any) -> option<string> {
    IF !fn::validation_required_string($link, 1, 8192).valid OR !fn::validation_regex($link, "[?&]cursor=[^&#%]*(%[0-9a-fA-F]{2}[^&#%]*)*($|[&#])").valid { RETURN NONE; };
    LET $query = "&" + array::last(string::split(array::first(string::split($link, "#")), "?"));
    LET $given = array::first(string::split(string::split($query, "&cursor=")[1], "&"));
    RETURN IF $given = "" { NONE } ELSE { fn::utils_decode_uri($given) };
} COMMENT "Confluence : curseur d'une adresse suivante (paramètre cursor, décodé) ; NONE si l'adresse n'en porte pas" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_confluence_v0_page($p: object, $key: string) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_confluence_v0_error($p); };
    LET $body = $p.response.body;
    LET $invalid = fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 });
    IF !type::is_array($body.results) { RETURN $invalid; };
    LET $output = object::from_entries([[$key, $body.results]]);
    LET $link = $body["_links"].next;
    IF $link IS NONE OR $link IS NULL OR $link = "" { RETURN fn::result_ok({ output: $output }); };
    LET $cursor = fn::connect_op_confluence_v0_cursor($link);
    -- Une suite annoncée mais illisible n'est pas une fin de liste
    IF $cursor IS NONE { RETURN $invalid; };
    RETURN fn::result_ok({ output: $output, next: { cursor: $cursor } });
} COMMENT "Confluence : page d'une liste ({ results, _links: { next } }) rendue sous la clé $key ; page suivante = { cursor }" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- user_whoami : essai et « qui suis-je »
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_confluence_v0_user_whoami_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_confluence_v0_error($p); };
    LET $body = $p.response.body;
    IF !fn::validation_required_string($body.accountId, 1, 128).valid {
        RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 });
    };
    LET $label = array::find([$body.displayName, $body.publicName], |$n| fn::validation_required_string($n, 1, 200).valid);
    RETURN fn::result_ok({ output: { account_id: $body.accountId, account_label: $label ?? $body.accountId } });
} COMMENT "Confluence GET /wiki/rest/api/user/current : lit la réponse (compte = accountId ; libellé : nom affiché, sinon nom public, sinon l'identifiant ; ni adresse électronique ni photo)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- page_changes : pages créées ou modifiées (déclencheur pages_polled)
-- ----------------------------------------------------------------------------
-- Curseur : date de la version la plus récente déjà vue. L'API n'a pas de filtre de date : les pages sont
-- lues de la plus récente à la plus ancienne (sort=-modified-date), jusqu'à la première dont la version
-- est antérieure au curseur, jamais comparée à l'heure de la passe. 1 000 pages au plus par passe ; au-delà,
-- les plus anciennes ne sont pas signalées. Premier passage : une page lue, rien signalé.

DEFINE FUNCTION OVERWRITE fn::connect_op_confluence_v0_page_changes_request($p: object) -> object {
    RETURN {
        method: "GET",
        path: ["wiki", "api", "v2", "pages"],
        query: object::from_entries(array::filter([
            ["sort", "-modified-date"],
            ["status", "current"],
            ["limit", IF $p.input.cursor IS NONE { "1" } ELSE { "100" }],
            ["space-id", $p.input.space_id],
            ["cursor", $p.page.cursor]
        ], |$e| $e[1] IS NOT NONE)),
        auth: "default"
    };
} COMMENT "Confluence GET /wiki/api/v2/pages : construit la requête ({ input : space_id facultatif, cursor (date de version la plus récente vue ; absent : premier passage) ; page : { cursor, top, count } })" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_confluence_v0_page_changes_response($p: object) -> object {
    LET $read = fn::connect_op_confluence_v0_page($p, "pages");
    IF !$read.ok { RETURN $read; };
    LET $pages = $read.data.output.pages;
    IF !array::all($pages, |$x| fn::validation_required_string($x.id, 1, 64).valid AND fn::validation_iso8601($x.version.createdAt, true).valid AND string::trim($x.version.createdAt) = $x.version.createdAt) {
        RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 });
    };
    LET $since = <datetime> ($p.input.cursor ?? "2000-01-01T00:00:00Z");
    LET $fresh = IF $p.input.cursor IS NONE { [] } ELSE { array::filter($pages, |$x| <datetime> $x.version.createdAt >= $since) };
    LET $items = array::map($fresh, |$x| {
        key: $x.id + "|" + $x.version.createdAt,
        at: $x.version.createdAt,
        type: IF $x.version.number = 1 OR (fn::validation_iso8601($x.createdAt, true).valid AND string::trim($x.createdAt) = $x.createdAt AND <datetime> $x.createdAt > $since) { "page.created" } ELSE { "page.updated" },
        data: { id: $x.id, title: $x.title, space_id: $x.spaceId, version: $x.version.number, created_at: $x.createdAt, modified_at: $x.version.createdAt }
    });
    LET $top = time::format(array::max(array::concat([<datetime> ($p.page.top ?? $since)], array::map($pages, |$x| <datetime> $x.version.createdAt))), "%Y-%m-%dT%H:%M:%S%.3fZ");
    LET $count = ($p.page.count ?? 0) + 1;
    LET $following = $read.data.next.cursor;
    IF $following IS NOT NONE AND $count < 10 AND !array::is_empty($pages) AND array::len($fresh) = array::len($pages) {
        RETURN fn::result_ok({ output: { items: $items }, next: { cursor: $following, top: $top, count: $count } });
    };
    RETURN fn::result_ok({ output: { items: $items, cursor: $top } });
} COMMENT "Confluence GET /wiki/api/v2/pages : lit la réponse (pages dont la version atteint le curseur : clé = page et date de version, type page.created ou page.updated ; curseur = date la plus récente, sur la dernière page ; page suivante tant que toutes les pages lues sont nouvelles, 10 au plus ; premier passage : curseur seul)" PERMISSIONS FULL;
