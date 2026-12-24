-- lyxal-test: assertions
-- Connecteur sellsy (lot C4, facturation électronique) : fonctions propres jouées sous l'identité
-- sans droits des fonctions de connecteurs (« qui suis-je » du collaborateur du jeton, erreurs de
-- Sellsy) ; en-tête (OAuth 2.0 avec PKCE, connexion d'application) ; opérations déclarées :
-- listes à crochets, pagination « seek », recherches POST lues, erreurs au pointeur.
-- connecteurs: sellsy
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : en-tête, moyens, essai et « qui suis-je », opérations déclarées
-- en tant que: runner
{
    LET $pkg = fn::test_connector_sellsy();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    RETURN $pkg.header.id = "sellsy" AND $pkg.header.base_url = "https://api.sellsy.com/v2"
        AND $pkg.header.hosts == { exact: ["api.sellsy.com", "login.sellsy.com"], suffixes: [] }
        AND $pkg.header.auth.kind == ["oauth2_code", "oauth2_client_credentials"]
        AND $pkg.header.auth[0].authorize_url = "https://login.sellsy.com/oauth2/authorization"
        AND $pkg.header.auth[0].token_url = "https://login.sellsy.com/oauth2/access-tokens"
        AND $pkg.header.auth[0].pkce = "S256" AND $pkg.header.auth[0].client_auth = "client_secret_post"
        AND $pkg.header.auth[0].default_scopes == ["staffs.read"]
        AND $pkg.header.auth[1].token_url = "https://login.sellsy.com/oauth2/access-tokens"
        AND $pkg.header.test.operation = "staff_whoami" AND $pkg.header.whoami.operation = "staff_whoami"
        AND array::len($pkg.operations) = 429
        AND $pkg.operations.id CONTAINSALL ["staff_whoami", "company_list", "company_search", "invoice_create", "invoice_validate", "credit_note_create", "opportunity_patch", "company_contact_link", "webhook_create"]
        AND array::all($pkg.operations, |$o| $o.http.base_url IS NONE)
        AND ($op("comment_list")).pagination == { style: "cursor_param", param: "offset", next: "/pagination/offset" }
        AND ($op("comment_list")).input.fields.offset IS NONE
        AND ($op("company_search")).effect = "read" AND ($op("invoice_compute")).effect = "read" AND ($op("invoice_create")).effect = "write"
        AND ($op("invoice_create")).scopes == ["invoices.write"]
        AND ($op("comment_list")).errors == { style: "json_pointer", code: "/error/context" };
};

-- test: opérations déclarées : listes à crochets, page suivante par le curseur, fin de liste, recherche POST, refus
-- en tant que: runner
{
    LET $op = |$id: string| array::find(fn::test_connector_sellsy().operations, |$o| $o.id = $id);
    LET $list = $op("comment_list");
    LET $values = { limit: 2, field: ["id", "description"], embed: ["owner"], order: "id" };
    LET $request = fn::connect_declared_request($list, { input: $values, config: {}, account: {}, language: "fr" });
    LET $second = fn::connect_declared_request($list, { input: $values, config: {}, account: {}, page: { offset: "WyIxMSJd" }, language: "fr" });
    LET $more = fn::connect_declared_response($list, { response: { status: 200, headers: {}, body: { data: [{ id: 1 }, { id: 2 }], pagination: { limit: 2, count: 2, total: 13, offset: "WyIxMSJd" } } }, input: $values, language: "fr" });
    LET $last = fn::connect_declared_response($list, { response: { status: 200, headers: {}, body: { data: [], pagination: { limit: 2, count: 0, total: 13, offset: NULL } } }, input: $values, language: "fr" });
    LET $search = fn::connect_declared_request($op("company_search"), { input: { limit: 1, filters: { name: "atelier" } }, config: {}, account: {}, language: "fr" });
    LET $patch = fn::connect_declared_request($op("opportunity_patch"), { input: { id: 12, only: ["status"], status: "won" }, config: {}, account: {}, language: "fr" });
    LET $refused = fn::connect_declared_response($list, { response: { status: 400, headers: {}, body: { error: { code: 400, message: "Bad request", context: "validation", details: {} } } }, input: {}, language: "fr" });
    RETURN $request.method = "GET" AND $request.path == ["comments"]
        AND $request.query == { limit: "2", "field[]": ["id", "description"], "embed[]": ["owner"], order: "id" }
        AND $second.query.offset = "WyIxMSJd"
        AND fn::connect_input_check($values, $list.input).valid
        AND !fn::connect_input_check({ offset: 25 }, $list.input).valid
        AND $more.ok AND $more.data.output.comments == [{ id: 1 }, { id: 2 }] AND $more.data.next == { offset: "WyIxMSJd" }
        AND $last.ok AND $last.data.next IS NONE
        AND $search.method = "POST" AND $search.path == ["companies", "search"] AND $search.query.limit = "1" AND $search.body.json.filters.name = "atelier"
        AND $patch.method = "PATCH" AND $patch.query["only[]"] == ["status"] AND $patch.body.json == { status: "won" }
        AND !$refused.ok AND $refused.error.code = "CONNECT_REMOTE_REJECTED" AND $refused.error.details.provider_code = "validation";
};

-- test: staff_whoami : requête, compte (collaborateur du jeton), réponse sans identifiant, erreurs
-- en tant que: runner
{
    LET $call = |$status: int, $headers: object, $body: any| fn::connect_op_sellsy_v0_staff_whoami_response({ response: { status: $status, headers: $headers, body: $body }, input: {}, config: {}, language: "fr" });
    RETURN fn::connect_op_sellsy_v0_staff_whoami_request({ input: {}, config: {}, account: {}, language: "fr" })
            == { method: "GET", path: ["staffs", "me"], auth: "default" }
        AND ($call(200, {}, { id: 6657, email: "personne@exemple.test", lastname: "Nom" })).data
            == { output: { account_id: "6657", account_label: "personne@exemple.test" } }
        AND ($call(200, {}, { id: 6657 })).data == { output: { account_id: "6657", account_label: "6657" } }
        AND ($call(200, {}, { email: "personne@exemple.test" })).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(200, {}, { id: "6657" })).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(200, {}, "")).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(401, {}, { error: { code: 401, message: "Unauthorized", context: "unauthorized" } })).error.code = "CONNECT_REMOTE_AUTH_FAILED"
        AND ($call(429, { "retry-after": "5" }, {})).error.details == { status: 429, retry_after: "5" }
        AND ($call(502, {}, "")).error.code = "CONNECT_REMOTE_UNAVAILABLE"
        AND ($call(403, {}, { error: { context: "forbidden" } })).error.details == { status: 403, provider_code: "forbidden" };
};

-- test: erreurs : quota avec attente, jeton refusé, indisponibilité, autre refus
-- en tant que: runner
{
    LET $err = |$status: int, $headers: object| fn::connect_op_sellsy_v0_error({ response: { status: $status, headers: $headers, body: {} }, language: "fr" }).error;
    RETURN ($err(429, { "retry-after": "30" })).code = "CONNECT_REMOTE_RATE_LIMITED" AND ($err(429, { "retry-after": "30" })).details.retry_after = "30"
        AND ($err(429, {})).details == { status: 429 }
        AND ($err(401, {})).code = "CONNECT_REMOTE_AUTH_FAILED"
        AND ($err(503, {})).code = "CONNECT_REMOTE_UNAVAILABLE"
        AND ($err(402, {})).code = "CONNECT_REMOTE_REJECTED";
};

-- test: séparateur de milliers : espace admise par la liste de Sellsy, valeur inconnue refusée ; corps d'un courriel long accepté
-- en tant que: runner
{
    LET $op = |$id: string| array::find(fn::test_connector_sellsy().operations, |$o| $o.id = $id);
    LET $check = |$id: string, $field: string, $value: any| fn::connect_input_check(object::from_entries([[$field, $value]]), {
        fields: object::from_entries([[$field, ($op($id)).input.fields[$field]]]), unknown_keys: "reject"
    }).valid;
    RETURN $check("invoice_compute", "number_format", { thousands_separator: " " }) AND !$check("invoice_compute", "number_format", { thousands_separator: "autre" })
        AND $check("email_send", "content", string::repeat("é", 100000));
};
