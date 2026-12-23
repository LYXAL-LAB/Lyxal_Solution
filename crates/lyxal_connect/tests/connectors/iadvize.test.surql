-- lyxal-test: assertions
-- Connecteur iadvize (lot C7 ter, messagerie conversationnelle) : connecteur entièrement déclaré
-- (aucune fonction propre) ; API GraphQL d'iAdvize, moyen session (adresse électronique et mot
-- de passe d'un utilisateur échangés contre un jeton de 12 heures), listes par curseur pageInfo,
-- erreurs graphql_errors.
-- connecteurs: iadvize
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : en-tête, moyen session, essai sans « qui suis-je », services et opérations
-- en tant que: runner
{
    LET $pkg = fn::test_connector_iadvize();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    RETURN $pkg.header.id = "iadvize" AND $pkg.header.base_url = "https://api.iadvize.com"
        AND $pkg.header.hosts == { exact: ["api.iadvize.com"], suffixes: [] }
        AND $pkg.header.categories == ["marketing", "communication"]
        AND $pkg.header.auth == [{ kind: "session", apply: "bearer", parts: ["username", "password"], login: { url: "https://api.iadvize.com/oauth2/token", body: { form: { grant_type: "password", username: "secret.username", password: "secret.password" } }, token: "/access_token", expires_in: "/expires_in", ttl_seconds: 43200 } }]
        AND $pkg.header.test.operation = "project_list" AND $pkg.header.whoami IS NONE
        AND $pkg.header.triggers IS NONE
        AND array::sort($pkg.header.services.id) == ["conversations", "knowledge", "messages", "projects", "routing", "users"]
        AND array::len($pkg.operations) = 55
        AND $pkg.operations.id CONTAINSALL ["project_list", "closed_conversation_list", "conversation_get", "visitor_get", "user_list", "skill_create", "routing_rule_list", "knowledge_products_upsert", "sms_outbound_message_send", "whatsapp_outbound_message_send"]
        -- Mot de passe en entrée, jeton de visiteur rendu, clé publique de la messagerie
        -- authentifiée, mutations dont les refus sont rendus dans userErrors : absents
        AND !($pkg.operations.id CONTAINSANY ["user_create", "user_update", "professional_create", "professional_update", "test_visitor_authenticate_from_credentials", "authenticated_messaging_settings_set", "professional_set_group", "user_delete", "chatbot_message_send", "visitor_anonymize"])
        AND array::all($pkg.operations, |$o| $o.http.method = "POST" AND $o.http.path == ["graphql"] AND $o.errors == { style: "graphql_errors" })
        AND array::all($pkg.operations, |$o| !string::contains($o.http.body.graphql.query, "publicKey") AND !string::contains($o.http.body.graphql.query, "accessToken") AND !string::contains(string::lowercase($o.http.body.graphql.query), "password"))
        AND array::len(array::filter($pkg.operations, |$o| $o.effect = "read")) = 31
        AND array::all(array::filter($pkg.operations, |$o| $o.effect = "read"), |$o| string::starts_with($o.http.body.graphql.query, "query "))
        AND array::all(array::filter($pkg.operations, |$o| $o.effect = "write"), |$o| string::starts_with($o.http.body.graphql.query, "mutation "))
        AND ($op("project_list")).pagination == { style: "graphql_cursor", field: "after", next: "/data/projects/pageInfo/endCursor", has_more: "/data/projects/pageInfo/hasNextPage" }
        AND ($op("project_list")).output == { pointer: "/data/projects/edges", key: "projects" };
};

-- test: opérations déclarées : visiteur, suppression d'une compétence, entrées refusées, erreurs
-- en tant que: runner
{
    LET $op = |$id: string| array::find(fn::test_connector_iadvize().operations, |$o| $o.id = $id);
    LET $visitor = $op("visitor_get");
    LET $entries = { visitor_id: "0190a2b4-7c1e-7d3a-9f00-1234567890ab" };
    LET $request = fn::connect_declared_request($visitor, { input: $entries, config: {}, account: {}, language: "fr" });
    LET $found = fn::connect_declared_response($visitor, { response: { status: 200, headers: {}, body: { data: { visitor: { id: "0190a2b4-7c1e-7d3a-9f00-1234567890ab", email: "camille@exemple.test" } } } }, input: $entries, language: "fr" });
    LET $refused = fn::connect_declared_response($visitor, { response: { status: 200, headers: {}, body: { errors: [{ message: "Forbidden", extensions: { code: "FORBIDDEN" } }] } }, input: $entries, language: "fr" });
    LET $delete = fn::connect_declared_request($op("skill_delete"), { input: { input: { skillId: 42 } }, config: {}, account: {}, language: "fr" });
    LET $expired = fn::connect_declared_response($visitor, { response: { status: 401, headers: {}, body: {} }, input: $entries, language: "fr" });
    RETURN $request.method = "POST" AND $request.path == ["graphql"]
        AND fn::connect_input_check($entries, $visitor.input).valid
        AND !fn::connect_input_check({ visitor_id: "pas-un-uuid" }, $visitor.input).valid
        AND !fn::connect_input_check({}, $visitor.input).valid
        AND $found.ok AND $found.data.output == { visitor: { id: "0190a2b4-7c1e-7d3a-9f00-1234567890ab", email: "camille@exemple.test" } }
        AND !$refused.ok
        AND $delete.method = "POST" AND $delete.path == ["graphql"]
        AND fn::connect_input_check({ input: { skillId: 42 } }, ($op("skill_delete")).input).valid
        AND !fn::connect_input_check({ input: { skillId: "x" } }, ($op("skill_delete")).input).valid
        AND !$expired.ok AND $expired.error.code = "CONNECT_REMOTE_AUTH_FAILED";
};
