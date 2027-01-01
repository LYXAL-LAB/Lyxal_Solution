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

-- test: listes : chacune rend ses éléments sous son nom et le curseur de la page suivante
-- en tant que: runner
{
    LET $given = { response: { status: 200, headers: {}, body: { results: [{ id: "1" }], "_links": { next: "/wiki/api/v2/pages?limit=2&cursor=suite" } } }, input: {}, language: "fr" };
    LET $good = |$answer: any, $name: string| $answer.ok AND $answer.data.output[$name] == [{ id: "1" }] AND $answer.data.next == { cursor: "suite" };
    RETURN $good(fn::connect_op_confluence_v0_attachment_list_response($given), "attachments")
        AND $good(fn::connect_op_confluence_v0_blog_post_attachment_list_response($given), "attachments")
        AND $good(fn::connect_op_confluence_v0_label_attachment_list_response($given), "attachments")
        AND $good(fn::connect_op_confluence_v0_page_attachment_list_response($given), "attachments")
        AND $good(fn::connect_op_confluence_v0_blog_post_list_response($given), "blog_posts")
        AND $good(fn::connect_op_confluence_v0_label_blog_post_list_response($given), "blog_posts")
        AND $good(fn::connect_op_confluence_v0_space_blog_post_list_response($given), "blog_posts")
        AND $good(fn::connect_op_confluence_v0_attachment_footer_comment_list_response($given), "footer_comments")
        AND $good(fn::connect_op_confluence_v0_blog_post_footer_comment_list_response($given), "footer_comments")
        AND $good(fn::connect_op_confluence_v0_blog_post_inline_comment_list_response($given), "inline_comments")
        AND $good(fn::connect_op_confluence_v0_footer_comment_list_response($given), "footer_comments")
        AND $good(fn::connect_op_confluence_v0_footer_comment_reply_list_response($given), "replies")
        AND $good(fn::connect_op_confluence_v0_inline_comment_list_response($given), "inline_comments")
        AND $good(fn::connect_op_confluence_v0_inline_comment_reply_list_response($given), "replies")
        AND $good(fn::connect_op_confluence_v0_page_footer_comment_list_response($given), "footer_comments")
        AND $good(fn::connect_op_confluence_v0_page_inline_comment_list_response($given), "inline_comments")
        AND $good(fn::connect_op_confluence_v0_database_descendant_list_response($given), "descendants")
        AND $good(fn::connect_op_confluence_v0_database_child_list_response($given), "children")
        AND $good(fn::connect_op_confluence_v0_embed_descendant_list_response($given), "descendants")
        AND $good(fn::connect_op_confluence_v0_embed_child_list_response($given), "children")
        AND $good(fn::connect_op_confluence_v0_folder_descendant_list_response($given), "descendants")
        AND $good(fn::connect_op_confluence_v0_folder_child_list_response($given), "children")
        AND $good(fn::connect_op_confluence_v0_whiteboard_descendant_list_response($given), "descendants")
        AND $good(fn::connect_op_confluence_v0_whiteboard_child_list_response($given), "children")
        AND $good(fn::connect_op_confluence_v0_attachment_label_list_response($given), "labels")
        AND $good(fn::connect_op_confluence_v0_blog_post_label_list_response($given), "labels")
        AND $good(fn::connect_op_confluence_v0_label_list_response($given), "labels")
        AND $good(fn::connect_op_confluence_v0_page_label_list_response($given), "labels")
        AND $good(fn::connect_op_confluence_v0_space_content_label_list_response($given), "labels")
        AND $good(fn::connect_op_confluence_v0_space_label_list_response($given), "labels")
        AND $good(fn::connect_op_confluence_v0_label_page_list_response($given), "pages")
        AND $good(fn::connect_op_confluence_v0_page_list_response($given), "pages")
        AND $good(fn::connect_op_confluence_v0_page_descendant_list_response($given), "descendants")
        AND $good(fn::connect_op_confluence_v0_page_child_list_response($given), "children")
        AND $good(fn::connect_op_confluence_v0_space_page_list_response($given), "pages")
        AND $good(fn::connect_op_confluence_v0_content_search_response($given), "results")
        AND $good(fn::connect_op_confluence_v0_blog_post_permission_list_response($given), "permissions")
        AND $good(fn::connect_op_confluence_v0_page_permission_list_response($given), "permissions")
        AND $good(fn::connect_op_confluence_v0_attachment_property_list_response($given), "properties")
        AND $good(fn::connect_op_confluence_v0_blog_post_property_list_response($given), "properties")
        AND $good(fn::connect_op_confluence_v0_comment_property_list_response($given), "properties")
        AND $good(fn::connect_op_confluence_v0_page_property_list_response($given), "properties")
        AND $good(fn::connect_op_confluence_v0_space_property_list_response($given), "properties")
        AND $good(fn::connect_op_confluence_v0_search_response($given), "results")
        AND $good(fn::connect_op_confluence_v0_space_permission_kind_list_response($given), "permissions")
        AND $good(fn::connect_op_confluence_v0_space_role_list_response($given), "roles")
        AND $good(fn::connect_op_confluence_v0_space_list_response($given), "spaces")
        AND $good(fn::connect_op_confluence_v0_space_permission_list_response($given), "permissions")
        AND $good(fn::connect_op_confluence_v0_space_role_assignment_list_response($given), "role_assignments")
        AND $good(fn::connect_op_confluence_v0_task_list_response($given), "tasks")
        AND $good(fn::connect_op_confluence_v0_attachment_version_list_response($given), "versions")
        AND $good(fn::connect_op_confluence_v0_blog_post_like_user_list_response($given), "users")
        AND $good(fn::connect_op_confluence_v0_blog_post_version_list_response($given), "versions")
        AND $good(fn::connect_op_confluence_v0_footer_comment_like_user_list_response($given), "users")
        AND $good(fn::connect_op_confluence_v0_footer_comment_version_list_response($given), "versions")
        AND $good(fn::connect_op_confluence_v0_inline_comment_like_user_list_response($given), "users")
        AND $good(fn::connect_op_confluence_v0_inline_comment_version_list_response($given), "versions")
        AND $good(fn::connect_op_confluence_v0_page_like_user_list_response($given), "users")
        AND $good(fn::connect_op_confluence_v0_page_version_list_response($given), "versions");
};

-- test: page : liste sous le nom demandé, fin sans adresse suivante, corps illisible refusé
-- en tant que: runner
{
    LET $call = |$body: any| fn::connect_op_confluence_v0_page({ response: { status: 200, headers: {}, body: $body }, input: {}, language: "fr" }, "pages");
    RETURN ($call({ results: [{ id: "3" }], "_links": {} })).data == { output: { pages: [{ id: "3" }] } }
        AND ($call({ results: "x" })).error.code = "CONNECT_RESPONSE_INVALID";
};

-- test: erreurs : classées, texte du service jamais recopié
-- en tant que: runner
{
    LET $err = |$status: int| fn::connect_op_confluence_v0_error({ response: { status: $status, headers: { "retry-after": "2" }, body: { message: "personne@exemple.test" } }, language: "fr" }).error;
    RETURN ($err(429)).code = "CONNECT_REMOTE_RATE_LIMITED" AND ($err(429)).details.retry_after = "2"
        AND ($err(401)).code = "CONNECT_REMOTE_AUTH_FAILED" AND ($err(503)).code = "CONNECT_REMOTE_UNAVAILABLE"
        AND ($err(403)).code = "CONNECT_REMOTE_REJECTED" AND ($err(403)).details == { status: 403 };
};

-- test: page_changes : une création dite une seule fois : jamais « créé » pour une fiche déjà vue puis modifiée, « créé » pour une création modifiée entre deux passes
-- en tant que: runner
{
    LET $row = |$id: any, $made: any, $changed: any| { id: $id, title: "T", spaceId: "65", createdAt: $made, version: { number: IF $made = $changed { 1 } ELSE { 2 }, createdAt: $changed } };
    LET $read = fn::connect_op_confluence_v0_page_changes_response({ response: { status: 200, headers: {}, body: { results: [$row("1", "2026-12-01T09:00:00.000Z", "2026-12-01T10:05:00.000Z"), $row("2", "2026-12-01T10:01:00.000Z", "2026-12-01T10:05:00.000Z"), $row("3", "2026-12-01T10:00:00.000Z", "2026-12-01T10:05:00.000Z"), $row("4", "2026-12-01T10:02:00.000Z", "2026-12-01T10:02:00.000Z")], _links: {} } }, input: { cursor: "2026-12-01T10:00:00.000Z" }, page: NONE, language: "fr" });
    LET $types = object::from_entries(array::map($read.data.output.items, |$i| [string::split($i.key, "|")[0], array::last(string::split($i.type, "."))]));
    -- 1 et 3 : créées avant le curseur ou à sa date ; 2 : créée après, modifiée depuis ; 4 : jamais modifiée
    RETURN $types == { "1": "updated", "2": "created", "3": "updated", "4": "created" };
};

-- test: page_changes : une date impossible (mois 13) ou entourée d'espaces est une réponse refusée, jamais une erreur de la base
-- en tant que: runner
{
    LET $read = |$date: string| fn::connect_op_confluence_v0_page_changes_response({
        response: { status: 200, headers: {}, body: { results: [{ id: "2", title: "Compte rendu de chantier", spaceId: "65", status: "current", createdAt: "2026-01-10T08:00:00.000Z", version: { number: 3, createdAt: $date } }, { id: "1", title: "Compte rendu de chantier", spaceId: "65", status: "current", createdAt: "2026-01-10T08:00:00.000Z", version: { number: 1, createdAt: $date } }, { id: "3", title: "Compte rendu de chantier", spaceId: "65", status: "current", createdAt: "2026-01-10T08:00:00.000Z", version: { number: 2, createdAt: $date } }], _links: { next: "/wiki/api/v2/pages?limit=100&cursor=suite" } } },
        input: { cursor: "2026-01-15T10:00:00.000Z", space_id: "65" }, page: {}, language: "fr"
    });
    RETURN ($read("2026-01-15T11:00:00.000Z")).ok
        AND ($read("2026-13-15T11:00:00.000Z")).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($read(" 2026-01-15T11:00:00.000Z")).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($read("2026-01-15T11:00:00.000Z ")).error.code = "CONNECT_RESPONSE_INVALID";
};
