-- lyxal-test: assertions
-- Connecteur jira (lot P5, travail d'équipe) : opérations déclarées, « qui suis-je » et
-- interrogation des tickets modifiés en fonctions propres.
-- connecteurs: jira
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : adresse du site, moyens, portées, webhook signé, document ADF exigé à un commentaire
-- en tant que: runner
{
    LET $pkg = fn::test_connector_jira();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    LET $doc = { type: "doc", version: 1, content: [{ type: "paragraph", content: [{ type: "text", text: "Bonjour" }] }] };
    LET $comment = ($op("comment_create")).input;
    LET $cloud = ($pkg.header.address_labels.cloud_id.pipeline)[0].options.pattern;
    RETURN $pkg.header.base_url = "https://api.atlassian.com/ex/jira/{cloud_id}" AND $pkg.header.auth.kind == ["basic", "oauth2_code"]
        AND fn::validation_regex("0b2a4c1e-0000-4000-8000-000000000001", $cloud).valid AND !fn::validation_regex("atelier", $cloud).valid
        AND $pkg.header.auth[1].default_scopes == ["read:jira-user", "read:jira-work", "write:jira-work", "offline_access"]
        AND $pkg.header.triggers.id == ["events", "issues_polled"] AND $pkg.header.triggers[0].signature.prefix = "sha256="
        AND $pkg.header.triggers[0].event_type = "/webhookEvent"
        AND array::len($pkg.operations) = 271
        AND (fn::connect_input_check({ issue_id_or_key: "DEVIS-1", body: $doc }, $comment)).valid
        AND !(fn::connect_input_check({ issue_id_or_key: "DEVIS-1" }, $comment)).valid;
};

-- test: listes : une page vide finit un décalage, jeton rendu dans le corps pour la recherche
-- en tant que: runner
{
    LET $ops = fn::test_connector_jira().operations;
    LET $read = |$id: string, $body: object, $input: object| fn::connect_declared_response(array::find($ops, |$o| $o.id = $id), { response: { status: 200, headers: {}, body: $body }, input: $input, language: "fr" });
    RETURN ($read("comment_list", { comments: [{ id: "1" }], startAt: 5, maxResults: 50, total: 1 }, { issue_id_or_key: "A-1", start_at: 5 })).data == { output: { comments: [{ id: "1" }] }, next: { startAt: 6 } }
        AND ($read("comment_list", { comments: [] }, { issue_id_or_key: "A-1" })).data.next IS NONE
        AND ($read("issue_search", { issues: [], nextPageToken: "suite" }, { jql: "project = A" })).data.next == { nextPageToken: "suite" }
        AND ($read("issue_search", { issues: [{ id: "1" }], isLast: true }, { jql: "project = A" })).data.next IS NONE;
};

-- test: user_whoami : compte et nom affiché ; erreurs classées, texte de Jira jamais recopié
-- en tant que: runner
{
    LET $call = |$status: int, $headers: object, $body: any| fn::connect_op_jira_v0_user_whoami_response({ response: { status: $status, headers: $headers, body: $body }, input: {}, language: "fr" });
    RETURN ($call(200, {}, { accountId: "1a", displayName: "Camille" })).data.output == { account_id: "1a", account_label: "Camille" }
        AND ($call(200, {}, { accountId: "1a" })).data.output.account_label = "1a"
        AND ($call(200, {}, {})).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(401, {}, {})).error.code = "CONNECT_REMOTE_AUTH_FAILED"
        AND ($call(429, { "retry-after": "10" }, {})).error.details == { status: 429, retry_after: "10" }
        AND ($call(503, {}, NONE)).error.code = "CONNECT_REMOTE_UNAVAILABLE"
        AND ($call(404, {}, { errorMessages: ["texte"] })).error.details == { status: 404 };
};

-- test: issue_changes, premier passage : le ticket modifié en dernier donne le curseur, rien de signalé
-- en tant que: runner
{
    LET $request = fn::connect_op_jira_v0_issue_changes_request({ input: {}, config: {}, account: {}, language: "fr" });
    LET $read = |$issues: array| fn::connect_op_jira_v0_issue_changes_response({ response: { status: 200, headers: {}, body: { issues: $issues, nextPageToken: "suite" } }, input: {}, language: "fr" });
    RETURN $request.body.json.jql = "updated >= 946684800000 ORDER BY updated DESC" AND $request.body.json.maxResults = 1
        AND ($read([{ id: "1", fields: { created: "2026-01-10T09:00:00.000+0100", updated: "2026-01-15T11:00:00.250+0100" } }])).data == { output: { items: [], cursor: "2026-01-15T10:00:00.250Z" } }
        AND ($read([])).data.output.cursor = "2000-01-01T00:00:00.000Z"
        AND ($read([{ id: "1", fields: { updated: "hier" } }])).error.code = "CONNECT_RESPONSE_INVALID";
};

-- test: issue_changes : borne au curseur, filtre entre parenthèses, type selon la création, dix pages au plus
-- en tant que: runner
{
    LET $given = { cursor: "2026-01-15T10:00:00.000Z", jql: "project = A OR project = B" };
    LET $request = fn::connect_op_jira_v0_issue_changes_request({ input: $given, page: { token: "t", top: $given.cursor, count: 1 }, config: {}, account: {}, language: "fr" });
    LET $body = { nextPageToken: "suite", issues: [
        { id: "1", key: "A-1", fields: { created: "2026-01-10T09:00:00.000+0100", updated: "2026-01-15T11:00:00.250+0100", summary: "Toiture", status: { name: "À faire" }, issuetype: { name: "Tâche" }, project: { key: "A" } } },
        { id: "2", key: "A-2", fields: { created: "2026-01-15T12:00:00.000+0100", updated: "2026-01-15T12:00:00.000+0100" } }
    ] };
    LET $read = |$count: int| (fn::connect_op_jira_v0_issue_changes_response({ response: { status: 200, headers: {}, body: $body }, input: $given, page: { token: "t", top: $given.cursor, count: $count }, language: "fr" })).data;
    LET $data = $read(1);
    LET $last = $read(9);
    RETURN $request.body.json.jql = "updated >= 1768471200000 AND (project = A OR project = B) ORDER BY updated ASC" AND $request.body.json.nextPageToken = "t"
        AND $data.output.items.key == ["1|2026-01-15T10:00:00.250Z", "2|2026-01-15T11:00:00.000Z"]
        AND $data.output.items.type == ["issue.updated", "issue.created"]
        AND $data.output.items[0].data.status = "À faire" AND $data.output.cursor IS NONE
        AND $data.next == { token: "suite", top: "2026-01-15T11:00:00.000Z", count: 2 }
        AND $last.next IS NONE AND $last.output.cursor = "2026-01-15T11:00:00.000Z";
};

-- test: date : décalage sans deux-points lu, date illisible sans valeur
-- en tant que: runner
{
    RETURN fn::connect_op_jira_v0_date("2026-01-15T11:00:00.250+0100") = "2026-01-15T10:00:00.250Z"
        AND fn::connect_op_jira_v0_date("hier") IS NONE AND fn::connect_op_jira_v0_date(NONE) IS NONE;
};

-- test: erreurs : classées, texte du service jamais recopié
-- en tant que: runner
{
    LET $err = |$status: int| fn::connect_op_jira_v0_error({ response: { status: $status, headers: { "retry-after": "2" }, body: { message: "personne@exemple.test" } }, language: "fr" }).error;
    RETURN ($err(429)).code = "CONNECT_REMOTE_RATE_LIMITED" AND ($err(429)).details.retry_after = "2"
        AND ($err(401)).code = "CONNECT_REMOTE_AUTH_FAILED" AND ($err(503)).code = "CONNECT_REMOTE_UNAVAILABLE"
        AND ($err(403)).code = "CONNECT_REMOTE_REJECTED" AND ($err(403)).details == { status: 403 };
};

-- test: issue_changes : une création dite une seule fois : jamais « créé » pour une fiche déjà vue puis modifiée, « créé » pour une création modifiée entre deux passes
-- en tant que: runner
{
    LET $row = |$id: any, $made: any, $changed: any| { id: $id, key: "A-1", fields: { created: $made, updated: $changed } };
    LET $read = fn::connect_op_jira_v0_issue_changes_response({ response: { status: 200, headers: {}, body: { issues: [$row("1", "2026-12-01T09:00:00.000Z", "2026-12-01T10:05:00.000Z"), $row("2", "2026-12-01T10:01:00.000Z", "2026-12-01T10:05:00.000Z"), $row("3", "2026-12-01T10:00:00.000Z", "2026-12-01T10:05:00.000Z"), $row("4", "2026-12-01T10:02:00.000Z", "2026-12-01T10:02:00.000Z")] } }, input: { cursor: "2026-12-01T10:00:00.000Z" }, page: NONE, language: "fr" });
    LET $types = object::from_entries(array::map($read.data.output.items, |$i| [string::split($i.key, "|")[0], array::last(string::split($i.type, "."))]));
    -- 1 et 3 : créées avant le curseur ou à sa date ; 2 : créée après, modifiée depuis ; 4 : jamais modifiée
    RETURN $types == { "1": "updated", "2": "created", "3": "updated", "4": "created" };
};

-- test: issue_changes : une date impossible (mois 13) ou entourée d'espaces est une réponse refusée, jamais une erreur de la base
-- en tant que: runner
{
    LET $read = |$date: string| fn::connect_op_jira_v0_issue_changes_response({
        response: { status: 200, headers: {}, body: { issues: [{ id: "10001", key: "DEVIS-1", fields: { summary: "Chiffrage de la toiture", status: { name: "À faire" }, issuetype: { name: "Tâche" }, project: { key: "DEVIS" }, created: "2026-01-10T09:00:00.000+0100", updated: $date } }], nextPageToken: "suite" } },
        input: { cursor: "2026-01-15T10:00:00.000Z", jql: "project = DEVIS" }, page: {}, language: "fr"
    });
    RETURN ($read("2026-01-15T11:00:00.250+0100")).ok
        AND ($read("2026-13-15T11:00:00.250+0100")).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($read(" 2026-01-15T11:00:00.250+0100")).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($read("2026-01-15T11:00:00.250+0100 ")).error.code = "CONNECT_RESPONSE_INVALID";
};
