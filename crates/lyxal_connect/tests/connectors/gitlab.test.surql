-- lyxal-test: assertions
-- Connecteur gitlab (lot P5, travail d'équipe) : opérations déclarées sur une adresse saisie, « qui
-- suis-je » et interrogation des tickets et des demandes de fusion en fonctions propres.
-- connecteurs: gitlab
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : adresse saisie, moyens, deux webhooks (jeton de signature, jeton secret), corps exigés
-- en tant que: runner
{
    LET $pkg = fn::test_connector_gitlab();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    LET $note = ($op("issue_note_create")).input;
    LET $file = $op("file_get");
    LET $request = fn::connect_declared_request($file, { input: { id: "atelier/site", file_path: "src/devis.py", ref: "main" }, config: {}, account: {}, language: "fr" });
    RETURN $pkg.header.destination = "user_chosen" AND $pkg.header.base_url IS NONE
        AND $pkg.header.auth.kind == ["bearer", "oauth2_code"]
        AND $pkg.header.triggers.id == ["events", "events_token", "issues_polled", "merge_requests_polled"]
        AND $pkg.header.triggers[0].signature.secret_prefix = "whsec_" AND $pkg.header.triggers[1].verification = "shared_token"
        AND array::len($pkg.operations) = 373
        AND array::last(($op("merge_request_merge")).http.path) = "merge"
        AND (fn::connect_input_check({ id: "4", noteable_id: 3, body: "Vu" }, $note)).valid
        AND !(fn::connect_input_check({ id: "4", noteable_id: 3 }, $note)).valid
        AND $request.path == ["api", "v4", "projects", "atelier/site", "repository", "files", "src/devis.py"];
};

-- test: listes : page suivante tant que la page est pleine, une page courte ou vide finit
-- en tant que: runner
{
    LET $ops = fn::test_connector_gitlab().operations;
    LET $read = |$id: string, $body: any, $input: object| fn::connect_declared_response(array::find($ops, |$o| $o.id = $id), { response: { status: 200, headers: {}, body: $body }, input: $input, language: "fr" });
    RETURN ($read("issue_list", [{ id: 1 }, { id: 2 }], { id: 4, per_page: 2 })).data.next == { page: 2 }
        AND ($read("issue_list", [], { id: 4, per_page: 2 })).data.next IS NONE
        AND ($read("project_search", [{ id: 1 }], { id: "4", search: "a", scope: "issues", per_page: 1 })).data.next == { page: 2 };
};

-- test: user_whoami : numéro et nom d'utilisateur ; erreurs classées, texte de GitLab jamais recopié
-- en tant que: runner
{
    LET $call = |$status: int, $headers: object, $body: any| fn::connect_op_gitlab_v0_user_whoami_response({ response: { status: $status, headers: $headers, body: $body }, input: {}, language: "fr" });
    RETURN ($call(200, {}, { id: 12, username: "camille.exemple" })).data.output == { account_id: "12", account_label: "camille.exemple" }
        AND ($call(200, {}, { id: 12 })).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(401, {}, { message: "401 Unauthorized" })).error.code = "CONNECT_REMOTE_AUTH_FAILED"
        AND ($call(403, {}, { error: "insufficient_scope" })).error.details == { status: 403 }
        AND ($call(429, { "retry-after": "10" }, {})).error.details == { status: 429, retry_after: "10" }
        AND ($call(502, {}, NONE)).error.code = "CONNECT_REMOTE_UNAVAILABLE";
};

-- test: issue_changes, premier passage : l'élément modifié en dernier donne le curseur, rien de signalé
-- en tant que: runner
{
    LET $request = fn::connect_op_gitlab_v0_issue_changes_request({ input: { project_id: "atelier/site" }, config: {}, account: {}, language: "fr" });
    LET $read = |$list: array| fn::connect_op_gitlab_v0_issue_changes_response({ response: { status: 200, headers: {}, body: $list }, input: { project_id: "4" }, language: "fr" });
    RETURN $request.path == ["api", "v4", "projects", "atelier/site", "issues"]
        AND $request.query == { scope: "all", order_by: "updated_at", sort: "desc", per_page: "1" }
        AND ($read([{ id: 1, updated_at: "2026-01-15T11:00:00.250+01:00" }])).data == { output: { items: [], cursor: "2026-01-15T10:00:00.250Z" } }
        AND ($read([])).data.output.cursor = "2000-01-01T00:00:00.000Z"
        AND ($read([{ id: 1, updated_at: "hier" }])).error.code = "CONNECT_RESPONSE_INVALID";
};

-- test: merge_request_changes : borne au curseur, type selon la création, page pleine suivie depuis la dernière date rendue, dix au plus
-- en tant que: runner
{
    LET $given = { project_id: "4", cursor: "2026-01-15T10:00:00.000Z" };
    LET $request = fn::connect_op_gitlab_v0_merge_request_changes_request({ input: $given, page: { top: $given.cursor, count: 1, since: $given.cursor, page: 2 }, config: {}, account: {}, language: "fr" });
    LET $old = { id: 1, iid: 1, title: "Toiture", state: "opened", created_at: "2026-01-10T09:00:00.000Z", updated_at: "2026-01-15T10:00:00.250Z" };
    LET $new = { id: 2, iid: 2, title: "Isolation", state: "opened", created_at: "2026-01-15T11:00:00.000Z", updated_at: "2026-01-15T11:00:00.000Z" };
    LET $read = |$list: array, $count: int| (fn::connect_op_gitlab_v0_merge_request_changes_response({ response: { status: 200, headers: {}, body: $list }, input: $given, page: { top: $given.cursor, count: $count }, language: "fr" })).data;
    LET $short = $read([$old, $new], 1);
    LET $full = array::repeat($new, 100);
    RETURN $request.path[4] = "merge_requests" AND $request.query.page = "2" AND $request.query.sort = "asc" AND $request.query.updated_after = $given.cursor
        AND $short.output.items.key == ["1|2026-01-15T10:00:00.250Z", "2|2026-01-15T11:00:00.000Z"]
        AND $short.output.items.type == ["merge_request.updated", "merge_request.created"]
        AND $short.output.cursor = "2026-01-15T11:00:00.000Z" AND $short.next IS NONE
        AND ($read($full, 1)).next == { top: "2026-01-15T11:00:00.000Z", count: 2, since: "2026-01-15T11:00:00.000Z", page: 1 } AND ($read($full, 1)).output.cursor IS NONE
        AND ($read($full, 9)).next IS NONE AND ($read($full, 9)).output.cursor = "2026-01-15T11:00:00.000Z";
};

-- test: issue_changes : page suivante lue dans les en-têtes : une page courte n'est pas la dernière, une page pleine peut l'être
-- en tant que: runner
{
    LET $row = { id: 2, iid: 2, title: "Isolation", state: "opened", created_at: "2026-01-15T11:00:00.000Z", updated_at: "2026-01-15T11:00:00.000Z" };
    LET $read = |$size: int, $headers: object| (fn::connect_op_gitlab_v0_issue_changes_response({ response: { status: 200, headers: $headers, body: array::repeat($row, $size) }, input: { project_id: "4", cursor: "2026-01-15T10:00:00.000Z" }, language: "fr" })).data;
    LET $first = "<https://gitlab.example/api/v4/projects/4/issues?page=1>; rel=\"first\"";
    RETURN ($read(97, { link: $first + ", <https://gitlab.example/api/v4/projects/4/issues?page=2>; rel=\"next\"" })).next == { top: "2026-01-15T11:00:00.000Z", count: 1, since: "2026-01-15T11:00:00.000Z", page: 1 }
        AND ($read(97, { "x-next-page": "2" })).next == { top: "2026-01-15T11:00:00.000Z", count: 1, since: "2026-01-15T11:00:00.000Z", page: 1 }
        AND ($read(100, { link: $first })).next IS NONE AND ($read(100, { "x-next-page": "" })).next IS NONE
        AND ($read(100, { link: $first })).output.cursor = "2026-01-15T11:00:00.000Z";
};

-- test: issue_changes : liste qui bouge pendant la lecture : page suivante relue depuis la dernière date, numéro avancé seulement quand toute la page porte cette date
-- en tant que: runner
{
    LET $given = { project_id: "4", cursor: "2026-01-15T10:00:00.000Z" };
    LET $row = |$id: int, $changed: string| { id: $id, iid: $id, title: "T", state: "opened", created_at: "2026-01-10T09:00:00.000Z", updated_at: $changed };
    LET $read = |$list: array, $page: any| (fn::connect_op_gitlab_v0_issue_changes_response({ response: { status: 200, headers: { "x-next-page": "2" }, body: $list }, input: $given, page: $page, language: "fr" })).data.next;
    LET $moved = $read([$row(1, "2026-01-15T10:00:00.000Z"), $row(2, "2026-01-15T10:30:00.000Z")], NONE);
    LET $same = $read([$row(3, "2026-01-15T10:30:00.000Z"), $row(4, "2026-01-15T10:30:00.000Z")], $moved);
    LET $asked = (fn::connect_op_gitlab_v0_issue_changes_request({ input: $given, page: $moved, config: {}, account: {}, language: "fr" })).query;
    RETURN $moved == { top: "2026-01-15T10:30:00.000Z", count: 1, since: "2026-01-15T10:30:00.000Z", page: 1 }
        AND $asked.updated_after = "2026-01-15T10:30:00.000Z" AND $asked.page = "1"
        AND $same == { top: "2026-01-15T10:30:00.000Z", count: 2, since: "2026-01-15T10:30:00.000Z", page: 2 };
};

-- test: issue_changes : ordre ignoré une fois, lecture par numéro de page jusqu'à la fin, même si une page suivante est rangée
-- en tant que: runner
{
    LET $given = { project_id: "4", cursor: "2026-01-15T10:00:00.000Z" };
    LET $row = |$id: int, $changed: string| { id: $id, iid: $id, title: "T", state: "opened", created_at: "2026-01-10T09:00:00.000Z", updated_at: $changed };
    LET $read = |$list: array, $page: any, $more: string| (fn::connect_op_gitlab_v0_issue_changes_response({ response: { status: 200, headers: { "x-next-page": $more }, body: $list }, input: $given, page: $page, language: "fr" })).data;
    LET $mixed = $read([$row(1, "2026-01-15T12:00:00.000Z"), $row(2, "2026-01-15T10:30:00.000Z")], NONE, "2");
    LET $tidy = $read([$row(3, "2026-01-15T10:40:00.000Z"), $row(4, "2026-01-15T11:00:00.000Z")], object::extend($mixed.next, { count: 9 }), "3");
    LET $end = $read([$row(5, "2026-01-15T10:20:00.000Z")], $tidy.next, "");
    RETURN $mixed.next == { top: "2026-01-15T12:00:00.000Z", count: 1, since: "2026-01-15T10:00:00.000Z", page: 2, unordered: true }
        AND $tidy.next == { top: "2026-01-15T12:00:00.000Z", count: 10, since: "2026-01-15T10:00:00.000Z", page: 3, unordered: true }
        AND $end.next IS NONE AND array::len($end.output.items) = 1 AND $end.output.cursor = "2026-01-15T12:00:00.000Z";
};

-- test: date et aides de l'interrogation : même requête et même lecture pour les deux listes
-- en tant que: runner
{
    LET $given = { input: { project_id: "4" }, config: {}, account: {}, language: "fr" };
    LET $answer = { response: { status: 200, headers: {}, body: [{ id: 1, updated_at: "2026-01-15T10:00:00.000Z" }] }, input: { project_id: "4" }, language: "fr" };
    RETURN fn::connect_op_gitlab_v0_date("2026-01-15T11:00:00.250+01:00") = "2026-01-15T10:00:00.250Z" AND fn::connect_op_gitlab_v0_date("hier") IS NONE
        AND (fn::connect_op_gitlab_v0_changes_request($given, "issues")).path == ["api", "v4", "projects", "4", "issues"]
        AND (fn::connect_op_gitlab_v0_changes_response($answer, "issue")).data == { output: { items: [], cursor: "2026-01-15T10:00:00.000Z" } };
};

-- test: erreurs : classées, texte du service jamais recopié
-- en tant que: runner
{
    LET $err = |$status: int| fn::connect_op_gitlab_v0_error({ response: { status: $status, headers: { "retry-after": "2" }, body: { message: "personne@exemple.test" } }, language: "fr" }).error;
    RETURN ($err(429)).code = "CONNECT_REMOTE_RATE_LIMITED" AND ($err(429)).details.retry_after = "2"
        AND ($err(401)).code = "CONNECT_REMOTE_AUTH_FAILED" AND ($err(503)).code = "CONNECT_REMOTE_UNAVAILABLE"
        AND ($err(403)).code = "CONNECT_REMOTE_REJECTED" AND ($err(403)).details == { status: 403 };
};

-- test: issue_changes : une création dite une seule fois : jamais « créé » pour une fiche déjà vue puis modifiée, « créé » pour une création modifiée entre deux passes
-- en tant que: runner
{
    LET $row = |$id: any, $made: any, $changed: any| { id: $id, iid: $id, title: "T", created_at: $made, updated_at: $changed };
    LET $read = fn::connect_op_gitlab_v0_issue_changes_response({ response: { status: 200, headers: {}, body: [$row(1, "2026-12-01T09:00:00.000Z", "2026-12-01T10:05:00.000Z"), $row(2, "2026-12-01T10:01:00.000Z", "2026-12-01T10:05:00.000Z"), $row(3, "2026-12-01T10:00:00.000Z", "2026-12-01T10:05:00.000Z"), $row(4, "2026-12-01T10:02:00.000Z", "2026-12-01T10:02:00.000Z")] }, input: { project_id: "7", cursor: "2026-12-01T10:00:00.000Z" }, page: NONE, language: "fr" });
    LET $types = object::from_entries(array::map($read.data.output.items, |$i| [string::split($i.key, "|")[0], array::last(string::split($i.type, "."))]));
    -- 1 et 3 : créées avant le curseur ou à sa date ; 2 : créée après, modifiée depuis ; 4 : jamais modifiée
    RETURN $types == { "1": "updated", "2": "created", "3": "updated", "4": "created" };
};

-- test: issue_changes : une date impossible (mois 13) ou entourée d'espaces est une réponse refusée, jamais une erreur de la base
-- en tant que: runner
{
    LET $read = |$date: string| fn::connect_op_gitlab_v0_issue_changes_response({
        response: { status: 200, headers: {}, body: [{ id: 76, iid: 3, project_id: 4, title: "Fuite sous la verrière", state: "opened", author: { id: 12, username: "camille.exemple" }, web_url: "https://gitlab.example/atelier/site/-/issues/3", created_at: "2026-01-10T09:00:00.000Z", updated_at: $date }] },
        input: { project_id: "atelier/site", cursor: "2026-01-15T10:00:00.000Z" }, page: {}, language: "fr"
    });
    RETURN ($read("2026-01-15T10:00:00.250Z")).ok
        AND ($read("2026-13-15T10:00:00.250Z")).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($read(" 2026-01-15T10:00:00.250Z")).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($read("2026-01-15T10:00:00.250Z ")).error.code = "CONNECT_RESPONSE_INVALID";
};

-- test: merge_request_changes : une date impossible (mois 13) ou entourée d'espaces est une réponse refusée, jamais une erreur de la base
-- en tant que: runner
{
    LET $read = |$date: string| fn::connect_op_gitlab_v0_merge_request_changes_response({
        response: { status: 200, headers: {}, body: [{ id: 76, iid: 3, project_id: 4, title: "Ajoute le devis en ligne", state: "opened", author: { id: 12, username: "camille.exemple" }, web_url: "https://gitlab.example/atelier/site/-/merge_requests/3", created_at: "2026-01-10T09:00:00.000Z", updated_at: $date }] },
        input: { project_id: "atelier/site", cursor: "2026-01-15T10:00:00.000Z" }, page: {}, language: "fr"
    });
    RETURN ($read("2026-01-15T10:00:00.250Z")).ok
        AND ($read("2026-13-15T10:00:00.250Z")).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($read(" 2026-01-15T10:00:00.250Z")).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($read("2026-01-15T10:00:00.250Z ")).error.code = "CONNECT_RESPONSE_INVALID";
};
