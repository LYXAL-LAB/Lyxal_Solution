-- lyxal-test: assertions
-- Connecteur brevo : fonctions propres jouées sous l'identité sans droits des fonctions de
-- connecteurs (« qui suis-je » du compte, déclencheur par interrogation des événements des
-- courriels transactionnels, erreurs de Brevo) ; opérations déclarées : corps JSON, erreur au
-- pointeur /code, groupe d'agents d'un visiteur (texte ou null).
-- connecteurs: brevo
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : en-tête, moyen, essai et « qui suis-je », déclencheurs, opérations déclarées
-- en tant que: runner
{
    LET $pkg = fn::test_connector_brevo();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    RETURN $pkg.header.id = "brevo" AND $pkg.header.base_url = "https://api.brevo.com/v3"
        AND $pkg.header.auth.kind == ["api_key_header"] AND $pkg.header.auth[0].header = "api-key"
        AND $pkg.header.test.operation = "account_whoami" AND $pkg.header.whoami.operation = "account_whoami"
        AND $pkg.header.triggers.id == ["transactional_events", "marketing_events", "email_events"]
        AND $pkg.header.triggers[0].subscription = "brevo_webhook" AND $pkg.header.triggers[2].operation = "email_event_changes"
        AND $pkg.operations.id CONTAINSALL ["account_whoami", "crm_file_upload", "email_event_changes", "conversation_visitor_group_update", "contact_create", "webhook_create"]
        AND ($op("crm_file_upload")).http.body.encoder = "multipart_form_data"
        AND ($op("contact_create")).errors == { style: "json_pointer", code: "/code" };
};

-- test: opérations déclarées : corps JSON, erreur au pointeur /code, groupe d'agents en texte ou null
-- en tant que: runner
{
    LET $group = array::find(fn::test_connector_brevo().operations, |$o| $o.id = "conversation_visitor_group_update");
    LET $create = array::find(fn::test_connector_brevo().operations, |$o| $o.id = "contact_create");
    LET $request = fn::connect_declared_request($group, { input: { group_id: "PjRBMhWGen6aRHjif" }, config: {}, account: {}, language: "fr" });
    LET $refused = fn::connect_declared_response($create, { response: { status: 400, headers: {}, body: { code: "duplicate_parameter", message: "Contact already exist" } }, input: {}, language: "fr" });
    RETURN $request.method = "PUT" AND $request.path == ["conversations", "visitorGroup"] AND $request.body.json == { groupId: "PjRBMhWGen6aRHjif" }
        AND $group.input.fields.group_id.nullable = true
        AND $refused.error.code = "CONNECT_REMOTE_REJECTED" AND $refused.error.details.provider_code = "duplicate_parameter";
};

-- test: account_whoami : requête, compte (nom de l'entreprise, sinon identifiant), erreurs
-- en tant que: runner
{
    LET $call = |$status: int, $headers: object, $body: any| fn::connect_op_brevo_v0_account_whoami_response({ response: { status: $status, headers: $headers, body: $body }, input: {}, language: "fr" });
    RETURN fn::connect_op_brevo_v0_account_whoami_request({ input: {}, config: {}, account: {}, language: "fr" })
            == { method: "GET", path: ["account"], auth: "default" }
        AND ($call(200, {}, { organization_id: "org-1", companyName: "Atelier d'essai", email: "personne@exemple.test", enterprise: false })).data
            == { output: { account_id: "org-1", account_label: "Atelier d'essai", enterprise: false } }
        AND ($call(200, {}, { organization_id: "org-1", companyName: "" })).data.output.account_label = "org-1"
        AND ($call(200, {}, { companyName: "Atelier" })).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(401, {}, { code: "unauthorized", message: "Key not found" })).error.details == { status: 401, provider_code: "unauthorized" }
        AND ($call(429, { "x-sib-ratelimit-reset": "7" }, {})).error.details == { status: 429, retry_after: "7" }
        AND ($call(502, {}, "")).error.code = "CONNECT_REMOTE_UNAVAILABLE"
        AND ($call(403, {}, { code: "permission_denied" })).error.code = "CONNECT_REMOTE_REJECTED";
};

-- test: email_event_changes : requêtes (premier passage, fenêtre de jours, page), éléments sans adresse, page suivante, dernière page
-- en tant que: runner
{
    LET $yesterday = time::format(time::now() - 1d, "%Y-%m-%dT%H:%M:%SZ");
    LET $call = |$input: object, $page_arg: any, $status: int, $body: any| fn::connect_op_brevo_v0_email_event_changes_response({ response: { status: $status, headers: {}, body: $body }, input: $input, page: $page_arg, language: "fr" });
    LET $sample = { date: "2026-12-01T10:00:00.500+01:00", email: "personne@exemple.test", event: "delivered", messageId: "<m1@exemple.test>", templateId: 4, tag: "Commande", ip: "192.0.2.1" };
    LET $more = $call({ cursor: "2026-12-01T08:00:00Z" }, NONE, 200, { events: array::repeat($sample, 500) });
    LET $last = $call({ cursor: "2026-12-01T08:00:00Z" }, { offset: 500, top: "2026-12-01T09:30:00Z" }, 200, { events: [$sample] });
    RETURN fn::connect_op_brevo_v0_email_event_changes_request({ input: { event: "delivered" }, config: {}, account: {}, language: "fr" })
            == { method: "GET", path: ["smtp", "statistics", "events"], query: { event: "delivered", limit: "1", sort: "desc", days: "1" }, auth: "default" }
        AND (fn::connect_op_brevo_v0_email_event_changes_request({ input: { cursor: $yesterday }, config: {}, account: {}, page: { offset: 500 }, language: "fr" })).query
            == { limit: "500", offset: "500", sort: "asc", days: "3" }
        AND (fn::connect_op_brevo_v0_email_event_changes_request({ input: { cursor: "2020-01-01T00:00:00Z" }, config: {}, account: {}, language: "fr" })).query.days = "90"
        AND ($call({}, NONE, 200, { events: [$sample] })).data == { output: { items: [], cursor: "2026-12-01T09:00:00Z" } }
        AND ($call({ cursor: "2026-12-01T08:00:00Z" }, NONE, 200, {})).data == { output: { items: [], cursor: "2026-12-01T08:00:00Z" } }
        AND $more.data.next == { offset: 500, top: "2026-12-01T09:00:00Z" } AND $more.data.output.cursor IS NONE
        AND $more.data.output.items[0] == { key: "<m1@exemple.test>|delivered|2026-12-01T10:00:00.500+01:00", at: "2026-12-01T10:00:00.500+01:00", type: "delivered",
            data: { event: "delivered", date: "2026-12-01T10:00:00.500+01:00", message_id: "<m1@exemple.test>", template_id: 4, tag: "Commande" } }
        AND fn::connect_op_brevo_v0_compact({ a: 1, b: NONE }) == { a: 1 }
        AND $last.data.output.cursor = "2026-12-01T09:30:00Z" AND $last.data.next IS NONE
        AND ($call({ cursor: "2026-12-01T08:00:00Z" }, NONE, 200, { events: [{ event: "delivered" }] })).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call({ cursor: "2026-12-01T08:00:00Z" }, NONE, 500, {})).error.code = "CONNECT_REMOTE_UNAVAILABLE";
};

-- test: error : débit avec x-sib-ratelimit-reset, clé refusée, indisponibilité, autre refus avec code
-- en tant que: runner
{
    LET $e = |$status: int, $headers: object, $body: any| fn::connect_op_brevo_v0_error({ response: { status: $status, headers: $headers, body: $body }, language: "fr" }).error;
    RETURN ($e(429, { "x-sib-ratelimit-reset": "12" }, {})).details == { status: 429, retry_after: "12" }
        AND ($e(429, {}, {})).code = "CONNECT_REMOTE_RATE_LIMITED"
        AND ($e(401, {}, { code: "unauthorized" })).code = "CONNECT_REMOTE_AUTH_FAILED"
        AND ($e(503, {}, {})).code = "CONNECT_REMOTE_UNAVAILABLE"
        AND ($e(400, {}, { code: "invalid_parameter" })).details == { status: 400, provider_code: "invalid_parameter" }
        AND ($e(400, {}, { code: string::repeat("x", 65) })).details == { status: 400 };
};

-- test: corps HTML d'un courriel : 100 000 caractères acceptés, plus de 1 000 000 refusés
-- en tant que: runner
{
    LET $op = array::find(fn::test_connector_brevo().operations, |$o| $o.id = "smtp_email_create");
    LET $check = |$size: int| fn::connect_input_check({ subject: "Bonjour", html_content: string::repeat("a", $size) }, $op.input).valid;
    RETURN $check(100000) AND !$check(1000001);
};

-- test: email_event_changes : une date impossible (mois 13) ou entourée d'espaces est une réponse refusée, jamais une erreur de la base
-- en tant que: runner
{
    LET $read = |$date: string| fn::connect_op_brevo_v0_email_event_changes_response({
        response: { status: 200, headers: {}, body: { events: [{ date: $date, email: "personne@exemple.test", event: "delivered", messageId: "<202001020830.1@exemple.test>", tag: "Commande", templateId: 4 }, { date: $date, email: "autre@exemple.test", event: "delivered", messageId: "<202001020945.2@exemple.test>", ip: "192.0.2.10", link: "https://exemple.test/lien", subject: "Votre commande" }] } },
        input: { cursor: "2020-01-02T08:30:00Z", event: "delivered" }, page: {}, language: "fr"
    });
    RETURN ($read("2020-01-02T09:30:00.250+01:00")).ok
        AND ($read("2020-13-02T09:30:00.250+01:00")).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($read(" 2020-01-02T09:30:00.250+01:00")).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($read("2020-01-02T09:30:00.250+01:00 ")).error.code = "CONNECT_RESPONSE_INVALID";
};
