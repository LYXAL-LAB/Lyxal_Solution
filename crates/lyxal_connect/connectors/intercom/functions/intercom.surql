-- ============================================================================
-- CONNECTEUR : intercom, fonctions propres (cas particuliers et aides)
-- MODULE     : lyxal_connect
-- ============================================================================
-- API REST d'Intercom (https://api.intercom.io), version 2.19 : le service est déclaré
-- (services/*.json, généré depuis la description du fournisseur). Ici, la seule opération dont la
-- réponse ne se déclare pas :
--   * user_whoami : essai et « qui suis-je » (GET /me) ; l'espace de travail du jeton, jamais les
--     renseignements de l'administrateur.
--
-- Documentation du fournisseur : https://developers.intercom.com/docs/references/rest-api/api.intercom.io/admins/identifyadmin.
--
-- Fonctions pures seulement : ni écriture, ni lecture de table, ni http::*, ni secret
-- (liste blanche de ConnectorChecker, CONNECTORS.md).

-- ----------------------------------------------------------------------------
-- Aide : erreurs
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_intercom_v0_error($p: object) -> object {
    LET $language = $p.language ?? "fr";
    LET $status = $p.response.status;
    LET $errors = $p.response.body.errors;
    LET $code = IF type::is_array($errors) AND array::len($errors) > 0 AND type::is_object($errors[0]) { $errors[0].code } ELSE { NONE };
    LET $details = IF fn::validation_required_string($code, 1, 64).valid { { status: $status, provider_code: $code } } ELSE { { status: $status } };
    IF $status = 429 {
        LET $wait = $p.response.headers["retry-after"];
        RETURN fn::error_result("CONNECT_REMOTE_RATE_LIMITED", $language, IF fn::validation_required_string($wait, 1, 12).valid { object::extend($details, { retry_after: $wait }) } ELSE { $details });
    };
    IF $status = 401 { RETURN fn::error_result("CONNECT_REMOTE_AUTH_FAILED", $language, $details); };
    IF $status >= 500 { RETURN fn::error_result("CONNECT_REMOTE_UNAVAILABLE", $language, $details); };
    RETURN fn::error_result("CONNECT_REMOTE_REJECTED", $language, $details);
} COMMENT "Intercom : erreur d'une réponse hors 200 (code d'Intercom errors[0].code quand il est rendu, jamais le message)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- user_whoami : essai et « qui suis-je »
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_intercom_v0_user_whoami_request($p: object) -> object {
    RETURN { method: "GET", path: ["me"], headers: { "intercom-version": "2.19" }, auth: "default" };
} COMMENT "Intercom GET /me : construit la requête (aucune entrée)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_intercom_v0_user_whoami_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_intercom_v0_error($p); };
    LET $app = $p.response.body.app;
    LET $id = fn::validation_required_string($app.id_code, 1, 64);
    IF !$id.valid { RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 }); };
    LET $name = fn::validation_required_string($app.name, 1, 200);
    RETURN fn::result_ok({ output: { account_id: $id.value, account_label: IF $name.valid { $name.value } ELSE { $id.value } } });
} COMMENT "Intercom GET /me : lit la réponse (identifiant de l'espace de travail app.id_code, 1 à 64 caractères ; libellé : son nom (texte de 1 à 200 caractères), sinon l'identifiant ; aucun renseignement de l'administrateur)" PERMISSIONS FULL;
