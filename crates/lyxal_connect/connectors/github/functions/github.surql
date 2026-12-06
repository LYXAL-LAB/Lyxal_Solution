-- ============================================================================
-- CONNECTEUR : github, fonctions propres (cas particuliers et aides)
-- MODULE     : lyxal_connect
-- ============================================================================
-- GitHub (api.github.com) : le service complet est déclaré (services/*.json, généré depuis la
-- description OpenAPI de GitHub, style d'erreur github). Ici, les seules opérations dont la
-- requête ou la réponse ne se déclare pas :
--   * user_whoami : essai et « qui suis-je » d'une connexion OAuth ou par jeton personnel ;
--   * installation_whoami : essai et « qui suis-je » d'une installation d'application GitHub
--     (compte extérieur = propriétaire des dépôts accessibles à l'installation) ;
--   * repo_content_get : contenu d'un fichier ou d'un dossier, chemin en plusieurs segments ;
--   * notification_changes, repo_event_changes : déclencheurs par interrogation.
-- Pagination de GitHub : en-tête Link (rel="next"), adresse complète rappelée telle quelle.
--
-- Documentation du fournisseur : https://docs.github.com/rest (users, apps/installations,
-- repos/contents, activity/notifications, activity/events), https://docs.github.com/rest/using-the-rest-api/rate-limits-for-the-rest-api,
-- https://docs.github.com/rest/using-the-rest-api/using-pagination-in-the-rest-api.
--
-- Fonctions pures seulement : ni écriture, ni lecture de table, ni http::*, ni secret
-- (liste blanche de ConnectorChecker, CONNECTORS.md).

-- ----------------------------------------------------------------------------
-- Aides : erreurs, page suivante
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_github_v0_error($p: object) -> object {
    LET $language = $p.language ?? "fr";
    LET $status = $p.response.status;
    LET $headers = $p.response.headers;
    LET $details = { status: $status };
    LET $reset = $headers["x-ratelimit-reset"];
    LET $wait = $headers["retry-after"] ?? (IF type::is_string($reset) AND string::is_numeric($reset) AND string::len($reset) <= 12 {
        <string> math::max([1, <int> $reset - time::unix(time::now())])
    } ELSE { NONE });
    LET $limited = $status = 429 OR ($status = 403 AND ($headers["x-ratelimit-remaining"] = "0" OR $headers["retry-after"] IS NOT NONE));
    IF $limited {
        RETURN fn::error_result("CONNECT_REMOTE_RATE_LIMITED", $language, IF $wait IS NONE { $details } ELSE { object::extend($details, { retry_after: $wait }) });
    };
    IF $status = 401 { RETURN fn::error_result("CONNECT_REMOTE_AUTH_FAILED", $language, $details); };
    IF $status >= 500 { RETURN fn::error_result("CONNECT_REMOTE_UNAVAILABLE", $language, $details); };
    RETURN fn::error_result("CONNECT_REMOTE_REJECTED", $language, $details);
} COMMENT "GitHub : erreur d'une réponse hors 2xx (débit en 403 ou 429 avec l'attente de Retry-After ou de x-ratelimit-reset, identifiants refusés, indisponibilité, autre refus)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_github_v0_link_next($link: any) -> any {
    IF !type::is_string($link) { RETURN NONE; };
    LET $next = array::filter(string::split($link, ","), |$part| string::contains($part, "rel=\"next\""));
    IF array::len($next) = 0 OR !string::contains($next[0], "<") OR !string::contains($next[0], ">") { RETURN NONE; };
    RETURN string::split(string::split($next[0], "<")[1], ">")[0];
} COMMENT "GitHub : adresse de la page suivante lue dans l'en-tête Link (rel=\"next\"), NONE sur la dernière page" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_github_v0_owner_response($p: object, $owner: any) -> object {
    IF !type::is_number($owner.id) OR !type::is_string($owner.login) {
        RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: $p.response.status });
    };
    RETURN fn::result_ok({ output: { account_id: <string> $owner.id, account_label: $owner.login, type: $owner.type } });
} COMMENT "GitHub : compte extérieur rendu par « qui suis-je » (identifiant numérique en texte, identifiant de connexion, type User ou Organization)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- user_whoami : essai et « qui suis-je » (OAuth, jeton personnel)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_github_v0_user_whoami_request($p: object) -> object {
    RETURN { method: "GET", path: ["user"], headers: { accept: "application/vnd.github+json", "x-github-api-version": "2022-11-28" }, auth: "default" };
} COMMENT "GitHub GET /user : construit la requête (aucune entrée)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_github_v0_user_whoami_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_github_v0_error($p); };
    RETURN fn::connect_op_github_v0_owner_response($p, $p.response.body);
} COMMENT "GitHub GET /user : lit la réponse (identifiant et identifiant de connexion de l'utilisateur)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- installation_whoami : essai et « qui suis-je » d'une installation d'application
-- ----------------------------------------------------------------------------
-- Le jeton d'installation ne lit pas l'installation elle-même (GET /app/installations/{id} exige
-- le JWT de l'application) : le compte extérieur est le propriétaire du premier dépôt accessible
-- (compte, utilisateur ou organisation, où l'application est installée). Une installation sans
-- aucun dépôt accessible est refusée (provider_code no_repository) : elle ne servirait à rien.

DEFINE FUNCTION OVERWRITE fn::connect_op_github_v0_installation_whoami_request($p: object) -> object {
    RETURN {
        method: "GET",
        path: ["installation", "repositories"],
        query: { per_page: "1" },
        headers: { accept: "application/vnd.github+json", "x-github-api-version": "2022-11-28" },
        auth: "default"
    };
} COMMENT "GitHub GET /installation/repositories : construit la requête (un seul dépôt, aucune entrée)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_github_v0_installation_whoami_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_github_v0_error($p); };
    LET $repositories = $p.response.body.repositories;
    IF !type::is_array($repositories) { RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 }); };
    IF array::len($repositories) = 0 { RETURN fn::error_result("CONNECT_REMOTE_REJECTED", $p.language ?? "fr", { status: 200, provider_code: "no_repository" }); };
    RETURN fn::connect_op_github_v0_owner_response($p, $repositories[0].owner);
} COMMENT "GitHub GET /installation/repositories : lit la réponse (propriétaire du premier dépôt accessible ; aucun dépôt : refus no_repository)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- repo_content_get : contenu d'un fichier ou d'un dossier
-- ----------------------------------------------------------------------------
-- Le chemin est découpé en segments (x-multi-segment de la description) : chaque segment est
-- encodé par Rust, les barres obliques restent des séparateurs. Réponse déclarée (style github).

DEFINE FUNCTION OVERWRITE fn::connect_op_github_v0_repo_content_get_request($p: object) -> object {
    LET $request = {
        method: "GET",
        path: array::concat(["repos", $p.input.owner, $p.input.repo, "contents"], string::split($p.input.path, "/")),
        headers: { accept: "application/vnd.github+json", "x-github-api-version": "2022-11-28" },
        auth: "default"
    };
    RETURN IF $p.input.ref IS NONE { $request } ELSE { object::extend($request, { query: { ref: $p.input.ref } }) };
} COMMENT "GitHub GET /repos/{owner}/{repo}/contents/{path} : construit la requête ({ input : owner, repo, path (segments séparés par /), ref })" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- notification_changes : notifications nouvelles ou mises à jour (déclencheur notifications)
-- ----------------------------------------------------------------------------
-- Curseur : plus grand updated_at vu (ISO 8601, à la seconde). Premier passage : une page, rien
-- de signalé ; curseur = plus grand updated_at, sinon l'heure de la passe. Passe suivante :
-- since = curseur, pages suivies par l'en-tête Link, plus grand updated_at porté de page en page
-- (top) et rendu comme curseur sur la dernière page. Clé : identifiant du fil et updated_at (une
-- mise à jour d'un fil est un élément nouveau ; un élément relu à la même seconde est écarté).

DEFINE FUNCTION OVERWRITE fn::connect_op_github_v0_notification_changes_request($p: object) -> object {
    LET $headers = { accept: "application/vnd.github+json", "x-github-api-version": "2022-11-28" };
    IF $p.page.url IS NOT NONE { RETURN { method: "GET", url: $p.page.url, headers: $headers, auth: "default" }; };
    LET $query = { per_page: "50", all: "true", participating: IF $p.input.participating = true { "true" } ELSE { "false" } };
    RETURN {
        method: "GET",
        path: ["notifications"],
        query: IF $p.input.cursor IS NONE { $query } ELSE { object::extend($query, { since: $p.input.cursor }) },
        headers: $headers,
        auth: "default"
    };
} COMMENT "GitHub GET /notifications : construit la requête ({ input : cursor (plus grand updated_at déjà vu ; absent : premier passage), participating ; page : { url, top } })" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_github_v0_notification_changes_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_github_v0_error($p); };
    LET $threads = $p.response.body;
    IF !type::is_array($threads) OR !array::all($threads, |$t| type::is_string($t.id) AND type::is_string($t.updated_at)) {
        RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 });
    };
    -- Résumé borné : le fil se relit par l'API (notification_thread_get)
    LET $items = array::map($threads, |$t| {
        key: string::slice($t.id, 0, 100) + "@" + string::slice($t.updated_at, 0, 40),
        at: $t.updated_at,
        type: $t.reason ?? "notification",
        data: {
            id: $t.id,
            reason: $t.reason,
            unread: $t.unread,
            updated_at: $t.updated_at,
            subject_type: $t.subject.type,
            subject_title: string::slice($t.subject.title ?? "", 0, 512),
            subject_url: $t.subject.url,
            repository: $t.repository.full_name
        }
    });
    LET $seen = array::concat(array::map($threads, |$t| $t.updated_at), array::filter([$p.page.top, $p.input.cursor], |$v| type::is_string($v)));
    LET $top = IF array::len($seen) = 0 { time::format(time::now(), "%Y-%m-%dT%H:%M:%SZ") } ELSE { array::max($seen) };
    LET $next = fn::connect_op_github_v0_link_next($p.response.headers.link);
    IF $p.input.cursor IS NOT NONE AND $next IS NOT NONE AND array::len($threads) > 0 {
        RETURN fn::result_ok({ output: { items: $items }, next: { url: $next, top: $top } });
    };
    RETURN fn::result_ok({ output: { items: $items, cursor: $top } });
} COMMENT "GitHub GET /notifications : lit la réponse (fils : clé = identifiant et updated_at, type = raison, résumé sans contenu ; curseur = plus grand updated_at de la passe, sur la dernière page ; page suivante = { url (en-tête Link), top } ; premier passage : une page, curseur seul)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- repo_event_changes : nouveaux événements d'un dépôt (déclencheur repo_events_polled)
-- ----------------------------------------------------------------------------
-- GitHub rend les événements du plus récent au plus ancien, sans filtre de date (300 au plus,
-- 90 jours). Curseur : plus grand identifiant d'événement vu (nombre en texte). Premier passage :
-- une page, rien de signalé. Passe suivante : pages suivies tant qu'aucun événement de la page
-- n'est déjà vu ; seuls les identifiants plus grands que le curseur sont rendus ; plus grand
-- identifiant porté de page en page (top) et rendu comme curseur sur la dernière page.

DEFINE FUNCTION OVERWRITE fn::connect_op_github_v0_repo_event_changes_request($p: object) -> object {
    LET $headers = { accept: "application/vnd.github+json", "x-github-api-version": "2022-11-28" };
    IF $p.page.url IS NOT NONE { RETURN { method: "GET", url: $p.page.url, headers: $headers, auth: "default" }; };
    RETURN {
        method: "GET",
        path: ["repos", $p.input.owner, $p.input.repo, "events"],
        query: { per_page: "100" },
        headers: $headers,
        auth: "default"
    };
} COMMENT "GitHub GET /repos/{owner}/{repo}/events : construit la requête ({ input : owner, repo, cursor (plus grand identifiant d'événement déjà vu ; absent : premier passage) ; page : { url, top } })" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_github_v0_repo_event_changes_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_github_v0_error($p); };
    LET $events = $p.response.body;
    IF !type::is_array($events) OR !array::all($events, |$e| type::is_string($e.id) AND string::is_numeric($e.id) AND string::len($e.id) <= 18) {
        RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 });
    };
    LET $cursor = <int> ($p.input.cursor ?? "0");
    LET $fresh = array::filter($events, |$e| <int> $e.id > $cursor);
    LET $items = array::map($fresh, |$e| {
        key: $e.id,
        at: $e.created_at,
        type: $e.type ?? "event",
        data: {
            id: $e.id,
            type: $e.type,
            created_at: $e.created_at,
            actor: $e.actor.login,
            repository: $e.repo.name,
            action: $e.payload.action,
            ref: $e.payload.ref,
            public: $e.public
        }
    });
    LET $top = math::max(array::concat(array::map($events, |$e| <int> $e.id), [<int> ($p.page.top ?? "0"), $cursor]));
    LET $next = fn::connect_op_github_v0_link_next($p.response.headers.link);
    -- Page suivante seulement si toute la page est nouvelle (sinon le reste est déjà vu)
    IF $p.input.cursor IS NOT NONE AND $next IS NOT NONE AND array::len($events) > 0 AND array::len($fresh) = array::len($events) {
        RETURN fn::result_ok({ output: { items: $items }, next: { url: $next, top: <string> $top } });
    };
    RETURN fn::result_ok({ output: { items: IF $p.input.cursor IS NONE { [] } ELSE { $items }, cursor: <string> $top } });
} COMMENT "GitHub GET /repos/{owner}/{repo}/events : lit la réponse (événements plus récents que le curseur : clé = identifiant, type, résumé sans charge utile complète ; curseur = plus grand identifiant ; page suivante = { url (en-tête Link), top } tant que la page est entièrement nouvelle ; premier passage : une page, curseur seul)" PERMISSIONS FULL;
