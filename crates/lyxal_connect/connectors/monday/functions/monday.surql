-- ============================================================================
-- CONNECTEUR : monday, fonctions propres (cas particuliers et aides)
-- MODULE     : lyxal_connect
-- ============================================================================
-- API de monday.com (https://api.monday.com/v2) : le service est déclaré (services/*.json, généré depuis
-- la description du fournisseur). Ici, la seule opération dont la réponse ne se déclare pas :
--   * user_whoami : essai et « qui suis-je » (POST /v2) ;
--     requête GraphQL limitée à l'identifiant et au nom. Portée exigée par monday.com : me:read.
--
-- Documentation du fournisseur : https://developer.monday.com/api-reference/reference/me (Authentication, Rate limits, Error handling).
--
-- Fonctions pures seulement : ni écriture, ni lecture de table, ni http::*, ni secret
-- (liste blanche de ConnectorChecker, CONNECTORS.md).

-- ----------------------------------------------------------------------------
-- Aide : erreurs
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_monday_v0_error($p: object) -> object {
    LET $language = $p.language ?? "fr";
    LET $status = $p.response.status;
    LET $errors = $p.response.body.errors;
    LET $code = IF type::is_array($errors) AND array::len($errors) > 0 AND type::is_object($errors[0]) { $errors[0].extensions.code } ELSE { NONE };
    LET $details = IF fn::validation_required_string($code, 1, 64).valid { { status: $status, provider_code: $code } } ELSE { { status: $status } };
    IF $status = 429 OR $code IN ["COMPLEXITY_BUDGET_EXHAUSTED", "IP_RATE_LIMIT_EXCEEDED", "maxConcurrencyExceeded"] {
        LET $wait = $p.response.headers["retry-after"];
        RETURN fn::error_result("CONNECT_REMOTE_RATE_LIMITED", $language, IF fn::validation_required_string($wait, 1, 12).valid { object::extend($details, { retry_after: $wait }) } ELSE { $details });
    };
    IF $status = 401 { RETURN fn::error_result("CONNECT_REMOTE_AUTH_FAILED", $language, $details); };
    IF $code = "missingRequiredPermissions" { RETURN fn::error_result("CONNECT_SCOPE_MISSING", $language, $details); };
    IF $status >= 500 { RETURN fn::error_result("CONNECT_REMOTE_UNAVAILABLE", $language, $details); };
    RETURN fn::error_result("CONNECT_REMOTE_REJECTED", $language, $details);
} COMMENT "monday.com : erreur d'une réponse hors 200 ou d'une réponse GraphQL à errors non vide (code de monday.com errors[0].extensions.code quand il est rendu : budget ou débit épuisé, portée manquante)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- user_whoami : essai et « qui suis-je »
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_monday_v0_user_whoami_request($p: object) -> object {
    RETURN {
        method: "POST",
        path: ["v2"],
        headers: { "api-version": "2026-10" },
        body: { json: { query: "query LyxalUserWhoami { me { id name } }", variables: {} } },
        auth: "default"
    };
} COMMENT "monday.com POST /v2 : construit la requête (aucune entrée)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_monday_v0_user_whoami_response($p: object) -> object {
    IF $p.response.status != 200 OR (type::is_array($p.response.body.errors) AND array::len($p.response.body.errors) > 0) { RETURN fn::connect_op_monday_v0_error($p); };
    LET $who = $p.response.body.data.me;
    LET $id = fn::validation_required_string($who.id, 1, 32);
    IF !$id.valid { RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 }); };
    LET $name = fn::validation_required_string($who.name, 1, 200);
    RETURN fn::result_ok({ output: { account_id: $id.value, account_label: IF $name.valid { $name.value } ELSE { $id.value } } });
} COMMENT "monday.com POST /v2 : lit la réponse (identifiant de la personne connectée, 1 à 32 caractères ; libellé : name (texte de 1 à 200 caractères), sinon l'identifiant ; aucun autre renseignement)" PERMISSIONS FULL;
