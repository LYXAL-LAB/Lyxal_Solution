-- lyxal-test: assertions
-- Connecteur lemlist (lot C7 sexies, prospection et recherche) : fonctions propres jouées sous
-- l'identité sans droits des fonctions de connecteurs (« qui suis-je » de l'équipe de la clé,
-- erreurs) ; clé d'API en Basic (nom d'utilisateur vide), listes par décalage ou par page,
-- refus rendus dans une réponse 2xx (style success_code), adresses de rappel jamais reprises.
-- connecteurs: lemlist
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : en-tête, moyen, débit, essai, services, opérations, secrets et adresses de rappel écartés
-- en tant que: runner
{
    LET $pkg = fn::test_connector_lemlist();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    RETURN $pkg.header.id = "lemlist" AND $pkg.header.base_url = "https://api.lemlist.com/api"
        AND $pkg.header.hosts == { exact: ["api.lemlist.com"], suffixes: [] }
        AND $pkg.header.categories == ["crm", "marketing"]
        AND $pkg.header.auth == [{ kind: "basic", apply: "basic" }]
        AND $pkg.header.rate_limit == { per_second: 10, burst: 20, level: "connection" }
        AND $pkg.header.test.operation = "team_whoami" AND $pkg.header.whoami.operation = "team_whoami"
        AND $pkg.header.triggers IS NONE
        AND array::sort($pkg.header.services.id) == ["activities", "campaigns", "companies", "contacts", "deliverability", "enrichment", "inbox", "leads", "people_database", "sequences", "signals", "team", "templates", "unsubscribes"]
        AND array::len($pkg.operations) = 205
        AND array::len(array::filter($pkg.operations, |$o| $o.effect = "read")) = 89
        AND $pkg.operations.id CONTAINSALL ["team_whoami", "campaign_list", "campaign_lead_create", "sequence_step_create", "contact_search", "company_list", "inbox_email_send", "enrichment_create", "unsubscribe_variable_create", "signal_agent_list", "database_people_search"]
        -- Webhooks, comptes d'envoi, invitations, domaines, exports, appels : absents
        AND array::len(array::filter($pkg.operations, |$o| $o.http.path CONTAINSANY ["hooks", "email-accounts", "invitations", "domains", "calls", "views", "dashboards"])) = 0
        -- Adresses de rappel (webhookUrl d'un enrichissement, url d'une étape « api ») : aucune entrée
        AND array::len(array::filter($pkg.operations, |$o| object::keys($o.input.fields) CONTAINSANY ["webhook_url", "target_url"])) = 0
        AND array::all(["sequence_step_create", "sequence_step_update"], |$id| ($op($id)).input.fields.url IS NONE AND ($op($id)).http.body.json.url IS NONE)
        AND ($op("campaign_lead_create")).http.trailing_slash = true AND ($op("campaign_get")).http.method = "GET" AND ($op("campaign_get")).http.trailing_slash IS NONE
        AND ($op("team_whoami")).functions == { request: true, response: true } AND ($op("team_whoami")).http IS NONE
        AND ($op("team_whoami")).input == { fields: {}, unknown_keys: "reject" }
        AND array::len(array::filter($pkg.operations, |$o| $o.errors.style = "success_code")) = 29
        AND ($op("inbox_email_send")).errors == { style: "success_code", code: "/ok", success: true }
        AND ($op("contact_delete")).errors == { style: "success_code", code: "/success", success: true }
        AND ($op("external_signal_push")).errors == { style: "success_code", code: "/status", success: "processed" }
        AND ($op("user_sending_settings_update")).errors == { style: "success_code", code: "/failed", success: 0 }
        AND ($op("lead_resume")).errors == { style: "success_code", code: "/0/isPaused", success: false }
        AND ($op("campaign_step_skip")).errors == { style: "http_status" }
        AND ($op("contact_search")).pagination == { style: "offset_limit", param: "offset", size: "input.limit", total: "/total" }
        AND ($op("contact_search")).output == { pointer: "/data", key: "contacts" }
        AND ($op("inbox_message_list")).pagination == { style: "offset_limit", param: "skip", size: "input.limit" }
        AND ($op("inbox_message_list")).output == { pointer: "/data", key: "messages" }
        AND ($op("deliverability_incident_list")).output == { pointer: "/data/incidents", key: "incidents" }
        AND ($op("signal_agent_history_list")).pagination == { style: "page_number", param: "page", size: "input.limit", items: "/data" }
        AND ($op("signal_agent_history_list")).output IS NONE
        -- Lectures d'un objet : réponse entière, sans page
        AND array::all(["campaign_check_list", "campaign_stats_get", "step_ab_test_get", "user_sending_settings_get"], |$id| ($op($id)).output IS NONE AND ($op($id)).pagination IS NONE)
        AND array::len(array::filter($pkg.operations, |$o| $o.pagination IS NOT NONE)) = 19;
};

-- test: opérations déclarées : contacts par décalage jusqu'au total, export en JSON, entrées refusées, erreurs
-- en tant que: runner
{
    LET $op = |$id: string| array::find(fn::test_connector_lemlist().operations, |$o| $o.id = $id);
    LET $list = $op("contact_search");
    LET $entries = { search: "exemple", limit: 2 };
    LET $request = fn::connect_declared_request($list, { input: $entries, config: {}, account: {}, language: "fr" });
    LET $more = fn::connect_declared_response($list, { response: { status: 200, headers: {}, body: { data: [{ _id: "ctc_1" }, { _id: "ctc_2" }], total: 3, limit: 2, offset: 0 } }, input: $entries, language: "fr" });
    LET $second = fn::connect_declared_request($list, { input: $entries, config: {}, account: {}, page: $more.data.next, language: "fr" });
    LET $last = fn::connect_declared_response($list, { response: { status: 200, headers: {}, body: { data: [{ _id: "ctc_3" }], total: 3, limit: 2, offset: 2 } }, input: $entries, page: $more.data.next, language: "fr" });
    LET $export = $op("campaign_lead_export");
    LET $default = fn::connect_input_check({ campaign_id: "cam_1" }, $export.input);
    LET $csv = fn::connect_declared_request($export, { input: $default.value, config: {}, account: {}, language: "fr" });
    LET $enrich = $op("enrichment_create");
    LET $step = $op("sequence_step_create");
    LET $limited = fn::connect_declared_response($list, { response: { status: 429, headers: { "retry-after": "2" }, body: {} }, input: $entries, language: "fr" });
    LET $expired = fn::connect_declared_response($list, { response: { status: 401, headers: {}, body: "Unauthorized" }, input: $entries, language: "fr" });
    RETURN $request.method = "GET" AND $request.path == ["v2", "contacts"]
        AND $request.query == { search: "exemple", limit: "2" }
        AND fn::connect_input_check($entries, $list.input).valid
        AND !fn::connect_input_check({ limit: 501 }, $list.input).valid
        AND !fn::connect_input_check({ search: "x" }, $list.input).valid
        AND $more.ok AND $more.data.output == { contacts: [{ _id: "ctc_1" }, { _id: "ctc_2" }] } AND $more.data.next IS NOT NONE
        AND $second.query.offset = "2" AND $second.query.limit = "2" AND $second.query.search = "exemple"
        AND $last.ok AND $last.data.output == { contacts: [{ _id: "ctc_3" }] } AND $last.data.next IS NONE
        AND $default.valid AND $default.value.format = "json"
        AND $csv.path == ["v2", "campaigns", "cam_1", "export", "leads"] AND $csv.query == { format: "json" }
        AND fn::connect_input_check({ email: "prospect@exemple.test", find_email: true }, $enrich.input).valid
        AND !fn::connect_input_check({ email: "prospect@exemple.test", webhook_url: "https://rappel.exemple.test/" }, $enrich.input).valid
        AND fn::connect_input_check({ sequence_id: "seq_1", type: "email", subject: "Bonjour", message: "Texte" }, $step.input).valid
        AND !fn::connect_input_check({ sequence_id: "seq_1", type: "api", url: "https://rappel.exemple.test/" }, $step.input).valid
        AND !$limited.ok AND $limited.error.code = "CONNECT_REMOTE_RATE_LIMITED"
        AND !$expired.ok AND $expired.error.code = "CONNECT_REMOTE_AUTH_FAILED";
};

-- test: refus rendus dans une réponse 2xx : envoi, suppression, signal ignoré, limites en échec partiel, reprise restée en pause
-- en tant que: runner
{
    LET $op = |$id: string| array::find(fn::test_connector_lemlist().operations, |$o| $o.id = $id);
    LET $read = |$id: string, $body: any| fn::connect_declared_response($op($id), { response: { status: 200, headers: {}, body: $body }, input: {}, language: "fr" });
    RETURN ($read("inbox_email_send", { ok: true })).ok
        AND !($read("inbox_email_send", { ok: false })).ok AND ($read("inbox_email_send", { ok: false })).error.code = "CONNECT_REMOTE_REJECTED"
        AND ($read("contact_delete", { success: true })).ok
        AND ($read("contact_delete", { success: false })).error.code = "CONNECT_REMOTE_REJECTED"
        AND ($read("external_signal_push", { status: "processed", processed: 1 })).ok
        AND ($read("external_signal_push", { status: "ignored", reason: "daily_limit_reached" })).error.code = "CONNECT_REMOTE_REJECTED"
        AND ($read("user_sending_settings_update", { total: 2, succeeded: 2, failed: 0, results: [] })).ok
        AND ($read("user_sending_settings_update", { total: 2, succeeded: 1, failed: 1, results: [] })).error.code = "CONNECT_REMOTE_REJECTED"
        AND ($read("lead_resume", [{ _id: "lea_1", isPaused: false }])).ok
        AND ($read("lead_resume", [{ _id: "lea_1", isPaused: true }])).error.code = "CONNECT_REMOTE_REJECTED"
        -- Étape déjà passée : réponse sans refus (rien à faire), jamais une erreur
        AND ($read("campaign_step_skip", { skipped: false })).ok;
};

-- test: team_whoami : requête, compte (équipe de la clé), libellé de repli, webhooks jamais rendus, erreurs
-- en tant que: runner
{
    LET $call = |$status: int, $headers: object, $body: any| fn::connect_op_lemlist_v0_team_whoami_response({ response: { status: $status, headers: $headers, body: $body }, input: {}, config: {}, language: "fr" });
    LET $team = { _id: "tea_k30", name: "Équipe Exemple", userIds: ["usr_1"], hooks: [{ _id: "hoo_1", targetUrl: "https://rappel.exemple.test/secret" }], invitedUsers: [{ email: "personne@exemple.test" }] };
    RETURN fn::connect_op_lemlist_v0_team_whoami_request({ input: {}, config: {}, account: {}, language: "fr" })
            == { method: "GET", path: ["team"], auth: "default" }
        AND ($call(200, {}, $team)).data == { output: { account_id: "tea_k30", account_label: "Équipe Exemple" } }
        AND ($call(200, {}, { _id: "tea_k30" })).data == { output: { account_id: "tea_k30", account_label: "tea_k30" } }
        AND ($call(200, {}, { _id: "tea_k30", name: "" })).data.output.account_label = "tea_k30"
        AND ($call(200, {}, { _id: "tea_k30", name: string::repeat("x", 201) })).data.output.account_label = "tea_k30"
        AND ($call(200, {}, { _id: "tea_k30", name: 12 })).data.output.account_label = "tea_k30"
        AND ($call(200, {}, { name: "Équipe Exemple" })).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(200, {}, { _id: 30 })).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(200, {}, { _id: "" })).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(200, {}, { _id: string::repeat("c", 129) })).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(200, {}, "")).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(204, {}, "")).error.code = "CONNECT_REMOTE_REJECTED"
        AND ($call(401, {}, "Unauthorized")).error.code = "CONNECT_REMOTE_AUTH_FAILED"
        AND ($call(401, {}, "Unauthorized")).error.details == { status: 401 }
        AND ($call(429, { "retry-after": "2" }, {})).error.code = "CONNECT_REMOTE_RATE_LIMITED"
        AND ($call(429, { "retry-after": "2" }, {})).error.details == { status: 429, retry_after: "2" }
        AND ($call(429, {}, {})).error.details == { status: 429 }
        AND ($call(502, {}, "")).error.code = "CONNECT_REMOTE_UNAVAILABLE"
        AND ($call(403, {}, "Forbidden")).error.code = "CONNECT_REMOTE_REJECTED";
};

-- test: erreurs : débit avec attente, clé refusée, indisponibilité, autre refus, corps jamais lu
-- en tant que: runner
{
    LET $err = |$status: int, $headers: object, $body: any| fn::connect_op_lemlist_v0_error({ response: { status: $status, headers: $headers, body: $body }, language: "fr" }).error;
    RETURN ($err(429, { "retry-after": "12" }, {})).code = "CONNECT_REMOTE_RATE_LIMITED" AND ($err(429, { "retry-after": "12" }, {})).details == { status: 429, retry_after: "12" }
        AND ($err(429, { "retry-after": "une attente trop longue" }, {})).details == { status: 429 }
        AND ($err(401, {}, {})).code = "CONNECT_REMOTE_AUTH_FAILED" AND ($err(401, {}, {})).details == { status: 401 }
        AND ($err(500, {}, "")).code = "CONNECT_REMOTE_UNAVAILABLE"
        AND ($err(404, {}, { message: "personne@exemple.test" })).code = "CONNECT_REMOTE_REJECTED"
        AND ($err(404, {}, { message: "personne@exemple.test" })).details == { status: 404 };
};

-- test: priorité d'une tâche laissée vide acceptée, valeur inconnue refusée, message long accepté ; listes par page ou par décalage au choix de l'appelant
-- en tant que: runner
{
    LET $op = |$id: string| array::find(fn::test_connector_lemlist().operations, |$o| $o.id = $id);
    LET $check = |$input: object| fn::connect_input_check(object::extend({ id: "tache_exemple" }, $input), ($op("task_update")).input).valid;
    RETURN $check({ priority: "" }) AND $check({ priority: "2" }) AND !$check({ priority: "9" })
        AND $check({ message: string::repeat("é", 100000) })
        AND ($op("campaign_list")).pagination IS NONE AND ($op("schedule_list")).pagination IS NONE;
};
