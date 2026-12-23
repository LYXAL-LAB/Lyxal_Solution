-- ============================================================================
-- CONNECTEUR : chorus_pro, fonctions propres (cas particuliers et aides)
-- MODULE     : lyxal_connect
-- ============================================================================
-- API « Factures » de Chorus Pro (AIFE, portail PISTE) : le service est déclaré
-- (services/*.json, générés depuis la description Swagger par scripts/connect/generate.py).
-- Ici, ce qui ne se déclare pas :
--   * réponses : le service répond 200 même quand il refuse la demande ; le corps porte alors un
--     codeRetour différent de 0 (et un libelle). Aucun style d'erreur déclaré ne lit un refus
--     dans une réponse 200 de cette forme : la fonction de réponse de chaque opération le rend
--     en CONNECT_REMOTE_REJECTED, avec le code du service.
--
-- Documentation du fournisseur : description « AIFE - Chorus Pro - Factures » (version 1.0.0).
--
-- Fonctions pures seulement : ni écriture, ni lecture de table, ni http::*, ni secret
-- (liste blanche de ConnectorChecker, CONNECTORS.md).

-- ----------------------------------------------------------------------------
-- Aide : lecture d'une réponse
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_chorus_pro_v0_read($p: object) -> object {
    LET $language = $p.language ?? "fr";
    LET $status = $p.response.status;
    IF $status = 429 {
        LET $wait = $p.response.headers["retry-after"];
        RETURN fn::error_result("CONNECT_REMOTE_RATE_LIMITED", $language, IF type::is_string($wait) AND string::len($wait) <= 12 { { status: $status, retry_after: $wait } } ELSE { { status: $status } });
    };
    IF $status >= 500 { RETURN fn::error_result("CONNECT_REMOTE_UNAVAILABLE", $language, { status: $status }); };
    IF $status = 401 { RETURN fn::error_result("CONNECT_REMOTE_AUTH_FAILED", $language, { status: $status }); };
    IF $status < 200 OR $status >= 300 { RETURN fn::error_result("CONNECT_REMOTE_REJECTED", $language, { status: $status }); };
    LET $body = $p.response.body;
    IF !type::is_object($body) { RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $language, { status: $status }); };
    -- Refus du service dans une réponse 200 : codeRetour différent de 0
    LET $code = $body.codeRetour;
    IF type::is_number($code) AND $code != 0 {
        RETURN fn::error_result("CONNECT_REMOTE_REJECTED", $language, { status: $status, provider_code: <string> $code });
    };
    RETURN fn::result_ok({ output: $body });
} COMMENT "Chorus Pro : lit une réponse (débit dépassé en 429 avec Retry-After, indisponibilité, jeton refusé en 401, autre refus hors 2xx ; réponse 2xx dont le codeRetour n'est pas 0 : refus du service avec ce code ; sinon corps rendu entier ; corps qui n'est pas un objet refusé)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- Une fonction de réponse par opération
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_chorus_pro_v0_invoice_supplier_search_response($p: object) -> object {
    RETURN fn::connect_op_chorus_pro_v0_read($p);
} COMMENT "Chorus Pro POST /cpro/factures/v1/rechercher/fournisseur : lit la réponse (refus rendu par codeRetour, corps entier sinon)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_chorus_pro_v0_invoice_supplier_pending_search_response($p: object) -> object {
    RETURN fn::connect_op_chorus_pro_v0_read($p);
} COMMENT "Chorus Pro POST /cpro/factures/v1/rechercher/atraiter/fournisseur : lit la réponse (refus rendu par codeRetour, corps entier sinon)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_chorus_pro_v0_invoice_supplier_get_response($p: object) -> object {
    RETURN fn::connect_op_chorus_pro_v0_read($p);
} COMMENT "Chorus Pro POST /cpro/factures/v1/consulter/fournisseur : lit la réponse (refus rendu par codeRetour, corps entier sinon)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_chorus_pro_v0_invoice_recipient_search_response($p: object) -> object {
    RETURN fn::connect_op_chorus_pro_v0_read($p);
} COMMENT "Chorus Pro POST /cpro/factures/v1/rechercher/recipiendaire : lit la réponse (refus rendu par codeRetour, corps entier sinon)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_chorus_pro_v0_invoice_recipient_pending_search_response($p: object) -> object {
    RETURN fn::connect_op_chorus_pro_v0_read($p);
} COMMENT "Chorus Pro POST /cpro/factures/v1/rechercher/atraiter/recipiendaire : lit la réponse (refus rendu par codeRetour, corps entier sinon)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_chorus_pro_v0_invoice_recipient_get_response($p: object) -> object {
    RETURN fn::connect_op_chorus_pro_v0_read($p);
} COMMENT "Chorus Pro POST /cpro/factures/v1/consulter/recipiendaire : lit la réponse (refus rendu par codeRetour, corps entier sinon)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_chorus_pro_v0_invoice_validator_search_response($p: object) -> object {
    RETURN fn::connect_op_chorus_pro_v0_read($p);
} COMMENT "Chorus Pro POST /cpro/factures/v1/rechercher/valideur : lit la réponse (refus rendu par codeRetour, corps entier sinon)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_chorus_pro_v0_invoice_validator_pending_search_response($p: object) -> object {
    RETURN fn::connect_op_chorus_pro_v0_read($p);
} COMMENT "Chorus Pro POST /cpro/factures/v1/rechercher/aTraiter/valideur : lit la réponse (refus rendu par codeRetour, corps entier sinon)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_chorus_pro_v0_invoice_validator_get_response($p: object) -> object {
    RETURN fn::connect_op_chorus_pro_v0_read($p);
} COMMENT "Chorus Pro POST /cpro/factures/v1/consulter/valideur : lit la réponse (refus rendu par codeRetour, corps entier sinon)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_chorus_pro_v0_invoice_validator_status_list_response($p: object) -> object {
    RETURN fn::connect_op_chorus_pro_v0_read($p);
} COMMENT "Chorus Pro POST /cpro/factures/v1/recuperer/statutsFactureVisibles/valideur : lit la réponse (refus rendu par codeRetour, corps entier sinon)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_chorus_pro_v0_invoice_history_get_response($p: object) -> object {
    RETURN fn::connect_op_chorus_pro_v0_read($p);
} COMMENT "Chorus Pro POST /cpro/factures/v1/consulter/historique : lit la réponse (refus rendu par codeRetour, corps entier sinon)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_chorus_pro_v0_payment_request_search_response($p: object) -> object {
    RETURN fn::connect_op_chorus_pro_v0_read($p);
} COMMENT "Chorus Pro POST /cpro/factures/v1/rechercher/demandePaiement : lit la réponse (refus rendu par codeRetour, corps entier sinon)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_chorus_pro_v0_invoice_download_response($p: object) -> object {
    RETURN fn::connect_op_chorus_pro_v0_read($p);
} COMMENT "Chorus Pro POST /cpro/factures/v1/telecharger/groupe : lit la réponse (refus rendu par codeRetour, corps entier sinon)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_chorus_pro_v0_invoice_submit_response($p: object) -> object {
    RETURN fn::connect_op_chorus_pro_v0_read($p);
} COMMENT "Chorus Pro POST /cpro/factures/v1/soumettre : lit la réponse (refus rendu par codeRetour, corps entier sinon)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_chorus_pro_v0_invoice_flow_deposit_response($p: object) -> object {
    RETURN fn::connect_op_chorus_pro_v0_read($p);
} COMMENT "Chorus Pro POST /cpro/factures/v1/deposer/flux : lit la réponse (refus rendu par codeRetour, corps entier sinon)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_chorus_pro_v0_invoice_pdf_deposit_response($p: object) -> object {
    RETURN fn::connect_op_chorus_pro_v0_read($p);
} COMMENT "Chorus Pro POST /cpro/factures/v1/deposer/pdf : lit la réponse (refus rendu par codeRetour, corps entier sinon)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_chorus_pro_v0_invoice_complete_response($p: object) -> object {
    RETURN fn::connect_op_chorus_pro_v0_read($p);
} COMMENT "Chorus Pro POST /cpro/factures/v1/completer : lit la réponse (refus rendu par codeRetour, corps entier sinon)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_chorus_pro_v0_invoice_recycle_response($p: object) -> object {
    RETURN fn::connect_op_chorus_pro_v0_read($p);
} COMMENT "Chorus Pro POST /cpro/factures/v1/recycler : lit la réponse (refus rendu par codeRetour, corps entier sinon)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_chorus_pro_v0_invoice_validator_correct_response($p: object) -> object {
    RETURN fn::connect_op_chorus_pro_v0_read($p);
} COMMENT "Chorus Pro POST /cpro/factures/v1/corriger/valideur/facture : lit la réponse (refus rendu par codeRetour, corps entier sinon)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_chorus_pro_v0_invoice_received_process_response($p: object) -> object {
    RETURN fn::connect_op_chorus_pro_v0_read($p);
} COMMENT "Chorus Pro POST /cpro/factures/v1/traiter/recue : lit la réponse (refus rendu par codeRetour, corps entier sinon)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_chorus_pro_v0_invoice_validation_process_response($p: object) -> object {
    RETURN fn::connect_op_chorus_pro_v0_read($p);
} COMMENT "Chorus Pro POST /cpro/factures/v1/traiter/factureAValider : lit la réponse (refus rendu par codeRetour, corps entier sinon)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_chorus_pro_v0_payment_request_rejection_process_response($p: object) -> object {
    RETURN fn::connect_op_chorus_pro_v0_read($p);
} COMMENT "Chorus Pro POST /cpro/factures/v1/traiterRejet : lit la réponse (refus rendu par codeRetour, corps entier sinon)" PERMISSIONS FULL;
