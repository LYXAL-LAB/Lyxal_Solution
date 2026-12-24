-- ============================================================================
-- CONNECTEUR : airtable, fonctions propres (cas particuliers et aides)
-- MODULE     : lyxal_connect
-- ============================================================================
-- API de Airtable (https://api.airtable.com) : le service est déclaré (services/*.json, généré depuis
-- la description du fournisseur). Ici, la seule opération dont la réponse ne se déclare pas :
--   * user_whoami : essai et « qui suis-je » (GET /v0/meta/whoami) ;
--     la réponse porte aussi les portées du jeton, qui ne sont pas rendues ; l'adresse
--     électronique (libellé du compte) n'est donnée qu'avec la portée user.email:read.
--
-- Documentation du fournisseur : https://airtable.com/developers/web/api/get-user-id-scopes (Authentication, Rate limits, Errors).
--
-- Fonctions pures seulement : ni écriture, ni lecture de table, ni http::*, ni secret
-- (liste blanche de ConnectorChecker, CONNECTORS.md).

-- ----------------------------------------------------------------------------
-- Aide : erreurs
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_airtable_v0_error($p: object) -> object {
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
} COMMENT "Airtable : erreur d'une réponse hors 200, lue dans le statut HTTP (débit en 429 avec l'attente de Retry-After quand elle est rendue, jeton refusé, indisponibilité, autre refus ; le corps n'est pas lu)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- user_whoami : essai et « qui suis-je »
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_airtable_v0_user_whoami_request($p: object) -> object {
    RETURN { method: "GET", path: ["v0", "meta", "whoami"], auth: "default" };
} COMMENT "Airtable GET /v0/meta/whoami : construit la requête (aucune entrée)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_airtable_v0_user_whoami_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_airtable_v0_error($p); };
    LET $who = $p.response.body;
    LET $id = fn::validation_required_string($who.id, 1, 64);
    IF !$id.valid { RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 }); };
    LET $name = fn::validation_required_string($who.email, 1, 200);
    RETURN fn::result_ok({ output: { account_id: $id.value, account_label: IF $name.valid { $name.value } ELSE { $id.value } } });
} COMMENT "Airtable GET /v0/meta/whoami : lit la réponse (identifiant de la personne qui a donné l'accès, 1 à 64 caractères ; libellé : email (texte de 1 à 200 caractères), sinon l'identifiant ; aucun autre renseignement)" PERMISSIONS FULL;
