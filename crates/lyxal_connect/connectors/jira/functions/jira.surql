-- Fonctions propres du connecteur jira (CONNECTORS.md §8), deux opérations :
--
--   * user_whoami : essai et « qui suis-je » (GET /rest/api/3/myself).
--   * issue_changes : déclencheur par interrogation des tickets créés ou modifiés (recherche JQL).
--
-- Documentation du fournisseur : https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro/
-- (« Get current user », « Search for issues using JQL enhanced search (POST) »).
--
-- Fonctions pures seulement : ni écriture, ni lecture de table, ni http::*, ni secret
-- (liste blanche de ConnectorChecker, CONNECTORS.md).

-- ----------------------------------------------------------------------------
-- Aides : erreurs, dates
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_jira_v0_error($p: object) -> object {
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
} COMMENT "Jira : erreur d'une réponse hors 200 (débit en 429, jeton refusé, indisponibilité, autre refus ; Jira ne donne aucun code, son texte n'est jamais recopié)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_jira_v0_date($text: any) -> option<string> {
    IF !fn::validation_required_string($text, 1, 40).valid { RETURN NONE; };
    LET $size = string::len($text);
    LET $iso = IF fn::validation_regex($text, "[+-][0-9]{4}$").valid { string::slice($text, 0, $size - 2) + ":" + string::slice($text, $size - 2) } ELSE { $text };
    RETURN IF fn::validation_iso8601($iso, true).valid AND string::trim($iso) = $iso { time::format(<datetime> $iso, "%Y-%m-%dT%H:%M:%S%.3fZ") } ELSE { NONE };
} COMMENT "Jira : date de réponse (2026-01-15T11:00:00.000+0100, décalage sans deux-points) en ISO 8601 UTC à la milliseconde ; NONE si elle n'est pas lisible" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- user_whoami : essai et « qui suis-je »
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_jira_v0_user_whoami_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_jira_v0_error($p); };
    LET $body = $p.response.body;
    IF !fn::validation_required_string($body.accountId, 1, 128).valid {
        RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 });
    };
    LET $name = $body.displayName;
    RETURN fn::result_ok({ output: { account_id: $body.accountId, account_label: IF fn::validation_required_string($name, 1, 200).valid { $name } ELSE { $body.accountId } } });
} COMMENT "Jira GET /rest/api/3/myself : lit la réponse (identifiant du compte Atlassian et nom affiché, sinon l'identifiant)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- issue_changes : tickets créés ou modifiés (déclencheur issues_polled)
-- ----------------------------------------------------------------------------
-- Curseur : date de modification la plus récente déjà vue (UTC, à la milliseconde), jamais comparée
-- à l'heure de la passe. Elle est écrite en millisecondes depuis 1970 dans le JQL : une date écrite
-- en texte y serait lue à la minute et dans le fuseau de la personne. Tickets du plus ancien au plus
-- récent, 100 par page, 1 000 au plus par passe : la suivante reprend au dernier vu ; la clé (ticket
-- et date) écarte ce qui a déjà été vu. Premier passage : le ticket modifié en dernier seulement,
-- rien signalé (l'an 2000 pour un site sans ticket).

DEFINE FUNCTION OVERWRITE fn::connect_op_jira_v0_issue_changes_request($p: object) -> object {
    LET $first = $p.input.cursor IS NONE;
    LET $since = time::millis(<datetime> ($p.input.cursor ?? "2000-01-01T00:00:00Z"));
    LET $where = "updated >= " + <string> $since + IF $p.input.jql IS NONE { "" } ELSE { " AND (" + $p.input.jql + ")" };
    LET $search = {
        jql: $where + IF $first { " ORDER BY updated DESC" } ELSE { " ORDER BY updated ASC" },
        maxResults: IF $first { 1 } ELSE { 100 },
        fields: ["summary", "status", "issuetype", "project", "created", "updated"]
    };
    RETURN {
        method: "POST",
        path: ["rest", "api", "3", "search", "jql"],
        body: { json: IF $p.page.token IS NONE { $search } ELSE { object::extend($search, { nextPageToken: $p.page.token }) } },
        auth: "default"
    };
} COMMENT "Jira POST /rest/api/3/search/jql : construit la requête ({ input : cursor (date de modification la plus récente vue ; absent : premier passage), jql (filtre sans ORDER BY) ; page : { token, top, count } })" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_jira_v0_issue_changes_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_jira_v0_error($p); };
    LET $language = $p.language ?? "fr";
    LET $issues = $p.response.body.issues;
    IF !type::is_array($issues) { RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $language, { status: 200 }); };
    LET $rows = array::map($issues, |$i| { issue: $i, created: fn::connect_op_jira_v0_date($i.fields.created), updated: fn::connect_op_jira_v0_date($i.fields.updated) });
    IF !array::all($rows, |$r| $r.updated IS NOT NONE AND fn::validation_required_string($r.issue.id, 1, 64).valid) {
        RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $language, { status: 200 });
    };
    LET $since = $p.input.cursor ?? "2000-01-01T00:00:00.000Z";
    LET $top = array::max(array::concat([$p.page.top ?? $since], $rows.updated));
    IF $p.input.cursor IS NONE { RETURN fn::result_ok({ output: { items: [], cursor: $top } }); };
    LET $items = array::map($rows, |$r| {
        key: $r.issue.id + "|" + $r.updated,
        at: $r.updated,
        type: IF $r.created IS NOT NONE AND ($r.created > $since OR $r.created = $r.updated) { "issue.created" } ELSE { "issue.updated" },
        data: {
            id: $r.issue.id, key: $r.issue.key, summary: $r.issue.fields.summary, status: $r.issue.fields.status.name,
            issue_type: $r.issue.fields.issuetype.name, project: $r.issue.fields.project.key, created_at: $r.created, updated_at: $r.updated
        }
    });
    LET $count = ($p.page.count ?? 0) + 1;
    LET $following = $p.response.body.nextPageToken;
    IF fn::validation_required_string($following, 1, 4096).valid AND $count < 10 {
        RETURN fn::result_ok({ output: { items: $items }, next: { token: $following, top: $top, count: $count } });
    };
    RETURN fn::result_ok({ output: { items: $items, cursor: $top } });
} COMMENT "Jira POST /rest/api/3/search/jql : lit la réponse (tickets modifiés depuis le curseur : clé = ticket et date de modification, type issue.created ou issue.updated ; curseur = date la plus récente, sur la dernière page ; page suivante = { token, top, count }, 10 pages au plus ; premier passage : curseur seul)" PERMISSIONS FULL;
