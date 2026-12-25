-- ============================================================================
-- CONNECTEUR : posthog, fonctions propres (cas particuliers et aides)
-- MODULE     : lyxal_connect
-- ============================================================================
-- API privée de PostHog Cloud (https://us.posthog.com, https://eu.posthog.com) : le service est
-- déclaré (services/*.json, généré depuis la description du fournisseur). Ici, la seule opération
-- dont la réponse ne doit pas être rendue entière :
--   * user_whoami : essai et « qui suis-je » (GET /api/users/@me/), portée user:read de la clé
--     personnelle. La réponse porte les jetons des projets et des réglages de la personne : seuls
--     l'identifiant et le prénom sont lus, rien d'autre n'est rendu.
--
-- Documentation du fournisseur : https://posthog.com/docs/api/users.
--
-- Fonctions pures seulement : ni écriture, ni lecture de table, ni http::*, ni secret
-- (liste blanche de ConnectorChecker, CONNECTORS.md).

-- ----------------------------------------------------------------------------
-- Aide : erreurs
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_posthog_v0_error($p: object) -> object {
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
} COMMENT "PostHog : erreur d'une réponse hors 200, lue dans le statut HTTP (débit en 429 avec l'attente de Retry-After quand elle est rendue, jeton refusé, indisponibilité, autre refus ; le corps n'est pas lu)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- user_whoami : essai et « qui suis-je »
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_posthog_v0_user_whoami_request($p: object) -> object {
    RETURN { method: "GET", path: ["api", "users", "@me"], trailing_slash: true, auth: "default" };
} COMMENT "PostHog GET /api/users/@me : construit la requête (aucune entrée)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_posthog_v0_user_whoami_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_posthog_v0_error($p); };
    LET $body = $p.response.body;
    LET $id = fn::validation_required_string($body.uuid, 1, 64);
    IF !$id.valid { RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 }); };
    LET $name = fn::validation_required_string($body.first_name, 1, 200);
    RETURN fn::result_ok({ output: { account_id: $id.value, account_label: IF $name.valid { $name.value } ELSE { $id.value } } });
} COMMENT "PostHog GET /api/users/@me : lit la réponse (identifiant : texte de 1 à 64 caractères ; libellé : prénom, texte de 1 à 200 caractères, sinon l'identifiant ; aucun jeton de projet rendu)" PERMISSIONS FULL;
