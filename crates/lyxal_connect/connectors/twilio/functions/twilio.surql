-- ============================================================================
-- CONNECTEUR : twilio, fonctions propres (cas particuliers et aides)
-- MODULE     : lyxal_connect
-- ============================================================================
-- API de Twilio (https://api.twilio.com/2010-04-01/Accounts/{account_sid}) : le service est déclaré (services/*.json, généré depuis
-- la description du fournisseur). Ici, la seule opération dont la réponse ne se déclare pas :
--   * account_whoami : essai et « qui suis-je » (GET /Balance.json) ;
--     lu par le solde : la fiche du compte (GET /Accounts/{Sid}.json) rendrait son jeton
--     d'authentification. Seul l'identifiant du compte est rendu, jamais le solde.
--
-- Documentation du fournisseur : https://www.twilio.com/docs/usage/api (Authentication, Responses, Pagination).
--
-- Fonctions pures seulement : ni écriture, ni lecture de table, ni http::*, ni secret
-- (liste blanche de ConnectorChecker, CONNECTORS.md).

-- ----------------------------------------------------------------------------
-- Aide : erreurs
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_twilio_v0_error($p: object) -> object {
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
} COMMENT "Twilio : erreur d'une réponse hors 200, lue dans le statut HTTP (débit en 429 avec l'attente de Retry-After quand elle est rendue, jeton refusé, indisponibilité, autre refus ; le corps n'est pas lu)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- account_whoami : essai et « qui suis-je »
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_twilio_v0_account_whoami_request($p: object) -> object {
    RETURN { method: "GET", path: ["Balance.json"], auth: "default" };
} COMMENT "Twilio GET /Balance.json : construit la requête (aucune entrée)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_twilio_v0_account_whoami_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_twilio_v0_error($p); };
    LET $who = $p.response.body;
    LET $id = fn::validation_required_string($who.account_sid, 1, 34);
    IF !$id.valid { RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 }); };
    LET $name = fn::validation_required_string($who.account_sid, 1, 200);
    RETURN fn::result_ok({ output: { account_id: $id.value, account_label: IF $name.valid { $name.value } ELSE { $id.value } } });
} COMMENT "Twilio GET /Balance.json : lit la réponse (identifiant du compte connecté, 1 à 34 caractères ; libellé : account_sid (texte de 1 à 200 caractères), sinon l'identifiant ; aucun autre renseignement)" PERMISSIONS FULL;
