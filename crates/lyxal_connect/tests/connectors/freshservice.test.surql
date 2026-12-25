-- lyxal-test: assertions
-- Connecteur Freshservice (lot C11 b) : opérations déclarées jouées sous l'identité sans droits des
-- fonctions de connecteurs ; champs secrets retirés et opérations exclues.
-- connecteurs: freshservice
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : en-tête, moyen, essai, services, opérations, exclusions, secrets retirés
-- en tant que: runner
{
    LET $pkg = fn::test_connector_freshservice();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    RETURN $pkg.header.id = "freshservice" AND $pkg.header.version = "0.1.0"
        AND array::len($pkg.operations) = 166 AND array::len($pkg.header.services) = 10
        AND array::len(array::filter($pkg.operations, |$o| $o.effect = "read")) = 77
        AND $pkg.header.test.operation = "workspace_list" AND $pkg.header.whoami IS NONE
        AND $pkg.header.auth.kind == ["basic"] AND $pkg.header.address_labels.domain.source = "config"
        AND $pkg.header.hosts == { exact: [], suffixes: ["freshservice.com"] } AND $pkg.header.triggers IS NONE
        AND ($op("ticket_get")).output.redact CONTAINSALL ["attachment_url", "canonical_url", "description", "resolution_notes_html"]
        AND ($op("conversation_list")).output.redact CONTAINSALL ["attachment_url", "body"]
        AND ($op("solution_article_get")).output.redact CONTAINSALL ["attachment_url", "description"]
        AND $pkg.operations.id CONTAINSNONE ["agent_create", "agent_update", "agent_delete", "requester_forget", "attachment_get"];
};

-- test: opérations déclarées : requête, valeurs admises, pages, refus lu dans le code
-- en tant que: runner
{
    LET $op = |$id: string| array::find(fn::test_connector_freshservice().operations, |$o| $o.id = $id);
    LET $create = $op("ticket_create");
    LET $doc = { subject: "Panne", description: "<p>Écran noir</p>", status: 2, priority: 1, email: "client@exemple.test" };
    LET $sent = fn::connect_declared_request($create, { input: $doc, config: {}, account: {}, language: "fr" });
    LET $restore = fn::connect_declared_request($op("ticket_restore"), { input: { id: 7 }, config: {}, account: {}, language: "fr" });
    LET $filter = $op("ticket_filter");
    LET $refused = fn::connect_declared_response($create, { response: { status: 400, headers: {}, body: { description: "Validation failed", errors: [{ field: "email", message: "personne@exemple.test", code: "missing_field" }] } }, input: {}, language: "fr" });
    RETURN $sent.method = "POST" AND $sent.path == ["api", "v2", "tickets"] AND $sent.body.json == $doc
        -- Un corps envoyé à une remise en place serait refusé par Freshservice
        AND $restore.method = "PUT" AND $restore.body IS NONE
        AND fn::connect_input_check($doc, $create.input).valid
        AND !fn::connect_input_check(object::extend($doc, { priority: 5 }), $create.input).valid
        AND !fn::connect_input_check({ query: string::repeat("x", 513) }, $filter.input).valid
        AND $refused.error.code = "CONNECT_REMOTE_REJECTED" AND $refused.error.details.provider_code = "missing_field" AND !string::contains(<string> $refused.error.details, "personne@exemple.test");
};

-- test: recherches à 30 éléments par page : la suite est demandée au-delà de 30 résultats
-- en tant que: runner
{
    LET $op = |$id: string| array::find(fn::test_connector_freshservice().operations, |$o| $o.id = $id);
    LET $page = |$id: string, $list: string, $asked: object, $read: int, $at: any| fn::connect_declared_response($op($id), {
        response: { status: 200, headers: {}, body: object::from_entries([[$list, array::map(array::range(0, $read), |$n| { id: $n })], ["meta", { total_items: 65 }]]) },
        input: fn::connect_input_check($asked, ($op($id)).input).value, page: $at, language: "fr"
    }).data.next;
    LET $items = $op("service_item_search");
    LET $articles = $op("solution_article_search");
    LET $asked = { search_term: "écran" };
    LET $sent = fn::connect_declared_request($items, { input: $asked, config: {}, account: {}, page: { page: 2 }, language: "fr" });
    RETURN $page("service_item_search", "service_items", $asked, 30, NONE) == { page: 2 }
        AND $page("service_item_search", "service_items", $asked, 30, { page: 2 }) == { page: 3 }
        AND $page("service_item_search", "service_items", $asked, 5, { page: 3 }) IS NONE
        AND $sent.query == { search_term: "écran", page: "2" }
        AND !fn::connect_input_check({ search_term: "écran", per_page: 100 }, $items.input).valid
        AND $page("solution_article_search", "articles", $asked, 30, NONE) == { page: 2 }
        AND $page("solution_article_search", "articles", $asked, 30, { page: 2 }) == { page: 3 }
        AND $page("solution_article_search", "articles", $asked, 5, { page: 3 }) IS NONE
        AND fn::connect_input_check({ search_term: "écran", per_page: 30 }, $articles.input).valid
        AND !fn::connect_input_check({ search_term: "écran", per_page: 31 }, $articles.input).valid
        AND fn::connect_input_check({ query: "status:2", per_page: 100 }, ($op("ticket_filter")).input).valid;
};
