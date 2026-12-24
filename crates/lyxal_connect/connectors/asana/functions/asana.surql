-- ============================================================================
-- CONNECTEUR : asana, fonctions propres (cas particuliers et aides)
-- MODULE     : lyxal_connect
-- ============================================================================
-- API REST d'Asana (https://app.asana.com/api/1.0) : le service est déclaré
-- (services/*.json, généré depuis la description OpenAPI d'Asana). Ici, la seule opération
-- dont la réponse ne se déclare pas :
--   * user_whoami : essai et « qui suis-je » (GET /users/me) ;
--     la réponse générée porte l'adresse électronique et les photos de la personne :
--     seuls son identifiant (gid) et son nom sont demandés (opt_fields) et rendus.
--
-- Documentation du fournisseur : https://developers.asana.com/docs (Authentication, Errors, Rate limits).
--
-- Fonctions pures seulement : ni écriture, ni lecture de table, ni http::*, ni secret
-- (liste blanche de ConnectorChecker, CONNECTORS.md).

-- ----------------------------------------------------------------------------
-- Aide : erreurs
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_asana_v0_error($p: object) -> object {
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
} COMMENT "asana : erreur d'une réponse hors 200, lue dans le statut HTTP (débit en 429 avec l'attente de Retry-After quand elle est rendue, jeton refusé, indisponibilité, autre refus ; le corps n'est pas lu)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- user_whoami : essai et « qui suis-je »
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_asana_v0_user_whoami_request($p: object) -> object {
    RETURN { method: "GET", path: ["users", "me"], query: { opt_fields: "name" }, auth: "default" };
} COMMENT "asana GET /users/me : construit la requête (aucune entrée)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_asana_v0_user_whoami_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_asana_v0_error($p); };
    LET $who = $p.response.body.data;
    LET $id = fn::validation_required_string($who.gid, 1, 128);
    IF !$id.valid { RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 }); };
    LET $name = fn::validation_required_string($who.name, 1, 200);
    RETURN fn::result_ok({ output: { account_id: $id.value, account_label: IF $name.valid { $name.value } ELSE { $id.value } } });
} COMMENT "asana GET /users/me : lit la réponse (identifiant de la personne connectée, 1 à 128 caractères ; libellé : son nom s'il est un texte de 1 à 200 caractères, sinon l'identifiant ; aucun autre renseignement)" PERMISSIONS FULL;
