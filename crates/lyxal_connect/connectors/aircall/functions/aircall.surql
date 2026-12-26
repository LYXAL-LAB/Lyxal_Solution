-- ============================================================================
-- CONNECTEUR : aircall, fonctions propres (cas particuliers et aides)
-- MODULE     : lyxal_connect
-- ============================================================================
-- API publique d'Aircall (https://api.aircall.io) : le service est déclaré (services/*.json).
-- Ici, la seule opération dont la réponse ne se déclare pas :
--   * account_whoami : « qui suis-je » d'une application OAuth (GET /v1/integrations/me) ;
--     la réponse porte aussi la personne qui a installé l'intégration : seuls le numéro de
--     l'entreprise et le nom de l'intégration sont rendus.
--
-- Documentation du fournisseur : https://developers.aircall.io/api-references/ (Integration).
--
-- Fonctions pures seulement : ni écriture, ni lecture de table, ni http::*, ni secret
-- (liste blanche de ConnectorChecker, CONNECTORS.md).

-- ----------------------------------------------------------------------------
-- Aide : erreurs
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_aircall_v0_error($p: object) -> object {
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
} COMMENT "aircall : erreur d'une réponse hors 200, lue dans le statut HTTP (débit en 429 avec l'attente de Retry-After quand elle est rendue, jeton refusé, indisponibilité, autre refus ; le corps n'est pas lu)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- account_whoami : « qui suis-je »
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_aircall_v0_account_whoami_request($p: object) -> object {
    RETURN { method: "GET", path: ["v1", "integrations", "me"], auth: "default" };
} COMMENT "aircall GET /v1/integrations/me : construit la requête (aucune entrée)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_aircall_v0_account_whoami_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_aircall_v0_error($p); };
    LET $who = $p.response.body.integration;
    LET $id = fn::validation_integer($who.company_id, 1, 9007199254740991);
    IF !$id.valid { RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 }); };
    LET $name = fn::validation_required_string($who.custom_name ?? $who.name, 1, 200);
    LET $account = <string> $id.value;
    RETURN fn::result_ok({ output: { account_id: $account, account_label: IF $name.valid { $name.value } ELSE { $account } } });
} COMMENT "aircall GET /v1/integrations/me : lit la réponse (numéro de l'entreprise ; libellé : nom donné à l'intégration, sinon son nom, s'il est un texte de 1 à 200 caractères, sinon le numéro ; aucun autre renseignement)" PERMISSIONS FULL;
