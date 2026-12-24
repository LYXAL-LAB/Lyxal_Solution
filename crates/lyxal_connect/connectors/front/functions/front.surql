-- ============================================================================
-- CONNECTEUR : front, fonctions propres (cas particuliers et aides)
-- MODULE     : lyxal_connect
-- ============================================================================
-- API « Core » de Front (https://api2.frontapp.com) : le service est déclaré (services/*.json,
-- généré depuis la description OpenAPI de Front, erreurs lues dans le statut HTTP). Ici, la
-- seule opération dont la requête et la réponse ne se déclarent pas :
--   * me_whoami : essai et « qui suis-je ». La réponse du point de jeton OAuth de Front ne porte
--     aucun identifiant de compte : le compte extérieur est l'entreprise du jeton, lue par
--     GET /me (« API Token details »).
--
-- Documentation du fournisseur : https://dev.frontapp.com/reference/introduction (Token
-- Identity, Rate limiting).
--
-- Fonctions pures seulement : ni écriture, ni lecture de table, ni http::*, ni secret
-- (liste blanche de ConnectorChecker, CONNECTORS.md).

-- ----------------------------------------------------------------------------
-- Aide : erreurs
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_front_v0_error($p: object) -> object {
    LET $language = $p.language ?? "fr";
    LET $status = $p.response.status;
    LET $details = { status: $status };
    IF $status = 429 {
        LET $wait = $p.response.headers["retry-after"];
        RETURN fn::error_result("CONNECT_REMOTE_RATE_LIMITED", $language, IF type::is_string($wait) AND string::len($wait) <= 12 { object::extend($details, { retry_after: $wait }) } ELSE { $details });
    };
    IF $status = 401 { RETURN fn::error_result("CONNECT_REMOTE_AUTH_FAILED", $language, $details); };
    IF $status >= 500 { RETURN fn::error_result("CONNECT_REMOTE_UNAVAILABLE", $language, $details); };
    RETURN fn::error_result("CONNECT_REMOTE_REJECTED", $language, $details);
} COMMENT "Front : erreur d'une réponse hors 200, lue dans le statut HTTP comme le style http_status (débit en 429 avec l'attente de Retry-After quand elle est rendue, jeton refusé, indisponibilité, autre refus ; le corps _error n'est pas lu)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- me_whoami : essai et « qui suis-je »
-- ----------------------------------------------------------------------------
-- Compte extérieur : identifiant de l'entreprise du jeton (id, « cmp_… »), libellé : son nom,
-- sinon l'identifiant ; les liens (_links) ne sont pas rendus.

DEFINE FUNCTION OVERWRITE fn::connect_op_front_v0_me_whoami_request($p: object) -> object {
    RETURN { method: "GET", path: ["me"], auth: "default" };
} COMMENT "Front GET /me : construit la requête (aucune entrée)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_front_v0_me_whoami_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_front_v0_error($p); };
    LET $company = $p.response.body;
    IF !type::is_object($company) OR !type::is_string($company.id) OR string::len($company.id) = 0 OR string::len($company.id) > 128 {
        RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 });
    };
    LET $label = IF type::is_string($company.name) AND string::len($company.name) > 0 AND string::len($company.name) <= 200 { $company.name } ELSE { $company.id };
    RETURN fn::result_ok({ output: { account_id: $company.id, account_label: $label } });
} COMMENT "Front GET /me : lit la réponse (identifiant de l'entreprise du jeton, texte de 1 à 128 caractères ; libellé : son nom s'il est un texte de 1 à 200 caractères, sinon l'identifiant ; aucun autre renseignement)" PERMISSIONS FULL;
