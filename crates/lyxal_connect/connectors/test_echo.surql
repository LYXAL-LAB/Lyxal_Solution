-- ============================================================================
-- CONNECTEUR : test_echo, version 0.1.0
-- MODULE     : lyxal_connect
-- ============================================================================
-- Connecteur d'essai : il éprouve le format des fichiers de connecteurs (données, fonctions de
-- requête et de réponse, pagination, erreurs du fournisseur, déclencheur webhook) sans jamais
-- être appelé chez un vrai service (hôte echo.lyxal.test, domaine réservé aux essais). Il n'est
-- pas installé par la release : seuls les essais l'installent. Guide d'écriture : CONNECTORS.md.
--
-- Fonctions pures seulement : ni écriture, ni lecture de table, ni http::*, ni secret
-- (liste blanche de ConnectorChecker).

-- ----------------------------------------------------------------------------
-- Données du connecteur
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_test_echo_v0_definition() -> object {
    RETURN {
        id: "test_echo",
        version: "0.1.0",
        labels: { name: "connect.test_echo.name", description: "connect.test_echo.description" },
        categories: ["test"],
        stability: "beta",
        maintainers: ["équipe noyau"],
        hosts: { exact: ["echo.lyxal.test"], suffixes: [] },
        base_url: "https://echo.lyxal.test/v1",
        auth: [
            { kind: "bearer", apply: "bearer" },
            { kind: "api_key_header", apply: "api_key_header", header: "x-echo-key" },
            {
                kind: "oauth2_code",
                apply: "bearer",
                authorize_url: "https://echo.lyxal.test/oauth/authorize",
                token_url: "https://echo.lyxal.test/oauth/token",
                revoke_url: "https://echo.lyxal.test/oauth/revoke",
                pkce: "S256",
                scope_separator: " ",
                default_scopes: ["echo:read"],
                token_fields: { account_id: "/account/id", account_label: "/account/name" },
                keep_alive_days: 30
            }
        ],
        rate_limit: { per_second: 5, burst: 10, level: "connection" },
        test: { operation: "ping" },
        operations: [
            {
                id: "ping",
                effect: "read",
                scopes: ["echo:read"],
                labels: { name: "connect.test_echo.ping" },
                input: { fields: {}, unknown_keys: "reject" }
            },
            {
                id: "message_send",
                effect: "write",
                scopes: ["echo:write"],
                idempotency_header: "idempotency-key",
                labels: { name: "connect.test_echo.message_send" },
                input: {
                    fields: {
                        channel: { pipeline: [{ rule: "snake_case_name", options: { min_length: 1, max_length: 80 } }], required: true },
                        text: { pipeline: [{ rule: "required_string", options: { min_length: 1, max_length: 4000 } }], required: true },
                        urgent: { pipeline: [{ rule: "boolean" }], default: false }
                    },
                    unknown_keys: "reject"
                }
            },
            {
                id: "items_list",
                effect: "read",
                scopes: ["echo:read"],
                max_pages: 5,
                labels: { name: "connect.test_echo.items_list" },
                input: {
                    fields: {
                        limit: { pipeline: [{ rule: "integer", options: { min_value: 1, max_value: 100 } }], default: 20 }
                    },
                    unknown_keys: "reject"
                }
            },
            {
                -- Opération de liste des déclencheurs par interrogation : sans curseur, le curseur
                -- courant (premier passage) ; avec, les changements depuis
                id: "changes_list",
                effect: "read",
                scopes: ["echo:read"],
                max_pages: 5,
                labels: { name: "connect.test_echo.changes_list" },
                input: {
                    fields: {
                        list: { pipeline: [{ rule: "snake_case_name", options: { min_length: 1, max_length: 64 } }], required: true },
                        cursor: { pipeline: [{ rule: "optional_string", options: { min_length: 1, max_length: 512 } }] }
                    },
                    unknown_keys: "reject"
                }
            }
        ],
        triggers: [
            {
                id: "event",
                kind: "webhook_manual",
                verification: "hmac_sha256_hex",
                signature: { header: "x-echo-signature", prefix: "sha256=", timestamp_header: "x-echo-timestamp" },
                event_id: "/id",
                event_type: "/type",
                labels: { name: "connect.test_echo.event" }
            },
            {
                id: "app_event",
                kind: "webhook_app",
                verification: "slack_v0",
                handshake: "slack_url_verification",
                secret: "supplied",
                route_by: "/team_id",
                event_id: "/event_id",
                event_type: "/event/type"
            },
            {
                id: "watch",
                kind: "webhook_subscription",
                verification: "shared_token",
                signature: { header: "x-goog-channel-token" },
                handshake: "google_channel_sync",
                subscription: "google_watch",
                subscription_options: { path: ["lists", ":list", "watch"], stop_path: ["channels", "stop"], ttl_seconds: 86400 },
                scopes: ["echo:read"],
                config: {
                    fields: { list: { pipeline: [{ rule: "snake_case_name", options: { min_length: 1, max_length: 64 } }], required: true } },
                    unknown_keys: "reject"
                },
                event_id_headers: ["x-goog-channel-id", "x-goog-message-number"],
                event_type_header: "x-goog-resource-state",
                keep_headers: ["x-goog-resource-id", "x-goog-resource-state", "x-goog-channel-expiration"]
            },
            {
                id: "graph",
                kind: "webhook_subscription",
                verification: "shared_token",
                signature: { pointer: "/clientState" },
                handshake: "ms_graph_validation_token",
                subscription: "ms_graph_subscription",
                subscription_options: { resource: "me/items", change_type: "created,updated", ttl_seconds: 172800 },
                scopes: ["echo:read"],
                items: "/value"
            },
            {
                id: "payments",
                kind: "webhook_manual",
                verification: "stripe_v1",
                secret: "provider",
                subscription: "stripe_webhook_endpoint",
                subscription_options: { enabled_events: ["*"] },
                event_id: "/id",
                event_type: "/type"
            },
            {
                -- Interrogation, déduplication par clé
                id: "changes",
                kind: "polling",
                operation: "changes_list",
                dedup: "key",
                interval_seconds: 300,
                scopes: ["echo:read"],
                config: {
                    fields: { list: { pipeline: [{ rule: "snake_case_name", options: { min_length: 1, max_length: 64 } }], required: true } },
                    unknown_keys: "reject"
                }
            },
            {
                -- Interrogation, déduplication par plus grand horodatage
                id: "recent",
                kind: "polling",
                operation: "changes_list",
                dedup: "timestamp",
                interval_seconds: 60,
                config: {
                    fields: { list: { pipeline: [{ rule: "snake_case_name", options: { min_length: 1, max_length: 64 } }], required: true } },
                    unknown_keys: "reject"
                }
            }
        ]
    };
} COMMENT "test_echo 0.1.0 : données du connecteur d'essai (hôte echo.lyxal.test, jamais appelé)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- ping : opération d'essai d'une connexion
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_test_echo_v0_ping_request($p: object) -> object {
    RETURN {
        method: "GET",
        path: ["ping"],
        headers: { accept: "application/json" },
        auth: "default"
    };
} COMMENT "test_echo ping : construit la requête ({ input, config, account, page, language })" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_test_echo_v0_ping_response($p: object) -> object {
    LET $language = $p.language ?? "fr";
    IF $p.response.status = 200 {
        RETURN fn::result_ok({ output: { pong: true, account: $p.response.body.account } });
    };
    IF $p.response.status = 401 {
        RETURN fn::error_result("CONNECT_REMOTE_AUTH_FAILED", $language, { status: 401 });
    };
    RETURN fn::error_result("CONNECT_REMOTE_REJECTED", $language, { status: $p.response.status });
} COMMENT "test_echo ping : lit la réponse ({ response: { status, headers, body }, input, page, language })" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- message_send : écriture, avec clé d'idempotence
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_test_echo_v0_message_send_request($p: object) -> object {
    RETURN {
        method: "POST",
        path: ["channels", $p.input.channel, "messages"],
        headers: { "content-type": "application/json; charset=utf-8" },
        body: { json: {
            text: fn::sanitize_trim($p.input.text),
            priority: IF $p.input.urgent { "high" } ELSE { "normal" }
        } },
        auth: "default"
    };
} COMMENT "test_echo message_send : construit la requête ({ input : channel, text, urgent })" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_test_echo_v0_message_send_response($p: object) -> object {
    LET $language = $p.language ?? "fr";
    LET $status = $p.response.status;
    IF $status IN [200, 201] {
        RETURN fn::result_ok({ output: { id: $p.response.body.id, channel: $p.input.channel } });
    };
    IF $status = 429 {
        RETURN fn::error_result("CONNECT_REMOTE_RATE_LIMITED", $language, { status: 429, retry_after: $p.response.headers["retry-after"] });
    };
    IF $status = 403 AND $p.response.body.error = "missing_scope" {
        RETURN fn::error_result("CONNECT_SCOPE_MISSING", $language, { provider_code: "missing_scope" });
    };
    IF $status >= 500 {
        RETURN fn::error_result("CONNECT_REMOTE_UNAVAILABLE", $language, { status: $status });
    };
    RETURN fn::error_result("CONNECT_REMOTE_REJECTED", $language, { status: $status, provider_code: $p.response.body.error });
} COMMENT "test_echo message_send : lit la réponse (succès, débit, portée manquante, indisponibilité, refus)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- items_list : lecture paginée par curseur
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_test_echo_v0_items_list_request($p: object) -> object {
    LET $query = { limit: <string> $p.input.limit };
    RETURN {
        method: "GET",
        path: ["items"],
        query: IF $p.page.cursor IS NONE { $query } ELSE { object::extend($query, { cursor: $p.page.cursor }) },
        auth: "default"
    };
} COMMENT "test_echo items_list : construit la requête ({ input : limit ; page : { cursor } de la réponse précédente })" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_test_echo_v0_items_list_response($p: object) -> object {
    LET $language = $p.language ?? "fr";
    IF $p.response.status != 200 {
        RETURN fn::error_result("CONNECT_REMOTE_REJECTED", $language, { status: $p.response.status });
    };
    IF !type::is_array($p.response.body.items) {
        RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $language, { status: 200 });
    };
    LET $cursor = $p.response.body.next_cursor;
    LET $page = { output: { items: $p.response.body.items } };
    -- Page suivante seulement si le fournisseur rend un curseur
    RETURN fn::result_ok(IF type::is_string($cursor) AND string::len($cursor) > 0 { object::extend($page, { next: { cursor: $cursor } }) } ELSE { $page });
} COMMENT "test_echo items_list : lit la réponse (éléments et page suivante)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- changes_list : opération de liste des déclencheurs par interrogation
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_test_echo_v0_changes_list_request($p: object) -> object {
    LET $query = IF $p.input.cursor IS NONE { { current: "true" } } ELSE { { since: $p.input.cursor } };
    RETURN {
        method: "GET",
        path: ["lists", $p.input.list, "changes"],
        query: IF $p.page.page_token IS NONE { $query } ELSE { object::extend($query, { page_token: $p.page.page_token }) },
        auth: "default"
    };
} COMMENT "test_echo changes_list : construit la requête ({ input : list, cursor (absent : curseur courant seul) ; page : { page_token } })" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_test_echo_v0_changes_list_response($p: object) -> object {
    LET $language = $p.language ?? "fr";
    IF $p.response.status = 410 { RETURN fn::error_result("CONNECT_POLL_CURSOR_INVALID", $language, { status: 410 }); };
    IF $p.response.status = 401 { RETURN fn::error_result("CONNECT_REMOTE_AUTH_FAILED", $language, { status: 401 }); };
    IF $p.response.status != 200 { RETURN fn::error_result("CONNECT_REMOTE_REJECTED", $language, { status: $p.response.status }); };
    LET $body = $p.response.body;
    LET $output = {
        items: array::map($body.changes ?? [], |$c| { key: $c.id, at: $c.at, type: $c.kind, data: $c }),
        cursor: $body.cursor
    };
    LET $next = $body.next_page;
    RETURN fn::result_ok(IF type::is_string($next) AND string::len($next) > 0 { { output: $output, next: { page_token: $next } } } ELSE { { output: $output } });
} COMMENT "test_echo changes_list : lit la réponse (changements : clé, horodatage, type, données ; curseur suivant ; page suivante) ; curseur refusé (410) : CONNECT_POLL_CURSOR_INVALID" PERMISSIONS FULL;
