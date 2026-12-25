-- ============================================================================
-- CONNECTEUR : zoho_crm, fonctions propres (cas particuliers et aides)
-- MODULE     : lyxal_connect
-- ============================================================================
-- API REST v8 de Zoho CRM (hôte du centre de données de la connexion) : le service est déclaré
-- (services/*.json, généré depuis les descriptions du fournisseur). Ici, la seule opération dont la
-- réponse ne se déclare pas :
--   * organization_whoami : essai et « qui suis-je » (GET /org) ; l'identifiant et le nom de
--     l'organisation, jamais ses coordonnées, ni celles d'une personne, ni sa licence.
--
-- Documentation du fournisseur : https://www.zoho.com/crm/developer/docs/api/v8/get-org-data.html.
--
-- Fonctions pures seulement : ni écriture, ni lecture de table, ni http::*, ni secret
-- (liste blanche de ConnectorChecker, CONNECTORS.md).

-- ----------------------------------------------------------------------------
-- Aide : erreurs
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_zoho_crm_v0_error($p: object) -> object {
    LET $language = $p.language ?? "fr";
    LET $status = $p.response.status;
    LET $code = $p.response.body.code;
    LET $details = IF fn::validation_required_string($code, 1, 64).valid { { status: $status, provider_code: $code } } ELSE { { status: $status } };
    IF $status = 429 {
        LET $wait = $p.response.headers["retry-after"];
        RETURN fn::error_result("CONNECT_REMOTE_RATE_LIMITED", $language, IF fn::validation_required_string($wait, 1, 12).valid { object::extend($details, { retry_after: $wait }) } ELSE { $details });
    };
    IF $status = 401 { RETURN fn::error_result(IF $code = "OAUTH_SCOPE_MISMATCH" { "CONNECT_SCOPE_MISSING" } ELSE { "CONNECT_REMOTE_AUTH_FAILED" }, $language, $details); };
    IF $status >= 500 { RETURN fn::error_result("CONNECT_REMOTE_UNAVAILABLE", $language, $details); };
    RETURN fn::error_result("CONNECT_REMOTE_REJECTED", $language, $details);
} COMMENT "Zoho CRM : erreur d'une réponse hors 200 (code de Zoho quand il est rendu, jamais le message)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- organization_whoami : essai et « qui suis-je »
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_zoho_crm_v0_organization_whoami_request($p: object) -> object {
    RETURN { method: "GET", path: ["org"], auth: "default" };
} COMMENT "Zoho CRM GET /org : construit la requête (aucune entrée)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_zoho_crm_v0_organization_whoami_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_zoho_crm_v0_error($p); };
    LET $org = $p.response.body.org[0];
    LET $id = fn::validation_required_string($org.id, 1, 64);
    IF !$id.valid { RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 }); };
    LET $name = fn::validation_required_string($org.company_name, 1, 200);
    RETURN fn::result_ok({ output: { account_id: $id.value, account_label: IF $name.valid { $name.value } ELSE { $id.value } } });
} COMMENT "Zoho CRM GET /org : lit la réponse (identifiant de l'organisation org[0].id, 1 à 64 caractères ; libellé : son nom (texte de 1 à 200 caractères), sinon l'identifiant ; aucune coordonnée)" PERMISSIONS FULL;
