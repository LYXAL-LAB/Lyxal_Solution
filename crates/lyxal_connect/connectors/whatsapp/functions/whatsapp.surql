-- ============================================================================
-- CONNECTEUR : whatsapp, fonctions propres (cas particuliers et aides)
-- MODULE     : lyxal_connect
-- ============================================================================
-- WhatsApp Business (API Cloud de Meta, graph.facebook.com/v23.0) : le service est déclaré
-- (services/*.json, généré depuis la description OpenAPI de Meta, style d'erreur meta). Ici, la
-- seule opération dont la réponse ne se déclare pas (erreurs lues comme au style meta) :
--   * me_whoami : essai et « qui suis-je » (compte extérieur = utilisateur du jeton, en général
--     un utilisateur système du portefeuille d'entreprise).
--
-- Documentation du fournisseur : https://developers.facebook.com/docs/graph-api/overview
-- (nœud /me), https://developers.facebook.com/docs/whatsapp/cloud-api/support/error-codes.
--
-- Fonctions pures seulement : ni écriture, ni lecture de table, ni http::*, ni secret
-- (liste blanche de ConnectorChecker, CONNECTORS.md).

-- ----------------------------------------------------------------------------
-- Aide : erreurs (mêmes règles que le style déclaré meta)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_whatsapp_v0_error($p: object) -> object {
    LET $language = $p.language ?? "fr";
    LET $status = $p.response.status;
    LET $code = $p.response.body.error.code;
    LET $details = IF type::is_number($code) { { status: $status, provider_code: <string> $code } } ELSE { { status: $status } };
    IF $status = 429 OR $code IN [4, 17, 32, 613, 80007, 130429, 131048, 131056] {
        LET $wait = $p.response.headers["retry-after"];
        RETURN fn::error_result("CONNECT_REMOTE_RATE_LIMITED", $language, IF fn::validation_required_string($wait, 1, 12).valid { object::extend($details, { retry_after: $wait }) } ELSE { $details });
    };
    IF $status >= 500 { RETURN fn::error_result("CONNECT_REMOTE_UNAVAILABLE", $language, $details); };
    IF $status = 401 OR $code = 190 { RETURN fn::error_result("CONNECT_REMOTE_AUTH_FAILED", $language, $details); };
    IF $code = 10 OR (type::is_number($code) AND $code >= 200 AND $code <= 299) { RETURN fn::error_result("CONNECT_SCOPE_MISSING", $language, $details); };
    RETURN fn::error_result("CONNECT_REMOTE_REJECTED", $language, $details);
} COMMENT "WhatsApp (Graph API) : erreur d'une réponse hors 2xx, { error: { code } } (débit : 429 ou codes 4, 17, 32, 613, 80007, 130429, 131048, 131056 ; indisponibilité ; jeton refusé : 401 ou code 190 ; permission manquante : codes 10 et 200 à 299 ; autre refus)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- me_whoami : essai et « qui suis-je »
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_whatsapp_v0_me_whoami_request($p: object) -> object {
    RETURN { method: "GET", path: ["v23.0", "me"], query: { fields: "id,name" }, auth: "default" };
} COMMENT "WhatsApp (Graph API) GET /me : construit la requête (identifiant et nom de l'utilisateur du jeton, aucune entrée)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_whatsapp_v0_me_whoami_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_whatsapp_v0_error($p); };
    LET $body = $p.response.body;
    IF !fn::validation_regex($body.id, "^[0-9]{1,32}$").valid {
        RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 });
    };
    LET $name = fn::validation_required_string($body.name, 1, NONE);
    LET $label = IF $name.valid { string::slice($name.value, 0, 200) } ELSE { $body.id };
    RETURN fn::result_ok({ output: { account_id: $body.id, account_label: $label } });
} COMMENT "WhatsApp (Graph API) GET /me : lit la réponse (identifiant et nom de l'utilisateur du jeton ; erreur lue au style meta)" PERMISSIONS FULL;
