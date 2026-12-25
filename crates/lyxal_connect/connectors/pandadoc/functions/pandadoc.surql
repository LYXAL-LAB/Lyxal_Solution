-- ============================================================================
-- CONNECTEUR : pandadoc, fonctions propres (cas particuliers et aides)
-- MODULE     : lyxal_connect
-- ============================================================================
-- API de PandaDoc (api.pandadoc.com ou api.pandadoc.eu selon la région) : les services sont déclarés
-- (services/*.json, générés depuis la description). Ici, la seule opération dont la réponse ne se déclare pas :
--   * user_whoami : essai et « qui suis-je » (GET /public/v1/members/current) : la personne à qui
--     appartient la clé ou qui a accordé l'accès. Son adresse électronique n'est pas rendue, ni son
--     espace de travail (l'espace actif de la personne, qui peut différer de celui de la clé).
--
-- Documentation du fournisseur : https://developers.pandadoc.com/reference/current-user-info
--
-- Fonctions pures seulement : ni écriture, ni lecture de table, ni http::*, ni secret
-- (liste blanche de ConnectorChecker, CONNECTORS.md).

-- ----------------------------------------------------------------------------
-- Aide : erreurs
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_pandadoc_v0_error($p: object) -> object {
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
} COMMENT "PandaDoc : erreur d'une réponse hors 200, lue dans le statut HTTP (débit en 429 avec l'attente de Retry-After quand elle est rendue, jeton refusé, indisponibilité, autre refus ; le corps n'est pas lu)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- user_whoami : essai et « qui suis-je »
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_pandadoc_v0_user_whoami_request($p: object) -> object {
    RETURN { method: "GET", path: ["public", "v1", "members", "current"], headers: { accept: "application/json" }, auth: "default" };
} COMMENT "PandaDoc GET /public/v1/members/current : construit la requête (aucune entrée)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_pandadoc_v0_user_whoami_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_pandadoc_v0_error($p); };
    LET $who = $p.response.body;
    LET $id = fn::validation_required_string($who.user_id, 1, 200);
    IF !$id.valid { RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 }); };
    LET $names = [$who.first_name, $who.last_name].filter(|$n| fn::validation_required_string($n, 1, 100).valid);
    RETURN fn::result_ok({ output: { account_id: $id.value, account_label: IF array::len($names) > 0 { array::join($names, " ") } ELSE { $id.value } } });
} COMMENT "PandaDoc GET /public/v1/members/current : lit la réponse (identifiant du compte ; libellé : son nom, sinon l'identifiant ; aucun autre renseignement)" PERMISSIONS FULL;
