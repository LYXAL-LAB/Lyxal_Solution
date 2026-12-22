-- ============================================================================
-- CONNECTEUR : sellsy, fonctions propres (cas particuliers et aides)
-- MODULE     : lyxal_connect
-- ============================================================================
-- API v2 de Sellsy (https://api.sellsy.com/v2) : le service est déclaré (services/*.json,
-- généré depuis la description OpenAPI de Sellsy, erreurs au pointeur /error/context). Ici, la
-- seule opération dont la requête et la réponse ne se déclarent pas :
--   * staff_whoami : essai et « qui suis-je ». Sellsy ne rend aucun identifiant du compte
--     (société abonnée) : le compte extérieur est le collaborateur du jeton, lu par l'alias
--     /staffs/me (portée staffs.read).
--
-- Documentation du fournisseur : https://api.sellsy.com/doc/v2/ (Staffs, Errors, Quotas).
--
-- Fonctions pures seulement : ni écriture, ni lecture de table, ni http::*, ni secret
-- (liste blanche de ConnectorChecker, CONNECTORS.md).

-- ----------------------------------------------------------------------------
-- Aide : erreurs
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_sellsy_v0_error($p: object) -> object {
    LET $language = $p.language ?? "fr";
    LET $status = $p.response.status;
    LET $code = $p.response.body.error.context;
    LET $details = IF type::is_string($code) AND string::len($code) > 0 AND string::len($code) <= 64 { { status: $status, provider_code: $code } } ELSE { { status: $status } };
    IF $status = 429 {
        LET $wait = $p.response.headers["retry-after"];
        RETURN fn::error_result("CONNECT_REMOTE_RATE_LIMITED", $language, IF type::is_string($wait) AND string::len($wait) <= 12 { object::extend($details, { retry_after: $wait }) } ELSE { $details });
    };
    IF $status = 401 { RETURN fn::error_result("CONNECT_REMOTE_AUTH_FAILED", $language, $details); };
    IF $status >= 500 { RETURN fn::error_result("CONNECT_REMOTE_UNAVAILABLE", $language, $details); };
    RETURN fn::error_result("CONNECT_REMOTE_REJECTED", $language, $details);
} COMMENT "Sellsy : erreur d'une réponse hors 2xx (quota de requêtes en 429 avec l'attente de Retry-After quand elle est rendue, jeton refusé, indisponibilité, autre refus ; code du contexte de l'erreur au pointeur /error/context quand il est rendu)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- staff_whoami : essai et « qui suis-je »
-- ----------------------------------------------------------------------------
-- Compte extérieur : identifiant numérique du collaborateur (id, en texte), libellé : son adresse
-- électronique, sinon l'identifiant ; rien d'autre du collaborateur n'est rendu.

DEFINE FUNCTION OVERWRITE fn::connect_op_sellsy_v0_staff_whoami_request($p: object) -> object {
    RETURN { method: "GET", path: ["staffs", "me"], auth: "default" };
} COMMENT "Sellsy GET /staffs/me : construit la requête (aucune entrée)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_sellsy_v0_staff_whoami_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_sellsy_v0_error($p); };
    LET $staff = $p.response.body;
    IF !type::is_object($staff) OR !type::is_int($staff.id) OR $staff.id <= 0 {
        RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 });
    };
    LET $label = IF type::is_string($staff.email) AND string::len($staff.email) > 0 AND string::len($staff.email) <= 200 { $staff.email } ELSE { <string> $staff.id };
    RETURN fn::result_ok({ output: { account_id: <string> $staff.id, account_label: $label } });
} COMMENT "Sellsy GET /staffs/me : lit la réponse (identifiant du collaborateur du jeton en texte, adresse électronique sinon identifiant ; aucun autre renseignement sur le collaborateur)" PERMISSIONS FULL;
