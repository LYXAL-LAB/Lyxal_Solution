-- ============================================================================
-- CONNECTEUR : procore, fonctions propres (cas particuliers et aides)
-- MODULE     : lyxal_connect
-- ============================================================================
-- API REST de Procore : le service est déclaré (services/*.json, généré depuis la description
-- OpenAPI, erreurs lues dans le statut HTTP). Ici, la seule réponse qui ne se déclare pas :
--   * user_whoami : essai et « qui suis-je ». La réponse du point de jeton ne porte aucun
--     identifiant de compte, et un jeton sert à toutes les entreprises de la personne (entreprise
--     en entrée de chaque opération) : le compte extérieur est la personne, ou le compte de
--     service, lue par GET /rest/v1.0/me sans en-tête Procore-Company-Id (que la description
--     n'exige qu'avec un paramètre company_id ou project_id).
--
-- Documentation du fournisseur : https://developers.procore.com/reference/rest/me (Show User
-- Info : « globally unique user id (across companies) »).
--
-- Fonctions pures seulement : ni écriture, ni lecture de table, ni http::*, ni secret
-- (liste blanche de ConnectorChecker, CONNECTORS.md).

-- ----------------------------------------------------------------------------
-- Aide : erreurs
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_procore_v0_error($p: object) -> object {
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
} COMMENT "Procore : erreur d'une réponse hors 200, lue dans le statut HTTP comme le style http_status (débit en 429 avec l'attente de Retry-After, jeton refusé, indisponibilité, autre refus ; le corps n'est pas lu)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- user_whoami : essai et « qui suis-je »
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_procore_v0_user_whoami_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_procore_v0_error($p); };
    LET $who = $p.response.body;
    LET $id = fn::validation_integer($who.id, 1, 9007199254740991);
    IF !$id.valid { RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 }); };
    LET $account = <string> $id.value;
    LET $label = array::find([$who.name, $who.login], |$n| fn::validation_required_string($n, 1, 200).valid) ?? $account;
    RETURN fn::result_ok({ output: { account_id: $account, account_label: $label } });
} COMMENT "Procore GET /rest/v1.0/me : lit la réponse (identifiant de la personne, entier unique entre les entreprises ; libellé : son nom, sinon son adresse de connexion, sinon l'identifiant ; aucun autre renseignement)" PERMISSIONS FULL;
