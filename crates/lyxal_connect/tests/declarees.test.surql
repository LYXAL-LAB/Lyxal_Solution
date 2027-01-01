-- lyxal-test: assertions
-- Opérations déclarées (décision L33) : fonctions du module fn::connect_declared_request et
-- fn::connect_declared_response, jouées sous l'identité sans droits des fonctions de connecteurs
-- (comme l'accès lyxal_connect_runner de ConnectorRunner). Chaque forme de liaison (entrées,
-- configuration, compte, page, littéral échappé, valeur absente), chaque corps (json, form,
-- encodeur), en-têtes JSON, chaque style de pagination et d'erreur, sortie au pointeur, Unicode.
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: liaisons : chemins, littéraux, littéral échappé, valeur absente
-- en tant que: runner
{
    LET $p = { input: { id: "c-1", n: 3, nested: { a: "x" } }, config: { region: "eu" }, account: { id: "acc" }, page: { cursor: "k" } };
    RETURN fn::connect_declared_bind("input.id", $p) = "c-1" AND fn::connect_declared_bind("input.nested.a", $p) = "x"
        AND fn::connect_declared_bind("config.region", $p) = "eu" AND fn::connect_declared_bind("account.id", $p) = "acc"
        AND fn::connect_declared_bind("page.cursor", $p) = "k" AND fn::connect_declared_bind("input.absent", $p) IS NONE
        AND fn::connect_declared_bind("input.id.trop", $p) IS NONE
        AND fn::connect_declared_bind("application/json", $p) = "application/json"
        AND fn::connect_declared_bind({ "$value": "input.id" }, $p) = "input.id"
        AND fn::connect_declared_bind(42, $p) = 42 AND fn::connect_declared_bind("secret.x", $p) = "secret.x";
};

-- test: textes : booléens, entiers, décimaux sans suffixe, listes, absents
-- en tant que: runner
RETURN fn::connect_declared_text(true) = "true" AND fn::connect_declared_text(20) = "20" AND fn::connect_declared_text(1.5) = "1.5"
    AND fn::connect_declared_text(["a", 2, NONE]) == ["a", "2"] AND fn::connect_declared_text(NONE) IS NONE AND fn::connect_declared_text(NULL) IS NONE
    AND fn::connect_declared_text("é") = "é" AND fn::connect_declared_text({ a: 1 }) == { a: 1 }
    AND fn::connect_declared_fields({ a: "input.a", b: "input.absent", c: true }, { input: { a: 7 } }) == { a: "7", c: "true" }
    AND fn::connect_declared_compact({ a: 1, b: NONE }) == { a: 1 };

-- test: gabarits : niveaux imbriqués, listes, valeurs absentes omises, valeur liée gardée telle quelle, profondeur bornée
-- en tant que: runner
{
    LET $p = { input: { a: "x", meta: { "input.b": "pas un gabarit" } } };
    RETURN fn::connect_declared_template({ a: "input.a", b: { c: "input.absent", d: ["input.a", 1, "input.absent"] }, m: "input.meta", l: { "$value": { k: "input.a" } } }, $p, 0)
            == { a: "x", b: { d: ["x", 1] }, m: { "input.b": "pas un gabarit" }, l: { k: "input.a" } }
        AND fn::connect_declared_template("input.a", $p, 9) IS NONE
        -- Objet facultatif : omis quand il reste vide, rempli sinon ; un objet ordinaire reste, même vide
        AND fn::connect_declared_template({ data: { type: "x", r: { "$optional": { c: "input.absent" } }, o: { c: "input.absent" } } }, $p, 0) == { data: { type: "x", o: {} } }
        AND fn::connect_declared_template({ r: { "$optional": { a: "input.a", c: "input.absent" } } }, $p, 0) == { r: { a: "x" } }
        AND fn::connect_declared_template({ r: { "$optional": { n: { "$optional": { c: "input.absent" } } } } }, $p, 0) == {};
};

-- test: pointeurs JSON (RFC 6901) et en-tête Link
-- en tant que: runner
{
    LET $doc = { data: [{ id: "a" }, { id: "b" }], "a/b": { "c~d": 1 }, "@odata.nextLink": "https://graph.test/next" };
    RETURN fn::connect_declared_pointer($doc, "/data/-1/id") = "b" AND fn::connect_declared_pointer($doc, "/data/0/id") = "a"
        AND fn::connect_declared_pointer($doc, "/a~1b/c~0d") = 1 AND fn::connect_declared_pointer($doc, "/data/x") IS NONE
        AND fn::connect_declared_pointer($doc, "/data/9/id") IS NONE AND fn::connect_declared_pointer($doc, "") == $doc
        AND fn::connect_declared_pointer($doc, "/@odata.nextLink") = "https://graph.test/next"
        AND fn::connect_declared_link_next('<https://api.test/p?page=2>; rel="next", <https://api.test/p?page=9>; rel="last"') = "https://api.test/p?page=2"
        AND fn::connect_declared_link_next('<https://api.test/p?page=9>; rel="last"') IS NONE AND fn::connect_declared_link_next(NONE) IS NONE;
};

-- test: requête : méthode, segments, paramètres, en-têtes, en-têtes JSON, corps JSON, auth
-- en tant que: runner
{
    LET $op = { http: {
        method: "POST", path: ["accounts", "account.id", "files", { "$value": "input.id" }], query: { limit: "input.limit", absent: "input.absent", flag: true },
        headers: { accept: "application/json", "x-region": "config.region" }, json_headers: { "x-arg": { path: "input.path", mode: { "$value": "raw" } } },
        body: { json: { name: "input.name", tags: ["input.tag"], none: "input.absent" } }, auth: "none"
    } };
    LET $p = { input: { limit: 20, path: "/Devis été.pdf", name: "Devis", tag: "btp" }, config: { region: "eu" }, account: { id: "acc-1" }, language: "fr" };
    RETURN fn::connect_declared_request($op, $p) == {
        method: "POST", path: ["accounts", "acc-1", "files", "input.id"], query: { limit: "20", flag: "true" },
        headers: { accept: "application/json", "x-region": "eu" }, json_headers: { "x-arg": { path: "/Devis été.pdf", mode: "raw" } },
        body: { json: { name: "Devis", tags: ["btp"] } }, auth: "none"
    };
};

-- test: requête : formulaire, encodeur nommé, segment absent laissé au contrôle de Rust
-- en tant que: runner
RETURN fn::connect_declared_request({ http: { method: "POST", path: ["customers"], body: { form: { email: "input.email", days: "input.days", none: "input.absent" } } } }, { input: { email: "a@b.fr", days: 30 } }).body == { form: { email: "a@b.fr", days: "30" } }
    AND fn::connect_declared_request({ http: { method: "POST", path: ["files"], body: { encoder: "multipart_form_data", value: { fields: { purpose: "input.purpose" }, file: { field: "file", content_base64: "input.content" } } } } }, { input: { purpose: "doc", content: "AA==" } }).body
        == { encoder: "multipart_form_data", value: { fields: { purpose: "doc" }, file: { field: "file", content_base64: "AA==" } } }
    AND !type::is_string(fn::connect_declared_request({ http: { method: "GET", path: ["items", "input.id"] } }, { input: {} }).path[1])
    AND fn::connect_declared_body(NONE, {}, NONE) IS NONE;

-- test: requête : adresse de base propre à l'opération, recopiée telle quelle, absente sinon
-- en tant que: runner
RETURN fn::connect_declared_request({ http: { method: "GET", base_url: "https://places.googleapis.com/v1", path: ["places", "input.id"] } }, { input: { id: "p-1" } })
        == { method: "GET", base_url: "https://places.googleapis.com/v1", path: ["places", "p-1"], query: {}, headers: {}, auth: "default" }
    AND fn::connect_declared_request({ http: { method: "GET", path: ["items"] } }, { input: {} }).base_url IS NONE;

-- test: requête : segment composé (identifiant suivi d'une action), partie absente
-- en tant que: runner
RETURN fn::connect_declared_request({ http: { method: "POST", path: ["spreadsheets", { join: ["input.id", ":batchUpdate"] }] } }, { input: { id: "s 1" } }).path
        == ["spreadsheets", "s 1:batchUpdate"]
    AND fn::connect_declared_segment({ join: ["input.n", ":wait"] }, { input: { n: 7 } }) = "7:wait"
    AND fn::connect_declared_segment({ join: ["input.absent", ":cancel"] }, { input: {} }) IS NONE;

-- test: requête de la page suivante : paramètre, champ du corps, adresse complète
-- en tant que: runner
{
    LET $page = |$style: object, $page: any| fn::connect_declared_request({ http: { method: "POST", path: ["list"], query: { q: "input.q" }, body: { json: { q: "input.q" } } }, pagination: $style }, { input: { q: "x" }, page: $page });
    RETURN ($page({ style: "cursor_param", param: "starting_after", next: "/data/-1/id" }, { starting_after: "cus_9" })).query == { q: "x", starting_after: "cus_9" }
        AND ($page({ style: "page_token", param: "pageToken", next: "/nextPageToken" }, { pageToken: "t2" })).query == { q: "x", pageToken: "t2" }
        AND ($page({ style: "offset_limit", param: "offset", size: 2 }, { offset: 4 })).query == { q: "x", offset: "4" }
        AND ($page({ style: "page_number", param: "page", size: 2 }, { page: 3 })).query == { q: "x", page: "3" }
        AND ($page({ style: "body_cursor", field: "start_cursor", next: "/next_cursor" }, { start_cursor: "n2" })).body == { json: { q: "x", start_cursor: "n2" } }
        AND $page({ style: "next_url", next: "/next" }, { url: "https://api.test/list?p=2" }) == { method: "POST", headers: {}, auth: "default", url: "https://api.test/list?p=2", body: { json: { q: "x" } } }
        AND ($page({ style: "link_header" }, { url: "https://api.test/list?p=3" })).url = "https://api.test/list?p=3"
        AND ($page({ style: "cursor_param", param: "starting_after", next: "/x" }, NONE)).query == { q: "x" };
};

-- test: réponse : sortie au pointeur sous une clé, corps entier, pointeur sans valeur, corps vide
-- en tant que: runner
{
    LET $ok = |$op: object, $body: any| fn::connect_declared_response($op, { response: { status: 200, headers: {}, body: $body }, input: {}, language: "fr" });
    RETURN ($ok({ output: { pointer: "/data", key: "customers" } }, { data: [{ id: "a" }] })).data == { output: { customers: [{ id: "a" }] } }
        AND ($ok({}, { id: "f1", name: "Devis.pdf" })).data == { output: { id: "f1", name: "Devis.pdf" } }
        AND ($ok({ output: { pointer: "/data" } }, {})).error.code == "CONNECT_RESPONSE_INVALID"
        AND ($ok({}, NONE)).data == { output: NONE }
        AND ($ok({ output: { pointer: "/nom" } }, { nom: "Société Générale — été" })).data.output = "Société Générale — été";
};

-- test: pages suivantes : curseur et has_more, jeton, adresse, en-tête Link, décalage et numéro (page pleine), champ du corps, suite
-- en tant que: runner
{
    LET $next = |$pagination: object, $body: any, $headers: object, $page: any, $input: object| fn::connect_declared_response({ pagination: $pagination, output: { pointer: "/items" } }, { response: { status: 200, headers: $headers, body: $body }, input: $input, page: $page, language: "fr" }).data.next;
    LET $items = { items: [1, 2], cursor: "c2", more: true, token: "t2", link: "https://api.test/next" };
    RETURN $next({ style: "cursor_param", param: "starting_after", next: "/items/-1", has_more: "/more" }, $items, {}, NONE, {}) == { starting_after: "2" }
        AND $next({ style: "cursor_param", param: "starting_after", next: "/items/-1", has_more: "/more" }, object::extend($items, { more: false }), {}, NONE, {}) IS NONE
        AND $next({ style: "page_token", param: "pageToken", next: "/token" }, $items, {}, NONE, {}) == { pageToken: "t2" }
        AND $next({ style: "page_token", param: "pageToken", next: "/token" }, object::extend($items, { token: "" }), {}, NONE, {}) IS NONE
        AND $next({ style: "next_url", next: "/link" }, $items, {}, NONE, {}) == { url: "https://api.test/next" }
        AND $next({ style: "link_header" }, $items, { link: '<https://api.test/p2>; rel="next"' }, NONE, {}) == { url: "https://api.test/p2" }
        AND $next({ style: "offset_limit", param: "offset", size: "input.limit" }, $items, {}, { offset: 4 }, { limit: 2 }) == { offset: 6 }
        AND $next({ style: "offset_limit", param: "offset", size: "input.limit" }, $items, {}, NONE, { limit: 5 }) IS NONE
        AND $next({ style: "page_number", param: "page", size: 2 }, $items, {}, NONE, {}) == { page: 2 }
        AND $next({ style: "page_number", param: "page", size: 2, start: 0 }, $items, {}, { page: 4 }, {}) == { page: 5 }
        AND $next({ style: "body_cursor", field: "start_cursor", next: "/cursor" }, $items, {}, NONE, {}) == { start_cursor: "c2" }
        AND $next({ style: "continue_operation", operation: "suite", next: "/cursor", has_more: "/more" }, $items, {}, NONE, {}) == { cursor: "c2" }
        AND $next({ style: "none" }, $items, {}, NONE, {}) IS NONE
        AND fn::connect_declared_next(NONE, { response: { body: {} } }, NONE) IS NONE;
};

-- test: pages suivantes : le départ donné en entrée (décalage ou numéro lié au paramètre de page) est gardé, puis la page reçue l'emporte
-- en tant que: runner
{
    LET $next = |$pagination: object, $query: object, $page: any, $input: object| fn::connect_declared_response({ http: { method: "GET", query: $query }, pagination: $pagination, output: { pointer: "/items" } }, { response: { status: 200, headers: {}, body: { items: [1, 2] } }, input: $input, page: $page, language: "fr" }).data.next;
    RETURN $next({ style: "offset_limit", param: "offset", size: "input.limit" }, { offset: "input.offset", limit: "input.limit" }, NONE, { offset: 50, limit: 2 }) == { offset: 52 }
        AND $next({ style: "offset_limit", param: "offset", size: "input.limit" }, { offset: "input.offset", limit: "input.limit" }, { offset: 52 }, { offset: 50, limit: 2 }) == { offset: 54 }
        AND $next({ style: "offset_limit", param: "offset", size: "input.limit" }, { offset: "input.offset", limit: "input.limit" }, NONE, { limit: 2 }) == { offset: 2 }
        AND $next({ style: "page_number", param: "pageIndex", size: 2 }, { pageIndex: "input.page_index" }, NONE, { page_index: 7 }) == { pageIndex: 8 }
        AND $next({ style: "page_number", param: "pageIndex", size: 2 }, { pageIndex: "input.page_index" }, { pageIndex: 8 }, { page_index: 7 }) == { pageIndex: 9 }
        AND $next({ style: "page_number", param: "page", size: 2, start: 0 }, { q: "input.q" }, NONE, { q: "x" }) == { page: 1 };
};

-- test: erreurs, style http_status : identifiants refusés, débit avec Retry-After, indisponibilité, refus
-- en tant que: runner
{
    LET $fail = |$status: int, $headers: object, $body: any| fn::connect_declared_failure({ style: "http_status" }, { status: $status, headers: $headers, body: $body });
    RETURN $fail(200, {}, {}) IS NONE AND $fail(204, {}, NONE) IS NONE
        AND $fail(401, {}, {}) == { code: "CONNECT_REMOTE_AUTH_FAILED", details: { status: 401 } }
        AND $fail(429, { "retry-after": "7" }, {}) == { code: "CONNECT_REMOTE_RATE_LIMITED", details: { status: 429, retry_after: "7" } }
        AND ($fail(503, {}, "panne")).code = "CONNECT_REMOTE_UNAVAILABLE" AND ($fail(404, {}, {})).code = "CONNECT_REMOTE_REJECTED"
        AND fn::connect_declared_response({}, { response: { status: 404, headers: {}, body: {} }, language: "en" }).error.code = "CONNECT_REMOTE_REJECTED";
};

-- test: erreurs des styles des fournisseurs : Stripe, Google, Microsoft Graph, Slack, GraphQL, pointeur déclaré
-- en tant que: runner
{
    LET $fail = |$errors: object, $status: int, $body: any| fn::connect_declared_failure($errors, { status: $status, headers: {}, body: $body });
    RETURN $fail({ style: "stripe" }, 400, { error: { type: "invalid_request_error", param: "email", code: "email_invalid" } }) == { code: "CONNECT_INPUT_INVALID", details: { status: 400, provider_code: "email_invalid", param: "email" } }
        AND $fail({ style: "stripe" }, 402, { error: { type: "card_error" } }) == { code: "CONNECT_REMOTE_REJECTED", details: { status: 402, provider_code: "card_error" } }
        AND ($fail({ style: "google" }, 403, { error: { errors: [{ reason: "insufficientPermissions" }] } })).code = "CONNECT_SCOPE_MISSING"
        AND ($fail({ style: "google" }, 403, { error: { errors: [{ reason: "userRateLimitExceeded" }] } })).code = "CONNECT_REMOTE_RATE_LIMITED"
        AND ($fail({ style: "google" }, 404, { error: { status: "NOT_FOUND" } })).details.provider_code = "NOT_FOUND"
        AND ($fail({ style: "graph" }, 403, { error: { code: "ErrorAccessDenied" } })).code = "CONNECT_SCOPE_MISSING"
        AND $fail({ style: "slack_ok" }, 200, { ok: true }) IS NONE
        AND ($fail({ style: "slack_ok" }, 200, { ok: false, error: "invalid_auth" })).code = "CONNECT_REMOTE_AUTH_FAILED"
        AND ($fail({ style: "slack_ok" }, 200, { ok: false, error: "missing_scope" })).code = "CONNECT_SCOPE_MISSING"
        AND ($fail({ style: "slack_ok" }, 200, { ok: false, error: "ratelimited" })).code = "CONNECT_REMOTE_RATE_LIMITED"
        AND $fail({ style: "slack_ok" }, 200, { ok: false, error: "channel_not_found" }) == { code: "CONNECT_REMOTE_REJECTED", details: { status: 200, provider_code: "channel_not_found" } }
        AND $fail({ style: "graphql_errors" }, 200, { data: {} }) IS NONE
        AND ($fail({ style: "graphql_errors" }, 200, { errors: [{ extensions: { code: "THROTTLED" } }] })).code = "CONNECT_REMOTE_RATE_LIMITED"
        AND ($fail({ style: "graphql_errors" }, 200, { errors: [{ extensions: { code: "UNAUTHENTICATED" } }] })).code = "CONNECT_REMOTE_AUTH_FAILED"
        AND $fail({ style: "graphql_errors" }, 200, { errors: [{ message: "Access denied", extensions: { code: "ACCESS_DENIED" } }] }) == { code: "CONNECT_SCOPE_MISSING", details: { status: 200, provider_code: "ACCESS_DENIED" } }
        AND $fail({ style: "json_pointer", code: "/fault/code" }, 422, { fault: { code: 17 } }) == { code: "CONNECT_REMOTE_REJECTED", details: { status: 422, provider_code: "17" } };
};

-- test: erreurs, style github : débit en 403 ou 429 (x-ratelimit-remaining à 0, Retry-After, attente tirée de x-ratelimit-reset), validation 422, refus
-- en tant que: runner
{
    LET $fail = |$status: int, $headers: object, $body: any| fn::connect_declared_failure({ style: "github" }, { status: $status, headers: $headers, body: $body });
    LET $reset = <string> (time::unix(time::now()) + 120);
    LET $limited = $fail(403, { "x-ratelimit-remaining": "0", "x-ratelimit-reset": $reset }, { message: "API rate limit exceeded" });
    RETURN $fail(200, {}, {}) IS NONE
        AND $limited.code = "CONNECT_REMOTE_RATE_LIMITED"
        AND <int> $limited.details.retry_after >= 110 AND <int> $limited.details.retry_after <= 120
        AND $fail(403, { "retry-after": "60" }, { message: "secondary rate limit" }) == { code: "CONNECT_REMOTE_RATE_LIMITED", details: { status: 403, retry_after: "60" } }
        AND $fail(429, { "x-ratelimit-reset": "1" }, {}) == { code: "CONNECT_REMOTE_RATE_LIMITED", details: { status: 429, retry_after: "1" } }
        AND $fail(403, { "x-ratelimit-remaining": "4999" }, { message: "Resource not accessible by integration" }) == { code: "CONNECT_REMOTE_REJECTED", details: { status: 403 } }
        AND $fail(422, {}, { message: "Validation Failed", errors: [{ resource: "Issue", field: "title", code: "missing_field" }] }) == { code: "CONNECT_INPUT_INVALID", details: { status: 422, provider_code: "missing_field", param: "title" } }
        AND $fail(422, {}, { message: "Validation Failed", errors: [{ code: "custom", message: "déjà pris" }] }) == { code: "CONNECT_REMOTE_REJECTED", details: { status: 422, provider_code: "custom" } }
        AND ($fail(401, {}, { message: "Bad credentials" })).code = "CONNECT_REMOTE_AUTH_FAILED"
        AND ($fail(502, {}, {})).code = "CONNECT_REMOTE_UNAVAILABLE";
};

-- test: erreurs, styles meta (WhatsApp Business : code de error) et hubspot (category) : débit, jeton refusé, portée manquante, refus
-- en tant que: runner
{
    LET $fail = |$style: string, $status: int, $body: any| fn::connect_declared_failure({ style: $style }, { status: $status, headers: {}, body: $body });
    RETURN $fail("meta", 400, { error: { message: "Invalid OAuth access token", type: "OAuthException", code: 190 } }) == { code: "CONNECT_REMOTE_AUTH_FAILED", details: { status: 400, provider_code: "190" } }
        AND ($fail("meta", 400, { error: { code: 131056 } })).code = "CONNECT_REMOTE_RATE_LIMITED"
        AND ($fail("meta", 400, { error: { code: 80007 } })).code = "CONNECT_REMOTE_RATE_LIMITED"
        AND ($fail("meta", 403, { error: { code: 10 } })).code = "CONNECT_SCOPE_MISSING"
        AND ($fail("meta", 403, { error: { code: 200 } })).code = "CONNECT_SCOPE_MISSING"
        AND $fail("meta", 400, { error: { code: 100 } }) == { code: "CONNECT_REMOTE_REJECTED", details: { status: 400, provider_code: "100" } }
        AND ($fail("meta", 503, { error: { code: 2 } })).code = "CONNECT_REMOTE_UNAVAILABLE"
        AND ($fail("hubspot", 429, { status: "error", category: "RATE_LIMITS" })).code = "CONNECT_REMOTE_RATE_LIMITED"
        AND ($fail("hubspot", 401, { status: "error", category: "INVALID_AUTHENTICATION" })).code = "CONNECT_REMOTE_AUTH_FAILED"
        AND $fail("hubspot", 403, { status: "error", category: "MISSING_SCOPES" }) == { code: "CONNECT_SCOPE_MISSING", details: { status: 403, provider_code: "MISSING_SCOPES" } }
        AND $fail("hubspot", 400, { status: "error", category: "VALIDATION_ERROR" }) == { code: "CONNECT_REMOTE_REJECTED", details: { status: 400, provider_code: "VALIDATION_ERROR" } };
};

-- test: GraphQL (décision L44) : document littéral, variables liées (absentes omises), nom d'opération, curseur dans les variables
-- en tant que: runner
{
    LET $op = { http: { method: "POST", path: ["graphql.json"], body: { graphql: { query: "query P($first: Int!, $after: String) { products(first: $first, after: $after) { nodes { id } } }", variables: { first: "input.first", filter: "input.absent", tags: ["input.tag"] }, operation_name: "P" } } }, pagination: { style: "graphql_cursor", field: "after", next: "/data/products/pageInfo/endCursor" } };
    LET $first = fn::connect_declared_request($op, { input: { first: 10, tag: "été" } });
    LET $second = fn::connect_declared_request($op, { input: { first: 10 }, page: { after: "c2" } });
    RETURN $first.body == { json: { query: "query P($first: Int!, $after: String) { products(first: $first, after: $after) { nodes { id } } }", variables: { first: 10, tags: ["été"] }, operationName: "P" } }
        AND $second.body.json.variables == { first: 10, tags: [], after: "c2" }
        AND fn::connect_declared_request({ http: { method: "POST", path: ["graphql"], body: { graphql: { query: "{ shop { id } }" } } } }, { input: {} }).body == { json: { query: "{ shop { id } }", variables: {} } }
        AND fn::connect_declared_body({ graphql: { query: "query { a }", variables: { input: "input.x" } } }, { input: { x: "input.y" } }, NONE) == { json: { query: "query { a }", variables: { input: "input.y" } } };
};

-- test: GraphQL : page suivante par pageInfo (hasNextPage, endCursor), dernière page
-- en tant que: runner
{
    LET $pagination = { style: "graphql_cursor", field: "after", next: "/data/products/pageInfo/endCursor", has_more: "/data/products/pageInfo/hasNextPage" };
    LET $read = |$info: object| fn::connect_declared_response({ pagination: $pagination, output: { pointer: "/data/products/nodes", key: "products" }, errors: { style: "graphql_errors" } }, { response: { status: 200, headers: {}, body: { data: { products: { nodes: [{ id: "p1" }], pageInfo: $info } } } }, input: {}, language: "fr" });
    RETURN ($read({ hasNextPage: true, endCursor: "c2" })).data == { output: { products: [{ id: "p1" }] }, next: { after: "c2" } }
        AND ($read({ hasNextPage: false, endCursor: "c3" })).data == { output: { products: [{ id: "p1" }] } };
};

-- test: GraphQL : erreurs d'utilisateur d'une mutation (userErrors), débit calculé par le coût, refus du document
-- en tant que: runner
{
    LET $errors = { style: "graphql_errors", user_errors: "/data/productCreate/userErrors" };
    LET $fail = |$status: int, $headers: object, $body: any| fn::connect_declared_failure($errors, { status: $status, headers: $headers, body: $body });
    LET $throttled = { errors: [{ message: "Throttled", extensions: { code: "THROTTLED" } }], extensions: { cost: { requestedQueryCost: 201, throttleStatus: { maximumAvailable: 1000, currentlyAvailable: 2, restoreRate: 50 } } } };
    RETURN $fail(200, {}, { data: { productCreate: { product: { id: "p1" }, userErrors: [] } } }) IS NONE
        AND $fail(200, {}, { data: { productCreate: { product: NULL, userErrors: [{ field: ["title"], message: "Title can't be blank", code: "BLANK" }] } } })
            == { code: "CONNECT_REMOTE_REJECTED", details: { status: 200, provider_code: "BLANK" } }
        AND $fail(200, {}, { data: { productCreate: { userErrors: [{ field: ["title"], message: "x" }] } } }) == { code: "CONNECT_REMOTE_REJECTED", details: { status: 200 } }
        AND $fail(200, {}, $throttled) == { code: "CONNECT_REMOTE_RATE_LIMITED", details: { status: 200, provider_code: "THROTTLED", retry_after: 4 } }
        AND ($fail(200, { "retry-after": "9" }, $throttled)).details.retry_after = "9"
        AND ($fail(200, {}, { errors: [{ message: "Field 'x' doesn't exist", extensions: { code: "undefinedField" } }] })).code = "CONNECT_REMOTE_REJECTED"
        AND fn::connect_declared_response({ errors: $errors, output: { pointer: "/data/productCreate/product" } }, { response: { status: 200, headers: {}, body: { data: { productCreate: { product: NULL, userErrors: [{ code: "TAKEN" }] } } } }, input: {}, language: "en" }).error.code = "CONNECT_REMOTE_REJECTED";
};

-- test: GraphQL : membre rendu d'une union (rejection) : succès rendu, rejet typé en refus avec le nom du type, jamais son libellé
-- en tant que: runner
{
    LET $errors = { style: "graphql_errors", rejection: { pointer: "/data/closeAccount", success: ["CloseAccountSuccessPayload", "CloseAccountConsentPending"] } };
    LET $fail = |$status: int, $body: any| fn::connect_declared_failure($errors, { status: $status, headers: {}, body: $body });
    LET $read = |$body: any| fn::connect_declared_response({ errors: $errors, output: { pointer: "/data/closeAccount/consent", key: "consent" } }, { response: { status: 200, headers: {}, body: $body }, input: {}, language: "fr" });
    LET $rejected = { data: { closeAccount: { __typename: "AccountNotFoundRejection", message: "Compte de Camille Martin introuvable" } } };
    RETURN $fail(200, { data: { closeAccount: { __typename: "CloseAccountSuccessPayload", consent: { id: "c1" } } } }) IS NONE
        AND $fail(200, { data: { closeAccount: { __typename: "CloseAccountConsentPending" } } }) IS NONE
        AND $fail(200, $rejected) == { code: "CONNECT_REMOTE_REJECTED", details: { status: 200, provider_code: "AccountNotFoundRejection" } }
        -- Nom qui n'est pas un nom de type GraphQL : refus sans code du fournisseur
        AND $fail(200, { data: { closeAccount: { __typename: "Compte de Camille Martin" } } }) == { code: "CONNECT_REMOTE_REJECTED", details: { status: 200 } }
        -- Sans type lisible (résultat nul, absent, liste, type non textuel) : aucun rejet lu, la sortie décide
        AND $fail(200, { data: { closeAccount: NULL } }) IS NONE
        AND $fail(200, { data: {} }) IS NONE
        AND $fail(200, { data: { closeAccount: [{ __typename: "AccountNotFoundRejection" }] } }) IS NONE
        AND $fail(200, { data: { closeAccount: { __typename: 4 } } }) IS NONE
        -- Erreurs GraphQL et statuts HTTP : règles ordinaires du style, avant le membre rendu
        AND $fail(200, { errors: [{ message: "x", extensions: { code: "UNAUTHENTICATED" } }], data: { closeAccount: { __typename: "ForbiddenRejection" } } }) == { code: "CONNECT_REMOTE_AUTH_FAILED", details: { status: 200, provider_code: "UNAUTHENTICATED" } }
        AND ($fail(503, $rejected)).code = "CONNECT_REMOTE_UNAVAILABLE"
        -- Sans rejection déclarée : le type rendu n'est pas lu
        AND fn::connect_declared_failure({ style: "graphql_errors" }, { status: 200, headers: {}, body: $rejected }) IS NONE
        AND $read({ data: { closeAccount: { __typename: "CloseAccountSuccessPayload", consent: { id: "c1" } } } }) == fn::result_ok({ output: { consent: { id: "c1" } } })
        AND ($read($rejected)).error.code = "CONNECT_REMOTE_REJECTED"
        AND ($read($rejected)).error.details == { status: 200, provider_code: "AccountNotFoundRejection" }
        AND ($read({ data: { closeAccount: NULL } })).error.code = "CONNECT_RESPONSE_INVALID";
};

-- test: pages suivantes sous un total déclaré : numéro de page (pages lues fois leur taille), décalage (décalage plus éléments), total illisible
-- en tant que: runner
{
    LET $read = |$pagination: object, $query: object, $body: any, $page: any, $input: object| fn::connect_declared_response({ http: { method: "GET", query: $query }, pagination: $pagination, output: { pointer: "/data" } }, { response: { status: 200, headers: {}, body: $body }, input: $input, page: $page, language: "fr" }).data.next;
    LET $pages = { style: "page_number", param: "page", size: "input.page_size", total: "/meta/pagination/total" };
    LET $query = { page: "input.page", page_size: "input.page_size" };
    LET $body = |$count: int, $total: any| { data: array::range(0, $count), meta: { pagination: { total: $total } } };
    LET $offsets = { style: "offset_limit", param: "offset", size: "input.fetch", total: "/totalResults" };
    RETURN $read($pages, $query, $body(20, 41), NONE, { page_size: 20 }) == { page: 2 }
        AND $read($pages, $query, $body(20, 41), { page: 2 }, { page_size: 20 }) == { page: 3 }
        -- Dernière page : total atteint, même par une page pleine (40 éléments en deux pages de 20)
        AND $read($pages, $query, $body(1, 41), { page: 3 }, { page_size: 20 }) IS NONE
        AND $read($pages, $query, $body(20, 40), { page: 2 }, { page_size: 20 }) IS NONE
        -- Page incomplète avant le total (taille plafonnée par le fournisseur) : la suite continue
        AND $read($pages, $query, $body(10, 41), NONE, { page_size: 20 }) == { page: 2 }
        -- Départ donné en entrée : les pages se comptent depuis la première page de la liste
        AND $read($pages, $query, $body(20, 41), NONE, { page: 2, page_size: 20 }) == { page: 3 }
        AND $read($pages, $query, $body(1, 41), NONE, { page: 3, page_size: 20 }) IS NONE
        AND $read(object::extend($pages, { start: 0 }), $query, $body(20, 41), { page: 1 }, { page_size: 20 }) == { page: 2 }
        AND $read(object::extend($pages, { start: 0 }), $query, $body(1, 41), { page: 2 }, { page_size: 20 }) IS NONE
        -- Total absent ou illisible, taille inconnue, page vide : aucune suite
        AND $read($pages, $query, $body(20, "41"), NONE, { page_size: 20 }) IS NONE
        AND $read($pages, $query, { data: [1, 2] }, NONE, { page_size: 2 }) IS NONE
        AND $read($pages, $query, $body(20, 41), NONE, {}) IS NONE
        AND $read($pages, $query, $body(0, 41), NONE, { page_size: 20 }) IS NONE
        -- Décalage : la taille de la page ne compte pas
        AND $read($offsets, { offset: "input.offset", fetch: "input.fetch" }, { data: [1, 2], totalResults: 5 }, NONE, { fetch: 2 }) == { offset: 2 }
        AND $read($offsets, { offset: "input.offset", fetch: "input.fetch" }, { data: [1], totalResults: 5 }, { offset: 2 }, { fetch: 2 }) == { offset: 3 }
        AND $read($offsets, { offset: "input.offset", fetch: "input.fetch" }, { data: [1, 2], totalResults: 5 }, NONE, { offset: 3, fetch: 2 }) IS NONE
        AND $read($offsets, { offset: "input.offset", fetch: "input.fetch" }, { data: [1, 2] }, NONE, { fetch: 2 }) IS NONE;
};

-- test: borne entière qui doit avancer (increasing) : page vidée par un filtre suivie ; zéro, vide ou borne déjà lue finissent la liste
-- en tant que: runner
{
    LET $bounds = { style: "cursor_param", param: "after", next: "/version/max", items: "/data", increasing: true };
    LET $read = |$count: int, $top: any, $page: any, $input: object| fn::connect_declared_response({ http: { method: "GET", query: { after: "input.after" } }, pagination: $bounds, output: { pointer: "/data" } }, { response: { status: 200, headers: {}, body: { data: array::range(0, $count), version: { max: $top } } }, input: $input, page: $page, language: "fr" });
    RETURN ($read(2, 9, NONE, {})).data.next == { after: "9" }
        -- Page vidée par un filtre : la borne avance encore
        AND ($read(0, 42, { after: "9" }, {})).data.next == { after: "42" }
        AND ($read(0, 100, { after: "99" }, {})).data.next == { after: "100" }
        -- Zéro, valeur nulle, borne déjà lue ou plus basse : jamais un curseur
        AND ($read(0, 0, NONE, {})).data == { output: [] }
        AND ($read(0, 0, { after: "42" }, {})).data == { output: [] }
        AND ($read(0, NULL, { after: "42" }, {})).data == { output: [] }
        AND ($read(0, 42, { after: "42" }, {})).data == { output: [] }
        AND ($read(0, 41, { after: "42" }, {})).data == { output: [] }
        AND ($read(0, "quarante", { after: "9" }, {})).data == { output: [] }
        -- Départ donné par l'appelant
        AND ($read(0, 50, NONE, { after: 50 })).data == { output: [] }
        AND ($read(1, 51, NONE, { after: 50 })).data.next == { after: "51" }
        -- Des éléments sans borne qui avance : la liste serait incomplète
        AND ($read(1, 42, { after: "42" }, {})).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($read(1, 0, { after: "42" }, {})).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($read(1, NULL, { after: "42" }, {})).data.next IS NONE
        AND fn::connect_declared_advances("10", "9") AND !fn::connect_declared_advances("9", "10") AND !fn::connect_declared_advances(NONE, NONE);
};

-- test: décalage qui avance de la taille demandée (step_by_size) : page réunie ou vide au milieu, seul le total finit la liste
-- en tant que: runner
{
    LET $steps = { style: "offset_limit", param: "offset", size: "input.fetch", total: "/total", step_by_size: true };
    LET $read = |$count: int, $total: any, $page: any, $input: object| fn::connect_declared_response({ http: { method: "GET", query: { offset: "input.offset", fetch: "input.fetch" } }, pagination: $steps, output: { pointer: "/data" } }, { response: { status: 200, headers: {}, body: { data: array::range(0, $count), total: $total } }, input: $input, page: $page, language: "fr" }).data.next;
    RETURN $read(1, 201, NONE, { fetch: 100 }) == { offset: 100 }
        AND $read(0, 201, { offset: 100 }, { fetch: 100 }) == { offset: 200 }
        AND $read(1, 201, { offset: 200 }, { fetch: 100 }) IS NONE
        AND $read(100, 100, NONE, { fetch: 100 }) IS NONE
        -- Départ donné en entrée ; total illisible
        AND $read(1, 201, NONE, { offset: 50, fetch: 100 }) == { offset: 150 }
        AND $read(1, "201", NONE, { fetch: 100 }) IS NONE;
};

-- test: pages suivantes sans taille connue : seule une page vide finit la liste ; plafond de rang (max_rank) : la page que le service refuserait n'est pas demandée et la liste est dite incomplète
-- en tant que: runner
{
    LET $read = |$pagination: object, $count: int, $total: any, $page: any, $input: object| (fn::connect_declared_response({ http: { method: "GET", query: { page: "input.page", per_page: "input.per_page", offset: "input.offset" } }, pagination: $pagination, output: { pointer: "/data" } }, { response: { status: 200, headers: {}, body: { data: array::range(0, $count), total: $total } }, input: $input, page: $page, language: "fr" })).data;
    LET $free = { style: "offset_limit", param: "offset" };
    LET $pages = { style: "page_number", param: "page", size: "input.per_page", max_rank: 100 };
    LET $offsets = { style: "offset_limit", param: "offset", size: "input.per_page", max_rank: 100 };
    LET $counted = object::extend($pages, { total: "/total" });
    LET $cut = |$data: any| $data.next IS NONE AND $data.truncated = true;
    LET $done = |$data: any| $data.next IS NONE AND $data.truncated IS NONE;
    RETURN ($read($free, 4, NONE, NONE, {})).next == { offset: 4 }
        AND ($read($free, 1, NONE, { offset: 4 }, {})).next == { offset: 5 }
        AND $done($read($free, 0, NONE, { offset: 5 }, {}))
        -- Page 5 de 20 : le rang 100 se lit encore ; la page 6 le dépasserait
        AND ($read($pages, 20, NONE, { page: 4 }, { per_page: 20 })).next == { page: 5 }
        AND $cut($read($pages, 20, NONE, { page: 5 }, { per_page: 20 }))
        AND $done($read($pages, 7, NONE, { page: 5 }, { per_page: 20 }))
        AND ($read($offsets, 20, NONE, { offset: 60 }, { per_page: 20 })).next == { offset: 80 }
        AND $cut($read($offsets, 20, NONE, { offset: 80 }, { per_page: 20 }))
        -- Taille qui ne tombe pas juste : la page à cheval sur le plafond n'est pas demandée
        AND $cut($read($offsets, 30, NONE, { offset: 60 }, { per_page: 30 }))
        -- Total plafonné par le service au rang refusé : la fin n'en est pas une
        AND $cut($read($counted, 20, 100, { page: 5 }, { per_page: 20 }))
        AND $done($read($counted, 20, 60, { page: 3 }, { per_page: 20 }));
};

-- test: segment encodé deux fois ({ double_encode }) : seulement une valeur qui commence par « / » ou contient « // »
-- en tant que: runner
{
    LET $path = |$id: any| (fn::connect_declared_request({ http: { method: "GET", path: ["past_meetings", { double_encode: "input.id" }] } }, { input: { id: $id } })).path;
    RETURN $path("/ab+c==") == ["past_meetings", "%2Fab%2Bc%3D%3D"]
        AND $path("a//b%") == ["past_meetings", "a%2F%2Fb%25"]
        AND $path("a/b==") == ["past_meetings", "a/b=="]
        AND $path("9339811") == ["past_meetings", "9339811"];
};

-- test: page suivante dans un en-tête (next_header) : curseur rendu ; absent ou vide : fin ; mal formé, trop long ou égal à celui de la page lue : erreur
-- en tant que: runner
{
    LET $read = |$headers: object, $page: any| fn::connect_declared_response({ pagination: { style: "cursor_param", param: "cursor", next_header: "x-cursor-next" } }, { response: { status: 200, headers: $headers, body: [1] }, input: {}, page: $page, language: "fr" });
    RETURN ($read({ "x-cursor-next": "cjkl44" }, NONE)).data == { output: [1], next: { cursor: "cjkl44" } }
        AND ($read({ "x-cursor-next": "cjkl45" }, { cursor: "cjkl44" })).data.next == { cursor: "cjkl45" }
        AND ($read({}, { cursor: "cjkl44" })).data == { output: [1] }
        AND ($read({ "x-cursor-next": "" }, NONE)).data == { output: [1] }
        AND ($read({ "x-cursor-next": "cjkl44" }, { cursor: "cjkl44" })).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($read({ "x-cursor-next": "a\tb" }, NONE)).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($read({ "x-cursor-next": string::repeat("a", 2049) }, NONE)).error.code = "CONNECT_RESPONSE_INVALID";
};

-- test: curseur du corps égal à celui de la page lue : erreur si la page porte des éléments, fin de la liste si elle est vide ou si le service l'annonce ; nombre comparé à son texte
-- en tant que: runner
{
    LET $read = |$more: object, $body: object, $page: any| fn::connect_declared_response({ output: { pointer: "/data" }, pagination: object::extend({ style: "cursor_param", param: "after", next: "/next" }, $more) }, { response: { status: 200, headers: {}, body: $body }, input: {}, page: $page, language: "fr" });
    RETURN ($read({}, { data: [1], next: "b" }, { after: "a" })).data == { output: [1], next: { after: "b" } }
        AND ($read({}, { data: [1], next: "a" }, NONE)).data.next == { after: "a" }
        AND ($read({}, { data: [1], next: "a" }, { after: "a" })).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($read({ style: "page_token" }, { data: [1], next: "a" }, { after: "a" })).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($read({}, { data: [1], next: 20 }, { after: "20" })).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($read({}, { data: [], next: "a" }, { after: "a" })).data == { output: [] }
        AND ($read({ items: "/rows" }, { data: 1, rows: [], next: "a" }, { after: "a" })).data == { output: 1 }
        AND ($read({ has_more: "/more" }, { data: [1], more: false, next: "a" }, { after: "a" })).data == { output: [1] }
        AND ($read({ has_more: "/more" }, { data: [1], more: true, next: "a" }, { after: "a" })).error.code = "CONNECT_RESPONSE_INVALID";
};

-- test: numéro de page posé dans le corps JSON : requête, page suivante en nombre, départ donné par l'appelant, fin au total (lot F8)
-- en tant que: runner
{
    LET $op = { http: { method: "POST", path: ["notes"], body: { json: { text: "input.text", pageNumber: "input.page", pageSize: "input.page_size" } } }, pagination: { style: "page_number", field: "pageNumber", size: "input.page_size", total: "/total" }, output: { pointer: "/notes", key: "notes" } };
    LET $ask = |$input: object, $page: any| (fn::connect_declared_request($op, { input: $input, page: $page })).body.json;
    LET $read = |$count: int, $total: any, $page: any, $input: object| (fn::connect_declared_response($op, { response: { status: 200, headers: {}, body: { notes: array::range(0, $count), total: $total } }, input: object::extend({ page_size: 2 }, $input), page: $page, language: "fr" })).data.next;
    RETURN $ask({ text: "a", page_size: 2 }, NONE) == { text: "a", pageSize: 2 }
        AND $ask({ text: "a", page_size: 2 }, { pageNumber: 2 }) == { text: "a", pageSize: 2, pageNumber: 2 }
        AND $ask({ page: 4, page_size: 2 }, { pageNumber: 5 }) == { pageSize: 2, pageNumber: 5 }
        AND $read(2, 5, NONE, {}) == { pageNumber: 2 }
        AND $read(2, 5, { pageNumber: 2 }, {}) == { pageNumber: 3 }
        AND $read(1, 5, { pageNumber: 3 }, {}) IS NONE
        AND $read(2, 9, NONE, { page: 4 }) == { pageNumber: 5 }
        AND $read(0, 9, { pageNumber: 2 }, {}) IS NONE
        AND $read(2, NONE, NONE, {}) IS NONE;
};

-- test: numéro et décalage posés dans les variables GraphQL ; plafond de rang et pas par taille avec un champ du corps (lot F8)
-- en tant que: runner
{
    LET $op = |$pagination: object| { http: { method: "POST", path: ["graphql"], body: { graphql: { query: "query B($limit: Int, $page: Int) { boards(limit: $limit, page: $page) { id } }", variables: { limit: "input.limit", page: "input.page" } } } }, pagination: $pagination, output: { pointer: "/data/boards" }, errors: { style: "graphql_errors" } };
    LET $pages = { style: "page_number", field: "page" };
    LET $read = |$pagination: object, $count: int, $page: any, $input: object| (fn::connect_declared_response($op($pagination), { response: { status: 200, headers: {}, body: { data: { boards: array::range(0, $count) }, total: 9 } }, input: $input, page: $page, language: "fr" })).data;
    LET $ask = |$page: any, $input: object| (fn::connect_declared_request($op($pages), { input: $input, page: $page })).body.json.variables;
    RETURN $ask(NONE, { limit: 25 }) == { limit: 25 }
        AND $ask({ page: 2 }, { limit: 25 }) == { limit: 25, page: 2 }
        AND ($read($pages, 3, NONE, {})).next == { page: 2 }
        AND ($read($pages, 3, NONE, { page: NULL })).next == { page: 2 }
        AND ($read($pages, 3, NONE, { page: 6 })).next == { page: 7 }
        AND ($read($pages, 1, { page: 2 }, {})).next == { page: 3 }
        AND ($read($pages, 0, { page: 3 }, {})).next IS NONE
        AND ($read({ style: "offset_limit", field: "page" }, 3, { page: 3 }, {})).next == { page: 6 }
        AND ($read({ style: "offset_limit", field: "page", size: 4, total: "/total", step_by_size: true }, 3, { page: 4 }, {})).next == { page: 8 }
        AND ($read({ style: "page_number", field: "page", size: 3, max_rank: 6 }, 3, { page: 1 }, {})).next == { page: 2 }
        AND ($read({ style: "page_number", field: "page", size: 3, max_rank: 6 }, 3, { page: 2 }, {})).truncated = true;
};

-- test: rang suivant rendu par le service et posé en nombre dans le corps (increasing de body_cursor) ; un rang qui n'avance pas est une erreur (lot F8)
-- en tant que: runner
{
    LET $op = { http: { method: "POST", path: ["traces"], body: { json: { offset: "input.offset" } } }, pagination: { style: "body_cursor", field: "offset", next: "/nextOffset", has_more: "/hasMore", increasing: true }, output: { pointer: "/results" } };
    LET $read = |$next: any, $more: bool, $count: int, $page: any, $input: object| fn::connect_declared_response($op, { response: { status: 200, headers: {}, body: { results: array::range(0, $count), nextOffset: $next, hasMore: $more } }, input: $input, page: $page, language: "fr" });
    RETURN ($read(20, true, 20, NONE, {})).data.next == { offset: 20 }
        AND (fn::connect_declared_request($op, { input: {}, page: { offset: 20 } })).body.json == { offset: 20 }
        AND ($read(40, true, 20, { offset: 20 }, {})).data.next == { offset: 40 }
        AND ($read(NONE, false, 3, { offset: 40 }, {})).data == { output: [0, 1, 2] }
        AND ($read(20, true, 20, { offset: 20 }, {})).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($read(0, true, 20, { offset: 20 }, {})).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($read(20, true, 20, NONE, { offset: 20 })).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($read(20, true, 0, { offset: 20 }, {})).data == { output: [] };
};

-- test: curseur et départage (tie) : les deux paramètres ensemble ; même date et autre identifiant : la liste avance ; page qui n'avance pas ou départage absent : erreur (lot F8)
-- en tant que: runner
{
    LET $op = { http: { method: "GET", path: ["comments"], query: { start: "input.start", start_id: "input.start_id", kind: "input.kind" } }, pagination: { style: "cursor_param", param: "start", next: "/comments/-1/date", tie: { param: "start_id", next: "/comments/-1/id" } }, output: { pointer: "/comments" } };
    LET $read = |$comments: array, $page: any| fn::connect_declared_response($op, { response: { status: 200, headers: {}, body: { comments: $comments } }, input: {}, page: $page, language: "fr" });
    LET $last = { id: "c2", date: "1700000000000" };
    RETURN ($read([{ id: "c1", date: "1700000000001" }, $last], NONE)).data.next == { start: "1700000000000", start_id: "c2" }
        AND (fn::connect_declared_request($op, { input: { kind: "k" }, page: { start: "1700000000000", start_id: "c2" } })).query == { kind: "k", start: "1700000000000", start_id: "c2" }
        AND (fn::connect_declared_request($op, { input: { start: 5, start_id: "c0" } })).query == { start: "5", start_id: "c0" }
        AND ($read([{ id: "c3", date: "1700000000000" }], { start: "1700000000000", start_id: "c2" })).data.next == { start: "1700000000000", start_id: "c3" }
        AND ($read([$last], { start: "1700000000000", start_id: "c2" })).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($read([{ date: "1700000000000" }], NONE)).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($read([{ id: "", date: "1700000000000" }], NONE)).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($read([], { start: "1700000000000", start_id: "c2" })).data == { output: [] };
};

-- test: aides internes : page donnée par l'appelant, place de la page suivante contrôlée à la publication (lot F8)
-- en tant que: runner
{
    LET $json = |$pagination: object, $fields: object| { http: { body: { json: $fields } }, pagination: $pagination };
    LET $valid = |$op: object| fn::connect_declared_page_valid($op);
    LET $tied = |$tie: object, $more: object| { http: { query: {} }, pagination: object::extend({ style: "cursor_param", param: "start", next: "/last", tie: $tie }, $more) };
    RETURN fn::connect_declared_given($json({ style: "page_number", field: "page" }, { page: "input.page" }), { input: { page: 3 } }) = 3
        AND fn::connect_declared_given({ http: { query: { page: "input.page" } }, pagination: { param: "page" } }, { input: { page: 4 } }) = 4
        AND fn::connect_declared_given({ http: { method: "GET" }, pagination: { param: "page" } }, { input: { page: 4 } }) IS NONE
        AND $valid($json({ style: "page_number", field: "page" }, { page: "input.page" }))
        AND !$valid($json({ style: "page_number", field: "page" }, { autre: "input.page" }))
        AND !$valid($json({ style: "page_number", field: "page" }, { page: 1 }))
        AND !$valid($json({ style: "page_number", field: "page", param: "page" }, { page: "input.page" }))
        AND !$valid($json({ style: "next_url", field: "page" }, { page: "input.page" }))
        AND !$valid({ http: { query: { page: "input.page" } }, pagination: { style: "page_number", field: "page" } })
        AND $valid({ http: { body: { graphql: { query: "", variables: { page: "input.page" } } } }, pagination: { style: "offset_limit", field: "page" } })
        AND $valid($json({ style: "body_cursor", field: "offset", next: "/next", increasing: true }, {}))
        AND !$valid($json({ style: "graphql_cursor", field: "offset", next: "/next", increasing: true }, {}))
        AND $valid($tied({ param: "start_id", next: "/id" }, {}))
        AND !$valid($tied({ param: "start", next: "/id" }, {}))
        AND !$valid($tied({ param: "start_id" }, {}))
        AND !$valid($tied({ param: "start_id", next: "/id" }, { increasing: true }))
        AND !$valid($tied({ param: "start_id", next: "/id" }, { style: "page_token" }));
};

-- test: pages suivantes : fin par page vide malgré un jeton (stop_on_empty), adresse relative, adresse de la page lue jamais rendue
-- en tant que: runner
{
    LET $read = |$op: object, $body: any, $page: any| fn::connect_declared_response($op, { response: { status: 200, headers: {}, body: $body }, input: {}, page: $page, language: "fr" }).data.next;
    LET $jeton = { style: "cursor_param", param: "continuationToken", next: "/pagination/continuationToken", stop_on_empty: true };
    LET $relative = { http: { method: "GET", path: ["transfers"] }, pagination: { style: "next_url", next: "/pagination/next_uri" }, output: { pointer: "/resources" } };
    LET $vide = object::extend($relative, { pagination: object::extend($relative.pagination, { stop_on_empty: true }) });
    LET $own = object::extend($relative, { http: { method: "GET", base_url: "https://autre.api.test/v9", path: ["transfers"] } });
    RETURN $read({ pagination: $jeton, output: { pointer: "/data" } }, { data: [1], pagination: { continuationToken: "t2" } }, NONE) == { continuationToken: "t2" }
        AND $read({ pagination: $jeton, output: { pointer: "/data" } }, { data: [], pagination: { continuationToken: "t2" } }, NONE) IS NONE
        -- Éléments au pointeur items quand la sortie est le corps entier
        AND $read({ pagination: object::extend($jeton, { items: "/data" }) }, { data: [], pagination: { continuationToken: "t2" } }, NONE) IS NONE
        AND $read({ pagination: object::extend($jeton, { items: "/data" }) }, { data: [1], pagination: { continuationToken: "t2" } }, NONE) == { continuationToken: "t2" }
        -- Sans l'option : le jeton d'une page vide est suivi
        AND $read({ pagination: object::remove($jeton, "stop_on_empty"), output: { pointer: "/data" } }, { data: [], pagination: { continuationToken: "t2" } }, NONE) == { continuationToken: "t2" }
        -- Adresse suivante rendue encore par une page vide (Mailgun) : suivie sans l'option, fin avec elle
        AND $read($relative, { resources: [], pagination: { next_uri: "/v3/transfers?after=a" } }, NONE) == { url: "/v3/transfers?after=a" }
        AND $read($vide, { resources: [], pagination: { next_uri: "/v3/transfers?after=a" } }, NONE) IS NONE
        AND $read($vide, { resources: [1], pagination: { next_uri: "/v3/transfers?after=a" } }, NONE) == { url: "/v3/transfers?after=a" }
        -- Adresse relative : rendue telle quelle, puis demandée telle quelle (Rust la rend complète)
        AND $read($relative, { resources: [1], pagination: { next_uri: "/v3/transfers?after=a" } }, NONE) == { url: "/v3/transfers?after=a" }
        AND $read($relative, { resources: [1], pagination: { next_uri: "/v3/transfers?after=a" } }, { url: "/v3/transfers?after=a" }) IS NONE
        -- Mot nu au pointeur (« null » en texte) : pas une adresse, aucune suite ; autre schéma : rendu, refusé par Rust
        AND $read($relative, { resources: [1], pagination: { next_uri: "null" } }, NONE) IS NONE
        AND $read($relative, { resources: [1], pagination: { next_uri: NULL } }, NONE) IS NONE
        AND $read($relative, { resources: [1], pagination: { next_uri: "http://api.test/p2" } }, NONE) == { url: "http://api.test/p2" }
        AND fn::connect_declared_request($relative, { input: {}, page: { url: "/v3/transfers?after=a" } }) == { method: "GET", headers: {}, auth: "default", url: "/v3/transfers?after=a" }
        -- Adresse de base propre à l'opération : jointe à une adresse relative, jamais à une adresse complète
        AND fn::connect_declared_request($own, { input: {}, page: { url: "/v9/transfers?after=a" } }).base_url = "https://autre.api.test/v9"
        AND fn::connect_declared_request($own, { input: {}, page: { url: "https://autre.api.test/v9/transfers?after=a" } }).base_url IS NONE;
};

-- test: erreurs du style success_code : code rendu dans un succès, valeur de réussite, code sans libellé
-- en tant que: runner
{
    LET $errors = { style: "success_code", code: "/codeRetour", success: 0 };
    LET $fail = |$status: int, $headers: object, $body: any| fn::connect_declared_failure($errors, { status: $status, headers: $headers, body: $body });
    LET $whole = |$body: any| fn::connect_declared_failure({ style: "success_code", code: "", success: true }, { status: 200, headers: {}, body: $body });
    LET $text = |$body: any| fn::connect_declared_failure({ style: "success_code", code: "/status", success: "OK" }, { status: 200, headers: {}, body: $body });
    RETURN $fail(200, {}, { codeRetour: 0, libelle: "TRA_MSG_00.000" }) IS NONE
        AND $fail(200, {}, { liste: [] }) IS NONE AND $fail(204, {}, NONE) IS NONE AND $fail(200, {}, { codeRetour: NULL }) IS NONE
        AND $fail(200, {}, { codeRetour: 20000, libelle: "GCU_MSG_01_000 : identifiant inconnu" }) == { code: "CONNECT_REMOTE_REJECTED", details: { status: 200, provider_code: "20000" } }
        AND $fail(200, {}, { codeRetour: "0" }) == { code: "CONNECT_REMOTE_REJECTED", details: { status: 200, provider_code: "0" } }
        -- Statuts : ceux de http_status, le code du corps en plus quand il est rendu
        AND $fail(429, { "retry-after": "3" }, {}) == { code: "CONNECT_REMOTE_RATE_LIMITED", details: { status: 429, retry_after: "3" } }
        AND ($fail(503, {}, "panne")).code = "CONNECT_REMOTE_UNAVAILABLE" AND ($fail(401, {}, {})).code = "CONNECT_REMOTE_AUTH_FAILED"
        AND $fail(400, {}, { codeRetour: 20001 }) == { code: "CONNECT_REMOTE_REJECTED", details: { status: 400, provider_code: "20001" } }
        -- Réponse qui n'est qu'un booléen (pointeur vide, Magento) : faux est un refus
        AND $whole(true) IS NONE AND $whole(false) == { code: "CONNECT_REMOTE_REJECTED", details: { status: 200, provider_code: "false" } }
        -- Valeur de réussite en texte ; code trop long ou structuré : refus sans code
        AND $text({ status: "OK" }) IS NONE
        AND $text({ status: "KO" }) == { code: "CONNECT_REMOTE_REJECTED", details: { status: 200, provider_code: "KO" } }
        AND $text({ status: string::repeat("x", 129) }) == { code: "CONNECT_REMOTE_REJECTED", details: { status: 200 } }
        AND $text({ status: { a: 1 } }) == { code: "CONNECT_REMOTE_REJECTED", details: { status: 200 } }
        AND fn::connect_declared_response({ errors: $errors, output: { pointer: "/liste" } }, { response: { status: 200, headers: {}, body: { codeRetour: 20000 } }, input: {}, language: "fr" }).error.code = "CONNECT_REMOTE_REJECTED";
};

-- test: aucune table lisible ni modifiable sous l'identité sans droits
-- en tant que: runner
RETURN (SELECT * FROM connect_operation) == [] AND (SELECT * FROM connect_package) == [];

-- test: aide interne : page suivante ou fin de liste au-delà du rang que le service refuse
-- en tant que: runner
{
    LET $pages = { style: "page_number", param: "page", declared_start: 1, max_rank: 100 };
    LET $offsets = { style: "offset_limit", param: "offset", size: 20, max_rank: 100, total: "/total" };
    LET $p = |$page: any, $total: any| { response: { body: { total: $total } }, input: { per_page: 25 }, page: $page, language: "fr" };
    RETURN !fn::connect_declared_beyond(object::extend($pages, { size: "input.per_page" }), $p({ page: 3 }, NONE), [], { page: 4 })
        AND fn::connect_declared_beyond(object::extend($pages, { size: "input.per_page" }), $p({ page: 4 }, NONE), [], { page: 5 })
        AND !fn::connect_declared_beyond($offsets, $p({ offset: 60 }, 400), [], { offset: 80 })
        AND fn::connect_declared_beyond($offsets, $p({ offset: 80 }, 100), [], NONE)
        AND !fn::connect_declared_beyond($offsets, $p({ offset: 40 }, 60), [], NONE);
};

-- test: liste vide omise par le service : output.empty ; sans lui, refus (lot F6)
-- en tant que: runner
{
    LET $listed = { pointer: "/files", key: "files", empty: [] };
    LET $read = |$body: any, $output: object| fn::connect_declared_response({ output: $output, errors: { style: "google" } }, { response: { status: 200, headers: {}, body: $body }, input: {}, language: "fr" });
    LET $rendered = |$body: any, $output: object| { LET $r = $read($body, $output); RETURN $r.data.output; };
    LET $refusal = |$body: any, $output: object| { LET $r = $read($body, $output); RETURN $r.error.code; };
    RETURN $rendered({}, $listed) == { files: [] } AND $rendered({ files: NULL }, $listed) == { files: [] }
        AND $rendered({ files: [{ id: "a" }] }, $listed) == { files: [{ id: "a" }] }
        AND $rendered({}, { pointer: "/files", empty: [] }) == []
        -- Ni un tableau, ni un texte, ni une réponse vide ne passent pour une liste vide
        AND $refusal([], $listed) = "CONNECT_RESPONSE_INVALID" AND $refusal("x", $listed) = "CONNECT_RESPONSE_INVALID"
        AND $refusal(NONE, $listed) = "CONNECT_RESPONSE_INVALID"
        AND $refusal({}, { pointer: "/files", key: "files" }) = "CONNECT_RESPONSE_INVALID";
};

-- test: champs gardés à côté de la liste et en-têtes de réponse rendus ; absents, omis (lot F6)
-- en tant que: runner
{
    LET $read = |$output: object, $response: object| { LET $r = fn::connect_declared_response({ output: $output }, { response: $response, input: {}, language: "fr" }); RETURN $r.data.output; };
    LET $kept = { pointer: "/items", key: "items", empty: [], keep: { next_sync_token: "/nextSyncToken", incomplete: "/incompleteSearch" } };
    LET $located = { headers: { location: "location" } };
    RETURN $read($kept, { status: 200, headers: {}, body: { nextSyncToken: "s1", incompleteSearch: false } }) == { items: [], next_sync_token: "s1", incomplete: false }
        AND $read($kept, { status: 200, headers: {}, body: { items: [1] } }) == { items: [1] }
        AND $read($located, { status: 202, headers: { location: "https://api.test/op/1" } }) == { location: "https://api.test/op/1" }
        AND $read($located, { status: 200, headers: {}, body: { id: "a" } }) == { id: "a" };
};

-- test: plusieurs parties attendues : document JSON seul d'un succès lu pour son refus, jamais un succès (lot P11)
-- en tant que: runner
{
    LET $op = { output: { format: "multipart" }, errors: { style: "success_code", code: "/code", success: "0" } };
    LET $read = |$type: any, $code: string| fn::connect_declared_response($op, { response: { status: 200, headers: { "content-type": $type }, body: { code: $code } }, input: {}, language: "fr" });
    LET $refused = ($read("application/json", "30204")).error;
    RETURN $refused.code = "CONNECT_REMOTE_REJECTED" AND $refused.details.provider_code = "30204"
        AND ($read("application/json", "0")).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($read(NONE, "0")).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($read("Multipart/Mixed; boundary=b", "0")).ok;
};

-- test: refus partiel d'une écriture par lot rendu dans un 2xx : CONNECT_REMOTE_REJECTED (lot F6)
-- en tant que: runner
{
    LET $read = |$body: any| fn::connect_declared_response({ errors: { style: "google", partial: "/insertErrors" } }, { response: { status: 200, headers: {}, body: $body }, input: {}, language: "fr" });
    LET $refused = $read({ insertErrors: [{ index: 0, errors: [{ reason: "invalid", message: "Marie Dupont" }] }, { index: 3, errors: [{ reason: "stopped" }] }] });
    LET $whole = $read({ kind: "ok" });
    LET $none = $read({ insertErrors: [] });
    RETURN !$refused.ok AND $refused.error.code = "CONNECT_REMOTE_REJECTED" AND $refused.error.details == { status: 200, refused_items: 2, provider_code: "invalid" }
        AND $whole.ok AND $none.ok;
};

-- test: première page demandée à l'adresse gardée (pagination.resume), en-têtes d'entrée gardés à chaque page (lot F6)
-- en tant que: runner
{
    LET $op = {
        http: { method: "GET", path: ["me", "events", "delta"], query: { "$top": "input.top" }, headers: { prefer: "input.prefer" } },
        pagination: { style: "next_url", next: "/next", resume: "input.cursor" }
    };
    LET $first = fn::connect_declared_request($op, { input: { top: 5, prefer: "x" } });
    LET $resumed = fn::connect_declared_request($op, { input: { top: 5, prefer: "x", cursor: "https://graph.test/delta?t=1" } });
    LET $second = fn::connect_declared_request($op, { input: { prefer: "x", cursor: "https://graph.test/delta?t=1" }, page: { url: "https://graph.test/delta?s=2" } });
    RETURN $first.path == ["me", "events", "delta"] AND $first.query == { "$top": "5" }
        AND $resumed.url = "https://graph.test/delta?t=1" AND $resumed.path IS NONE AND $resumed.query IS NONE AND $resumed.headers == { prefer: "x" }
        AND $second.url = "https://graph.test/delta?s=2" AND $second.headers == { prefer: "x" };
};
