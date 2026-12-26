-- ============================================================================
-- CONNECTEUR : inqom, fonctions propres (cas particuliers et aides)
-- MODULE     : lyxal_connect
-- ============================================================================
-- API de comptabilité d'Inqom : le service est déclaré (services/*.json, généré depuis la
-- description OpenAPI, erreurs lues dans le statut HTTP). Ici, la seule réponse qui ne se
-- déclare pas :
--   * user_whoami : « qui suis-je ». La réponse du point de jeton ne porte aucun identifiant
--     lisible sans décoder un jeton, et un jeton sert à tous les cabinets et toutes les entreprises de la
--     personne : le compte extérieur est la personne, lue au point userinfo d'OpenID Connect du
--     serveur d'identité (portées openid et email, demandées d'office).
--
-- Documentation du fournisseur : https://auth.inqom.com/identity/.well-known/openid-configuration
-- (userinfo_endpoint, claims_supported : sub, email ; même document servi par
-- auth-staging.inqom.com pour la recette).
--
-- Fonctions pures seulement : ni écriture, ni lecture de table, ni http::*, ni secret
-- (liste blanche de ConnectorChecker, CONNECTORS.md).

-- ----------------------------------------------------------------------------
-- Aide : erreurs
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_inqom_v0_error($p: object) -> object {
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
} COMMENT "Inqom : erreur d'une réponse hors 200, lue dans le statut HTTP comme le style http_status (débit en 429 avec l'attente de Retry-After, jeton refusé, indisponibilité, autre refus ; le corps n'est pas lu)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- user_whoami : « qui suis-je »
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_inqom_v0_user_whoami_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_inqom_v0_error($p); };
    LET $who = $p.response.body;
    LET $id = fn::validation_required_string($who.sub, 1, 128);
    IF !$id.valid { RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 }); };
    LET $account = $id.value;
    LET $name = fn::validation_required_string($who.email, 1, 200);
    LET $label = IF $name.valid { $name.value } ELSE { $account };
    RETURN fn::result_ok({ output: { account_id: $account, account_label: $label } });
} COMMENT "Inqom GET /identity/connect/userinfo : lit la réponse (identifiant sub de la personne, texte de 1 à 128 caractères ; libellé : son adresse électronique, sinon l'identifiant ; aucun autre renseignement)" PERMISSIONS FULL;
