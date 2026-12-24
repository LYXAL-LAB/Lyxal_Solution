-- ============================================================================
-- CONNECTEUR : test_echo, fonctions propres (cas particuliers et aides)
-- MODULE     : lyxal_connect
-- ============================================================================
-- Connecteur d'essai : il éprouve le format des paquets de connecteurs (opérations déclarées
-- dans services/echo.json, fonctions propres de requête et de réponse ci-dessous, pagination,
-- erreurs du fournisseur, déclencheurs) sans jamais être appelé chez un vrai service (hôte echo.lyxal.test, domaine réservé aux essais). Il n'est
-- pas installé par la release : seuls les essais l'installent. Guide d'écriture : CONNECTORS.md.
--
-- Fonctions pures seulement : ni écriture, ni lecture de table, ni http::*, ni secret
-- (liste blanche de ConnectorChecker).

-- ----------------------------------------------------------------------------
-- ping : opération d'essai d'une connexion
-- ----------------------------------------------------------------------------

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
    RETURN fn::result_ok(IF fn::validation_required_string($next, 1, NONE).valid { { output: $output, next: { page_token: $next } } } ELSE { { output: $output } });
} COMMENT "test_echo changes_list : lit la réponse (changements : clé, horodatage, type, données ; curseur suivant ; page suivante) ; curseur refusé (410) : CONNECT_POLL_CURSOR_INVALID" PERMISSIONS FULL;
