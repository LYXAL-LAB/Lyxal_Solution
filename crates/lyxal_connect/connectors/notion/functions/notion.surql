-- ============================================================================
-- CONNECTEUR : notion, fonctions propres (cas particuliers et aides)
-- MODULE     : lyxal_connect
-- ============================================================================
-- Notion (api.notion.com) : l'API publique complète est déclarée (services/*.json, générée depuis
-- la description OpenAPI de Notion, en-tête Notion-Version fixé, erreurs au pointeur /code). Ici,
-- les seules opérations dont la requête ou la réponse ne se déclare pas :
--   * workspace_whoami : « qui suis-je » (compte extérieur = espace de travail du jeton) ;
--   * page_changes, data_source_changes : déclencheurs par interrogation.
--
-- Documentation du fournisseur : https://developers.notion.com/reference/get-self,
-- https://developers.notion.com/reference/post-search,
-- https://developers.notion.com/reference/query-a-data-source,
-- https://developers.notion.com/reference/request-limits,
-- https://developers.notion.com/reference/status-codes.
--
-- Fonctions pures seulement : ni écriture, ni lecture de table, ni http::*, ni secret
-- (liste blanche de ConnectorChecker, CONNECTORS.md).

-- ----------------------------------------------------------------------------
-- Aides : erreurs, horodatages, éléments
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_notion_v0_error($p: object) -> object {
    LET $language = $p.language ?? "fr";
    LET $status = $p.response.status;
    LET $code = $p.response.body.code;
    LET $details = IF fn::validation_required_string($code, 1, 64).valid { { status: $status, provider_code: $code } } ELSE { { status: $status } };
    LET $wait = $p.response.headers["retry-after"];
    IF $status = 429 {
        RETURN fn::error_result("CONNECT_REMOTE_RATE_LIMITED", $language, IF fn::validation_required_string($wait, 1, NONE).valid { object::extend($details, { retry_after: $wait }) } ELSE { $details });
    };
    IF $status = 401 { RETURN fn::error_result("CONNECT_REMOTE_AUTH_FAILED", $language, $details); };
    IF $status >= 500 { RETURN fn::error_result("CONNECT_REMOTE_UNAVAILABLE", $language, $details); };
    RETURN fn::error_result("CONNECT_REMOTE_REJECTED", $language, $details);
} COMMENT "Notion : erreur d'une réponse hors 2xx (débit en 429 avec Retry-After, jeton refusé, indisponibilité dont 529, autre refus ; code de Notion en provider_code)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_notion_v0_minute() -> string {
    RETURN time::format(time::floor(time::now(), 1m), "%Y-%m-%dT%H:%M:%S.000Z");
} COMMENT "Notion : heure de la passe arrondie à la minute inférieure, au format des horodatages de Notion (last_edited_time est arrondi à la minute)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_notion_v0_items($p: object) -> any {
    LET $results = $p.response.body.results;
    IF !type::is_array($results) OR !array::all($results, |$r| type::is_string($r.id) AND string::len($r.id) <= 64 AND fn::validation_iso8601($r.last_edited_time, true).valid AND string::trim($r.last_edited_time) = $r.last_edited_time) {
        RETURN NONE;
    };
    RETURN $results;
} COMMENT "Notion : résultats d'une recherche ou d'une requête de source de données (identifiant et last_edited_time exigés), NONE si la réponse est hors contrat" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_notion_v0_changes($p: object, $results: array) -> object {
    LET $cursor = $p.input.cursor;
    -- Éléments au moins aussi récents que le curseur (horodatages arrondis à la minute : un
    -- élément relu à la même minute a la même clé et est écarté par la déduplication)
    LET $fresh = IF $cursor IS NONE { [] } ELSE { array::filter($results, |$r| $r.last_edited_time >= $cursor) };
    LET $items = array::map($fresh, |$r| {
        key: $r.id + "@" + $r.last_edited_time,
        at: $r.last_edited_time,
        type: $r.object ?? "page",
        data: {
            id: $r.id,
            object: $r.object,
            url: $r.url,
            created_time: $r.created_time,
            last_edited_time: $r.last_edited_time,
            in_trash: $r.in_trash,
            parent: $r.parent
        }
    });
    LET $seen = array::concat(array::map($results, |$r| $r.last_edited_time), array::filter([$p.page.top, $cursor], |$v| type::is_string($v)));
    LET $top = IF array::len($seen) = 0 { fn::connect_op_notion_v0_minute() } ELSE { array::max($seen) };
    LET $more = $p.response.body.has_more = true AND fn::validation_required_string($p.response.body.next_cursor, 1, NONE).valid;
    -- Page suivante seulement si toute la page est nouvelle (tri du plus récent au plus ancien)
    IF $cursor IS NOT NONE AND $more AND array::len($results) > 0 AND array::len($fresh) = array::len($results) {
        RETURN fn::result_ok({ output: { items: $items }, next: { start_cursor: $p.response.body.next_cursor, top: $top } });
    };
    RETURN fn::result_ok({ output: { items: $items, cursor: $top } });
} COMMENT "Notion : éléments nouveaux d'une page de résultats triés du plus récent au plus ancien (clé = identifiant et last_edited_time, résumé sans propriétés ni contenu) ; curseur = plus grand last_edited_time (heure arrondie à la minute sans résultat) ; page suivante { start_cursor, top } tant que la page est entièrement nouvelle ; premier passage : rien de signalé" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- workspace_whoami : « qui suis-je » (jeton interne ou OAuth)
-- ----------------------------------------------------------------------------
-- GET /v1/users/me rend l'utilisateur robot du jeton ; son objet bot porte l'espace de travail
-- (workspace_id, workspace_name), qui est le compte extérieur de la connexion.

DEFINE FUNCTION OVERWRITE fn::connect_op_notion_v0_workspace_whoami_request($p: object) -> object {
    RETURN { method: "GET", path: ["v1", "users", "me"], headers: { "notion-version": "2026-12-01" }, auth: "default" };
} COMMENT "Notion GET /v1/users/me : construit la requête (aucune entrée)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_notion_v0_workspace_whoami_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_notion_v0_error($p); };
    LET $bot = $p.response.body.bot;
    IF $p.response.body.type != "bot" OR !fn::validation_required_string($bot.workspace_id, 1, 64).valid {
        RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 });
    };
    LET $name = fn::validation_required_string($bot.workspace_name, 1, NONE);
    RETURN fn::result_ok({ output: {
        account_id: $bot.workspace_id,
        account_label: IF $name.valid { string::slice($name.value, 0, 200) } ELSE { $bot.workspace_id },
        owner_type: $bot.owner.type
    } });
} COMMENT "Notion GET /v1/users/me : lit la réponse (espace de travail du robot : identifiant, nom, genre du propriétaire workspace ou user)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- page_changes : pages créées ou modifiées (déclencheur pages)
-- ----------------------------------------------------------------------------
-- POST /v1/search filtré sur les pages et trié par last_edited_time décroissant (100 par page).
-- La recherche de Notion n'est pas instantanée : une page peut apparaître avec retard ; elle est
-- alors signalée à la passe suivante si son last_edited_time n'est pas plus ancien que le curseur.

DEFINE FUNCTION OVERWRITE fn::connect_op_notion_v0_page_changes_request($p: object) -> object {
    LET $body = {
        filter: { property: "object", value: "page" },
        sort: { timestamp: "last_edited_time", direction: "descending" },
        page_size: 100
    };
    RETURN {
        method: "POST",
        path: ["v1", "search"],
        headers: { "notion-version": "2026-12-01" },
        body: { json: IF type::is_string($p.page.start_cursor) { object::extend($body, { start_cursor: $p.page.start_cursor }) } ELSE { $body } },
        auth: "default"
    };
} COMMENT "Notion POST /v1/search (pages, plus récentes d'abord) : construit la requête ({ input : cursor (plus grand last_edited_time déjà vu ; absent : premier passage) ; page : { start_cursor, top } })" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_notion_v0_page_changes_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_notion_v0_error($p); };
    LET $results = fn::connect_op_notion_v0_items($p);
    IF $results IS NONE { RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 }); };
    RETURN fn::connect_op_notion_v0_changes($p, $results);
} COMMENT "Notion POST /v1/search (pages) : lit la réponse (pages modifiées depuis le curseur, curseur et page suivante par fn::connect_op_notion_v0_changes)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- data_source_changes : entrées créées ou modifiées d'une source de données (déclencheur entries)
-- ----------------------------------------------------------------------------
-- POST /v1/data_sources/{id}/query filtré par last_edited_time (on_or_after le curseur) et trié
-- par last_edited_time décroissant (100 par page).

DEFINE FUNCTION OVERWRITE fn::connect_op_notion_v0_data_source_changes_request($p: object) -> object {
    LET $base = {
        sorts: [{ timestamp: "last_edited_time", direction: "descending" }],
        page_size: 100
    };
    LET $filtered = IF $p.input.cursor IS NONE { $base } ELSE {
        object::extend($base, { filter: { timestamp: "last_edited_time", last_edited_time: { on_or_after: $p.input.cursor } } })
    };
    RETURN {
        method: "POST",
        path: ["v1", "data_sources", $p.input.data_source_id, "query"],
        headers: { "notion-version": "2026-12-01" },
        body: { json: IF type::is_string($p.page.start_cursor) { object::extend($filtered, { start_cursor: $p.page.start_cursor }) } ELSE { $filtered } },
        auth: "default"
    };
} COMMENT "Notion POST /v1/data_sources/{data_source_id}/query (plus récentes d'abord, depuis le curseur) : construit la requête ({ input : data_source_id, cursor (plus grand last_edited_time déjà vu ; absent : premier passage) ; page : { start_cursor, top } })" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_notion_v0_data_source_changes_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_notion_v0_error($p); };
    LET $results = fn::connect_op_notion_v0_items($p);
    IF $results IS NONE { RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 }); };
    RETURN fn::connect_op_notion_v0_changes($p, $results);
} COMMENT "Notion POST /v1/data_sources/{data_source_id}/query : lit la réponse (entrées modifiées depuis le curseur, curseur et page suivante par fn::connect_op_notion_v0_changes)" PERMISSIONS FULL;
