-- lyxal-test: assertions
-- Connecteur front (lot C7 quinquies, relation client et communication) : fonctions propres jouées
-- sous l'identité sans droits des fonctions de connecteurs (« qui suis-je » de l'entreprise du
-- jeton, erreurs) ; API « Core » de Front, jeton d'API en Bearer ou OAuth 2.0 par code,
-- listes { _pagination, _links, _results } par l'adresse _pagination.next (hôte de
-- l'entreprise sous api.frontapp.com), erreurs lues dans le statut HTTP.
-- connecteurs: front
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : en-tête, moyens, débit, essai, services, opérations, secrets et binaires écartés
-- en tant que: runner
{
    LET $pkg = fn::test_connector_front();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    RETURN $pkg.header.id = "front" AND $pkg.header.base_url = "https://api2.frontapp.com"
        AND $pkg.header.hosts == { exact: ["api2.frontapp.com", "app.frontapp.com"], suffixes: ["api.frontapp.com"] }
        AND $pkg.header.categories == ["communication"]
        AND $pkg.header.auth == [
            { kind: "bearer", apply: "bearer" },
            { kind: "oauth2_code", apply: "bearer", authorize_url: "https://app.frontapp.com/oauth/authorize", token_url: "https://app.frontapp.com/oauth/token", pkce: "none", client_auth: "client_secret_basic", scope_separator: " ", default_scopes: [] }
        ]
        AND $pkg.header.rate_limit == { per_second: 1, level: "connection" }
        AND $pkg.header.test.operation = "me_whoami" AND $pkg.header.whoami.operation = "me_whoami"
        AND $pkg.header.triggers IS NONE
        AND array::sort($pkg.header.services.id) == ["accounts", "analytics", "contacts", "conversations", "events", "inboxes", "knowledge", "messages", "planning", "settings", "team", "templates"]
        AND array::len($pkg.operations) = 227
        AND array::len(array::filter($pkg.operations, |$o| $o.effect = "read")) = 113
        AND $pkg.operations.id CONTAINSALL ["me_get", "me_whoami", "conversation_list", "conversation_search", "conversation_message_create", "channel_message_create", "contact_create", "inbox_list", "tag_create", "teammate_list", "knowledge_base_list"]
        -- Téléchargements binaires, exports d'activité, création et modification d'un canal
        -- (identifiants, adresse de rappel), groupes de contacts dépréciés : absents
        AND array::len(array::filter($pkg.operations, |$o| $o.http.path CONTAINSANY ["download", "exports", "contact_groups"])) = 0
        AND !($pkg.operations.id CONTAINSANY ["inbox_channel_create", "channel_update"])
        -- Pièces jointes et avatar binaires (multipart seulement) : aucune entrée
        AND array::len(array::filter($pkg.operations, |$o| object::keys($o.input.fields) CONTAINSANY ["attachments", "avatar", "page_token"])) = 0
        AND array::all($pkg.operations, |$o| $o.id = "me_whoami" OR $o.errors == { style: "http_status" })
        AND ($op("me_whoami")).functions == { request: true, response: true } AND ($op("me_whoami")).http IS NONE
        AND ($op("me_whoami")).input == { fields: {}, unknown_keys: "reject" }
        AND ($op("conversation_list")).pagination == { style: "next_url", next: "/_pagination/next" }
        AND ($op("conversation_list")).output == { pointer: "/_results", key: "conversations" }
        AND ($op("conversation_search")).pagination == { style: "next_url", next: "/_pagination/next" }
        AND ($op("conversation_search")).output == { pointer: "/_results", key: "conversations" };
};

-- test: opérations déclarées : conversations par pages, réponse, entrées refusées, erreurs
-- en tant que: runner
{
    LET $op = |$id: string| array::find(fn::test_connector_front().operations, |$o| $o.id = $id);
    LET $list = $op("conversation_list");
    LET $entries = { q: "statuses:open", limit: 2 };
    LET $next = "https://atelier.api.frontapp.com/conversations?page_token=suite";
    LET $request = fn::connect_declared_request($list, { input: $entries, config: {}, account: {}, language: "fr" });
    LET $more = fn::connect_declared_response($list, { response: { status: 200, headers: {}, body: { _pagination: { next: $next }, _links: {}, _results: [{ id: "cnv_1" }, { id: "cnv_2" }] } }, input: $entries, language: "fr" });
    LET $second = fn::connect_declared_request($list, { input: $entries, config: {}, account: {}, page: $more.data.next, language: "fr" });
    LET $last = fn::connect_declared_response($list, { response: { status: 200, headers: {}, body: { _pagination: { next: NULL }, _links: {}, _results: [{ id: "cnv_3" }] } }, input: $entries, page: $more.data.next, language: "fr" });
    LET $reply = $op("conversation_message_create");
    LET $message = { conversation_id: "cnv_1", body: "Bonjour, voici notre réponse.", to: ["destinataire@exemple.test"] };
    LET $post = fn::connect_declared_request($reply, { input: $message, config: {}, account: {}, language: "fr" });
    LET $limited = fn::connect_declared_response($list, { response: { status: 429, headers: {}, body: { _error: { status: 429, title: "Too Many Requests" } } }, input: $entries, language: "fr" });
    LET $expired = fn::connect_declared_response($list, { response: { status: 401, headers: {}, body: { _error: { status: 401, title: "Unauthenticated" } } }, input: $entries, language: "fr" });
    LET $missing = fn::connect_declared_response($reply, { response: { status: 404, headers: {}, body: { _error: { status: 404, title: "Not found" } } }, input: $message, language: "fr" });
    RETURN $request.method = "GET" AND $request.path == ["conversations"]
        AND $request.query == { q: "statuses:open", limit: "2" }
        AND fn::connect_input_check($entries, $list.input).valid
        AND !fn::connect_input_check({ limit: 101 }, $list.input).valid
        AND !fn::connect_input_check({ page_token: "suite" }, $list.input).valid
        AND $more.ok AND $more.data.output == { conversations: [{ id: "cnv_1" }, { id: "cnv_2" }] } AND $more.data.next == { url: $next }
        AND $second.url = $next AND $second.path IS NONE AND $second.query IS NONE AND $second.auth = "default"
        AND $last.ok AND $last.data.output == { conversations: [{ id: "cnv_3" }] } AND $last.data.next IS NONE
        AND $post.method = "POST" AND $post.path == ["conversations", "cnv_1", "messages"]
        AND $post.body.json == { body: "Bonjour, voici notre réponse.", to: ["destinataire@exemple.test"] }
        AND fn::connect_input_check($message, $reply.input).valid
        AND !fn::connect_input_check({ conversation_id: "cnv_1" }, $reply.input).valid
        AND !fn::connect_input_check({ conversation_id: "cnv_1", body: "x", attachments: ["YQ=="] }, $reply.input).valid
        AND !$limited.ok AND $limited.error.code = "CONNECT_REMOTE_RATE_LIMITED"
        AND !$expired.ok AND $expired.error.code = "CONNECT_REMOTE_AUTH_FAILED"
        AND !$missing.ok AND $missing.error.code = "CONNECT_REMOTE_REJECTED";
};

-- test: me_whoami : requête, compte (entreprise du jeton), libellé de repli, réponse sans identifiant, erreurs
-- en tant que: runner
{
    LET $call = |$status: int, $headers: object, $body: any| fn::connect_op_front_v0_me_whoami_response({ response: { status: $status, headers: $headers, body: $body }, input: {}, config: {}, language: "fr" });
    LET $long = string::repeat("x", 201);
    RETURN fn::connect_op_front_v0_me_whoami_request({ input: {}, config: {}, account: {}, language: "fr" })
            == { method: "GET", path: ["me"], auth: "default" }
        AND ($call(200, {}, { _links: { self: "https://atelier.api.frontapp.com/me" }, id: "cmp_k30", name: "Entreprise Exemple" })).data
            == { output: { account_id: "cmp_k30", account_label: "Entreprise Exemple" } }
        AND ($call(200, {}, { id: "cmp_k30" })).data == { output: { account_id: "cmp_k30", account_label: "cmp_k30" } }
        AND ($call(200, {}, { id: "cmp_k30", name: "" })).data.output.account_label = "cmp_k30"
        AND ($call(200, {}, { id: "cmp_k30", name: $long })).data.output.account_label = "cmp_k30"
        AND ($call(200, {}, { id: "cmp_k30", name: 12 })).data.output.account_label = "cmp_k30"
        AND ($call(200, {}, { name: "Entreprise Exemple" })).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(200, {}, { id: 30, name: "Entreprise Exemple" })).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(200, {}, { id: "cmp_k30", name: "  " })).data.output.account_label = "cmp_k30"
        AND ($call(200, {}, { id: "  " })).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(200, {}, { id: "" })).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(200, {}, { id: string::repeat("c", 129) })).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(200, {}, "")).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(204, {}, "")).error.code = "CONNECT_REMOTE_REJECTED"
        AND ($call(401, {}, { _error: { status: 401, title: "Unauthenticated" } })).error.code = "CONNECT_REMOTE_AUTH_FAILED"
        AND ($call(401, {}, { _error: { status: 401, title: "Unauthenticated" } })).error.details == { status: 401 }
        AND ($call(429, { "retry-after": "5" }, {})).error.code = "CONNECT_REMOTE_RATE_LIMITED"
        AND ($call(429, { "retry-after": "5" }, {})).error.details == { status: 429, retry_after: "5" }
        AND ($call(429, {}, {})).error.details == { status: 429 }
        AND ($call(502, {}, "")).error.code = "CONNECT_REMOTE_UNAVAILABLE"
        AND ($call(403, {}, { _error: { status: 403, title: "Forbidden" } })).error.code = "CONNECT_REMOTE_REJECTED";
};

-- test: erreurs : débit avec attente, identifiants refusés, indisponibilité, autre refus, corps jamais lu
-- en tant que: runner
{
    LET $err = |$status: int, $headers: object, $body: any| fn::connect_op_front_v0_error({ response: { status: $status, headers: $headers, body: $body }, language: "fr" }).error;
    RETURN ($err(429, { "retry-after": "12" }, {})).code = "CONNECT_REMOTE_RATE_LIMITED" AND ($err(429, { "retry-after": "12" }, {})).details == { status: 429, retry_after: "12" }
        AND ($err(429, { "retry-after": "une attente trop longue" }, {})).details == { status: 429 }
        AND ($err(401, {}, {})).code = "CONNECT_REMOTE_AUTH_FAILED" AND ($err(401, {}, {})).details == { status: 401 }
        AND ($err(500, {}, "")).code = "CONNECT_REMOTE_UNAVAILABLE"
        AND ($err(404, {}, { message: "personne@exemple.test" })).code = "CONNECT_REMOTE_REJECTED"
        AND ($err(404, {}, { message: "personne@exemple.test" })).details == { status: 404 };
};
