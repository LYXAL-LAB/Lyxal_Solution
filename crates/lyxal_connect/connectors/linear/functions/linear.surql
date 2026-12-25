-- ============================================================================
-- CONNECTEUR : linear, fonctions propres (cas particuliers et aides)
-- MODULE     : lyxal_connect
-- ============================================================================
-- API GraphQL de Linear (https://api.linear.app/graphql) : le service est déclaré (services/*.json,
-- généré depuis le schéma public de Linear). Ici, la seule opération dont la réponse ne se déclare pas :
--   * user_whoami : essai et « qui suis-je » (requête viewer), limitée à l'identifiant et au nom de la
--     personne et au nom de son organisation. Portée exigée par Linear : read.
--
-- Documentation du fournisseur : https://linear.app/developers/graphql et /rate-limiting.
--
-- Fonctions pures seulement : ni écriture, ni lecture de table, ni http::*, ni secret
-- (liste blanche de ConnectorChecker, CONNECTORS.md).

-- ----------------------------------------------------------------------------
-- Aide : erreurs
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_linear_v0_error($p: object) -> object {
    LET $language = $p.language ?? "fr";
    LET $status = $p.response.status;
    LET $errors = $p.response.body.errors;
    LET $code = IF type::is_array($errors) AND array::len($errors) > 0 AND type::is_object($errors[0]) { $errors[0].extensions.code } ELSE { NONE };
    LET $details = IF fn::validation_required_string($code, 1, 64).valid { { status: $status, provider_code: $code } } ELSE { { status: $status } };
    IF $status = 429 OR $code = "RATELIMITED" {
        LET $wait = $p.response.headers["retry-after"];
        RETURN fn::error_result("CONNECT_REMOTE_RATE_LIMITED", $language, IF fn::validation_required_string($wait, 1, 12).valid { object::extend($details, { retry_after: $wait }) } ELSE { $details });
    };
    IF $status = 401 OR $code = "AUTHENTICATION_ERROR" { RETURN fn::error_result("CONNECT_REMOTE_AUTH_FAILED", $language, $details); };
    IF $status >= 500 { RETURN fn::error_result("CONNECT_REMOTE_UNAVAILABLE", $language, $details); };
    RETURN fn::error_result("CONNECT_REMOTE_REJECTED", $language, $details);
} COMMENT "Linear : erreur d'une réponse hors 200 ou d'une réponse GraphQL à errors non vide (code de Linear errors[0].extensions.code quand il est rendu : débit dépassé, identifiants refusés)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- user_whoami : essai et « qui suis-je »
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_linear_v0_user_whoami_request($p: object) -> object {
    RETURN {
        method: "POST",
        path: ["graphql"],
        body: { json: { query: "query LyxalUserWhoami { viewer { id name organization { name } } }", variables: {} } },
        auth: "default"
    };
} COMMENT "Linear POST /graphql : construit la requête (aucune entrée)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_linear_v0_user_whoami_response($p: object) -> object {
    IF $p.response.status != 200 OR (type::is_array($p.response.body.errors) AND array::len($p.response.body.errors) > 0) { RETURN fn::connect_op_linear_v0_error($p); };
    LET $who = $p.response.body.data.viewer;
    LET $id = fn::validation_required_string($who.id, 1, 64);
    IF !$id.valid { RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 }); };
    LET $organization = fn::validation_required_string($who.organization.name, 1, 200);
    LET $name = fn::validation_required_string($who.name, 1, 200);
    RETURN fn::result_ok({ output: { account_id: $id.value, account_label: IF $organization.valid { $organization.value } ELSE IF $name.valid { $name.value } ELSE { $id.value } } });
} COMMENT "Linear POST /graphql : lit la réponse (identifiant de la personne connectée, 1 à 64 caractères ; libellé : nom de l'organisation, sinon de la personne (textes de 1 à 200 caractères), sinon l'identifiant ; aucun autre renseignement)" PERMISSIONS FULL;
