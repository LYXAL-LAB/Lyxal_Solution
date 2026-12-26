-- ============================================================================
-- CONNECTEUR : spendesk, fonctions propres (cas particuliers et aides)
-- MODULE     : lyxal_connect
-- ============================================================================
-- API publique de Spendesk : le service est déclaré (services/*.json, généré depuis la
-- description OpenAPI, erreurs lues dans le statut HTTP). Ici, la seule réponse qui ne se
-- déclare pas :
--   * company_whoami : essai et « qui suis-je ». La réponse du point de jeton ne porte aucun
--     identifiant de compte : le compte extérieur est le portefeuille (l'entreprise choisie à
--     l'autorisation, ou celle de la clé), lu par GET /v1/wallet-summary. Un jeton de niveau
--     organisation exige l'en-tête X-Company-Id et est refusé par cette lecture.
--
-- Documentation du fournisseur : https://developer.spendesk.com/ (« How to Authenticate »,
-- « Get Wallet Summary », « Organisation-level access »).
--
-- Fonctions pures seulement : ni écriture, ni lecture de table, ni http::*, ni secret
-- (liste blanche de ConnectorChecker, CONNECTORS.md).

-- ----------------------------------------------------------------------------
-- Aide : erreurs
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_spendesk_v0_error($p: object) -> object {
    LET $language = $p.language ?? "fr";
    LET $status = $p.response.status;
    LET $code = $p.response.body.errors[0].code;
    LET $details = IF fn::validation_required_string($code, 1, 64).valid { { status: $status, provider_code: $code } } ELSE { { status: $status } };
    IF $status = 429 {
        LET $wait = $p.response.headers["retry-after"];
        RETURN fn::error_result("CONNECT_REMOTE_RATE_LIMITED", $language, IF fn::validation_required_string($wait, 1, 12).valid { object::extend($details, { retry_after: $wait }) } ELSE { $details });
    };
    IF $status = 401 { RETURN fn::error_result("CONNECT_REMOTE_AUTH_FAILED", $language, $details); };
    IF $status >= 500 { RETURN fn::error_result("CONNECT_REMOTE_UNAVAILABLE", $language, $details); };
    RETURN fn::error_result("CONNECT_REMOTE_REJECTED", $language, $details);
} COMMENT "Spendesk : erreur d'une réponse hors 200 (code errors[0].code quand il est rendu, jamais le message ; débit en 429 avec l'attente de Retry-After, jeton refusé, indisponibilité, autre refus)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- company_whoami : essai et « qui suis-je »
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_spendesk_v0_company_whoami_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_spendesk_v0_error($p); };
    LET $who = $p.response.body;
    LET $id = fn::validation_required_string($who.id, 1, 128);
    IF !$id.valid { RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 }); };
    LET $account = $id.value;
    LET $name = fn::validation_required_string($who.name, 1, 200);
    LET $label = IF $name.valid { $name.value } ELSE { $account };
    RETURN fn::result_ok({ output: { account_id: $account, account_label: $label } });
} COMMENT "Spendesk GET /v1/wallet-summary : lit la réponse (identifiant du portefeuille, texte de 1 à 128 caractères ; libellé : son nom, sinon l'identifiant ; aucun montant, aucun autre renseignement)" PERMISSIONS FULL;
