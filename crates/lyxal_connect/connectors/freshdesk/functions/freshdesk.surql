-- ============================================================================
-- CONNECTEUR : freshdesk, fonctions propres (cas particuliers et aides)
-- MODULE     : lyxal_connect
-- ============================================================================
-- API de Freshdesk (https://{domain}.freshdesk.com) : le service est déclaré (services/*.json, généré depuis
-- la description du fournisseur). Ici, la seule opération dont la réponse ne se déclare pas :
--   * user_whoami : essai et « qui suis-je » (GET /api/v2/agents/me) ;
--     la réponse porte aussi le téléphone, la signature et les rôles : seuls l'identifiant et
--     l'adresse électronique (libellé) sont rendus.
--
-- Documentation du fournisseur : https://developers.freshdesk.com/api/#me (Currently Authenticated Agent).
--
-- Fonctions pures seulement : ni écriture, ni lecture de table, ni http::*, ni secret
-- (liste blanche de ConnectorChecker, CONNECTORS.md).

-- ----------------------------------------------------------------------------
-- Aide : erreurs
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_freshdesk_v0_error($p: object) -> object {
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
} COMMENT "Freshdesk : erreur d'une réponse hors 200, lue dans le statut HTTP (débit en 429 avec l'attente de Retry-After quand elle est rendue, jeton refusé, indisponibilité, autre refus ; le corps n'est pas lu)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- user_whoami : essai et « qui suis-je »
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_freshdesk_v0_user_whoami_request($p: object) -> object {
    RETURN { method: "GET", path: ["api", "v2", "agents", "me"], auth: "default" };
} COMMENT "Freshdesk GET /api/v2/agents/me : construit la requête (aucune entrée)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_freshdesk_v0_user_whoami_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_freshdesk_v0_error($p); };
    LET $who = $p.response.body;
    IF !fn::validation_integer($who.id, 1, NONE).valid { RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 }); };
    LET $id = fn::validation_required_string(<string> $who.id, 1, 32);
    IF !$id.valid { RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 }); };
    LET $name = fn::validation_required_string($who.contact.email, 1, 200);
    LET $name1 = fn::validation_required_string($who.contact.name, 1, 200);
    RETURN fn::result_ok({ output: { account_id: $id.value, account_label: IF $name.valid { $name.value } ELSE IF $name1.valid { $name1.value } ELSE { $id.value } } });
} COMMENT "Freshdesk GET /api/v2/agents/me : lit la réponse (identifiant de l'agent à qui appartient la clé, 1 à 32 caractères ; libellé : contact.email puis contact.name (texte de 1 à 200 caractères), sinon l'identifiant ; aucun autre renseignement)" PERMISSIONS FULL;
