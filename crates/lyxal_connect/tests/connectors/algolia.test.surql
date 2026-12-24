-- lyxal-test: assertions
-- Connecteur algolia (lot C7 sexies, prospection et recherche) : paquet entièrement déclaré,
-- sans fonction propre, joué sous l'identité sans droits des fonctions de connecteurs ; API
-- Search et Recommend de l'application (adresse à étiquette app_id), identifiant de
-- l'application et clé d'API en deux en-têtes (clé composée), recherches en POST lues comme des
-- lectures, réponses entières (pages demandées dans le corps), clés d'API jamais reprises.
-- connecteurs: algolia
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : en-tête, étiquette d'adresse, clé composée, essai, services, opérations, clés d'API écartées
-- en tant que: runner
{
    LET $pkg = fn::test_connector_algolia();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    RETURN $pkg.header.id = "algolia" AND $pkg.header.base_url = "https://{app_id}.algolia.net"
        AND $pkg.header.hosts == { exact: [], suffixes: ["algolia.net"] }
        AND $pkg.header.address_labels == { app_id: { source: "config", pipeline: [{ rule: "regex", options: { pattern: "^[a-z0-9]{4,32}$" } }] } }
        AND $pkg.header.categories == ["developer"]
        AND $pkg.header.auth == [{ kind: "composite_key", apply: "composite_key", parts: ["application_id", "api_key"], headers: [{ name: "x-algolia-application-id", template: "{application_id}" }, { name: "x-algolia-api-key", template: "{api_key}" }] }]
        AND $pkg.header.rate_limit IS NONE
        AND $pkg.header.test.operation = "index_list" AND $pkg.header.whoami IS NONE
        AND $pkg.header.triggers IS NONE
        AND array::sort($pkg.header.services.id) == ["dictionaries", "indices", "recommend", "records", "rules", "search", "synonyms"]
        AND array::len($pkg.operations) = 44
        AND array::len(array::filter($pkg.operations, |$o| $o.effect = "read")) = 21
        AND array::all($pkg.operations, |$o| $o.functions IS NONE AND $o.errors == { style: "http_status" } AND $o.pagination IS NONE)
        -- Clés d'API, journal des requêtes, sources autorisées, grappes, chemins libres : absents
        AND array::len(array::filter($pkg.operations, |$o| $o.http.path CONTAINSANY ["keys", "logs", "security", "clusters"])) = 0
        AND array::all($pkg.operations, |$o| $o.http.path[0] = "1")
        AND array::all($pkg.operations, |$o| !(object::keys($o.input.fields) CONTAINSANY ["api_key", "key", "x_algolia_api_key", "x_algolia_application_id"]))
        -- Recherches en POST : lectures ; réponses entières
        AND array::all(["index_search", "multi_search", "index_browse", "facet_value_search", "synonym_search", "rule_search", "dictionary_entry_search", "recommendation_get", "recommend_rule_search", "record_multi_get"], |$id| ($op($id)).effect = "read" AND ($op($id)).http.method = "POST")
        AND array::all(["index_search", "index_browse", "index_list", "synonym_search", "rule_search", "facet_value_search"], |$id| ($op($id)).output IS NONE)
        AND ($op("multi_search")).output == { pointer: "/results", key: "queries" }
        AND ($op("record_save")).effect = "write" AND ($op("record_save")).http.method = "PUT";
};

-- test: opérations déclarées : recherche, enregistrement, liste des index, entrées refusées, erreurs
-- en tant que: runner
{
    LET $op = |$id: string| array::find(fn::test_connector_algolia().operations, |$o| $o.id = $id);
    LET $search = $op("index_search");
    LET $query = { index_name: "produits", body: { query: "chaise", hitsPerPage: 2, page: 0 } };
    LET $request = fn::connect_declared_request($search, { input: $query, config: { app_id: "atelieressai" }, account: {}, language: "fr" });
    LET $found = fn::connect_declared_response($search, { response: { status: 200, headers: {}, body: { hits: [{ objectID: "1" }, { objectID: "2" }], nbHits: 5, page: 0, nbPages: 3, hitsPerPage: 2 } }, input: $query, language: "fr" });
    LET $save = $op("record_save");
    LET $record = { index_name: "produits", object_id: "chaise-1", body: { nom: "Chaise", prix: 49 } };
    LET $put = fn::connect_declared_request($save, { input: $record, config: { app_id: "atelieressai" }, account: {}, language: "fr" });
    LET $accepted = fn::connect_declared_response($save, { response: { status: 200, headers: {}, body: { objectID: "chaise-1", taskID: 12, updatedAt: "2026-12-24T10:00:00.000Z" } }, input: $record, language: "fr" });
    LET $list = $op("index_list");
    LET $indexes = fn::connect_declared_response($list, { response: { status: 200, headers: {}, body: { items: [{ name: "produits", entries: 5 }], nbPages: 1 } }, input: {}, language: "fr" });
    LET $limited = fn::connect_declared_response($search, { response: { status: 429, headers: {}, body: { message: "Too Many Requests", status: 429 } }, input: $query, language: "fr" });
    LET $refused = fn::connect_declared_response($search, { response: { status: 403, headers: {}, body: { message: "Invalid Application-ID or API key", status: 403 } }, input: $query, language: "fr" });
    LET $missing = fn::connect_declared_response($search, { response: { status: 404, headers: {}, body: { message: "Index produits does not exist", status: 404 } }, input: $query, language: "fr" });
    LET $down = fn::connect_declared_response($search, { response: { status: 503, headers: {}, body: "" }, input: $query, language: "fr" });
    RETURN $request.method = "POST" AND $request.path == ["1", "indexes", "produits", "query"]
        AND $request.body.json == { query: "chaise", hitsPerPage: 2, page: 0 }
        AND fn::connect_input_check($query, $search.input).valid
        AND !fn::connect_input_check({ body: { query: "chaise" } }, $search.input).valid
        AND !fn::connect_input_check({ index_name: "produits", body: {}, api_key: "x" }, $search.input).valid
        AND $found.ok AND $found.data.output == { hits: [{ objectID: "1" }, { objectID: "2" }], nbHits: 5, page: 0, nbPages: 3, hitsPerPage: 2 } AND $found.data.next IS NONE
        AND $put.method = "PUT" AND $put.path == ["1", "indexes", "produits", "chaise-1"] AND $put.body.json == { nom: "Chaise", prix: 49 }
        AND fn::connect_input_check($record, $save.input).valid
        AND !fn::connect_input_check({ index_name: "produits", object_id: "chaise-1", body: "texte" }, $save.input).valid
        AND $accepted.ok AND $accepted.data.output.taskID = 12
        AND $indexes.ok AND $indexes.data.output == { items: [{ name: "produits", entries: 5 }], nbPages: 1 }
        AND !$limited.ok AND $limited.error.code = "CONNECT_REMOTE_RATE_LIMITED"
        AND !$refused.ok AND $refused.error.code = "CONNECT_REMOTE_REJECTED"
        AND !$missing.ok AND $missing.error.code = "CONNECT_REMOTE_REJECTED"
        AND !$down.ok AND $down.error.code = "CONNECT_REMOTE_UNAVAILABLE";
};
