-- lyxal-test: assertions
-- Connecteur confluence (lot P5, travail d'équipe) : opérations déclarées, listes à curseur,
-- « qui suis-je » et interrogation des pages modifiées en fonctions propres.
-- connecteurs: confluence
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : adresse du site, moyens, portées des deux API, déclencheur, corps d'une page
-- en tant que: runner
{
    LET $pkg = fn::test_connector_confluence();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    LET $page = ($op("page_create")).input;
    RETURN $pkg.header.base_url = "https://api.atlassian.com/ex/confluence/{cloud_id}" AND $pkg.header.auth.kind == ["basic", "oauth2_code"]
        AND $pkg.header.auth[1].authorize_params.audience = "api.atlassian.com"
        AND $pkg.header.triggers.id == ["pages_polled"] AND $pkg.header.triggers[0].operation = "page_changes"
        AND array::len($pkg.operations) = 204
        AND ($op("page_list")).scopes == ["read:page:confluence"] AND ($op("search")).scopes == ["search:confluence"]
        AND (fn::connect_input_check({ space_id: "65", title: "Compte rendu", body: { representation: "storage", value: "<p>Bonjour</p>" } }, $page)).valid
        AND !(fn::connect_input_check({ title: "Compte rendu" }, $page)).valid;
};

-- test: listes : curseur repris de l'adresse relative et décodé, renvoyé à la page suivante ; suite illisible refusée
-- en tant que: runner
{
    LET $op = array::find(fn::test_connector_confluence().operations, |$o| $o.id = "page_list");
    LET $read = |$links: any| fn::connect_op_confluence_v0_page_list_response({ response: { status: 200, headers: {}, body: { results: [{ id: "1" }], "_links": $links } }, input: {}, language: "fr" });
    LET $link = |$text: string| fn::connect_op_confluence_v0_cursor($text);
    LET $request = fn::connect_declared_request($op, { input: { limit: 2 }, config: {}, account: {}, page: { cursor: "a==" }, language: "fr" });
    RETURN ($read({ next: "/wiki/api/v2/pages?limit=2&cursor=suite9%2BZA%3D%3D" })).data == { output: { pages: [{ id: "1" }] }, next: { cursor: "suite9+ZA==" } }
        AND ($read({ base: "https://a.atlassian.net/wiki" })).data == { output: { pages: [{ id: "1" }] } }
        AND ($read(NONE)).data.next IS NONE AND ($read({ next: "" })).data.next IS NONE
        AND ($read({ next: "/wiki/api/v2/pages?limit=2" })).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($read({ next: "/wiki/api/v2/pages?cursor=%zz" })).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($link("/rest/api/search?cursor=abc&limit=25&cql=type=page")) = "abc" AND ($link("/x?precursor=abc")) IS NONE AND ($link("/x?cursor=&a=1")) IS NONE
        AND $request.query.cursor = "a==" AND $request.query.limit = "2";
};

-- test: user_whoami : compte et nom affiché ; erreurs classées, texte de Confluence jamais recopié
-- en tant que: runner
{
    LET $call = |$status: int, $headers: object, $body: any| fn::connect_op_confluence_v0_user_whoami_response({ response: { status: $status, headers: $headers, body: $body }, input: {}, language: "fr" });
    RETURN ($call(200, {}, { accountId: "1a", displayName: "Camille", publicName: "cam", email: "camille@exemple.fr" })).data.output == { account_id: "1a", account_label: "Camille" }
        AND ($call(200, {}, { accountId: "1a", displayName: NULL, publicName: "cam" })).data.output.account_label = "cam"
        AND ($call(200, {}, { type: "anonymous" })).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(401, {}, {})).error.code = "CONNECT_REMOTE_AUTH_FAILED"
        AND ($call(429, { "retry-after": "10" }, {})).error.details == { status: 429, retry_after: "10" }
        AND ($call(503, {}, NONE)).error.code = "CONNECT_REMOTE_UNAVAILABLE"
        AND ($call(403, {}, { message: "texte" })).error.details == { status: 403 };
};

-- test: page_changes, premier passage : la page modifiée en dernier donne le curseur, rien de signalé
-- en tant que: runner
{
    LET $request = fn::connect_op_confluence_v0_page_changes_request({ input: {}, config: {}, account: {}, language: "fr" });
    LET $read = |$pages: array| fn::connect_op_confluence_v0_page_changes_response({ response: { status: 200, headers: {}, body: { results: $pages, "_links": { next: "/wiki/api/v2/pages?cursor=suite" } } }, input: {}, language: "fr" });
    RETURN $request.query == { sort: "-modified-date", status: "current", limit: "1" }
        AND ($read([{ id: "1", version: { number: 1, createdAt: "2026-01-15T11:00:00.250+01:00" } }])).data == { output: { items: [], cursor: "2026-01-15T10:00:00.250Z" } }
        AND ($read([])).data.output.cursor = "2000-01-01T00:00:00.000Z"
        AND ($read([{ id: "1" }])).error.code = "CONNECT_RESPONSE_INVALID";
};

-- test: page_changes : limite tirée du curseur même ancien, arrêt à la première page plus ancienne, 10 pages au plus
-- en tant que: runner
{
    LET $given = { cursor: "2024-02-29T23:59:59.000Z", space_id: "65" };
    LET $new = { id: "2", title: "Plan", spaceId: "65", createdAt: "2024-03-01T07:00:00Z", version: { number: 1, createdAt: "2024-03-01T08:00:00Z" } };
    LET $old = { id: "1", title: "Devis", spaceId: "65", createdAt: "2024-01-01T00:00:00Z", version: { number: 4, createdAt: "2024-02-01T00:00:00Z" } };
    LET $call = |$page: any, $pages: array| fn::connect_op_confluence_v0_page_changes_response({ response: { status: 200, headers: {}, body: { results: $pages, "_links": { next: "/wiki/api/v2/pages?cursor=suite" } } }, input: $given, page: $page, language: "fr" });
    LET $full = $call(NONE, [$new]);
    LET $last = $call({ cursor: "suite", top: "2024-03-02T00:00:00.000Z", count: 1 }, [$new, $old]);
    RETURN $full.data.next == { cursor: "suite", top: "2024-03-01T08:00:00.000Z", count: 1 } AND $full.data.output.cursor IS NONE
        AND $full.data.output.items[0].type = "page.created"
        AND $last.data.next IS NONE AND $last.data.output.cursor = "2024-03-02T00:00:00.000Z" AND $last.data.output.items.key == ["2|2024-03-01T08:00:00Z"]
        AND ($call({ cursor: "suite", top: "2024-03-02T00:00:00.000Z", count: 9 }, [$new])).data.output.cursor = "2024-03-02T00:00:00.000Z"
        AND ($call(NONE, [$old])).data.output == { items: [], cursor: "2024-02-29T23:59:59.000Z" }
        AND (fn::connect_op_confluence_v0_page_changes_request({ input: $given, page: { cursor: "suite" }, config: {}, account: {}, language: "fr" })).query == { sort: "-modified-date", status: "current", limit: "100", "space-id": "65", cursor: "suite" };
};
