-- ============================================================================
-- CONNECTEUR : mailjet, fonctions propres (cas particuliers et aides)
-- MODULE     : lyxal_connect
-- ============================================================================
-- API de courriel de Mailjet (https://api.mailjet.com) : le service est déclaré (services/*.json,
-- généré depuis la description OpenAPI de Mailjet, erreurs lues dans le statut HTTP). Ici, la
-- seule opération dont la réponse ne se déclare pas :
--   * email_send (Send API v3.1, POST /v3.1/send) : requête déclarée, réponse propre. Mailjet
--     traite chaque message d'un lot à part : la réponse rend un statut par message
--     (Messages[*].Status, « success » ou « error ») et peut mêler messages acceptés et refusés,
--     que le statut HTTP soit 2xx ou 400. Le style http_status rendrait un succès pour un lot
--     dont des messages sont refusés.
--
-- Documentation du fournisseur : https://dev.mailjet.com/docs/email-api/send-api-v31/send-api-errors
-- (« we will process each message separately […] the response can contain both success and error
-- notifications »), description OpenAPI de POST /v3.1/send (réponse 400 : « A batch can include
-- successful and failed messages »).
--
-- Fonctions pures seulement : ni écriture, ni lecture de table, ni http::*, ni secret
-- (liste blanche de ConnectorChecker, CONNECTORS.md).

-- ----------------------------------------------------------------------------
-- Aide : erreurs
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_mailjet_v0_error($p: object) -> object {
    LET $language = $p.language ?? "fr";
    LET $status = $p.response.status;
    LET $details = { status: $status };
    IF $status = 429 {
        LET $wait = $p.response.headers["retry-after"];
        RETURN fn::error_result("CONNECT_REMOTE_RATE_LIMITED", $language, IF type::is_string($wait) AND string::len($wait) <= 12 { object::extend($details, { retry_after: $wait }) } ELSE { $details });
    };
    IF $status = 401 { RETURN fn::error_result("CONNECT_REMOTE_AUTH_FAILED", $language, $details); };
    IF $status >= 500 { RETURN fn::error_result("CONNECT_REMOTE_UNAVAILABLE", $language, $details); };
    RETURN fn::error_result("CONNECT_REMOTE_REJECTED", $language, $details);
} COMMENT "Mailjet : erreur d'une réponse hors 2xx, lue dans le statut HTTP comme le style http_status (débit en 429 avec l'attente de Retry-After quand elle est rendue, clés refusées, indisponibilité, autre refus ; le corps n'est pas lu)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- email_send : envoi par la Send API v3.1 (réponse propre)
-- ----------------------------------------------------------------------------
-- Tous les messages en « success » dans un 2xx : succès, corps rendu entier. Au moins un message
-- d'un autre statut, dans un 2xx ou un 400 : CONNECT_REMOTE_REJECTED (jamais repris : un message
-- déjà accepté ne doit pas être renvoyé), avec le nombre de messages acceptés et refusés et le
-- premier code d'erreur de Mailjet (ErrorCode, « send-0010 ») ; jamais d'adresse, de nom ni de
-- libellé d'erreur. L'appelant relit le détail par message en renvoyant les seuls refusés après
-- correction, ou par l'API des messages.

DEFINE FUNCTION OVERWRITE fn::connect_op_mailjet_v0_email_send_response($p: object) -> object {
    LET $language = $p.language ?? "fr";
    LET $status = $p.response.status;
    LET $success = $status >= 200 AND $status < 300;
    LET $messages = $p.response.body.Messages;
    LET $listed = type::is_array($messages) AND array::all($messages, |$m| type::is_object($m) AND type::is_string($m.Status));
    IF !$success AND !($status = 400 AND $listed AND array::len($messages) > 0) { RETURN fn::connect_op_mailjet_v0_error($p); };
    IF !$listed { RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $language, { status: $status }); };
    LET $failed = array::filter($messages, |$m| $m.Status != "success");
    IF $success AND array::len($failed) = 0 { RETURN fn::result_ok({ output: $p.response.body }); };
    LET $code = $failed[0].Errors[0].ErrorCode;
    LET $counts = { status: $status, accepted: array::len($messages) - array::len($failed), refused: array::len($failed) };
    RETURN fn::error_result("CONNECT_REMOTE_REJECTED", $language, IF type::is_string($code) AND string::matches($code, "^[A-Za-z0-9_-]{1,32}$") { object::extend($counts, { provider_code: $code }) } ELSE { $counts });
} COMMENT "Mailjet POST /v3.1/send : lit la réponse (un statut par message : tous « success » dans un 2xx, corps rendu entier ; au moins un autre statut, dans un 2xx ou un 400 : CONNECT_REMOTE_REJECTED avec { status, accepted, refused, provider_code : premier ErrorCode s'il est un code court }, sans adresse, nom ni libellé d'erreur ; liste Messages absente ou mal formée dans un 2xx : CONNECT_RESPONSE_INVALID ; autre statut : erreurs du statut HTTP)" PERMISSIONS FULL;
