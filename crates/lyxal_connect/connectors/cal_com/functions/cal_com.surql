-- ============================================================================
-- CONNECTEUR : cal_com, fonctions propres (cas particuliers et aides)
-- MODULE     : lyxal_connect
-- ============================================================================
-- API de Cal.com (https://api.cal.com) : les services sont déclarés (services/*.json, générés depuis la
-- description). Ici, la seule opération dont la réponse ne se déclare pas :
--   * user_whoami : essai et « qui suis-je » (GET /v2/me) : la personne à qui appartient la clé ou
--     qui a accordé l'accès. Son adresse électronique n'est pas rendue.
--
-- Documentation du fournisseur : https://cal.com/docs/api-reference/v2/me/get-my-profile
--
-- Fonctions pures seulement : ni écriture, ni lecture de table, ni http::*, ni secret
-- (liste blanche de ConnectorChecker, CONNECTORS.md).

-- ----------------------------------------------------------------------------
-- Aide : erreurs
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_cal_com_v0_error($p: object) -> object {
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
} COMMENT "Cal.com : erreur d'une réponse hors 200, lue dans le statut HTTP (débit en 429 avec l'attente de Retry-After quand elle est rendue, jeton refusé, indisponibilité, autre refus ; le corps n'est pas lu)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- user_whoami : essai et « qui suis-je »
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_cal_com_v0_user_whoami_request($p: object) -> object {
    RETURN { method: "GET", path: ["v2", "me"], headers: { accept: "application/json" }, auth: "default" };
} COMMENT "Cal.com GET /v2/me : construit la requête (aucune entrée)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_cal_com_v0_user_whoami_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_cal_com_v0_error($p); };
    LET $body = $p.response.body;
    -- Refus rendu dans un 2xx : jamais un essai réussi
    IF $body.status = "error" { RETURN fn::error_result("CONNECT_REMOTE_REJECTED", $p.language ?? "fr", { status: 200 }); };
    LET $who = $body.data;
    LET $id = fn::validation_integer($who.id, 1, NONE);
    IF !$id.valid { RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 }); };
    LET $names = [$who.name, $who.username].filter(|$n| fn::validation_required_string($n, 1, 200).valid);
    RETURN fn::result_ok({ output: { account_id: <string> $who.id, account_label: IF array::len($names) > 0 { $names[0] } ELSE { <string> $who.id } } });
} COMMENT "Cal.com GET /v2/me : lit la réponse (identifiant du compte ; libellé : son nom, sinon l'identifiant ; aucun autre renseignement)" PERMISSIONS FULL;
