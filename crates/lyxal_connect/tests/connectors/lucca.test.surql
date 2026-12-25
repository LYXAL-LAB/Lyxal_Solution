-- lyxal-test: assertions
-- Connecteur lucca : fonctions propres jouées sous l'identité sans droits des fonctions de
-- connecteurs (« qui suis-je » du compte Lucca, erreurs de Lucca) ; en-tête (adresse paramétrée
-- par le compte et l'environnement, connexion d'application client_credentials) ; opérations
-- déclarées : en-tête Api-Version, page suivante par curseur ou par adresse complète.
-- connecteurs: lucca
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : en-tête, étiquettes d'adresse, moyen, essai et « qui suis-je », opérations déclarées
-- en tant que: runner
{
    LET $pkg = fn::test_connector_lucca();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    RETURN $pkg.header.id = "lucca" AND $pkg.header.base_url = "https://{account}.{environment.domain}"
        -- Production par défaut ; environnement de test : hôtes écrits dans le paquet
        AND $pkg.header.address_labels.environment == { source: "config", default: "production", hosts: { demo: { domain: "ilucca-demo.net" }, production: { domain: "ilucca.net" }, test: { domain: "ilucca-test.net" } } }
        AND $pkg.header.hosts == { exact: ["accounts.world.luccasoftware.com"], suffixes: ["ilucca-demo.net", "ilucca-test.net", "ilucca.net"] }
        AND $pkg.header.address_labels.account.source = "config"
        AND $pkg.header.auth.kind == ["oauth2_client_credentials"]
        AND $pkg.header.auth[0].token_url = "https://accounts.world.luccasoftware.com/connect/token"
        AND $pkg.header.test.operation = "account_whoami" AND $pkg.header.whoami.operation = "account_whoami"
        AND $pkg.operations.id CONTAINSALL ["account_whoami", "legal_entity_list", "employee_list", "employee_create", "employment_list", "webhook_endpoint_list", "taxonomy_replace", "taxonomy_update"]
        AND "webhook_endpoint_create" NOTINSIDE $pkg.operations.id
        AND ($op("employee_list")).pagination == { style: "page_token", param: "page", next: "/links/next/cursor" }
        AND ($op("event_list")).pagination == { style: "next_url", next: "/links/next/href" }
        AND ($op("employee_list")).http.headers["api-version"] = "2024-11-01"
        AND ($op("taxonomy_replace")).http.method = "PUT" AND ($op("taxonomy_update")).http.method = "PATCH";
};

-- test: opérations déclarées : requête, page suivante par curseur, page suivante par adresse
-- en tant que: runner
{
    LET $pkg = fn::test_connector_lucca();
    LET $list = array::find($pkg.operations, |$o| $o.id = "employee_list");
    LET $events = array::find($pkg.operations, |$o| $o.id = "event_list");
    LET $request = fn::connect_declared_request($list, { input: { limit: 10 }, config: {}, account: {}, language: "fr" });
    LET $more = fn::connect_declared_response($list, { response: { status: 200, headers: {}, body: { items: [{ id: "1" }], links: { prev: NULL, next: { href: "https://atelier-essai.ilucca.net/lucca-api/employees?page=c2", cursor: "c2" } } } }, input: {}, language: "fr" });
    LET $last = fn::connect_declared_response($list, { response: { status: 200, headers: {}, body: { items: [], links: { prev: NULL, next: NULL } } }, input: {}, language: "fr" });
    LET $next_events = fn::connect_declared_response($events, { response: { status: 200, headers: {}, body: { items: [], links: { prev: NULL, next: { href: "https://atelier-essai.ilucca.net/lucca-api/events?page=e2", cursor: "e2" } } } }, input: {}, language: "fr" });
    LET $refused = fn::connect_declared_response($list, { response: { status: 400, headers: {}, body: { type: "about:blank", title: "Bad Request", status: 400 } }, input: {}, language: "fr" });
    RETURN $request.method = "GET" AND $request.path == ["lucca-api", "employees"] AND $request.query.limit = "10"
        AND $more.data.next IS NOT NONE AND $last.data.next IS NONE
        AND $next_events.data.next IS NOT NONE
        AND $refused.error.code = "CONNECT_REMOTE_REJECTED";
};

-- test: entrées : filtres à plusieurs valeurs, tri et include en un seul paramètre à virgules
-- en tant que: runner
{
    LET $list = array::find(fn::test_connector_lucca().operations, |$o| $o.id = "employee_list");
    LET $values = { id: "123,456", status: "active", sort: "-id", include: "embedded,totalCount", applicable_employment_starts_on_between: "2024-01-01--2024-12-31" };
    LET $request = fn::connect_declared_request($list, { input: $values, config: {}, account: {}, language: "fr" });
    RETURN fn::connect_input_check($values, $list.input).valid
        AND !fn::connect_input_check({ id: ["123", "456"] }, $list.input).valid
        AND !fn::connect_input_check({ id: "" }, $list.input).valid
        AND $request.query == { id: "123,456", status: "active", sort: "-id", include: "embedded,totalCount", "applicableEmployment.startsOn.between": "2024-01-01--2024-12-31" };
};

-- test: account_whoami : requête, compte (hôte de l'adresse de la collection, domaine déclaré), erreurs
-- en tant que: runner
{
    LET $call = |$status: int, $headers: object, $body: any| fn::connect_op_lucca_v0_account_whoami_response({ response: { status: $status, headers: $headers, body: $body }, input: {}, config: {}, language: "fr" });
    RETURN fn::connect_op_lucca_v0_account_whoami_request({ input: {}, config: {}, account: {}, language: "fr" })
            == { method: "GET", path: ["lucca-api", "legal-entities"], query: { limit: "1" }, headers: { "api-version": "2024-11-01" }, auth: "default" }
        AND ($call(200, {}, { url: "https://atelier-essai.ilucca.net/lucca-api/legal-entities?limit=1", items: [] })).data
            == { output: { account_id: "atelier-essai.ilucca.net", account_label: "atelier-essai.ilucca.net" } }
        AND ($call(200, {}, { url: "https://atelier-essai.ilucca-test.net/lucca-api/legal-entities", items: [] })).data.output.account_id = "atelier-essai.ilucca-test.net"
        AND ($call(200, {}, { url: "https://atelier-essai.ilucca-demo.net/lucca-api/legal-entities", items: [] })).data.output.account_id = "atelier-essai.ilucca-demo.net"
        AND ($call(200, {}, { url: "https://atelier.exemple.test/lucca-api/legal-entities" })).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(200, {}, { url: "http://atelier.ilucca.net/lucca-api/legal-entities" })).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(200, {}, { items: [] })).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(401, {}, {})).error.code = "CONNECT_REMOTE_AUTH_FAILED"
        AND ($call(429, { "retry-after": "5" }, {})).error.details == { status: 429, retry_after: "5" }
        AND ($call(502, {}, "")).error.code = "CONNECT_REMOTE_UNAVAILABLE"
        AND ($call(403, {}, {})).error.code = "CONNECT_REMOTE_REJECTED";
};

-- test: erreurs : débit avec attente, clé refusée, indisponibilité, autre refus
-- en tant que: runner
{
    LET $err = |$status: int, $headers: object| fn::connect_op_lucca_v0_error({ response: { status: $status, headers: $headers, body: {} }, language: "fr" }).error;
    RETURN ($err(429, { "retry-after": "30" })).code = "CONNECT_REMOTE_RATE_LIMITED" AND ($err(429, { "retry-after": "30" })).details.retry_after = "30"
        AND ($err(429, {})).details == { status: 429 }
        AND ($err(401, {})).code = "CONNECT_REMOTE_AUTH_FAILED"
        AND ($err(503, {})).code = "CONNECT_REMOTE_UNAVAILABLE"
        AND ($err(422, {})).code = "CONNECT_REMOTE_REJECTED";
};
