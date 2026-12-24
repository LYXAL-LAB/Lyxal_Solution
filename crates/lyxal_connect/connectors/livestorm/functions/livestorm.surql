-- ============================================================================
-- CONNECTEUR : livestorm, fonctions propres (cas particuliers et aides)
-- MODULE     : lyxal_connect
-- ============================================================================
-- API publique de Livestorm (https://api.livestorm.co/v1, documents JSON:API) : le service est
-- déclaré (services/*.json, généré depuis les blocs OpenAPI de la référence, erreurs lues dans le
-- statut HTTP). Ici, la seule opération dont la requête et la réponse ne se déclarent pas :
--   * organization_whoami : essai et « qui suis-je ». La réponse du point de jeton OAuth de
--     Livestorm ne porte aucun identifiant de compte : le compte extérieur est l'organisation du
--     jeton, lue par GET /organization (droit identity ou admin du jeton).
--
-- Documentation du fournisseur : https://developers.livestorm.co/reference (Get current
-- organization), https://developers.livestorm.co/docs (OAuth2 authentication, Rate limits).
--
-- Fonctions pures seulement : ni écriture, ni lecture de table, ni http::*, ni secret
-- (liste blanche de ConnectorChecker, CONNECTORS.md).

-- ----------------------------------------------------------------------------
-- Aide : erreurs
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_livestorm_v0_error($p: object) -> object {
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
} COMMENT "Livestorm : erreur d'une réponse hors 200, lue dans le statut HTTP comme le style http_status (débit en 429 avec l'attente de Retry-After quand elle est rendue, jeton refusé, indisponibilité, autre refus ; le corps n'est pas lu)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- organization_whoami : essai et « qui suis-je »
-- ----------------------------------------------------------------------------
-- Compte extérieur : identifiant de l'organisation (data.id), libellé : son nom, sinon
-- l'identifiant.

DEFINE FUNCTION OVERWRITE fn::connect_op_livestorm_v0_organization_whoami_request($p: object) -> object {
    RETURN { method: "GET", path: ["organization"], headers: { accept: "application/vnd.api+json" }, auth: "default" };
} COMMENT "Livestorm GET /organization : construit la requête (aucune entrée)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_livestorm_v0_organization_whoami_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_livestorm_v0_error($p); };
    LET $organization = $p.response.body.data;
    IF $organization.type != "organizations" OR !fn::validation_required_string($organization.id, 1, 128).valid {
        RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 });
    };
    LET $name = fn::validation_required_string($organization.attributes.name, 1, 200);
    LET $label = IF $name.valid { $name.value } ELSE { $organization.id };
    RETURN fn::result_ok({ output: { account_id: $organization.id, account_label: $label } });
} COMMENT "Livestorm GET /organization : lit la réponse JSON:API (identifiant de l'organisation du jeton, texte de 1 à 128 caractères ; libellé : son nom s'il est un texte de 1 à 200 caractères, sinon l'identifiant ; aucun autre renseignement)" PERMISSIONS FULL;
