-- ============================================================================
-- CONNECTEUR : grist, fonctions propres (cas particuliers et aides)
-- MODULE     : lyxal_connect
-- ============================================================================
-- API REST de Grist (https://<équipe>.getgrist.com/api) : le service est déclaré (services/*.json,
-- généré depuis la description du fournisseur). Ici, la seule opération dont la réponse ne se
-- déclare pas :
--   * user_whoami : essai et « qui suis-je » (GET /profile/user), portée user.profile:read.
--     L'adresse électronique et l'image de la personne ne sont pas rendues.
--
-- Documentation du fournisseur : https://support.getgrist.com/api/ (profile).
--
-- Fonctions pures seulement : ni écriture, ni lecture de table, ni http::*, ni secret
-- (liste blanche de ConnectorChecker, CONNECTORS.md).

-- ----------------------------------------------------------------------------
-- Aide : erreurs
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_grist_v0_error($p: object) -> object {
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
} COMMENT "Grist : erreur d'une réponse hors 200, lue dans le statut HTTP (débit en 429 avec l'attente de Retry-After quand elle est rendue, jeton refusé, indisponibilité, autre refus ; le corps n'est pas lu)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- user_whoami : essai et « qui suis-je »
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_grist_v0_user_whoami_request($p: object) -> object {
    RETURN { method: "GET", path: ["profile", "user"], auth: "default" };
} COMMENT "Grist GET /profile/user : construit la requête (aucune entrée)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_grist_v0_user_whoami_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_grist_v0_error($p); };
    LET $who = $p.response.body;
    -- Identifiant numérique de la personne, rendu en texte
    LET $number = fn::validation_integer($who.id, 1, NONE);
    IF !$number.valid { RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 }); };
    LET $id = { value: <string> $who.id };
    LET $name = fn::validation_required_string($who.name, 1, 200);
    RETURN fn::result_ok({ output: { account_id: $id.value, account_label: IF $name.valid { $name.value } ELSE { $id.value } } });
} COMMENT "Grist GET /profile/user : lit la réponse (identifiant numérique de la personne, rendu en texte ; libellé : son nom, texte de 1 à 200 caractères, sinon l'identifiant ; aucun autre renseignement)" PERMISSIONS FULL;
