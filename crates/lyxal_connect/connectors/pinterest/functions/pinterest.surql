-- Fonctions propres du connecteur pinterest (CONNECTORS.md §8) :
--
--   * account_whoami : essai et « qui suis-je » ; la réponse du point de jeton ne porte aucun identifiant de compte.
--
-- Documentation du fournisseur : https://developers.pinterest.com/docs/api/v5/.
--
-- Fonctions pures seulement : ni écriture, ni lecture de table, ni http::*, ni secret
-- (liste blanche de ConnectorChecker, CONNECTORS.md).

-- ----------------------------------------------------------------------------
-- Aide : erreurs
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_pinterest_v0_error($p: object) -> object {
    LET $language = $p.language ?? "fr";
    LET $status = $p.response.status;
    IF $status = 429 { RETURN fn::error_result("CONNECT_REMOTE_RATE_LIMITED", $language, { status: $status }); };
    IF $status = 401 { RETURN fn::error_result("CONNECT_REMOTE_AUTH_FAILED", $language, { status: $status }); };
    IF $status >= 500 { RETURN fn::error_result("CONNECT_REMOTE_UNAVAILABLE", $language, { status: $status }); };
    RETURN fn::error_result("CONNECT_REMOTE_REJECTED", $language, { status: $status });
} COMMENT "Pinterest : erreur d'une réponse hors 200 (débit en 429, clé refusée, indisponibilité, autre refus ; jamais son texte)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- account_whoami : essai et « qui suis-je »
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_pinterest_v0_account_whoami_request($p: object) -> object {
    RETURN { method: "GET", path: ["user_account"], auth: "default" };
} COMMENT "Pinterest GET /user_account : construit la requête (aucune entrée)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_pinterest_v0_account_whoami_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_pinterest_v0_error($p); };
    LET $account = $p.response.body;
    IF !fn::validation_required_string($account.id, 1, 128).valid { RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 }); };
    LET $business = fn::validation_required_string($account.business_name, 1, 200);
    LET $name = fn::validation_required_string($account.username, 1, 200);
    RETURN fn::result_ok({ output: { account_id: $account.id, account_label: IF $business.valid { $business.value } ELSE IF $name.valid { $name.value } ELSE { $account.id } } });
} COMMENT "Pinterest GET /user_account : lit la réponse (identifiant du compte ; libellé : nom de l'entreprise, sinon nom du compte, sinon l'identifiant)" PERMISSIONS FULL;
