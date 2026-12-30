-- ============================================================================
-- CONNECTEUR : square, fonctions propres (cas particuliers et aides)
-- MODULE     : lyxal_connect
-- ============================================================================
-- API de Square : les services sont déclarés (services/*.json, générés depuis la description
-- OpenAPI, erreurs lues par le style json_pointer). Ici, la seule réponse qui ne se déclare pas :
--   * merchant_whoami : « qui suis-je » d'un jeton ou d'une autorisation OAuth. Un jeton d'accès
--     est lié à un seul commerce : la liste rendue par Square n'a qu'un élément ; toute autre
--     réponse est refusée.
--
-- Documentation du fournisseur : https://developer.squareup.com/reference/square/merchants-api.
--
-- Fonctions pures seulement : ni écriture, ni lecture de table, ni http::*, ni secret
-- (liste blanche de ConnectorChecker, CONNECTORS.md).

-- ----------------------------------------------------------------------------
-- Aide : erreurs
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_square_v0_error($p: object) -> object {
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
} COMMENT "Square : erreur d'une réponse hors 200, lue dans le statut HTTP (débit en 429 avec l'attente de Retry-After, jeton refusé, indisponibilité, autre refus ; le corps n'est pas lu)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- merchant_whoami : essai et « qui suis-je »
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_square_v0_merchant_whoami_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_square_v0_error($p); };
    LET $listed = IF type::is_array($p.response.body.merchant) { $p.response.body.merchant } ELSE { [] };
    LET $who = $listed[0];
    IF array::len($listed) != 1 OR !fn::validation_required_string($who.id, 1, 128).valid {
        RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 });
    };
    LET $name = fn::validation_required_string($who.business_name, 1, 200);
    RETURN fn::result_ok({ output: { account_id: $who.id, account_label: IF $name.valid { $name.value } ELSE { $who.id } } });
} COMMENT "Square GET /v2/merchants : lit la réponse (identifiant du seul commerce du jeton, texte de 1 à 128 caractères ; libellé : son nom, sinon son identifiant ; zéro ou plusieurs commerces : refus)" PERMISSIONS FULL;
