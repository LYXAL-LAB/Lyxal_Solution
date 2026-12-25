-- ============================================================================
-- CONNECTEUR : klaviyo, fonctions propres (cas particuliers et aides)
-- MODULE     : lyxal_connect
-- ============================================================================
-- API de Klaviyo (https://a.klaviyo.com/api, JSON:API) : le service est déclaré (services/*.json,
-- généré depuis la description du fournisseur). Ici, la seule opération dont la réponse ne se
-- déclare pas :
--   * account_whoami : essai et « qui suis-je » (GET /api/accounts), portée accounts:read. La
--     réponse est une liste d'un seul compte, celui de la clé ou de l'autorisation. Ses
--     coordonnées ne sont pas rendues.
--
-- Documentation du fournisseur : https://developers.klaviyo.com/en/reference/get_accounts.
--
-- Fonctions pures seulement : ni écriture, ni lecture de table, ni http::*, ni secret
-- (liste blanche de ConnectorChecker, CONNECTORS.md).

-- ----------------------------------------------------------------------------
-- Aide : erreurs
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_klaviyo_v0_error($p: object) -> object {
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
} COMMENT "Klaviyo : erreur d'une réponse hors 200, lue dans le statut HTTP (débit en 429 avec l'attente de Retry-After quand elle est rendue, jeton refusé, indisponibilité, autre refus ; le corps n'est pas lu)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- account_whoami : essai et « qui suis-je »
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_klaviyo_v0_account_whoami_request($p: object) -> object {
    RETURN { method: "GET", path: ["api", "accounts"], headers: { revision: "2026-10-15" }, auth: "default" };
} COMMENT "Klaviyo GET /api/accounts : construit la requête (aucune entrée)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_klaviyo_v0_account_whoami_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_klaviyo_v0_error($p); };
    LET $who = $p.response.body.data[0];
    LET $id = fn::validation_required_string($who.id, 1, 64);
    IF !$id.valid { RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 }); };
    LET $name = fn::validation_required_string($who.attributes.contact_information.organization_name, 1, 200);
    RETURN fn::result_ok({ output: { account_id: $id.value, account_label: IF $name.valid { $name.value } ELSE { $id.value } } });
} COMMENT "Klaviyo GET /api/accounts : lit la réponse (premier et seul compte de la liste ; identifiant de 1 à 64 caractères ; libellé : nom de l'organisation, texte de 1 à 200 caractères, sinon l'identifiant ; aucun autre renseignement)" PERMISSIONS FULL;
