-- ============================================================================
-- CONNECTEUR : hunter, fonctions propres (cas particuliers et aides)
-- MODULE     : lyxal_connect
-- ============================================================================
-- API v2 de Hunter (https://api.hunter.io/v2) : les services sont déclarés (services/*.json,
-- générés depuis specs/hunter/openapi.json). Ici, les deux opérations dont la réponse ne se
-- déclare pas :
--   * user_whoami : essai et « qui suis-je » (GET /account). Hunter rend l'identifiant de l'équipe,
--     le nom et l'adresse électronique de la personne ; l'adresse n'est pas rendue ;
--   * email_verify : une vérification en cours (202) ou impossible (222) est rendue dans un statut
--     2xx ; elle n'est jamais annoncée comme un résultat.
--
-- Documentation du fournisseur : https://hunter.io/api-documentation/v2
--
-- Fonctions pures seulement : ni écriture, ni lecture de table, ni http::*, ni secret
-- (liste blanche de ConnectorChecker, CONNECTORS.md).

-- ----------------------------------------------------------------------------
-- Aide : erreurs
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_hunter_v0_error($p: object) -> object {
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
} COMMENT "Hunter : erreur d'une réponse hors 200, lue dans le statut HTTP (débit en 429 avec l'attente de Retry-After quand elle est rendue, jeton refusé, indisponibilité, autre refus ; le corps n'est pas lu)" PERMISSIONS FULL;

---- ----------------------------------------------------------------------------
-- user_whoami : essai et « qui suis-je »
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_hunter_v0_user_whoami_request($p: object) -> object {
    RETURN { method: "GET", path: ["account"], auth: "default" };
} COMMENT "Hunter GET /account : construit la requête (aucune entrée)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_hunter_v0_user_whoami_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_hunter_v0_error($p); };
    LET $who = $p.response.body.data;
    IF !fn::validation_integer($who.team_id, 1, NONE).valid { RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 }); };
    LET $id = <string> $who.team_id;
    LET $names = array::filter([$who.first_name, $who.last_name], |$n| fn::validation_required_string($n, 1, 100).valid);
    RETURN fn::result_ok({ output: { account_id: $id, account_label: IF array::len($names) > 0 { array::join($names, " ") } ELSE { "Hunter " + $id } } });
} COMMENT "Hunter GET /account : lit la réponse (identifiant de l'équipe de la clé ; libellé : prénom et nom de la personne, sinon « Hunter » et l'identifiant ; aucun autre renseignement)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- email_verify : vérification d'une adresse
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_hunter_v0_email_verify_response($p: object) -> object {
    LET $language = $p.language ?? "fr";
    LET $status = $p.response.status;
    IF $status = 202 { RETURN fn::error_result("CONNECT_REMOTE_UNAVAILABLE", $language, { status: 202, pending: true }); };
    IF $status != 200 { RETURN fn::connect_op_hunter_v0_error($p); };
    LET $data = $p.response.body.data;
    IF !type::is_object($data) OR !fn::validation_required_string($data.status, 1, 50).valid { RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $language, { status: 200 }); };
    RETURN fn::result_ok({ output: $data });
} COMMENT "Hunter GET /email-verifier : lit la réponse (200 : résultat de la vérification ; 202, vérification en cours : CONNECT_REMOTE_UNAVAILABLE, lecture à reprendre ; 222, serveur de courrier en échec : CONNECT_REMOTE_REJECTED ; 200 sans statut : CONNECT_RESPONSE_INVALID)" PERMISSIONS FULL;
