-- ============================================================================
-- CONNECTEUR : http, version 0.1.0
-- MODULE     : lyxal_connect
-- ============================================================================
-- HTTP générique : une requête vers un service choisi par une personne (adresse de base dans
-- la configuration de la connexion, config.base_url). L'hôte n'est jamais choisi par ce
-- fichier : fn::connect_operation_prepare n'accepte qu'une adresse HTTPS d'un hôte permis par
-- les réglages de l'installation (http_allowed_hosts) et non refusé (http_denied_hosts), et
-- lyxal_outbound vérifie à chaque appel toutes les adresses résolues (régime « choisie par une
-- personne » : réseaux internes refusés, adresse épinglée, aucune redirection). Connexion
-- créée par un administrateur d'organisation seulement (connect.connection.manage).
-- Authentification : aucune, Bearer, Basic, clé d'API dans l'en-tête X-API-Key ou dans le
-- paramètre api_key. L'opération request est une écriture (méthode quelconque) : jamais
-- reprise après une réponse 5xx ou une coupure (issue inconnue) ; son essai est un GET sur
-- l'adresse de base.
--
-- Documentation : CONNECTORS.md (connecteur à adresse choisie).
--
-- Fonctions pures seulement : ni écriture, ni lecture de table, ni http::*, ni secret
-- (liste blanche de ConnectorChecker, CONNECTORS.md).

-- ----------------------------------------------------------------------------
-- Données du connecteur
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_http_v0_definition() -> object {
    RETURN {
        id: "http",
        version: "0.1.0",
        labels: { name: "connect.http.name", description: "connect.http.description" },
        categories: ["generic", "developer"],
        stability: "beta",
        maintainers: ["équipe noyau"],
        destination: "user_chosen",
        auth: [
            { kind: "none", apply: "none" },
            { kind: "bearer", apply: "bearer" },
            { kind: "basic", apply: "basic" },
            { kind: "api_key_header", apply: "api_key_header", header: "x-api-key" },
            { kind: "api_key_query", apply: "api_key_query", param: "api_key" }
        ],
        rate_limit: { per_second: 5, level: "connection" },
        test: { operation: "request" },
        operations: [{
            id: "request",
            effect: "write",
            labels: { name: "connect.http.request" },
            input: {
                fields: {
                    method: { pipeline: [{ rule: "enum", options: { allowed: ["GET", "POST", "PUT", "PATCH", "DELETE"], case_sensitive: true } }], default: "GET" },
                    path: { pipeline: [{ rule: "max_length", options: { max_length: 2048 } }, { rule: "regex", options: { pattern: "^[^?#\\\\]*$" } }] },
                    query: { pipeline: [{ rule: "is_object" }, { rule: "max_serialized_length", options: { max_length: 8192 } }], default: {} },
                    headers: { pipeline: [{ rule: "is_object" }, { rule: "max_serialized_length", options: { max_length: 8192 } }], default: {} },
                    body: { pipeline: [{ rule: "max_serialized_length", options: { max_length: 1048576 } }] }
                },
                unknown_keys: "reject"
            },
            output_example: { status: 200, headers: { "content-type": "application/json" }, body: { id: 1 } }
        }]
    };
} COMMENT "HTTP générique 0.1.0 : données du connecteur (adresse choisie, contrôle SSRF complet par lyxal_outbound)" PERMISSIONS FULL;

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
