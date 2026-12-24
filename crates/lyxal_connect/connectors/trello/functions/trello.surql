-- ============================================================================
-- CONNECTEUR : trello, fonctions propres (cas particuliers et aides)
-- MODULE     : lyxal_connect
-- ============================================================================
-- API REST de Trello (https://api.trello.com/1) : le service est déclaré
-- (services/*.json, généré depuis la description OpenAPI d'Atlassian). Ici, la seule opération
-- dont la réponse ne se déclare pas :
--   * member_whoami : essai et « qui suis-je » (GET /members/me) ;
--     seuls l'identifiant et le nom complet sont demandés (fields) et rendus.
--
-- Documentation du fournisseur : https://developer.atlassian.com/cloud/trello/ (Authorization, Rate limits).
--
-- Fonctions pures seulement : ni écriture, ni lecture de table, ni http::*, ni secret
-- (liste blanche de ConnectorChecker, CONNECTORS.md).

-- ----------------------------------------------------------------------------
-- Aide : erreurs
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_trello_v0_error($p: object) -> object {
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
} COMMENT "trello : erreur d'une réponse hors 200, lue dans le statut HTTP (débit en 429 avec l'attente de Retry-After quand elle est rendue, jeton refusé, indisponibilité, autre refus ; le corps n'est pas lu)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- member_whoami : essai et « qui suis-je »
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_trello_v0_member_whoami_request($p: object) -> object {
    RETURN { method: "GET", path: ["members", "me"], query: { fields: "fullName,username" }, auth: "default" };
} COMMENT "trello GET /members/me : construit la requête (aucune entrée)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_trello_v0_member_whoami_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_trello_v0_error($p); };
    LET $who = $p.response.body;
    LET $id = fn::validation_required_string($who.id, 1, 128);
    IF !$id.valid { RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 }); };
    LET $name = fn::validation_required_string($who.fullName, 1, 200);
    RETURN fn::result_ok({ output: { account_id: $id.value, account_label: IF $name.valid { $name.value } ELSE { $id.value } } });
} COMMENT "trello GET /members/me : lit la réponse (identifiant de la personne connectée, 1 à 128 caractères ; libellé : son nom s'il est un texte de 1 à 200 caractères, sinon l'identifiant ; aucun autre renseignement)" PERMISSIONS FULL;
