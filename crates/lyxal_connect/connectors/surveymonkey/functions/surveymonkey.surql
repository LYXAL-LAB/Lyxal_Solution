-- ============================================================================
-- CONNECTEUR : surveymonkey, fonctions propres (cas particuliers et aides)
-- MODULE     : lyxal_connect
-- ============================================================================
-- API de SurveyMonkey (https://api.surveymonkey.com/v3) : les services sont déclarés (services/*.json, générés depuis la
-- description). Ici, la seule opération dont la réponse ne se déclare pas :
--   * user_whoami : GET /users/me rend l'utilisateur du jeton, avec son adresse électronique et son nom
--     d'utilisateur (souvent une adresse) : seuls son identifiant et son nom sont gardés.
--
-- Documentation du fournisseur : https://api.surveymonkey.com/v3/docs
--
-- Fonctions pures seulement : ni écriture, ni lecture de table, ni http::*, ni secret
-- (liste blanche de ConnectorChecker, CONNECTORS.md).

-- ----------------------------------------------------------------------------
-- Aide : erreurs
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_surveymonkey_v0_error($p: object) -> object {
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
} COMMENT "SurveyMonkey : erreur d'une réponse hors 200, lue dans le statut HTTP (débit en 429 avec l'attente de Retry-After quand elle est rendue, jeton refusé, indisponibilité, autre refus ; le corps n'est pas lu)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- user_whoami : essai et « qui suis-je »
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_surveymonkey_v0_user_whoami_request($p: object) -> object {
    RETURN { method: "GET", path: ["users", "me"], headers: { accept: "application/json" }, auth: "default" };
} COMMENT "SurveyMonkey GET /users/me : construit la requête (aucune entrée)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_surveymonkey_v0_user_whoami_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_surveymonkey_v0_error($p); };
    LET $who = $p.response.body;
    LET $id = fn::validation_required_string($who.id, 1, 40);
    IF !$id.valid { RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 }); };
    LET $first = fn::validation_required_string($who.first_name, 1, 100);
    LET $last = fn::validation_required_string($who.last_name, 1, 100);
    LET $name = IF $first.valid AND $last.valid { string::concat($first.value, " ", $last.value) } ELSE IF $last.valid { $last.value } ELSE IF $first.valid { $first.value } ELSE { $id.value };
    RETURN fn::result_ok({ output: { account_id: $id.value, account_label: $name } });
} COMMENT "SurveyMonkey GET /users/me : lit la réponse (identifiant du compte ; libellé : son nom, sinon l'identifiant ; aucun autre renseignement)" PERMISSIONS FULL;
