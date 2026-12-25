-- ============================================================================
-- CONNECTEUR : factorial, fonctions propres (cas particuliers et aides)
-- MODULE     : lyxal_connect
-- ============================================================================
-- API publique de Factorial : le service est déclaré (services/*.json, généré depuis la
-- description OpenAPI, erreurs lues dans le statut HTTP). Ici, la seule réponse qui ne se
-- déclare pas :
--   * company_whoami : essai et « qui suis-je ». La réponse du point de jeton de Factorial ID ne
--     porte aucun identifiant de compte : le compte extérieur est l'entreprise du jeton ou de la
--     clé (GET /api_public/credentials, champ company_id, présent « for all kind of accesses »).
--
-- Documentation du fournisseur : https://apidoc.factorialhr.com/ (« ApiPublic > Credential :
-- Reads all Credentials », « Authentication methods », « OAuth Scopes »).
--
-- Fonctions pures seulement : ni écriture, ni lecture de table, ni http::*, ni secret
-- (liste blanche de ConnectorChecker, CONNECTORS.md).

-- ----------------------------------------------------------------------------
-- Aide : erreurs
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_factorial_v0_error($p: object) -> object {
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
} COMMENT "Factorial : erreur d'une réponse hors 200, lue dans le statut HTTP comme le style http_status (débit en 429 avec l'attente de Retry-After, jeton refusé, indisponibilité, autre refus ; le corps n'est pas lu)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- company_whoami : essai et « qui suis-je »
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_factorial_v0_company_whoami_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_factorial_v0_error($p); };
    LET $credentials = $p.response.body.data;
    LET $who = IF type::is_array($credentials) AND type::is_object($credentials[0]) { $credentials[0] } ELSE { {} };
    LET $id = fn::validation_required_string($who.company_id, 1, 128);
    IF !$id.valid { RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 }); };
    LET $account = $id.value;
    LET $label = array::find([$who.name, $who.legal_name], |$n| fn::validation_required_string($n, 1, 200).valid) ?? $account;
    RETURN fn::result_ok({ output: { account_id: $account, account_label: $label } });
} COMMENT "Factorial GET /api_public/credentials : lit la réponse (identifiant de l'entreprise du jeton ou de la clé, texte de 1 à 128 caractères ; libellé : son nom, sinon sa raison sociale, sinon l'identifiant ; aucun autre renseignement)" PERMISSIONS FULL;
