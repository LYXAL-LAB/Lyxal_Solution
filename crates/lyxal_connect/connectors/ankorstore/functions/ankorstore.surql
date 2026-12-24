-- ============================================================================
-- CONNECTEUR : ankorstore, fonctions propres (cas particuliers et aides)
-- MODULE     : lyxal_connect
-- ============================================================================
-- API publique d'Ankorstore (https://www.ankorstore.com, documents JSON:API) : le service est
-- déclaré (services/*.json, généré depuis la description OpenAPI). Ici, la seule opération dont
-- la réponse ne se déclare pas :
--   * brand_whoami : essai et « qui suis-je ». La marque de l'application est la première
--     ressource de la liste rendue par GET /api/v1/brands/me.
--
-- Documentation du fournisseur : https://ankorstore.github.io/api-docs/ (Brands, Get own brand
-- details).
--
-- Fonctions pures seulement : ni écriture, ni lecture de table, ni http::*, ni secret
-- (liste blanche de ConnectorChecker, CONNECTORS.md).

-- ----------------------------------------------------------------------------
-- Aide : erreurs
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_ankorstore_v0_error($p: object) -> object {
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
} COMMENT "Ankorstore : erreur d'une réponse hors 200, lue dans le statut HTTP comme le style http_status (débit en 429 avec l'attente de Retry-After quand elle est rendue, jeton refusé, indisponibilité, autre refus ; le corps n'est pas lu)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- brand_whoami : essai et « qui suis-je »
-- ----------------------------------------------------------------------------
-- Compte extérieur : identifiant de la marque (data[0].id), libellé : son nom, sinon
-- l'identifiant.

DEFINE FUNCTION OVERWRITE fn::connect_op_ankorstore_v0_brand_whoami_request($p: object) -> object {
    RETURN { method: "GET", path: ["api", "v1", "brands", "me"], headers: { accept: "application/vnd.api+json" }, auth: "default" };
} COMMENT "Ankorstore GET /api/v1/brands/me : construit la requête (aucune entrée)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_ankorstore_v0_brand_whoami_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_ankorstore_v0_error($p); };
    LET $brand = $p.response.body.data[0];
    IF $brand.type != "brands" OR !fn::validation_required_string($brand.id, 1, 128).valid {
        RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 });
    };
    LET $name = fn::validation_required_string($brand.attributes.name, 1, 200);
    LET $label = IF $name.valid { $name.value } ELSE { $brand.id };
    RETURN fn::result_ok({ output: { account_id: $brand.id, account_label: $label } });
} COMMENT "Ankorstore GET /api/v1/brands/me : lit la réponse JSON:API (identifiant de la marque de l'application, texte de 1 à 128 caractères ; libellé : son nom s'il est un texte de 1 à 200 caractères, sinon l'identifiant ; aucun autre renseignement)" PERMISSIONS FULL;
