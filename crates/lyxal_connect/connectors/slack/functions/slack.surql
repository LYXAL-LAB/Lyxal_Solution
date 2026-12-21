-- ============================================================================
-- CONNECTEUR : slack, fonctions propres (cas particuliers et aides)
-- MODULE     : lyxal_connect
-- ============================================================================
-- Slack (Web API) : les méthodes sont des opérations déclarées, générées par
-- scripts/connect/generate.py (generate.toml, coverage.md) ; seule auth.test, qui sert d'essai et
-- de « qui suis-je », a une fonction de réponse propre (compte extérieur = espace de travail).
-- Authentification : OAuth 2.0 v2 (application Slack, portées séparées par des virgules, sans
-- PKCE ; jeton de robot ; renouvellement seulement si la rotation des jetons est activée dans
-- l'application), ou jeton saisi (Bearer xoxb-… ou xoxp-…). Les erreurs de Slack arrivent en
-- HTTP 200 avec { ok: false, error } : style slack_ok des opérations déclarées, aide _error
-- ci-dessous pour auth.test. Déclencheur events : Events API (webhook d'application, signature
-- v0).
--
-- Documentation du fournisseur : https://docs.slack.dev/reference/methods (auth.test),
-- https://docs.slack.dev/authentication/installing-with-oauth,
-- https://docs.slack.dev/apis/web-api/rate-limits.
--
-- Fonctions pures seulement : ni écriture, ni lecture de table, ni http::*, ni secret
-- (liste blanche de ConnectorChecker, CONNECTORS.md).

-- ----------------------------------------------------------------------------
-- Erreurs de Slack (aide)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_slack_v0_error($p: object) -> object {
    LET $language = $p.language ?? "fr";
    LET $status = $p.response.status;
    LET $code = $p.response.body.error;
    IF $status = 429 OR $code = "ratelimited" {
        RETURN fn::error_result("CONNECT_REMOTE_RATE_LIMITED", $language, { status: $status, provider_code: "ratelimited", retry_after: $p.response.headers["retry-after"] });
    };
    IF $status >= 500 {
        RETURN fn::error_result("CONNECT_REMOTE_UNAVAILABLE", $language, { status: $status });
    };
    IF $code IN ["invalid_auth", "not_authed", "token_revoked", "token_expired", "account_inactive"] {
        RETURN fn::error_result("CONNECT_REMOTE_AUTH_FAILED", $language, { status: $status, provider_code: $code });
    };
    IF $code = "missing_scope" {
        RETURN fn::error_result("CONNECT_SCOPE_MISSING", $language, { status: $status, provider_code: $code, missing: string::split($p.response.body.needed ?? "", ",") });
    };
    RETURN fn::error_result("CONNECT_REMOTE_REJECTED", $language, { status: $status, provider_code: $code });
} COMMENT "Slack : erreur d'une réponse sans ok vrai (débit, indisponibilité, jeton refusé, portée manquante, autre refus avec le code de Slack)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- auth_test : essai et « qui suis-je »
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_slack_v0_auth_test_response($p: object) -> object {
    LET $body = $p.response.body;
    IF $p.response.status = 200 AND $body.ok = true {
        RETURN fn::result_ok({ output: { account_id: $body.team_id, account_label: $body.team, user_id: $body.user_id, url: $body.url } });
    };
    RETURN fn::connect_op_slack_v0_error($p);
} COMMENT "Slack auth.test : lit la réponse (espace de travail : account_id, account_label ; robot ; adresse)" PERMISSIONS FULL;
