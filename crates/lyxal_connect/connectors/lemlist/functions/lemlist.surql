-- ============================================================================
-- CONNECTEUR : lemlist, fonctions propres (cas particuliers et aides)
-- MODULE     : lyxal_connect
-- ============================================================================
-- API de lemlist (https://api.lemlist.com/api) : le service est déclaré (services/*.json,
-- généré depuis la description OpenAPI de lemlist, erreurs lues dans le statut HTTP). Ici, la
-- seule opération dont la réponse ne se déclare pas :
--   * team_whoami : essai et « qui suis-je ». GET /team rend aussi les webhooks de l'équipe avec
--     leurs adresses de rappel (hooks[].targetUrl), les utilisateurs et les invitations : seuls
--     l'identifiant et le nom de l'équipe sont rendus (un secret ne passe jamais par une
--     opération ; l'opération générée est exclue).
--
-- Documentation du fournisseur : https://developer.lemlist.com/ (Authentication, Rate limits).
--
-- Fonctions pures seulement : ni écriture, ni lecture de table, ni http::*, ni secret
-- (liste blanche de ConnectorChecker, CONNECTORS.md).

-- ----------------------------------------------------------------------------
-- Aide : erreurs
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_lemlist_v0_error($p: object) -> object {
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
} COMMENT "lemlist : erreur d'une réponse hors 200, lue dans le statut HTTP comme le style http_status (débit en 429 avec l'attente de Retry-After quand elle est rendue, clé refusée, indisponibilité, autre refus ; le corps n'est pas lu)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- team_whoami : essai et « qui suis-je »
-- ----------------------------------------------------------------------------
-- Compte extérieur : identifiant de l'équipe de la clé (_id, « tea_… »), libellé : son nom,
-- sinon l'identifiant ; webhooks, utilisateurs et invitations ne sont pas rendus.

DEFINE FUNCTION OVERWRITE fn::connect_op_lemlist_v0_team_whoami_request($p: object) -> object {
    RETURN { method: "GET", path: ["team"], auth: "default" };
} COMMENT "lemlist GET /team : construit la requête (aucune entrée)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_lemlist_v0_team_whoami_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_lemlist_v0_error($p); };
    LET $team = $p.response.body;
    IF !type::is_object($team) OR !type::is_string($team._id) OR string::len($team._id) = 0 OR string::len($team._id) > 128 {
        RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 });
    };
    LET $label = IF type::is_string($team.name) AND string::len($team.name) > 0 AND string::len($team.name) <= 200 { $team.name } ELSE { $team._id };
    RETURN fn::result_ok({ output: { account_id: $team._id, account_label: $label } });
} COMMENT "lemlist GET /team : lit la réponse (identifiant de l'équipe de la clé, texte de 1 à 128 caractères ; libellé : son nom s'il est un texte de 1 à 200 caractères, sinon l'identifiant ; aucun autre renseignement, ni webhook ni utilisateur)" PERMISSIONS FULL;
