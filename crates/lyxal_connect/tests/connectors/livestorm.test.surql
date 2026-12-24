-- lyxal-test: assertions
-- Connecteur Livestorm (lot C7 septies, webinaires) : fonctions propres jouées sous l'identité
-- sans droits des fonctions de connecteurs (« qui suis-je » de l'organisation du jeton, erreurs) ;
-- corps JSON:API composé par la déclaration (type et id fixés, attributs en entrées), pages par
-- meta.next_page, lien de connexion, code d'accès et adresses d'enregistrement déclarés retirés
-- (retrait par Rust, joué par les cas enregistrés).
-- connecteurs: livestorm
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : en-tête, moyens, débit, essai, services, opérations, secrets retirés
-- en tant que: runner
{
    LET $pkg = fn::test_connector_livestorm();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    RETURN $pkg.header.id = "livestorm" AND $pkg.header.base_url = "https://api.livestorm.co/v1"
        AND $pkg.header.hosts == { exact: ["api.livestorm.co", "app.livestorm.co"], suffixes: [] }
        AND $pkg.header.categories == ["events", "marketing"]
        AND $pkg.header.auth[0] == { kind: "bearer", apply: "bearer", token_template: "{token}" }
        AND $pkg.header.auth[1].kind = "oauth2_code" AND $pkg.header.auth[1].pkce = "S256" AND $pkg.header.auth[1].default_scopes == ["identity:read"]
        AND $pkg.header.rate_limit == { per_second: 5, level: "connection" }
        AND $pkg.header.test.operation = "organization_whoami" AND $pkg.header.whoami.operation = "organization_whoami"
        AND $pkg.header.triggers IS NONE
        AND array::sort($pkg.header.services.id) == ["account", "events", "jobs", "people", "sessions", "team", "webhooks"]
        AND array::len($pkg.operations) = 41
        AND array::len(array::filter($pkg.operations, |$o| $o.effect = "read")) = 23
        AND $pkg.operations.id CONTAINSNONE ["webhook_create"]
        AND ($op("organization_whoami")).functions == { request: true, response: true } AND ($op("organization_whoami")).http IS NONE
        AND ($op("organization_whoami")).input == { fields: {}, unknown_keys: "reject" }
        -- Tout corps envoyé est un document JSON:API, de type fixé par la déclaration
        AND array::all(array::filter($pkg.operations, |$o| $o.http.body IS NOT NONE), |$o| $o.http.headers["content-type"] = "application/vnd.api+json" AND $o.http.body.json.data.type IN ["events", "sessions", "tags", "people", "jobs", "users"])
        -- Lien de connexion et code d'accès d'un participant retirés partout où une personne peut être rendue
        AND array::all(["event_person_list", "event_person_get", "person_list", "person_get", "session_person_list", "session_person_get", "session_person_add", "session_person_update", "session_person_bulk_add", "session_chat_message_list", "session_question_list", "job_task_list", "event_list", "event_get", "session_get"], |$id| ($op($id)).output.redact CONTAINSALL ["connection_link", "password_key"])
        AND ($op("session_recording_list")).output.redact CONTAINS "url"
        AND ($op("session_get")).output.redact CONTAINS "/included/*/attributes/url"
        AND ($op("webhook_list")).output.redact CONTAINS "url"
        AND array::len(array::filter($pkg.operations, |$o| $o.pagination == { style: "cursor_param", param: "page[number]", next: "/meta/next_page" })) = 13;
};

-- test: opérations déclarées : événement créé et modifié sans écrire l'enveloppe, entrées refusées
-- en tant que: runner
{
    LET $op = |$id: string| array::find(fn::test_connector_livestorm().operations, |$o| $o.id = $id);
    LET $create = $op("event_create");
    LET $webinar = { title: "Démonstration produit", chat_enabled: true, sessions: [{ type: "sessions", attributes: { estimated_started_at: "2027-01-12T10:00:00.000Z", timezone: "Europe/Paris" } }] };
    LET $created = fn::connect_declared_request($create, { input: $webinar, config: {}, account: {}, language: "fr" });
    LET $update = $op("session_person_update");
    LET $updated = fn::connect_declared_request($update, { input: { period_id: "ses_1", id: "per_1", session_role: "team_member" }, config: {}, account: {}, language: "fr" });
    RETURN fn::connect_input_check($webinar, $create.input).valid
        AND $created.method = "POST" AND $created.path == ["events"]
        AND $created.headers["content-type"] = "application/vnd.api+json" AND $created.headers.accept = "application/vnd.api+json"
        AND $created.body.json == { data: { type: "events", attributes: { title: "Démonstration produit", chat_enabled: true }, relationships: { sessions: $webinar.sessions } } }
        AND $updated.method = "PATCH" AND $updated.path == ["sessions", "ses_1", "people", "per_1"]
        AND $updated.body.json.data.type = "people" AND $updated.body.json.data.attributes == { session_role: "team_member" }
        AND !fn::connect_input_check({ data: { type: "events" } }, $create.input).valid
        AND !fn::connect_input_check({ title: "" }, $create.input).valid
        AND !fn::connect_input_check({ period_id: "ses_1", id: "per_1", session_role: "administrateur" }, $update.input).valid
        AND !fn::connect_input_check({ page_size: 51 }, ($op("event_list")).input).valid;
};

-- test: listes : page suivante, dernière page, liste réduite à ses éléments, débit dépassé
-- en tant que: runner
{
    LET $op = |$id: string| array::find(fn::test_connector_livestorm().operations, |$o| $o.id = $id);
    LET $people = $op("session_person_list");
    LET $entries = { period_id: "ses_1", page_size: 1 };
    LET $person = |$id: string| { id: $id, type: "people", attributes: { email: "camille@exemple.test" } };
    LET $page = fn::connect_declared_response($people, { response: { status: 200, headers: {}, body: { data: [$person("per_1")], included: [$person("per_2")], meta: { current_page: 0, next_page: 1 } } }, input: $entries, language: "fr" });
    LET $second = fn::connect_declared_request($people, { input: $entries, config: {}, account: {}, page: $page.data.next, language: "fr" });
    LET $recordings = fn::connect_declared_response($op("session_recording_list"), { response: { status: 200, headers: {}, body: { data: [{ id: "rec_1", type: "media" }], meta: { next_page: NULL } } }, input: { id: "ses_1" }, language: "fr" });
    LET $limited = fn::connect_declared_response($people, { response: { status: 429, headers: { "retry-after": "2" }, body: {} }, input: $entries, language: "fr" });
    RETURN $page.ok AND $page.data.output.data == [$person("per_1")] AND $page.data.output.included == [$person("per_2")]
        AND $second.query == { "page[number]": "1", "page[size]": "1" }
        AND $recordings.ok AND $recordings.data.output == { recordings: [{ id: "rec_1", type: "media" }] } AND $recordings.data.next IS NONE
        AND !$limited.ok AND $limited.error.code = "CONNECT_REMOTE_RATE_LIMITED";
};

-- test: organization_whoami : requête, compte (organisation du jeton), libellé de repli, erreurs
-- en tant que: runner
{
    LET $call = |$status: int, $headers: object, $body: any| fn::connect_op_livestorm_v0_organization_whoami_response({ response: { status: $status, headers: $headers, body: $body }, input: {}, config: {}, language: "fr" });
    LET $doc = |$id: any, $name: any| { data: { id: $id, type: "organizations", attributes: { name: $name, slug: "exemple" } } };
    RETURN fn::connect_op_livestorm_v0_organization_whoami_request({ input: {}, config: {}, account: {}, language: "fr" })
            == { method: "GET", path: ["organization"], headers: { accept: "application/vnd.api+json" }, auth: "default" }
        AND ($call(200, {}, $doc("org_1", "Entreprise Exemple"))).data == { output: { account_id: "org_1", account_label: "Entreprise Exemple" } }
        AND ($call(200, {}, $doc("org_1", NONE))).data.output.account_label = "org_1"
        AND ($call(200, {}, $doc("org_1", string::repeat("x", 201)))).data.output.account_label = "org_1"
        AND ($call(200, {}, $doc(NONE, "Entreprise Exemple"))).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(200, {}, $doc(12, "Entreprise Exemple"))).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(200, {}, $doc(string::repeat("c", 129), "Entreprise Exemple"))).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(200, {}, { data: { id: "ses_1", type: "sessions" } })).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(200, {}, "")).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(204, {}, "")).error.code = "CONNECT_REMOTE_REJECTED"
        AND ($call(401, {}, {})).error.code = "CONNECT_REMOTE_AUTH_FAILED" AND ($call(401, {}, {})).error.details == { status: 401 }
        AND ($call(429, { "retry-after": "2" }, {})).error.code = "CONNECT_REMOTE_RATE_LIMITED"
        AND ($call(429, { "retry-after": "2" }, {})).error.details == { status: 429, retry_after: "2" }
        AND ($call(429, { "retry-after": "une attente trop longue" }, {})).error.details == { status: 429 }
        AND ($call(502, {}, "")).error.code = "CONNECT_REMOTE_UNAVAILABLE"
        AND ($call(403, {}, { errors: [{ title: "personne@exemple.test" }] })).error.details == { status: 403 };
};

-- test: erreurs : classe et détails lus dans le statut, corps jamais recopié
-- en tant que: runner
{
    LET $err = |$status: int| fn::connect_op_livestorm_v0_error({ response: { status: $status, headers: {}, body: { errors: [{ title: "personne@exemple.test" }] } }, language: "fr" }).error;
    RETURN ($err(429)).code = "CONNECT_REMOTE_RATE_LIMITED" AND ($err(429)).details == { status: 429 }
        AND ($err(401)).code = "CONNECT_REMOTE_AUTH_FAILED"
        AND ($err(503)).code = "CONNECT_REMOTE_UNAVAILABLE"
        AND ($err(422)).code = "CONNECT_REMOTE_REJECTED" AND ($err(422)).details == { status: 422 };
};
