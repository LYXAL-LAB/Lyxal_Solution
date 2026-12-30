-- ============================================================================
-- CONNECTEUR : xero, fonctions propres (cas particuliers et aides)
-- MODULE     : lyxal_connect
-- ============================================================================
-- API de Xero : les services sont déclarés (services/*.json, générés depuis les descriptions
-- OpenAPI, erreurs lues par le style json_pointer). Ici, la seule réponse qui ne se déclare pas :
--   * connection_whoami : « qui suis-je » d'une autorisation OAuth. Une autorisation peut relier
--     plusieurs organisations Xero ; le compte extérieur est la première reliée (createdDateUtc le
--     plus ancien), qui ne change pas quand la personne en ajoute une autre. Aucune organisation
--     reliée : la réponse est refusée.
--
-- Documentation du fournisseur : https://developer.xero.com/documentation/guides/oauth2/auth-flow.
--
-- Fonctions pures seulement : ni écriture, ni lecture de table, ni http::*, ni secret
-- (liste blanche de ConnectorChecker, CONNECTORS.md).

-- ----------------------------------------------------------------------------
-- Aide : erreurs
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_xero_v0_error($p: object) -> object {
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
} COMMENT "Xero : erreur d'une réponse hors 200, lue dans le statut HTTP (débit en 429 avec l'attente de Retry-After, jeton refusé, indisponibilité, autre refus ; le corps n'est pas lu)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- connection_whoami : essai et « qui suis-je »
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_xero_v0_connection_whoami_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_xero_v0_error($p); };
    LET $listed = IF type::is_array($p.response.body) { $p.response.body } ELSE { [] };
    LET $known = array::filter($listed, |$c| fn::validation_required_string($c.tenantId, 1, 64).valid AND fn::validation_required_string($c.createdDateUtc, 1, 40).valid);
    IF array::is_empty($known) { RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 }); };
    LET $oldest = array::min(array::map($known, |$c| $c.createdDateUtc));
    LET $who = array::find($known, |$c| $c.createdDateUtc = $oldest);
    LET $name = fn::validation_required_string($who.tenantName, 1, 200);
    RETURN fn::result_ok({ output: { account_id: $who.tenantId, account_label: IF $name.valid { $name.value } ELSE { $who.tenantId } } });
} COMMENT "Xero GET /connections : lit la réponse (identifiant de la première organisation reliée, texte de 1 à 64 caractères ; libellé : son nom, sinon son identifiant ; aucune organisation : refus)" PERMISSIONS FULL;
