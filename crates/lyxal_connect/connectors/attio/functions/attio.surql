-- ============================================================================
-- CONNECTEUR : attio, fonctions propres (cas particuliers et aides)
-- MODULE     : lyxal_connect
-- ============================================================================
-- API d'Attio (https://api.attio.com) : les services sont déclarés (services/*.json, générés depuis
-- la description du fournisseur). Ici, la seule opération dont la réponse ne se déclare pas :
--   * user_whoami : essai et « qui suis-je » (GET /v2/self). Attio répond 200 { "active": false } à
--     un jeton inconnu ou révoqué : rendu en jeton refusé, jamais en succès. Le compte est l'espace
--     de travail ; ni ses portées, ni le membre qui a accordé l'accès, ni son image ne sont rendus.
--
-- Documentation du fournisseur : https://docs.attio.com/rest-api/endpoint-reference/meta/identify
--
-- Fonctions pures seulement : ni écriture, ni lecture de table, ni http::*, ni secret
-- (liste blanche de ConnectorChecker, CONNECTORS.md).

-- ----------------------------------------------------------------------------
-- Aide : erreurs
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_attio_v0_error($p: object) -> object {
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
} COMMENT "Attio : erreur d'une réponse hors 200, lue dans le statut HTTP (débit en 429 avec l'attente de Retry-After quand elle est rendue, jeton refusé, indisponibilité, autre refus ; le corps n'est pas lu)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- user_whoami : essai et « qui suis-je »
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_attio_v0_user_whoami_request($p: object) -> object {
    RETURN { method: "GET", path: ["v2", "self"], headers: { accept: "application/json" }, auth: "default" };
} COMMENT "Attio GET /v2/self : construit la requête (aucune entrée)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_attio_v0_user_whoami_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_attio_v0_error($p); };
    LET $who = $p.response.body;
    IF $who.active = false { RETURN fn::error_result("CONNECT_REMOTE_AUTH_FAILED", $p.language ?? "fr", { status: 200 }); };
    LET $id = fn::validation_required_string($who.workspace_id, 1, 200);
    IF $who.active != true OR !$id.valid { RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 }); };
    LET $name = fn::validation_required_string($who.workspace_name, 1, 200);
    RETURN fn::result_ok({ output: { account_id: $id.value, account_label: IF $name.valid { $name.value } ELSE { $id.value } } });
} COMMENT "Attio GET /v2/self : lit la réponse (identifiant de l'espace de travail ; libellé : son nom, texte de 1 à 200 caractères, sinon l'identifiant ; jeton inactif rendu en jeton refusé)" PERMISSIONS FULL;
