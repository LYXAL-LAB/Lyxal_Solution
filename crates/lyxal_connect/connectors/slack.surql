-- ============================================================================
-- CONNECTEUR : slack, version 0.1.0
-- MODULE     : lyxal_connect
-- ============================================================================
-- Slack (API Web) : publier un message, lister les canaux, vérifier le jeton (auth.test, qui
-- sert d'essai et de « qui suis-je »). Authentification : OAuth 2.0 v2 (application Slack,
-- portées séparées par des virgules, sans PKCE ; jeton de robot ; renouvellement seulement si
-- la rotation des jetons est activée dans l'application), ou jeton de robot saisi (Bearer
-- xoxb-…). Les erreurs de Slack arrivent en HTTP 200 avec { ok: false, error } : elles sont
-- lues ici. Déclencheur events : Events API (webhook d'application, signature v0).
--
-- Documentation du fournisseur : https://api.slack.com/methods (chat.postMessage,
-- conversations.list, auth.test), https://api.slack.com/authentication/oauth-v2,
-- https://api.slack.com/docs/rate-limits.
--
-- Fonctions pures seulement : ni écriture, ni lecture de table, ni http::*, ni secret
-- (liste blanche de ConnectorChecker, CONNECTORS.md).

-- ----------------------------------------------------------------------------
-- Données du connecteur
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_slack_v0_definition() -> object {
    RETURN {
        id: "slack",
        version: "0.1.0",
        labels: { name: "connect.slack.name", description: "connect.slack.description" },
        categories: ["communication"],
        stability: "beta",
        maintainers: ["équipe noyau"],
        documentation: "https://api.slack.com/methods",
        hosts: { exact: ["slack.com"], suffixes: [] },
        base_url: "https://slack.com/api",
        auth: [
            {
                kind: "oauth2_code",
                apply: "bearer",
                authorize_url: "https://slack.com/oauth/v2/authorize",
                token_url: "https://slack.com/api/oauth.v2.access",
                pkce: "none",
                scope_separator: ",",
                client_auth: "client_secret_post",
                default_scopes: ["chat:write", "channels:read"],
                token_fields: { account_id: "/team/id", account_label: "/team/name" }
            },
            { kind: "bearer", apply: "bearer" }
        ],
        rate_limit: { per_second: 1, level: "connection" },
        test: { operation: "auth_test" },
        whoami: { operation: "auth_test" },
        operations: [
            {
                id: "auth_test",
                effect: "read",
                scopes: [],
                labels: { name: "connect.slack.auth_test" },
                input: { fields: {}, unknown_keys: "reject" },
                output_example: { account_id: "T0123", account_label: "Dupont BTP", user_id: "U0123", url: "https://dupont.slack.com/" }
            },
            {
                id: "chat_post_message",
                effect: "write",
                scopes: ["chat:write"],
                labels: { name: "connect.slack.chat_post_message" },
                input: {
                    fields: {
                        channel: { pipeline: [{ rule: "required_string", options: { min_length: 1, max_length: 80 } }], required: true },
                        text: { pipeline: [{ rule: "required_string", options: { min_length: 1, max_length: 40000 } }], required: true },
                        thread_ts: { pipeline: [{ rule: "regex", options: { pattern: "^[0-9]{1,12}\\.[0-9]{1,8}$" } }] }
                    },
                    unknown_keys: "reject"
                },
                output_example: { channel: "C0123", ts: "1700000000.000100" }
            },
            {
                id: "conversations_list",
                effect: "read",
                scopes: ["channels:read"],
                max_pages: 20,
                labels: { name: "connect.slack.conversations_list" },
                input: {
                    fields: {
                        limit: { pipeline: [{ rule: "integer", options: { min_value: 1, max_value: 1000 } }], default: 200 },
                        exclude_archived: { pipeline: [{ rule: "boolean" }], default: true }
                    },
                    unknown_keys: "reject"
                },
                output_example: { channels: [{ id: "C0123", name: "chantier", is_private: false }] }
            }
        ],
        triggers: [{
            -- Events API : une seule adresse pour l'application (secret de signature de
            -- l'application saisi par l'administrateur), signature v0 horodatée, défi
            -- url_verification renvoyé une fois la signature vérifiée, message routé vers la
            -- connexion de l'application dont le compte (team_id) est celui de l'espace
            id: "events",
            kind: "webhook_app",
            verification: "slack_v0",
            handshake: "slack_url_verification",
            secret: "supplied",
            route_by: "/team_id",
            event_id: "/event_id",
            event_type: "/event/type",
            labels: { name: "connect.slack.events" }
        }]
    };
} COMMENT "Slack 0.1.0 : données du connecteur (API Web, OAuth 2.0 v2 ou jeton de robot)" PERMISSIONS FULL;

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

DEFINE FUNCTION OVERWRITE fn::connect_op_slack_v0_auth_test_request($p: object) -> object {
    RETURN { method: "POST", path: ["auth.test"], auth: "default" };
} COMMENT "Slack auth.test : construit la requête (aucune entrée)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_slack_v0_auth_test_response($p: object) -> object {
    LET $body = $p.response.body;
    IF $p.response.status = 200 AND $body.ok = true {
        RETURN fn::result_ok({ output: { account_id: $body.team_id, account_label: $body.team, user_id: $body.user_id, url: $body.url } });
    };
    RETURN fn::connect_op_slack_v0_error($p);
} COMMENT "Slack auth.test : lit la réponse (espace de travail : account_id, account_label ; robot ; adresse)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- chat_post_message : publier un message
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_slack_v0_chat_post_message_request($p: object) -> object {
    LET $message = { channel: $p.input.channel, text: fn::sanitize_trim($p.input.text) };
    RETURN {
        method: "POST",
        path: ["chat.postMessage"],
        headers: { "content-type": "application/json; charset=utf-8" },
        body: { json: IF $p.input.thread_ts IS NONE { $message } ELSE { object::extend($message, { thread_ts: $p.input.thread_ts }) } },
        auth: "default"
    };
} COMMENT "Slack chat.postMessage : construit la requête ({ input : channel, text, thread_ts })" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_slack_v0_chat_post_message_response($p: object) -> object {
    LET $body = $p.response.body;
    IF $p.response.status = 200 AND $body.ok = true {
        RETURN fn::result_ok({ output: { channel: $body.channel, ts: $body.ts } });
    };
    RETURN fn::connect_op_slack_v0_error($p);
} COMMENT "Slack chat.postMessage : lit la réponse (canal et horodatage du message)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- conversations_list : lister les canaux (pagination par curseur)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_slack_v0_conversations_list_request($p: object) -> object {
    LET $query = { limit: <string> $p.input.limit, exclude_archived: <string> $p.input.exclude_archived, types: "public_channel" };
    RETURN {
        method: "GET",
        path: ["conversations.list"],
        query: IF $p.page.cursor IS NONE { $query } ELSE { object::extend($query, { cursor: $p.page.cursor }) },
        auth: "default"
    };
} COMMENT "Slack conversations.list : construit la requête ({ input : limit, exclude_archived ; page : { cursor } })" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_slack_v0_conversations_list_response($p: object) -> object {
    LET $body = $p.response.body;
    IF $p.response.status != 200 OR $body.ok != true { RETURN fn::connect_op_slack_v0_error($p); };
    IF !type::is_array($body.channels) { RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 }); };
    LET $page = { output: { channels: array::map($body.channels, |$c| { id: $c.id, name: $c.name, is_private: $c.is_private ?? false }) } };
    LET $cursor = $body.response_metadata.next_cursor;
    RETURN fn::result_ok(IF type::is_string($cursor) AND string::len($cursor) > 0 { object::extend($page, { next: { cursor: $cursor } }) } ELSE { $page });
} COMMENT "Slack conversations.list : lit la réponse (canaux ; page suivante par response_metadata.next_cursor)" PERMISSIONS FULL;
