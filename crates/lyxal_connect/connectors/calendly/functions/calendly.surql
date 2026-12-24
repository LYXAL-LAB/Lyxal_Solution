-- ============================================================================
-- CONNECTEUR : calendly, fonctions propres (cas particuliers et aides)
-- MODULE     : lyxal_connect
-- ============================================================================
-- API v2 de Calendly (https://api.calendly.com) : le service est déclaré
-- (services/*.json, généré depuis la description OpenAPI de Calendly). Ici, la seule opération
-- dont la réponse ne se déclare pas :
--   * user_whoami : essai et « qui suis-je » (GET /users/me) ;
--     la réponse porte aussi l'adresse électronique, la page de réservation et
--     l'organisation : seuls l'adresse d'API (uri, l'identifiant chez Calendly) et le nom sont rendus.
--
-- Documentation du fournisseur : https://developer.calendly.com/ (Authentication, API conventions, Rate limits).
--
-- Fonctions pures seulement : ni écriture, ni lecture de table, ni http::*, ni secret
-- (liste blanche de ConnectorChecker, CONNECTORS.md).

-- ----------------------------------------------------------------------------
-- Aide : erreurs
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_calendly_v0_error($p: object) -> object {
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
} COMMENT "calendly : erreur d'une réponse hors 200, lue dans le statut HTTP (débit en 429 avec l'attente de Retry-After quand elle est rendue, jeton refusé, indisponibilité, autre refus ; le corps n'est pas lu)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- user_whoami : essai et « qui suis-je »
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_calendly_v0_user_whoami_request($p: object) -> object {
    RETURN { method: "GET", path: ["users", "me"], auth: "default" };
} COMMENT "calendly GET /users/me : construit la requête (aucune entrée)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_calendly_v0_user_whoami_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_calendly_v0_error($p); };
    LET $who = $p.response.body.resource;
    LET $id = fn::validation_required_string($who.uri, 1, 128);
    IF !$id.valid { RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 }); };
    LET $name = fn::validation_required_string($who.name, 1, 200);
    RETURN fn::result_ok({ output: { account_id: $id.value, account_label: IF $name.valid { $name.value } ELSE { $id.value } } });
} COMMENT "calendly GET /users/me : lit la réponse (identifiant de la personne connectée, 1 à 128 caractères ; libellé : son nom s'il est un texte de 1 à 200 caractères, sinon l'identifiant ; aucun autre renseignement)" PERMISSIONS FULL;
