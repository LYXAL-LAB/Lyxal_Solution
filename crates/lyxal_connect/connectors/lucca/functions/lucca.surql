-- ============================================================================
-- CONNECTEUR : lucca, fonctions propres (cas particuliers et aides)
-- MODULE     : lyxal_connect
-- ============================================================================
-- Lucca API (https://{account}.ilucca.net/lucca-api, ou domaine de test ou de démonstration) : le service est déclaré
-- (services/*.json, généré depuis la description OpenAPI de Lucca). Ici, la seule opération dont
-- la requête et la réponse ne se déclarent pas :
--   * account_whoami : essai et « qui suis-je » d'une connexion d'application (client_credentials,
--     sans utilisateur). Compte extérieur = compte Lucca, lu dans l'adresse absolue que Lucca rend
--     avec chaque collection (url) : son hôte, contrôlé contre les domaines déclarés.
--
-- Documentation du fournisseur : https://developers.luccasoftware.com/lucca-api/,
-- https://developers.luccasoftware.com/lucca-api/2024-11-01/organization/legal-entity.
--
-- Fonctions pures seulement : ni écriture, ni lecture de table, ni http::*, ni secret
-- (liste blanche de ConnectorChecker, CONNECTORS.md).

-- ----------------------------------------------------------------------------
-- Aide : erreurs
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_lucca_v0_error($p: object) -> object {
    LET $language = $p.language ?? "fr";
    LET $status = $p.response.status;
    IF $status = 429 {
        LET $wait = $p.response.headers["retry-after"];
        RETURN fn::error_result("CONNECT_REMOTE_RATE_LIMITED", $language, IF fn::validation_required_string($wait, 1, 12).valid { { status: $status, retry_after: $wait } } ELSE { { status: $status } });
    };
    IF $status = 401 { RETURN fn::error_result("CONNECT_REMOTE_AUTH_FAILED", $language, { status: $status }); };
    IF $status >= 500 { RETURN fn::error_result("CONNECT_REMOTE_UNAVAILABLE", $language, { status: $status }); };
    RETURN fn::error_result("CONNECT_REMOTE_REJECTED", $language, { status: $status });
} COMMENT "Lucca : erreur d'une réponse hors 2xx (débit en 429 avec l'attente de Retry-After, jeton refusé, indisponibilité, autre refus ; Lucca rend un problème RFC 9457 sans code propre)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- account_whoami : essai et « qui suis-je »
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_lucca_v0_account_whoami_request($p: object) -> object {
    RETURN { method: "GET", path: ["lucca-api", "legal-entities"], query: { limit: "1" }, headers: { "api-version": "2024-11-01" }, auth: "default" };
} COMMENT "Lucca GET /lucca-api/legal-entities?limit=1 : construit la requête (aucune entrée)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_lucca_v0_account_whoami_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_lucca_v0_error($p); };
    LET $url = $p.response.body.url;
    LET $host = IF fn::validation_url($url, 2048).valid AND string::starts_with($url, "https://") { string::lowercase(parse::url::host($url) ?? "") } ELSE { "" };
    LET $declared = array::any([".ilucca.net", ".ilucca-test.net", ".ilucca-demo.net"], |$domain| string::ends_with($host, $domain));
    IF !$declared OR string::len($host) > 253 {
        RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 });
    };
    RETURN fn::result_ok({ output: { account_id: $host, account_label: $host } });
} COMMENT "Lucca GET /lucca-api/legal-entities : lit la réponse (compte Lucca = hôte de l'adresse de la collection, domaine déclaré ; aucune donnée d'un collaborateur)" PERMISSIONS FULL;
