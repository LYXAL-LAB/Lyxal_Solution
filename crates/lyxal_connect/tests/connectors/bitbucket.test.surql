-- lyxal-test: assertions
-- Connecteur bitbucket (lot P5, travail d'équipe) : opérations déclarées, « qui suis-je » et commit
-- d'un fichier en fonctions propres.
-- connecteurs: bitbucket
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : moyens, portées, webhook signé, secrets retirés
-- en tant que: runner
{
    LET $pkg = fn::test_connector_bitbucket();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    RETURN $pkg.header.base_url = "https://api.bitbucket.org/2.0" AND $pkg.header.auth.kind == ["basic", "oauth2_code"]
        AND $pkg.header.auth[1].client_auth = "client_secret_basic" AND $pkg.header.auth[1].default_scopes == ["account", "repository", "pullrequest"]
        AND $pkg.header.triggers.id == ["events"] AND $pkg.header.triggers[0].signature.header = "x-hub-signature"
        AND $pkg.header.triggers[0].signature.prefix = "sha256=" AND $pkg.header.triggers[0].event_type_header = "x-event-key"
        AND array::len($pkg.operations) = 190
        AND ($op("repo_pipeline_step_get")).output.redact == ["password"]
        AND ($op("repo_pipeline_run")).input.fields.variables IS NONE;
};

-- test: pull_request_list : adresse complète de la page suivante, 50 par page au plus ; erreur sans code du fournisseur
-- en tant que: runner
{
    LET $op = array::find(fn::test_connector_bitbucket().operations, |$o| $o.id = "pull_request_list");
    LET $read = |$body: object| fn::connect_declared_response($op, { response: { status: 200, headers: {}, body: $body }, input: {}, language: "fr" });
    LET $url = "https://api.bitbucket.org/2.0/repositories/a/b/pullrequests?page=2";
    LET $refused = fn::connect_declared_response($op, { response: { status: 404, headers: {}, body: { type: "error", error: { message: "texte" } } }, input: {}, language: "fr" });
    RETURN ($read({ values: [{ id: 1 }], next: $url })).data.next == { url: $url } AND ($read({ values: [{ id: 1 }] })).data.next IS NONE
        AND !(fn::connect_input_check({ workspace: "a", repo_slug: "b", pagelen: 51 }, $op.input)).valid
        AND (fn::connect_input_check({ workspace: "a", repo_slug: "b", pagelen: 50 }, $op.input)).valid
        AND $refused.error.code = "CONNECT_REMOTE_REJECTED" AND $refused.error.details == { status: 404 };
};

-- test: repo_file_get et repo_src_root_list : chemin en un segment, racine avec barre oblique finale, chemin absolu refusé
-- en tant que: runner
{
    LET $ops = fn::test_connector_bitbucket().operations;
    LET $file = array::find($ops, |$o| $o.id = "repo_file_get");
    LET $root = array::find($ops, |$o| $o.id = "repo_src_root_list");
    LET $given = { workspace: "a", repo_slug: "b", commit: "main", path: "src/devis.py" };
    RETURN (fn::connect_declared_request($file, { input: $given, config: {}, account: {}, language: "fr" })).path == ["repositories", "a", "b", "src", "main", "src/devis.py"]
        AND $root.http.trailing_slash = true AND $file.output.format = "binary"
        AND !(fn::connect_input_check(object::extend($given, { path: "/src" }), $file.input)).valid;
};

-- test: user_whoami : identifiant et nom affiché ; erreurs classées
-- en tant que: runner
{
    LET $call = |$status: int, $headers: object, $body: any| fn::connect_op_bitbucket_v0_user_whoami_response({ response: { status: $status, headers: $headers, body: $body }, input: {}, language: "fr" });
    RETURN ($call(200, {}, { uuid: "{1}", display_name: "Camille" })).data.output == { account_id: "{1}", account_label: "Camille" }
        AND ($call(200, {}, { uuid: "{1}" })).data.output.account_label = "{1}"
        AND ($call(200, {}, {})).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(401, {}, {})).error.code = "CONNECT_REMOTE_AUTH_FAILED"
        AND ($call(429, { "retry-after": "60" }, {})).error.details == { status: 429, retry_after: "60" }
        AND ($call(503, {}, NONE)).error.code = "CONNECT_REMOTE_UNAVAILABLE"
        AND ($call(403, {}, {})).error.code = "CONNECT_REMOTE_REJECTED";
};

-- test: repo_file_commit : fichier sous son chemin absolu, champs absents omis, 4 000 000 de caractères au plus
-- en tant que: runner
{
    LET $op = array::find(fn::test_connector_bitbucket().operations, |$o| $o.id = "repo_file_commit");
    LET $given = { workspace: "a", repo_slug: "b", path: "docs/message", content_type: "text/plain", content_base64: "Qm9u", message: "Ajout" };
    LET $request = fn::connect_op_bitbucket_v0_repo_file_commit_request({ input: $given, config: {}, account: {}, language: "fr" });
    LET $full = fn::connect_op_bitbucket_v0_repo_file_commit_request({ input: object::extend($given, { branch: "main", author: "Camille <client@exemple.test>", parents: "0123" }), config: {}, account: {}, language: "fr" });
    RETURN $request.path == ["repositories", "a", "b", "src"] AND $request.body.value.fields == { message: "Ajout" }
        AND $request.body.value.file == { field: "/docs/message", filename: "message", content_type: "text/plain", content_base64: "Qm9u" }
        AND $full.body.value.fields == { message: "Ajout", branch: "main", author: "Camille <client@exemple.test>", parents: "0123" }
        AND (fn::connect_input_check($given, $op.input)).valid AND !(fn::connect_input_check(object::extend($given, { path: "docs//a" }), $op.input)).valid;
};
