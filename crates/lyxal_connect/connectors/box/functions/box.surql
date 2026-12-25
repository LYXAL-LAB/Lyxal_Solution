-- ============================================================================
-- CONNECTEUR : box, fonctions propres (cas particuliers et aides)
-- MODULE     : lyxal_connect
-- ============================================================================
-- Box Platform API 2.0 (https://api.box.com/2.0) : le service est déclaré (services/*.json,
-- généré depuis les descriptions du fournisseur). Ici, la seule opération dont la réponse ne se
-- déclare pas :
--   * user_whoami : essai et « qui suis-je » (GET /users/me) ; l'identifiant et le nom de la
--     personne du jeton, seuls champs demandés.
--
-- Documentation du fournisseur : https://developer.box.com/reference/get-users-me/.
--
-- Fonctions pures seulement : ni écriture, ni lecture de table, ni http::*, ni secret
-- (liste blanche de ConnectorChecker, CONNECTORS.md).

-- ----------------------------------------------------------------------------
-- Aide : erreurs
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_box_v0_error($p: object) -> object {
    LET $language = $p.language ?? "fr";
    LET $status = $p.response.status;
    LET $code = $p.response.body.code;
    LET $details = IF fn::validation_required_string($code, 1, 64).valid { { status: $status, provider_code: $code } } ELSE { { status: $status } };
    IF $status = 429 {
        LET $wait = $p.response.headers["retry-after"];
        RETURN fn::error_result("CONNECT_REMOTE_RATE_LIMITED", $language, IF fn::validation_required_string($wait, 1, 12).valid { object::extend($details, { retry_after: $wait }) } ELSE { $details });
    };
    IF $status = 401 { RETURN fn::error_result("CONNECT_REMOTE_AUTH_FAILED", $language, $details); };
    IF $status >= 500 { RETURN fn::error_result("CONNECT_REMOTE_UNAVAILABLE", $language, $details); };
    RETURN fn::error_result("CONNECT_REMOTE_REJECTED", $language, $details);
} COMMENT "Box : erreur d'une réponse hors 200 (code de Box quand il est rendu, jamais le message ni les détails)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- user_whoami : essai et « qui suis-je »
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_box_v0_user_whoami_request($p: object) -> object {
    RETURN { method: "GET", path: ["users", "me"], query: { fields: "id,name" }, auth: "default" };
} COMMENT "Box GET /users/me : construit la requête (aucune entrée ; identifiant et nom seuls demandés)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_box_v0_user_whoami_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_box_v0_error($p); };
    LET $id = fn::validation_required_string($p.response.body.id, 1, 32);
    IF !$id.valid { RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 }); };
    LET $name = fn::validation_required_string($p.response.body.name, 1, 200);
    RETURN fn::result_ok({ output: { account_id: $id.value, account_label: IF $name.valid { $name.value } ELSE { $id.value } } });
} COMMENT "Box GET /users/me : lit la réponse (identifiant de la personne, 1 à 32 caractères ; libellé : son nom (texte de 1 à 200 caractères), sinon l'identifiant)" PERMISSIONS FULL;
