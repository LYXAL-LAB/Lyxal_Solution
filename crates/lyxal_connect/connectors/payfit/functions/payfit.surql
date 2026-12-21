-- ============================================================================
-- CONNECTEUR : payfit, fonctions propres (cas particuliers et aides)
-- MODULE     : lyxal_connect
-- ============================================================================
-- PayFit (partner-api.payfit.com) : le service est déclaré (services/*.json, généré depuis la
-- description OpenAPI de PayFit). Ici, la seule opération dont la requête et la réponse ne se
-- déclarent pas :
--   * company_whoami : essai et « qui suis-je » (compte extérieur = entreprise PayFit). La clé
--     d'API d'un client PayFit ne vaut que pour son entreprise, dont l'identifiant n'est rendu que
--     par l'introspection (jeton dans le corps : hors d'atteinte d'un connecteur) ; il est donc
--     saisi à la création de la connexion (config.company_id).
--
-- Documentation du fournisseur : https://developers.payfit.io/docs/authentication-via-api-key,
-- https://developers.payfit.io/reference/get_company.
--
-- Fonctions pures seulement : ni écriture, ni lecture de table, ni http::*, ni secret
-- (liste blanche de ConnectorChecker, CONNECTORS.md).

-- ----------------------------------------------------------------------------
-- Aide : erreurs
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_payfit_v0_error($p: object) -> object {
    LET $language = $p.language ?? "fr";
    LET $status = $p.response.status;
    IF $status = 429 {
        LET $wait = $p.response.headers["retry-after"];
        RETURN fn::error_result("CONNECT_REMOTE_RATE_LIMITED", $language, IF type::is_string($wait) AND string::len($wait) <= 12 { { status: $status, retry_after: $wait } } ELSE { { status: $status } });
    };
    IF $status = 401 { RETURN fn::error_result("CONNECT_REMOTE_AUTH_FAILED", $language, { status: $status }); };
    IF $status >= 500 { RETURN fn::error_result("CONNECT_REMOTE_UNAVAILABLE", $language, { status: $status }); };
    RETURN fn::error_result("CONNECT_REMOTE_REJECTED", $language, { status: $status });
} COMMENT "PayFit : erreur d'une réponse hors 2xx (débit en 429 avec l'attente de Retry-After, clé refusée, indisponibilité, autre refus ; PayFit ne rend pas de code d'erreur, seulement un message)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- company_whoami : essai et « qui suis-je »
-- ----------------------------------------------------------------------------
-- Entreprise de la connexion : identifiant config.company_id (lettres, chiffres, « _ » et « - »,
-- 64 au plus, contrôlé par lyxal_core ; absent ou mal formé : segment absent, requête refusée par
-- Rust en CONNECT_REQUEST_INVALID, rien n'est envoyé). Compte extérieur : identifiant et nom de
-- l'entreprise ; jamais un collaborateur.

DEFINE FUNCTION OVERWRITE fn::connect_op_payfit_v0_company_whoami_request($p: object) -> object {
    LET $company = fn::validation_regex($p.config.company_id, "^[A-Za-z0-9_-]{1,64}$");
    RETURN { method: "GET", path: ["companies", $company.value], auth: "default" };
} COMMENT "PayFit GET /companies/{config.company_id} : construit la requête (entreprise saisie à la création de la connexion, contrôlée par lyxal_core)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_payfit_v0_company_whoami_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_payfit_v0_error($p); };
    LET $company = $p.response.body;
    IF !type::is_object($company) OR !type::is_string($company.id) OR string::len($company.id) = 0 OR string::len($company.id) > 64 {
        RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 });
    };
    LET $label = IF type::is_string($company.name) AND string::len($company.name) > 0 { string::slice($company.name, 0, 200) } ELSE { $company.id };
    RETURN fn::result_ok({ output: { account_id: $company.id, account_label: $label } });
} COMMENT "PayFit GET /companies/{id} : lit la réponse (identifiant et nom de l'entreprise ; aucun renseignement sur un collaborateur)" PERMISSIONS FULL;
