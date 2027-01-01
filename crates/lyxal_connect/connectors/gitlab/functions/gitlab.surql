-- Fonctions propres du connecteur gitlab (CONNECTORS.md §8), trois opérations :
--
--   * user_whoami : essai et « qui suis-je » (GET /api/v4/user).
--   * issue_changes, merge_request_changes : déclencheurs par interrogation des tickets et des
--     demandes de fusion d'un projet, créés ou modifiés.
--
-- Documentation du fournisseur : https://docs.gitlab.com/api/users/ (« Retrieve the current user »),
-- https://docs.gitlab.com/api/issues/ et https://docs.gitlab.com/api/merge_requests/ (« List project
-- issues », « List project merge requests »).
--
-- Fonctions pures seulement : ni écriture, ni lecture de table, ni http::*, ni secret
-- (liste blanche de ConnectorChecker, CONNECTORS.md).

-- ----------------------------------------------------------------------------
-- Aides : erreurs, dates
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_gitlab_v0_error($p: object) -> object {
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
} COMMENT "GitLab : erreur d'une réponse hors 200 (débit en 429, jeton refusé, indisponibilité, autre refus ; le texte de GitLab n'est jamais recopié)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_gitlab_v0_date($text: any) -> option<string> {
    RETURN IF fn::validation_iso8601($text, true).valid AND string::trim($text) = $text { time::format(<datetime> $text, "%Y-%m-%dT%H:%M:%S%.3fZ") } ELSE { NONE };
} COMMENT "GitLab : date de réponse en ISO 8601 UTC à la milliseconde ; NONE si elle n'est pas lisible" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- user_whoami : essai et « qui suis-je »
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_gitlab_v0_user_whoami_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_gitlab_v0_error($p); };
    LET $body = $p.response.body;
    IF !type::is_int($body.id) OR !fn::validation_required_string($body.username, 1, 255).valid {
        RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 });
    };
    RETURN fn::result_ok({ output: { account_id: <string> $body.id, account_label: $body.username } });
} COMMENT "GitLab GET /api/v4/user : lit la réponse (numéro de la personne et nom d'utilisateur ; pour un jeton de projet ou de groupe, le compte technique du jeton)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- issue_changes, merge_request_changes : tickets et demandes de fusion modifiés
-- ----------------------------------------------------------------------------
-- Curseur : date de modification la plus récente déjà vue (UTC, à la milliseconde), jamais comparée à
-- l'heure de la passe. Du plus ancien au plus récent, 100 par page, 1 000 au plus par passe : la
-- suivante reprend au dernier vu ; la clé (numéro et date) écarte ce qui a déjà été vu. Un élément
-- modifié pendant la lecture passe en fin de liste et décale les numéros de page : la page suivante
-- est donc relue depuis la dernière date rendue (updated_after, borne comprise), et le numéro de page
-- n'avance que si la page entière porte cette même date. Dès qu'une page n'est pas dans l'ordre demandé,
-- la passe finit par numéro de page, sans limite de pages : s'arrêter avant la fin sauterait des éléments. Premier passage : l'élément modifié en dernier seulement, rien signalé (l'an 2000 pour un projet vide).

DEFINE FUNCTION OVERWRITE fn::connect_op_gitlab_v0_changes_request($p: object, $list: string) -> object {
    LET $first = $p.input.cursor IS NONE;
    LET $query = { scope: "all", order_by: "updated_at", sort: IF $first { "desc" } ELSE { "asc" }, per_page: IF $first { "1" } ELSE { "100" } };
    RETURN {
        method: "GET",
        path: ["api", "v4", "projects", $p.input.project_id, $list],
        query: IF $first { $query } ELSE { object::extend($query, { updated_after: $p.page.since ?? $p.input.cursor, page: <string> ($p.page.page ?? 1) }) },
        auth: "default"
    };
} COMMENT "GitLab GET /api/v4/projects/{id}/issues ou /merge_requests : construit la requête ({ input : project_id (numéro ou chemin complet), cursor (date de modification la plus récente vue ; absent : premier passage) ; page : { top, count, since, page, unordered (ordre demandé ignoré par le service) } })" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_gitlab_v0_changes_response($p: object, $kind: string) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_gitlab_v0_error($p); };
    LET $language = $p.language ?? "fr";
    LET $list = $p.response.body;
    IF !type::is_array($list) { RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $language, { status: 200 }); };
    LET $rows = array::map($list, |$i| { row: $i, created: fn::connect_op_gitlab_v0_date($i.created_at), updated: fn::connect_op_gitlab_v0_date($i.updated_at) });
    IF !array::all($rows, |$r| $r.updated IS NOT NONE AND type::is_int($r.row.id)) {
        RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $language, { status: 200 });
    };
    LET $since = $p.input.cursor ?? "2000-01-01T00:00:00.000Z";
    LET $top = array::max(array::concat([$p.page.top ?? $since], $rows.updated));
    IF $p.input.cursor IS NONE { RETURN fn::result_ok({ output: { items: [], cursor: $top } }); };
    LET $items = array::map($rows, |$r| {
        key: <string> $r.row.id + "|" + $r.updated,
        at: $r.updated,
        type: $kind + IF $r.created IS NOT NONE AND ($r.created > $since OR $r.created = $r.updated) { ".created" } ELSE { ".updated" },
        data: {
            id: $r.row.id, iid: $r.row.iid, project_id: $r.row.project_id, title: $r.row.title, state: $r.row.state,
            author: $r.row.author.username, web_url: $r.row.web_url, created_at: $r.created, updated_at: $r.updated
        }
    });
    LET $count = ($p.page.count ?? 0) + 1;
    -- Page suivante annoncée par les en-têtes (Link, sinon x-next-page) : une page peut être courte
    LET $headers = $p.response.headers;
    LET $more = IF type::is_string($headers.link) { string::contains($headers.link, "rel=\"next\"") }
        ELSE IF type::is_string($headers["x-next-page"]) { $headers["x-next-page"] != "" }
        ELSE { array::len($list) >= 100 };
    LET $from = $p.page.since ?? $since;
    -- Ordre ignoré une fois : par numéro de page jusqu'à la fin de la passe, même si une page suivante est rangée
    IF $more AND ($p.page.unordered = true OR $rows.updated != array::sort($rows.updated)) {
        RETURN fn::result_ok({ output: { items: $items }, next: { top: $top, count: $count, since: $from, page: ($p.page.page ?? 1) + 1, unordered: true } });
    };
    IF $more AND $count < 10 {
        LET $last = array::max(array::concat([$from], $rows.updated));
        LET $page_number = IF $last > $from { 1 } ELSE { ($p.page.page ?? 1) + 1 };
        RETURN fn::result_ok({ output: { items: $items }, next: { top: $top, count: $count, since: $last, page: $page_number } });
    };
    RETURN fn::result_ok({ output: { items: $items, cursor: $top } });
} COMMENT "GitLab GET /api/v4/projects/{id}/issues ou /merge_requests : lit la réponse (éléments modifiés depuis le curseur : clé = numéro et date de modification, type created ou updated ; curseur = date la plus récente, sur la dernière page ; page suivante quand les en-têtes en annoncent une, relue depuis la dernière date rendue, 10 pages au plus, ou par numéro de page jusqu'au bout si l'ordre est ignoré ; premier passage : curseur seul)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_gitlab_v0_issue_changes_request($p: object) -> object {
    RETURN fn::connect_op_gitlab_v0_changes_request($p, "issues");
} COMMENT "GitLab GET /api/v4/projects/{id}/issues : construit la requête du déclencheur des tickets" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_gitlab_v0_issue_changes_response($p: object) -> object {
    RETURN fn::connect_op_gitlab_v0_changes_response($p, "issue");
} COMMENT "GitLab GET /api/v4/projects/{id}/issues : lit la réponse du déclencheur des tickets" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_gitlab_v0_merge_request_changes_request($p: object) -> object {
    RETURN fn::connect_op_gitlab_v0_changes_request($p, "merge_requests");
} COMMENT "GitLab GET /api/v4/projects/{id}/merge_requests : construit la requête du déclencheur des demandes de fusion" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_gitlab_v0_merge_request_changes_response($p: object) -> object {
    RETURN fn::connect_op_gitlab_v0_changes_response($p, "merge_request");
} COMMENT "GitLab GET /api/v4/projects/{id}/merge_requests : lit la réponse du déclencheur des demandes de fusion" PERMISSIONS FULL;
