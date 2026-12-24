-- lyxal-test: assertions
-- Connecteur agorapulse (lot C7 quinquies, relation client et communication) : connecteur entièrement
-- déclaré (aucune fonction propre) ; API d'Agorapulse, clé d'API dans l'en-tête x-api-key,
-- listes de la boîte de réception et de la veille par le curseur offset, erreurs lues dans le
-- statut HTTP.
-- connecteurs: agorapulse
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : en-tête, moyen, essai, services, opérations, médias écartés
-- en tant que: runner
{
    LET $pkg = fn::test_connector_agorapulse();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    RETURN $pkg.header.id = "agorapulse" AND $pkg.header.base_url = "https://api.agorapulse.com"
        AND $pkg.header.hosts == { exact: ["api.agorapulse.com"], suffixes: [] }
        AND $pkg.header.categories == ["marketing", "communication"]
        AND $pkg.header.auth == [{ kind: "api_key_header", apply: "api_key_header", header: "x-api-key" }]
        AND $pkg.header.test.operation = "organization_list" AND $pkg.header.whoami IS NONE
        AND $pkg.header.triggers IS NONE
        AND array::sort($pkg.header.services.id) == ["core", "inbox", "listening", "publishing", "reports"]
        AND array::len($pkg.operations) = 43
        AND array::len(array::filter($pkg.operations, |$o| $o.effect = "read")) = 24
        AND $pkg.operations.id CONTAINSALL ["organization_list", "workspace_list", "profile_list", "inbox_item_list", "inbox_reply_create", "listening_mention_list", "report_audience_get", "calendar_note_create"]
        -- Téléversement d'un média (adresse signée) et lecture d'un média : absents
        AND array::len(array::filter($pkg.operations, |$o| $o.http.path CONTAINS "media")) = 0
        AND array::all($pkg.operations, |$o| $o.errors == { style: "http_status" })
        -- Calcul d'un jeu de mesures : POST qui ne fait que lire
        AND ($op("report_metric_set_compute")).http.method = "POST" AND ($op("report_metric_set_compute")).effect = "read"
        AND ($op("inbox_item_list")).pagination == { style: "cursor_param", param: "offset", next: "/offset" }
        AND ($op("organization_list")).output == { pointer: "/organizations", key: "organizations" };
};

-- test: opérations déclarées : organisations, réponse à un élément, entrées refusées, erreurs
-- en tant que: runner
{
    LET $op = |$id: string| array::find(fn::test_connector_agorapulse().operations, |$o| $o.id = $id);
    LET $list = $op("organization_list");
    LET $request = fn::connect_declared_request($list, { input: {}, config: {}, account: {}, language: "fr" });
    LET $page = fn::connect_declared_response($list, { response: { status: 200, headers: {}, body: { organizations: [{ organizationId: 7, organizationName: "Atelier Exemple" }] } }, input: {}, language: "fr" });
    LET $reply = $op("inbox_reply_create");
    LET $entries = { organization_id: 7, workspace_id: 12, profile_uid: "facebook_1", item_id: "item-1", message: "Merci pour votre message." };
    LET $post = fn::connect_declared_request($reply, { input: $entries, config: {}, account: {}, language: "fr" });
    LET $limited = fn::connect_declared_response($list, { response: { status: 429, headers: {}, body: {} }, input: {}, language: "fr" });
    LET $expired = fn::connect_declared_response($list, { response: { status: 401, headers: {}, body: {} }, input: {}, language: "fr" });
    LET $missing = fn::connect_declared_response($reply, { response: { status: 404, headers: {}, body: {} }, input: $entries, language: "fr" });
    RETURN $request.method = "GET" AND $request.path == ["v1.0", "core", "organizations"]
        AND fn::connect_input_check({}, $list.input).valid
        AND !fn::connect_input_check({ v: "1" }, $list.input).valid
        AND $page.ok AND $page.data.output == { organizations: [{ organizationId: 7, organizationName: "Atelier Exemple" }] }
        AND $post.method = "POST"
        AND $post.path == ["v1.0", "inbox", "organizations", "7", "workspaces", "12", "profiles", "facebook_1", "reply"]
        AND $post.body.json == { itemId: "item-1", message: "Merci pour votre message." }
        AND fn::connect_input_check($entries, $reply.input).valid
        AND !fn::connect_input_check({ organization_id: 7, workspace_id: 12, profile_uid: "facebook_1", item_id: "item-1" }, $reply.input).valid
        AND !$limited.ok AND $limited.error.code = "CONNECT_REMOTE_RATE_LIMITED"
        AND !$expired.ok AND $expired.error.code = "CONNECT_REMOTE_AUTH_FAILED"
        AND !$missing.ok AND $missing.error.code = "CONNECT_REMOTE_REJECTED";
};
