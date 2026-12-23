-- lyxal-test: assertions
-- Connecteur ringover (lot C7 ter, téléphonie) : connecteur entièrement déclaré (aucune fonction
-- propre) ; API publique v2 de Ringover, clé d'API posée telle quelle dans l'en-tête
-- Authorization (gabarit {token}), région en étiquette d'adresse, listes par décalage
-- limit_offset / limit_count, erreurs lues dans le statut HTTP.
-- connecteurs: ringover
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : en-tête, adresse par région, moyen, débit, essai sans « qui suis-je », services et opérations
-- en tant que: runner
{
    LET $pkg = fn::test_connector_ringover();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    RETURN $pkg.header.id = "ringover" AND $pkg.header.base_url = "https://{region}.ringover.com/v2"
        AND $pkg.header.hosts == { exact: [], suffixes: ["ringover.com"] }
        AND $pkg.header.address_labels == { region: { source: "config", pipeline: [{ rule: "enum", options: { allowed: ["public-api", "public-api-us"], case_sensitive: true } }] } }
        AND $pkg.header.categories == ["telephony"]
        AND $pkg.header.auth == [{ kind: "bearer", apply: "bearer", token_template: "{token}" }]
        AND $pkg.header.rate_limit == { per_second: 2 }
        AND $pkg.header.test.operation = "team_get" AND $pkg.header.whoami IS NONE
        AND $pkg.header.triggers IS NONE
        AND array::sort($pkg.header.services.id) == ["calls", "campaigns", "contacts", "conversations", "empower", "meets", "team", "users", "whatsapp", "workflow"]
        AND array::len($pkg.operations) = 165
        AND $pkg.operations.id CONTAINSALL ["team_get", "user_list", "call_list", "call_search", "call_get", "callback_create", "contact_list", "contact_update", "blacklist_number_create", "transcription_get", "tag_list"]
        -- Webhooks (clé de signature rendue), serveur MCP (jeton dans le chemin), code des
        -- salles de conférence et des réunions, provisionnement SCIM : absents
        AND array::len(array::filter($pkg.operations, |$o| $o.http.path[0] INSIDE ["webhooks", "mcp", "scim"])) = 0
        AND !($pkg.operations.id CONTAINSANY ["webhook_list", "webhook_create", "meet_create", "meet_list", "contact_create", "user_create"])
        AND array::all($pkg.operations, |$o| $o.errors == { style: "http_status" })
        -- POST qui ne font que lire
        AND ($op("call_search")).http.method = "POST" AND ($op("call_search")).effect = "read"
        AND ($op("call_current_list")).effect = "read" AND ($op("task_team_list")).effect = "read"
        AND array::len(array::filter($pkg.operations, |$o| $o.effect = "read")) = 74
        AND ($op("contact_list")).pagination == { style: "offset_limit", param: "limit_offset", size: "input.limit_count" }
        AND ($op("contact_list")).output == { pointer: "/contact_list", key: "contacts" }
        AND ($op("user_list")).output == { pointer: "/list", key: "users" };
};

-- test: opérations déclarées : contacts, appel, suppression d'un numéro bloqué, entrées refusées, erreurs
-- en tant que: runner
{
    LET $op = |$id: string| array::find(fn::test_connector_ringover().operations, |$o| $o.id = $id);
    LET $list = $op("contact_list");
    LET $entries = { search: "Dupont", limit_count: 50 };
    LET $request = fn::connect_declared_request($list, { input: $entries, config: { region: "public-api" }, account: {}, language: "fr" });
    LET $page = fn::connect_declared_response($list, { response: { status: 200, headers: {}, body: { contact_list_count: 1, total_contact_count: 1, contact_list: [{ contact_id: 12, firstname: "Camille", lastname: "Dupont" }] } }, input: $entries, language: "fr" });
    LET $call = fn::connect_declared_request($op("call_get"), { input: { call_id: "appel-123" }, config: { region: "public-api" }, account: {}, language: "fr" });
    LET $unblock = fn::connect_declared_request($op("blacklist_number_delete"), { input: { phone_number: "33100000000" }, config: { region: "public-api" }, account: {}, language: "fr" });
    LET $limited = fn::connect_declared_response($list, { response: { status: 429, headers: {}, body: {} }, input: $entries, language: "fr" });
    LET $expired = fn::connect_declared_response($list, { response: { status: 401, headers: {}, body: {} }, input: $entries, language: "fr" });
    LET $missing = fn::connect_declared_response($op("call_get"), { response: { status: 404, headers: {}, body: {} }, input: { call_id: "appel-123" }, language: "fr" });
    RETURN $request.method = "GET" AND $request.path == ["contacts"] AND $request.query.search = "Dupont" AND $request.query.limit_count = "50"
        AND fn::connect_input_check($entries, $list.input).valid
        AND !fn::connect_input_check({ limit_count: 501 }, $list.input).valid
        AND !fn::connect_input_check({ inconnu: 1 }, $list.input).valid
        AND $page.ok AND $page.data.output == { contacts: [{ contact_id: 12, firstname: "Camille", lastname: "Dupont" }] }
        AND $call.method = "GET" AND $call.path == ["calls", "appel-123"]
        AND !fn::connect_input_check({}, ($op("call_get")).input).valid
        AND $unblock.method = "DELETE" AND $unblock.path == ["blacklists", "numbers", "33100000000"]
        AND !$limited.ok AND $limited.error.code = "CONNECT_REMOTE_RATE_LIMITED"
        AND !$expired.ok AND $expired.error.code = "CONNECT_REMOTE_AUTH_FAILED"
        AND !$missing.ok AND $missing.error.code = "CONNECT_REMOTE_REJECTED";
};
