-- ============================================================================
-- CONNECTEUR : dolibarr, fonctions propres (cas particulier)
-- MODULE     : lyxal_connect
-- ============================================================================
-- Opérations déclarées : services/*.json (générées, generate.toml). Ici, record_list : fiches d'une
-- ressource d'une liste fermée, page par page (page depuis 0). Une liste vide, ou une page après la
-- dernière, est rendue [] ou, selon la ressource et la version, en 404 avec le message « No …
-- found » : c'est une fin de liste. Un 404 sans ce message (module éteint, adresse fausse) reste un
-- refus, jamais une liste vide.
-- Filtre dans la syntaxe de Dolibarr ((t.champ:opérateur:valeur) and …), contrôlée par le serveur.
--
-- Documentation du fournisseur :
-- https://wiki.dolibarr.org/index.php/Module_Web_Services_API_REST_(developer).
--
-- Fonctions pures seulement : ni écriture, ni lecture de table, ni http::*, ni secret
-- (liste blanche de ConnectorChecker, CONNECTORS.md).

DEFINE FUNCTION OVERWRITE fn::connect_op_dolibarr_v0_record_list_request($p: object) -> object {
    -- Champ demandé, trié ou cherché qui porte un secret (mot de passe, clé, numéro de suivi)
    LET $secret = "(?i)pass|token|secret|api_key|webservices_key|track_id";
    LET $clean = !array::any(array::concat($p.input.fields ?? [], [$p.input.sort_field ?? "id"]), |$name| fn::validation_regex($name, $secret).valid)
        AND !fn::validation_regex($p.input.filter ?? "", "(?i)[a-z0-9_.]*(pass|token|secret|api_key|webservices_key|track_id)[a-z0-9_.]*\\s*:[<>!=a-z]+:").valid;
    -- Identifiant des événements de l'agenda : id, rowid ailleurs
    LET $id = IF $p.input.resource = "agendaevents" { "t.id" } ELSE { "t.rowid" };
    LET $query = {
        -- Tri complété par l'identifiant : sans tri total, deux pages peuvent rendre la même fiche
        sortfield: IF $p.input.sort_field IS NONE { $id } ELSE { string::concat("t.", $p.input.sort_field, ",", $id) },
        sortorder: $p.input.sort_order,
        limit: <string> $p.input.limit,
        page: <string> ($p.page.page ?? $p.input.page ?? 0),
        -- Total et nombre de pages rendus avec la liste, par les versions et ressources qui le savent
        pagination_data: "1",
        sqlfilters: $p.input.filter,
        properties: IF $p.input.fields IS NONE { NONE } ELSE { array::join($p.input.fields, ",") }
    };
    RETURN {
        method: "GET",
        -- Champ refusé : segment absent, requête refusée par Rust (CONNECT_REQUEST_INVALID)
        path: ["api", "index.php", IF $clean { $p.input.resource } ELSE { NONE }],
        query: object::from_entries(array::filter(object::entries($query), |$e| $e[1] IS NOT NONE)),
        auth: "api_key_header"
    };
} COMMENT "Dolibarr, liste d'une ressource : construit la requête (filtre, champs, tri, page depuis 0) ; un champ qui porte un secret est refusé (rien n'est envoyé)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_dolibarr_v0_record_list_response($p: object) -> object {
    LET $language = $p.language ?? "fr";
    LET $status = $p.response.status;
    -- Liste vide rendue en 404 : message « No … found », lu et jamais recopié
    IF $status = 404 AND fn::validation_regex($p.response.body.error.message ?? "", "^Not Found: No [A-Za-z ]+ found").valid { RETURN fn::result_ok({ output: { records: [] } }); };
    IF $status = 429 { RETURN fn::error_result("CONNECT_REMOTE_RATE_LIMITED", $language, { status: $status }); };
    IF $status = 401 { RETURN fn::error_result("CONNECT_REMOTE_AUTH_FAILED", $language, { status: $status }); };
    IF $status >= 500 { RETURN fn::error_result("CONNECT_REMOTE_UNAVAILABLE", $language, { status: $status }); };
    IF $status != 200 { RETURN fn::error_result("CONNECT_REMOTE_REJECTED", $language, { status: $status }); };
    -- Liste seule, ou { data, pagination } quand la ressource connaît pagination_data
    LET $body = $p.response.body;
    LET $records = IF type::is_object($body) { $body.data } ELSE { $body };
    IF !type::is_array($records) { RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $language, { status: 200 }); };
    LET $output = { records: $records };
    LET $following = ($p.page.page ?? $p.input.page ?? 0) + 1;
    -- Une fiche illisible est sautée après la lecture : le nombre de pages finit la liste, sinon la page pleine
    LET $pages = IF type::is_object($body) { $body.pagination.page_count } ELSE { NONE };
    LET $more = IF type::is_int($pages) { $following < $pages } ELSE { array::len($records) >= $p.input.limit };
    IF !$more { RETURN fn::result_ok({ output: $output }); };
    RETURN fn::result_ok({ output: $output, next: { page: $following } });
} COMMENT "Dolibarr, liste d'une ressource : lit la réponse (fiches ; page suivante selon pagination.page_count, sinon tant que la page est pleine ; liste vide rendue [] ou en 404 avec le message « No … found »)" PERMISSIONS FULL;
