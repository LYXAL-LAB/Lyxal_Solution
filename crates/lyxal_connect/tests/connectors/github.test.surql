-- lyxal-test: assertions
-- Connecteur github : fonctions propres jouées sous l'identité sans droits des fonctions de
-- connecteurs (« qui suis-je » d'un utilisateur et d'une installation, contenu à chemin en
-- plusieurs segments, déclencheurs par interrogation des notifications et des événements d'un
-- dépôt, page suivante lue dans l'en-tête Link, erreurs de débit de GitHub) ; opérations
-- déclarées : style d'erreur github et pagination par l'en-tête Link.
-- connecteurs: github
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : en-tête, moyens, essai et « qui suis-je », déclencheurs, en-têtes fixes
-- en tant que: runner
{
    LET $pkg = fn::test_connector_github();
    LET $ids = $pkg.operations.id;
    LET $list = array::find($pkg.operations, |$o| $o.id = "repo_issue_list");
    RETURN $pkg.header.id = "github" AND $pkg.header.base_url = "https://api.github.com"
        AND $pkg.header.test.operation = "user_whoami" AND $pkg.header.whoami.operation = "user_whoami"
        AND $pkg.header.auth.kind == ["oauth2_code", "github_app_installation", "bearer"]
        AND $pkg.header.auth[1].whoami.operation = "installation_whoami"
        AND $pkg.header.triggers.id == ["repo_events", "org_events", "notifications", "repo_events_polled"]
        AND array::len($ids) = 1198
        AND $ids CONTAINSALL ["user_whoami", "installation_whoami", "repo_content_get", "notification_changes", "repo_event_changes"]
        AND $list.http.headers == { accept: "application/vnd.github+json", "x-github-api-version": "2022-11-28" }
        AND $list.pagination == { style: "link_header" } AND $list.errors == { style: "github" };
};

-- test: user_whoami : requête, compte extérieur, jeton refusé, réponse illisible
-- en tant que: runner
RETURN fn::connect_op_github_v0_user_whoami_request({ input: {}, config: {}, account: {}, language: "fr" })
        == { method: "GET", path: ["user"], headers: { accept: "application/vnd.github+json", "x-github-api-version": "2022-11-28" }, auth: "default" }
    AND fn::connect_op_github_v0_user_whoami_response({ response: { status: 200, headers: {}, body: { login: "exemple", id: 1001, type: "User" } }, input: {}, language: "fr" }).data
        == { output: { account_id: "1001", account_label: "exemple", type: "User" } }
    AND fn::connect_op_github_v0_user_whoami_response({ response: { status: 401, headers: {}, body: { message: "Bad credentials" } }, input: {}, language: "fr" }).error.code = "CONNECT_REMOTE_AUTH_FAILED"
    AND fn::connect_op_github_v0_user_whoami_response({ response: { status: 200, headers: {}, body: { login: "exemple" } }, input: {}, language: "fr" }).error.code = "CONNECT_RESPONSE_INVALID";

-- test: installation_whoami : propriétaire du premier dépôt, installation sans dépôt, débit (x-ratelimit-reset)
-- en tant que: runner
{
    LET $call = |$status: int, $headers: object, $body: any| fn::connect_op_github_v0_installation_whoami_response({ response: { status: $status, headers: $headers, body: $body }, input: {}, language: "fr" });
    LET $limited = $call(403, { "x-ratelimit-remaining": "0", "x-ratelimit-reset": <string> (time::unix(time::now()) + 60) }, { message: "API rate limit exceeded" });
    RETURN fn::connect_op_github_v0_installation_whoami_request({ input: {}, config: {}, account: {}, language: "fr" }).query == { per_page: "1" }
        AND ($call(200, {}, { total_count: 1, repositories: [{ owner: { id: 2002, login: "organisation-essai", type: "Organization" } }] })).data
            == { output: { account_id: "2002", account_label: "organisation-essai", type: "Organization" } }
        AND ($call(200, {}, { total_count: 0, repositories: [] })).error.details == { status: 200, provider_code: "no_repository" }
        AND ($call(200, {}, { total_count: 0 })).error.code = "CONNECT_RESPONSE_INVALID"
        AND $limited.error.code = "CONNECT_REMOTE_RATE_LIMITED" AND <int> $limited.error.details.retry_after <= 60
        AND ($call(403, { "retry-after": "30" }, {})).error.details == { status: 403, retry_after: "30" }
        AND ($call(502, {}, {})).error.code = "CONNECT_REMOTE_UNAVAILABLE"
        AND ($call(404, {}, {})).error.code = "CONNECT_REMOTE_REJECTED";
};

-- test: repo_content_get : chemin découpé en segments, référence facultative ; réponse déclarée
-- en tant que: runner
{
    LET $op = array::find(fn::test_connector_github().operations, |$o| $o.id = "repo_content_get");
    RETURN fn::connect_op_github_v0_repo_content_get_request({ input: { owner: "exemple", repo: "depot", path: "docs/guide/lisez-moi.md" }, config: {}, account: {}, language: "fr" })
            == { method: "GET", path: ["repos", "exemple", "depot", "contents", "docs", "guide", "lisez-moi.md"], headers: { accept: "application/vnd.github+json", "x-github-api-version": "2022-11-28" }, auth: "default" }
        AND fn::connect_op_github_v0_repo_content_get_request({ input: { owner: "exemple", repo: "depot", path: "README.md", ref: "v1.2" }, config: {}, account: {}, language: "fr" }).query == { ref: "v1.2" }
        AND fn::connect_declared_response($op, { response: { status: 200, headers: {}, body: { type: "file", name: "README.md" } }, input: {}, language: "fr" }).data == { output: { type: "file", name: "README.md" } }
        AND fn::connect_declared_response($op, { response: { status: 404, headers: {}, body: { message: "Not Found" } }, input: {}, language: "fr" }).error.code = "CONNECT_REMOTE_REJECTED";
};

-- test: aide link_next : page suivante de l'en-tête Link, dernière page, en-tête absent
-- en tant que: runner
RETURN fn::connect_op_github_v0_link_next("<https://api.github.com/user/repos?page=2>; rel=\"next\", <https://api.github.com/user/repos?page=5>; rel=\"last\"") = "https://api.github.com/user/repos?page=2"
    AND fn::connect_op_github_v0_link_next("<https://api.github.com/user/repos?page=1>; rel=\"first\", <https://api.github.com/user/repos?page=4>; rel=\"prev\"") IS NONE
    AND fn::connect_op_github_v0_link_next(NONE) IS NONE;

-- test: notification_changes : premier passage (sans since, curseur seul), passe suivante, page suivante (url, top), dernière page
-- en tant que: runner
{
    LET $thread = |$id: string, $at: string| { id: $id, unread: true, reason: "mention", updated_at: $at, subject: { title: "Sujet", url: "https://api.github.com/repos/exemple/depot/issues/1", type: "Issue" }, repository: { full_name: "exemple/depot" } };
    LET $first = fn::connect_op_github_v0_notification_changes_request({ input: { participating: false }, config: {}, account: {}, language: "fr" });
    LET $again = fn::connect_op_github_v0_notification_changes_request({ input: { cursor: "2026-12-01T08:00:00Z", participating: true }, config: {}, account: {}, language: "fr" });
    LET $page = fn::connect_op_github_v0_notification_changes_request({ input: { cursor: "2026-12-01T08:00:00Z" }, config: {}, account: {}, page: { url: "https://api.github.com/notifications?page=2", top: "2026-12-02T00:00:00Z" }, language: "fr" });
    LET $initial = fn::connect_op_github_v0_notification_changes_response({ response: { status: 200, headers: {}, body: [$thread("1", "2026-11-30T10:00:00Z")] }, input: { participating: false }, language: "fr" });
    LET $empty = fn::connect_op_github_v0_notification_changes_response({ response: { status: 200, headers: {}, body: [] }, input: { participating: false }, language: "fr" });
    LET $more = fn::connect_op_github_v0_notification_changes_response({ response: { status: 200, headers: { link: "<https://api.github.com/notifications?page=2>; rel=\"next\"" }, body: [$thread("2", "2026-12-01T09:00:00Z")] }, input: { cursor: "2026-12-01T08:00:00Z" }, language: "fr" });
    LET $last = fn::connect_op_github_v0_notification_changes_response({ response: { status: 200, headers: {}, body: [$thread("3", "2026-12-01T08:30:00Z")] }, input: { cursor: "2026-12-01T08:00:00Z" }, page: { url: "https://api.github.com/notifications?page=2", top: "2026-12-01T09:00:00Z" }, language: "fr" });
    RETURN $first == { method: "GET", path: ["notifications"], query: { per_page: "50", all: "true", participating: "false" }, headers: { accept: "application/vnd.github+json", "x-github-api-version": "2022-11-28" }, auth: "default" }
        AND $again.query == { per_page: "50", all: "true", participating: "true", since: "2026-12-01T08:00:00Z" }
        AND $page == { method: "GET", url: "https://api.github.com/notifications?page=2", headers: { accept: "application/vnd.github+json", "x-github-api-version": "2022-11-28" }, auth: "default" }
        AND $initial.data.output.cursor = "2026-11-30T10:00:00Z" AND $initial.data.next IS NONE
        AND type::is_string($empty.data.output.cursor) AND $empty.data.output.items == []
        AND $more.data.next == { url: "https://api.github.com/notifications?page=2", top: "2026-12-01T09:00:00Z" } AND $more.data.output.cursor IS NONE
        AND $more.data.output.items[0].key = "2@2026-12-01T09:00:00Z" AND $more.data.output.items[0].at = "2026-12-01T09:00:00Z"
        AND $last.data.output.cursor = "2026-12-01T09:00:00Z" AND $last.data.next IS NONE
        AND fn::connect_op_github_v0_notification_changes_response({ response: { status: 200, headers: {}, body: { message: "inattendu" } }, input: {}, language: "fr" }).error.code = "CONNECT_RESPONSE_INVALID"
        AND fn::connect_op_github_v0_notification_changes_response({ response: { status: 429, headers: { "retry-after": "5" }, body: {} }, input: {}, language: "fr" }).error.details == { status: 429, retry_after: "5" };
};

-- test: repo_event_changes : premier passage, événements plus récents que le curseur, page suivante tant que tout est nouveau
-- en tant que: runner
{
    LET $sample = |$id: string| { id: $id, type: "PushEvent", actor: { login: "exemple" }, repo: { name: "exemple/depot" }, payload: { ref: "refs/heads/main" }, public: false, created_at: "2026-12-02T10:00:00Z" };
    LET $link = { link: "<https://api.github.com/repositories/5001/events?page=2>; rel=\"next\"" };
    LET $request = fn::connect_op_github_v0_repo_event_changes_request({ input: { owner: "exemple", repo: "depot" }, config: {}, account: {}, language: "fr" });
    LET $initial = fn::connect_op_github_v0_repo_event_changes_response({ response: { status: 200, headers: $link, body: [$sample("12"), $sample("11")] }, input: { owner: "exemple", repo: "depot" }, language: "fr" });
    LET $all_new = fn::connect_op_github_v0_repo_event_changes_response({ response: { status: 200, headers: $link, body: [$sample("15"), $sample("14")] }, input: { cursor: "12" }, language: "fr" });
    LET $reached = fn::connect_op_github_v0_repo_event_changes_response({ response: { status: 200, headers: $link, body: [$sample("13"), $sample("12")] }, input: { cursor: "12" }, page: { url: "https://api.github.com/repositories/5001/events?page=2", top: "15" }, language: "fr" });
    RETURN $request == { method: "GET", path: ["repos", "exemple", "depot", "events"], query: { per_page: "100" }, headers: { accept: "application/vnd.github+json", "x-github-api-version": "2022-11-28" }, auth: "default" }
        AND fn::connect_op_github_v0_repo_event_changes_request({ input: { owner: "exemple", repo: "depot", cursor: "12" }, config: {}, account: {}, page: { url: "https://api.github.com/repositories/5001/events?page=2", top: "15" }, language: "fr" }).url = "https://api.github.com/repositories/5001/events?page=2"
        AND $initial.data == { output: { items: [], cursor: "12" } }
        AND $all_new.data.next == { url: "https://api.github.com/repositories/5001/events?page=2", top: "15" } AND $all_new.data.output.items.key == ["15", "14"]
        AND $reached.data == { output: { items: [{ key: "13", at: "2026-12-02T10:00:00Z", type: "PushEvent", data: { id: "13", type: "PushEvent", created_at: "2026-12-02T10:00:00Z", actor: "exemple", repository: "exemple/depot", action: NONE, ref: "refs/heads/main", public: false } }], cursor: "15" } }
        AND fn::connect_op_github_v0_repo_event_changes_response({ response: { status: 200, headers: {}, body: [{ id: "abc" }] }, input: {}, language: "fr" }).error.code = "CONNECT_RESPONSE_INVALID"
        AND fn::connect_op_github_v0_repo_event_changes_response({ response: { status: 404, headers: {}, body: { message: "Not Found" } }, input: {}, language: "fr" }).error.code = "CONNECT_REMOTE_REJECTED";
};

-- test: error et owner_response : débit (429, 403 épuisé), identifiants refusés, indisponibilité, refus ; propriétaire lu ou refusé
-- en tant que: runner
{
    LET $err = |$status: int, $headers: object| fn::connect_op_github_v0_error({ response: { status: $status, headers: $headers, body: {} }, language: "fr" });
    RETURN ($err(429, { "retry-after": "7" })).error.details == { status: 429, retry_after: "7" }
        AND ($err(403, { "x-ratelimit-remaining": "0" })).error.code = "CONNECT_REMOTE_RATE_LIMITED"
        AND ($err(403, {})).error.code = "CONNECT_REMOTE_REJECTED"
        AND ($err(401, {})).error.code = "CONNECT_REMOTE_AUTH_FAILED"
        AND ($err(502, {})).error.code = "CONNECT_REMOTE_UNAVAILABLE"
        AND fn::connect_op_github_v0_owner_response({ response: { status: 200 }, language: "fr" }, { id: 42, login: "exemple", type: "User" }).data == { output: { account_id: "42", account_label: "exemple", type: "User" } }
        AND fn::connect_op_github_v0_owner_response({ response: { status: 200 }, language: "fr" }, { login: "exemple" }).error.code = "CONNECT_RESPONSE_INVALID";
};

-- test: alertes d'un dépôt : page suivante de l'en-tête Link, sans numéro de page ajouté aux curseurs before et after de l'appelant
-- en tant que: runner
{
    LET $op = |$id: string| array::find(fn::test_connector_github().operations, |$o| $o.id = $id);
    LET $list = $op("repo_code_scanning_alert_list");
    LET $asked = { owner: "exemple", repo: "depot", before: "curseur" };
    LET $url = "https://api.github.com/repositories/5001/code-scanning/alerts?before=suite";
    LET $first = fn::connect_declared_response($list, { response: { status: 200, headers: { link: "<" + $url + ">; rel=\"next\"" }, body: [{ number: 1 }] }, input: $asked, language: "fr" });
    RETURN fn::connect_declared_request($list, { input: $asked, config: {}, account: {}, language: "fr" }).query == { before: "curseur" }
        AND $first.data.next == { url: $url } AND ($op("repo_secret_scanning_alert_list")).pagination == { style: "link_header" };
};
