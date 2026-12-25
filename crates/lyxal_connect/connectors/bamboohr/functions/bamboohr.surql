-- ============================================================================
-- CONNECTEUR : bamboohr, fonctions propres (cas particuliers et aides)
-- MODULE     : lyxal_connect
-- ============================================================================
-- API de BambooHR (https://<entreprise>.bamboohr.com) : les services sont déclarés
-- (services/*.json, générés depuis la description du fournisseur ; service people écrit à la main,
-- champs professionnels seulement). Ici, la seule opération dont la réponse ne se déclare pas :
--   * user_whoami : essai et « qui suis-je » (GET /api/v1/company_information). Une clé d'API ne lit
--     aucun identifiant de compte : le compte extérieur est le sous-domaine de l'entreprise.
--
-- Documentation du fournisseur : https://documentation.bamboohr.com/reference
--
-- Fonctions pures seulement : ni écriture, ni lecture de table, ni http::*, ni secret
-- (liste blanche de ConnectorChecker, CONNECTORS.md).

-- ----------------------------------------------------------------------------
-- Aide : erreurs
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_bamboohr_v0_error($p: object) -> object {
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
} COMMENT "BambooHR : erreur d'une réponse hors 200, lue dans le statut HTTP (débit en 429 avec l'attente de Retry-After quand elle est rendue, jeton refusé, indisponibilité, autre refus ; le corps n'est pas lu)" PERMISSIONS FULL;

---- ----------------------------------------------------------------------------
-- user_whoami : essai et « qui suis-je »
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_bamboohr_v0_user_whoami_request($p: object) -> object {
    RETURN { method: "GET", path: ["api", "v1", "company_information"], headers: { accept: "application/json" }, auth: "default" };
} COMMENT "BambooHR GET /api/v1/company_information : construit la requête (aucune entrée)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_bamboohr_v0_user_whoami_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_bamboohr_v0_error($p); };
    LET $company = $p.response.body;
    LET $domain = fn::validation_required_string($company.domain, 1, 200);
    IF !$domain.valid { RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 }); };
    LET $names = array::filter([$company.displayName, $company.legalName], |$n| fn::validation_required_string($n, 1, 200).valid);
    RETURN fn::result_ok({ output: { account_id: $domain.value, account_label: IF array::len($names) > 0 { $names[0] } ELSE { $domain.value } } });
} COMMENT "BambooHR GET /api/v1/company_information : lit la réponse (identifiant : sous-domaine de l'entreprise ; libellé : son nom affiché, sinon son nom légal, sinon le sous-domaine ; aucun autre renseignement)" PERMISSIONS FULL;
