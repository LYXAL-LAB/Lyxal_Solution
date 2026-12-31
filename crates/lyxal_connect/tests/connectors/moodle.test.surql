-- lyxal-test: assertions
-- Connecteur moodle (lot P7, formation) : services web à adresse saisie, refus rendus dans un
-- 200, « qui suis-je » et interrogation des remises de devoirs en fonctions propres.
-- connecteurs: moodle
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : jeton posé par Rust dans le formulaire, jamais demandé ; aucun mot de passe saisi ; clé d'un groupe et mot de passe d'un test retirés
-- en tant que: runner
{
    LET $pkg = fn::test_connector_moodle();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    RETURN $pkg.header.destination = "user_chosen" AND $pkg.header.auth == [{ kind: "body_key", apply: "body_key", parts: ["token"], body_key: { format: "form", fields: { wstoken: "token" } } }]
        AND array::len($pkg.operations) = 55
        AND array::all($pkg.operations, |$o| $o.input.fields.wstoken IS NONE AND $o.input.fields.password IS NONE)
        AND ($op("group_list")).output.redact == ["enrolmentkey"] AND ($op("quiz_list")).output.redact == ["password"];
};

-- test: user_create : mot de passe créé et envoyé par Moodle, champs absents non envoyés ; inscription en formulaire à crochets
-- en tant que: runner
{
    LET $pkg = fn::test_connector_moodle();
    LET $call = |$id: string, $given: object| (fn::connect_declared_request(array::find($pkg.operations, |$o| $o.id = $id), { input: $given, config: {}, account: {}, language: "fr" }));
    LET $user = $call("user_create", { username: "camille", firstname: "Camille", lastname: "Exemple", email: "camille@exemple.test" });
    LET $enrol = $call("enrolment_create", { course_id: 12, user_id: 7, role_id: 5 });
    RETURN $user.query == { wsfunction: "core_user_create_users", moodlewsrestformat: "json" }
        AND $user.body.value == { users: [{ createpassword: 1, username: "camille", firstname: "Camille", lastname: "Exemple", email: "camille@exemple.test" }] }
        AND $enrol.body.value == { enrolments: [{ roleid: 5, userid: 7, courseid: 12 }] };
};

-- test: refus dans un 200 : jamais un succès, texte du site jamais recopié ; réponse sans valeur acceptée
-- en tant que: runner
{
    LET $op = array::find(fn::test_connector_moodle().operations, |$o| $o.id = "enrolment_create");
    LET $read = |$body: any| fn::connect_declared_response($op, { response: { status: 200, headers: {}, body: $body }, input: {}, language: "fr" });
    LET $refused = $read({ exception: "moodle_exception", errorcode: "nopermissions", message: "texte du site" });
    RETURN $refused.error.code = "CONNECT_REMOTE_REJECTED" AND $refused.error.details == { status: 200, provider_code: "nopermissions" }
        AND ($read(NULL)).ok;
};

-- test: site_whoami : clé privée de la personne jamais rendue, jeton refusé reconnu
-- en tant que: runner
{
    LET $read = |$body: any| fn::connect_op_moodle_v0_site_whoami_response({ response: { status: 200, headers: {}, body: $body }, input: {}, language: "fr" });
    RETURN ($read({ siteurl: "https://moodle.example", userid: 2, sitename: "", userprivateaccesskey: "motif-exemple" })).data.output == { account_id: "https://moodle.example|2", account_label: "https://moodle.example" }
        AND ($read({ errorcode: "invalidtoken", message: "texte" })).error.code = "CONNECT_REMOTE_AUTH_FAILED"
        AND ($read({ sitename: "Site" })).error.code = "CONNECT_RESPONSE_INVALID";
};

-- test: submission_changes : premier passage sans rien signaler, relecture depuis le curseur, même ancien
-- en tant que: runner
{
    LET $ask = |$given: object| (fn::connect_op_moodle_v0_submission_changes_request({ input: $given, language: "fr" })).body.value;
    LET $read = |$given: object, $rows: any| fn::connect_op_moodle_v0_submission_changes_response({ response: { status: 200, headers: {}, body: { assignments: [{ assignmentid: 61, submissions: $rows }] } }, input: $given, language: "fr" });
    LET $new = { id: 82, userid: 7, status: "submitted", attemptnumber: 0, timecreated: 1700000500, timemodified: 1700000500 };
    LET $old = { id: 81, userid: 8, status: "draft", attemptnumber: 0, timecreated: 1600000000, timemodified: 1700000100 };
    LET $first = $read({ assignment_ids: [61] }, [$old, $new]);
    LET $next = $read({ assignment_ids: [61], cursor: "1700000100" }, [$old, $new]);
    RETURN $ask({ assignment_ids: [61] }) == { assignmentids: [61] } AND $ask({ assignment_ids: [61], cursor: "1700000100" }) == { assignmentids: [61], since: "1700000100" }
        AND $first.data == { output: { items: [], cursor: "1700000500" } }
        AND $next.data.output.cursor = "1700000500" AND $next.data.output.items.key == ["81|1700000100", "82|1700000500"]
        AND $next.data.output.items.type == ["submission.updated", "submission.created"]
        AND ($read({ assignment_ids: [61], cursor: "1700000100" }, [])).data.output == { items: [], cursor: "1700000100" }
        AND ($read({ assignment_ids: [61] }, [{ id: 81 }])).error.code = "CONNECT_RESPONSE_INVALID";
};

-- test: requête et refus : fonction nommée dans l'adresse, code de Moodle seul gardé
-- en tant que: runner
{
    LET $answer = |$status: int, $body: any| { response: { status: $status, headers: { "retry-after": "2" }, body: $body }, language: "fr" };
    LET $err = |$status: int, $body: any| (fn::connect_op_moodle_v0_error($answer($status, $body))).error;
    RETURN (fn::connect_op_moodle_v0_site_whoami_request({ input: {}, language: "fr" })) == fn::connect_op_moodle_v0_call("core_webservice_get_site_info", {})
        AND (fn::connect_op_moodle_v0_call("f", { a: 1 })).body == { encoder: "form_brackets", value: { a: 1 } }
        AND fn::connect_op_moodle_v0_refused($answer(200, { errorcode: "accessexception" })) AND fn::connect_op_moodle_v0_refused($answer(500, NONE))
        AND !fn::connect_op_moodle_v0_refused($answer(200, NULL))
        AND ($err(200, { errorcode: "invalidtoken" })).code = "CONNECT_REMOTE_AUTH_FAILED"
        AND ($err(429, {})).code = "CONNECT_REMOTE_RATE_LIMITED" AND ($err(503, {})).code = "CONNECT_REMOTE_UNAVAILABLE"
        AND ($err(200, { errorcode: "accessexception", message: "personne@exemple.test" })).details == { status: 200, provider_code: "accessexception" };
};

-- test: submission_changes : une création dite une seule fois : jamais « créé » pour une fiche déjà vue puis modifiée, « créé » pour une création modifiée entre deux passes
-- en tant que: runner
{
    LET $row = |$id: any, $made: any, $changed: any| { id: $id, userid: 7, status: "submitted", attemptnumber: 0, timecreated: $made, timemodified: $changed };
    LET $read = fn::connect_op_moodle_v0_submission_changes_response({ response: { status: 200, headers: {}, body: { assignments: [{ assignmentid: 4, submissions: [$row(1, 1796115600, 1796119500), $row(2, 1796119260, 1796119500), $row(3, 1796119200, 1796119500), $row(4, 1796119320, 1796119320)] }] } }, input: { assignment_ids: [4], cursor: "1796119200" }, page: NONE, language: "fr" });
    LET $types = object::from_entries(array::map($read.data.output.items, |$i| [string::split($i.key, "|")[0], array::last(string::split($i.type, "."))]));
    -- 1 et 3 : créées avant le curseur ou à sa date ; 2 : créée après, modifiée depuis ; 4 : jamais modifiée
    RETURN $types == { "1": "updated", "2": "created", "3": "updated", "4": "created" };
};
