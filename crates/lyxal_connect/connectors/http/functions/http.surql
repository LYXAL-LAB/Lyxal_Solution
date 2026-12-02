-- ============================================================================
-- CONNECTEUR : http, fonctions propres (cas particuliers et aides)
-- MODULE     : lyxal_connect
-- ============================================================================
-- HTTP générique : une requête vers un service choisi par une personne (adresse de base dans
-- la configuration de la connexion, config.base_url). L'hôte n'est jamais choisi par ce
-- fichier : fn::connect_operation_prepare n'accepte qu'une adresse HTTPS d'un hôte permis par
-- les réglages de l'installation (http_allowed_hosts) et non refusé (http_denied_hosts), et
-- lyxal_outbound vérifie à chaque appel toutes les adresses résolues (régime « choisie par une
-- personne » : réseaux internes refusés, adresse épinglée, aucune redirection). Connexion
-- créée par un administrateur d'organisation seulement (connect.connection.manage).
-- Authentification : aucune, Bearer, Basic, clé d'API dans l'en-tête X-API-Key (ou celui que choisit la
-- connexion : config.key_header, nom en minuscules, en-têtes réservés refusés) ou dans le
-- paramètre api_key ; OAuth 2.0 (code avec PKCE, client_credentials) à adresses saisies dans
-- l'application propre de la connexion (connect_app.dedicated), jamais dans ce paquet. L'opération request est une écriture (méthode quelconque) : jamais
-- reprise après une réponse 5xx ou une coupure (issue inconnue) ; son essai est un GET sur
-- l'adresse de base.
--
-- Documentation : CONNECTORS.md (connecteur à adresse choisie).
--
-- Fonctions pures seulement : ni écriture, ni lecture de table, ni http::*, ni secret
-- (liste blanche de ConnectorChecker, CONNECTORS.md).

-- ----------------------------------------------------------------------------
-- request : requête libre, relative à l'adresse de base de la connexion
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_http_v0_request_request($p: object) -> object {
    LET $description = {
        method: $p.input.method,
        path: array::filter(string::split($p.input.path ?? "", "/"), |$segment| $segment != ""),
        query: $p.input.query,
        headers: object::extend({ accept: "application/json" }, $p.input.headers),
        auth: "default"
    };
    RETURN IF $p.input.body IS NONE { $description } ELSE { object::extend($description, { body: { json: $p.input.body } }) };
} COMMENT "HTTP générique : construit la requête ({ input : method, path (relatif à config.base_url, segments séparés par /, encodés par Rust), query (textes ou listes de textes), headers (noms en minuscules ; authorization, cookie, host… refusés), body (JSON) })" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_http_v0_request_response($p: object) -> object {
    LET $language = $p.language ?? "fr";
    LET $status = $p.response.status;
    IF $status >= 200 AND $status < 300 {
        RETURN fn::result_ok({ output: { status: $status, headers: $p.response.headers, body: $p.response.body } });
    };
    IF $status = 401 OR $status = 403 { RETURN fn::error_result("CONNECT_REMOTE_AUTH_FAILED", $language, { status: $status }); };
    IF $status = 429 { RETURN fn::error_result("CONNECT_REMOTE_RATE_LIMITED", $language, { status: $status, retry_after: $p.response.headers["retry-after"] }); };
    IF $status >= 500 { RETURN fn::error_result("CONNECT_REMOTE_UNAVAILABLE", $language, { status: $status }); };
    RETURN fn::error_result("CONNECT_REMOTE_REJECTED", $language, { status: $status });
} COMMENT "HTTP générique : lit la réponse (2xx : statut, en-têtes et corps rendus tels quels ; 401 et 403 : identifiants refusés ; 429 : débit ; 5xx : indisponible ; autre : refus)" PERMISSIONS FULL;
