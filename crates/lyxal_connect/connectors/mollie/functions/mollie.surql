-- ============================================================================
-- CONNECTEUR : mollie, fonctions propres (cas particuliers et aides)
-- MODULE     : lyxal_connect
-- ============================================================================
-- Opérations déclarées de l'API v2 : services/*.json (générées, generate.toml). Ici, ce qui ne se
-- déclare pas, « qui suis-je » selon ce que porte la connexion :
--   * account_whoami : clé d'API d'un profil de site (GET /v2/profiles/me) ou, quand la connexion
--     le dit (config.credential = "access_token"), jeton d'accès avancé de l'organisation
--     (GET /v2/organizations/me) ;
--   * organization_whoami : autorisation OAuth 2.0 (GET /v2/organizations/me).
-- Le compte extérieur est donc un profil (pfl_…) ou une organisation (org_…). Ni adresse, ni
-- numéro de TVA, ni téléphone n'est rendu.
--
-- Documentation du fournisseur : https://docs.mollie.com/reference/get-current-profile et
-- https://docs.mollie.com/reference/get-current-organization.
--
-- Fonctions pures seulement : ni écriture, ni lecture de table, ni http::*, ni secret
-- (liste blanche de ConnectorChecker, CONNECTORS.md).

-- ----------------------------------------------------------------------------
-- Aides
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_mollie_v0_error($p: object) -> object {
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
} COMMENT "Mollie : erreur d'une réponse hors 200, lue dans le statut HTTP (débit en 429 avec l'attente de Retry-After, clé refusée, indisponibilité, autre refus ; le corps n'est pas lu)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_mollie_v0_account($p: object, $resources: array) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_mollie_v0_error($p); };
    LET $id = fn::validation_required_string($p.response.body.id, 1, 128);
    -- Un autre genre d'objet que ceux attendus désignerait un autre compte
    IF !$id.valid OR $p.response.body.resource NOT IN $resources { RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 }); };
    LET $name = fn::validation_required_string($p.response.body.name, 1, 200);
    RETURN fn::result_ok({ output: { account_id: $id.value, account_label: IF $name.valid { $name.value } ELSE { $id.value } } });
} COMMENT "Mollie : compte lu dans la réponse (identifiant, texte de 1 à 128 caractères, et nom ; genre d'objet hors de la liste attendue : CONNECT_RESPONSE_INVALID)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- account_whoami : essai et « qui suis-je » d'une clé saisie
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_mollie_v0_account_whoami_request($p: object) -> object {
    RETURN { method: "GET", path: ["v2", IF $p.config.credential = "access_token" { "organizations" } ELSE { "profiles" }, "me"], auth: "bearer" };
} COMMENT "Mollie GET /v2/profiles/me ou /v2/organizations/me : construit la requête (organisation quand la connexion porte un jeton d'accès avancé, config.credential = access_token)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_mollie_v0_account_whoami_response($p: object) -> object {
    RETURN fn::connect_op_mollie_v0_account($p, ["profile", "organization"]);
} COMMENT "Mollie GET /v2/profiles/me ou /v2/organizations/me : lit la réponse (identifiant et nom du profil ou de l'organisation)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- organization_whoami : essai et « qui suis-je » d'une autorisation OAuth 2.0
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_mollie_v0_organization_whoami_response($p: object) -> object {
    RETURN fn::connect_op_mollie_v0_account($p, ["organization"]);
} COMMENT "Mollie GET /v2/organizations/me : lit la réponse (identifiant et nom de l'organisation)" PERMISSIONS FULL;
