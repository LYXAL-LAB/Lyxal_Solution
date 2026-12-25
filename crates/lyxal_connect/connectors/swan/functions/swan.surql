-- ============================================================================
-- CONNECTEUR : swan, fonctions propres (cas particuliers et aides)
-- MODULE     : lyxal_connect
-- ============================================================================
-- API GraphQL de Swan : le service est déclaré (services/*.json, généré depuis le schéma, erreurs
-- lues dans errors[0].extensions.code). Ici, les réponses des deux « qui suis-je », un par sorte
-- de jeton :
--   * user_whoami : jeton d'une personne (autorisation OAuth). La réponse du point de jeton ne
--     porte aucun identifiant lisible sans décoder un jeton : le compte extérieur est la
--     personne, rendue par la requête user sans argument (« For a User access token : returns
--     the signed-in user ») ;
--   * project_whoami : jeton du projet (connexion d'application), requête projectInfo.
--
-- Documentation du fournisseur : specs/swan/partner-schema.gql (Query.user, Query.projectInfo) et
-- https://docs.swan.io/developers/using-api/authentication/ (User access tokens, Project access
-- tokens).
--
-- Fonctions pures seulement : ni écriture, ni lecture de table, ni http::*, ni secret
-- (liste blanche de ConnectorChecker, CONNECTORS.md).

-- ----------------------------------------------------------------------------
-- Aide : erreurs
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_swan_v0_error($p: object) -> object {
    LET $language = $p.language ?? "fr";
    LET $status = $p.response.status;
    LET $code = $p.response.body.errors[0].extensions.code;
    LET $details = IF fn::validation_required_string($code, 1, 64).valid { { status: $status, provider_code: $code } } ELSE { { status: $status } };
    IF $status = 429 {
        LET $wait = $p.response.headers["retry-after"];
        RETURN fn::error_result("CONNECT_REMOTE_RATE_LIMITED", $language, IF fn::validation_required_string($wait, 1, 12).valid { object::extend($details, { retry_after: $wait }) } ELSE { $details });
    };
    IF $status = 401 OR $code = "UNAUTHENTICATED" { RETURN fn::error_result("CONNECT_REMOTE_AUTH_FAILED", $language, $details); };
    IF $status >= 500 { RETURN fn::error_result("CONNECT_REMOTE_UNAVAILABLE", $language, $details); };
    RETURN fn::error_result("CONNECT_REMOTE_REJECTED", $language, $details);
} COMMENT "Swan : erreur d'une réponse hors 200 ou à errors non vide (code errors[0].extensions.code quand il est rendu, jamais le message ; débit en 429 avec l'attente de Retry-After, jeton refusé, indisponibilité, autre refus)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- user_whoami : « qui suis-je » du jeton d'une personne
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_swan_v0_user_whoami_response($p: object) -> object {
    IF $p.response.status != 200 OR (type::is_array($p.response.body.errors) AND array::len($p.response.body.errors) > 0) { RETURN fn::connect_op_swan_v0_error($p); };
    LET $who = $p.response.body.data.user;
    LET $id = fn::validation_required_string($who.id, 1, 128);
    IF !$id.valid { RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 }); };
    LET $account = $id.value;
    LET $name = fn::validation_required_string($who.fullName, 1, 200);
    LET $label = IF $name.valid { $name.value } ELSE { $account };
    RETURN fn::result_ok({ output: { account_id: $account, account_label: $label } });
} COMMENT "Swan query user : lit la réponse (identifiant de la personne connectée, texte de 1 à 128 caractères ; libellé : son nom complet, sinon l'identifiant ; aucun autre renseignement)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- project_whoami : essai et « qui suis-je » du jeton du projet
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_swan_v0_project_whoami_response($p: object) -> object {
    IF $p.response.status != 200 OR (type::is_array($p.response.body.errors) AND array::len($p.response.body.errors) > 0) { RETURN fn::connect_op_swan_v0_error($p); };
    LET $who = $p.response.body.data.projectInfo;
    LET $id = fn::validation_required_string($who.id, 1, 128);
    IF !$id.valid { RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 }); };
    LET $account = $id.value;
    LET $name = fn::validation_required_string($who.name, 1, 200);
    LET $label = IF $name.valid { $name.value } ELSE { $account };
    RETURN fn::result_ok({ output: { account_id: $account, account_label: $label } });
} COMMENT "Swan query projectInfo : lit la réponse (identifiant du projet, texte de 1 à 128 caractères ; libellé : son nom, sinon l'identifiant ; aucun autre renseignement)" PERMISSIONS FULL;
