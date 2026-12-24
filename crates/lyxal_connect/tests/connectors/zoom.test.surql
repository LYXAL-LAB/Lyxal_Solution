-- lyxal-test: assertions
-- Connecteur Zoom (lot C8 b) : fonctions propres jouées sous l'identité sans droits des
-- fonctions de connecteurs (« qui suis-je », erreurs) ; réunions
-- sans mot de passe en entrée, pages par jeton, liens d'entrée et codes d'accès déclarés retirés.
-- connecteurs: zoom
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : en-tête, moyens, essai, services, opérations, exclusions, secrets retirés
-- en tant que: runner
{
    LET $pkg = fn::test_connector_zoom();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    RETURN $pkg.header.id = "zoom" AND $pkg.header.version = "0.1.0"
        AND array::len($pkg.operations) = 189 AND array::len($pkg.header.services) = 8
        AND array::len(array::filter($pkg.operations, |$o| $o.effect = "read")) = 105
        AND $pkg.header.test.operation = "user_whoami" AND $pkg.header.whoami.operation = "user_whoami"
        AND ($op("user_whoami")).functions == { request: true, response: true } AND ($op("user_whoami")).http IS NONE
        AND $pkg.header.auth.kind == ["oauth2_code"] AND $pkg.header.auth[0].pkce = "none" AND $pkg.header.auth[0].default_scopes == ["user:read:user"]
        AND !$pkg.header.triggers
        -- Liens d'entrée et de démarrage, codes d'accès, clé d'animation, adresses d'enregistrement
        AND array::all(["meeting_create", "meeting_get"], |$id| ($op($id)).output.redact CONTAINSALL ["start_url", "join_url", "password", "encrypted_password", "h323_password"])
        AND ($op("meeting_list")).output.redact CONTAINS "join_url" AND ($op("user_list")).output.redact CONTAINS "host_key"
        AND ($op("recording_list")).output.redact CONTAINSALL ["download_url", "play_url", "share_url", "recording_play_passcode"]
        AND array::all($pkg.operations, |$o| object::keys($o.input.fields) CONTAINSNONE ["password", "passcode", "host_key"]);
};

-- test: opérations déclarées : réunion créée, page suivante, mot de passe refusé en entrée
-- en tant que: runner
{
    LET $op = |$id: string| array::find(fn::test_connector_zoom().operations, |$o| $o.id = $id);
    LET $create = $op("meeting_create");
    LET $wanted = { user_id: "me", topic: "Point d'équipe", type: 2, start_time: "2026-01-15T10:30:00Z", duration: 30 };
    LET $sent = fn::connect_declared_request($create, { input: $wanted, config: {}, account: {}, language: "fr" });
    LET $list = $op("meeting_list");
    LET $asked = { user_id: "me", page_size: 1 };
    LET $page = fn::connect_declared_response($list, { response: { status: 200, headers: {}, body: { meetings: [{ id: 1 }], next_page_token: "suite" } }, input: $asked, language: "fr" });
    LET $second = fn::connect_declared_request($list, { input: $asked, config: {}, account: {}, page: $page.data.next, language: "fr" });
    LET $last = fn::connect_declared_response($list, { response: { status: 200, headers: {}, body: { meetings: [], next_page_token: "" } }, input: $asked, language: "fr" });
    LET $registrant = ($op("meeting_registrant_add")).input;
    RETURN fn::connect_input_check($wanted, $create.input).valid AND $sent.path == ["users", "me", "meetings"] AND $sent.body.json.topic = "Point d'équipe" AND $sent.body.json.duration = 30
        AND !fn::connect_input_check(object::extend($wanted, { password: "abc" }), $create.input).valid
        AND !fn::connect_input_check(object::extend($wanted, { settings: { audio_conference_info: "code 123" } }), $create.input).valid
        AND $page.data.next == { next_page_token: "suite" } AND $second.query.next_page_token = "suite" AND !$last.data.next
        -- Liste de Zoom qui admet un texte vide : valeur vide acceptée, valeur inconnue refusée
        AND fn::connect_input_check({ meeting_id: 1, first_name: "Camille", email: "personne@exemple.test", no_of_employees: "1-20" }, $registrant).valid
        AND fn::connect_input_check({ meeting_id: 1, first_name: "Camille", email: "personne@exemple.test", no_of_employees: "" }, $registrant).valid
        AND !fn::connect_input_check({ meeting_id: 1, first_name: "Camille", email: "personne@exemple.test", no_of_employees: "autre" }, $registrant).valid
        -- Numéro de page déprécié, contraire au jeton de page : absent des entrées
        AND !fn::connect_input_check(object::extend($asked, { page_number: 2 }), $list.input).valid;
};

-- test: user_whoami : requête, compte, libellés de repli, erreurs
-- en tant que: runner
{
    LET $call = |$status: int, $headers: object, $body: any| fn::connect_op_zoom_v0_user_whoami_response({ response: { status: $status, headers: $headers, body: $body }, input: {}, config: {}, language: "fr" });
    LET $doc = |$id: any, $name: any| { id: $id, display_name: $name, email: "personne@exemple.test", pmi: 1 };
    RETURN fn::connect_op_zoom_v0_user_whoami_request({ input: {}, config: {}, account: {}, language: "fr" })
            == { method: "GET", path: ["users", "me"], auth: "default" }
        AND ($call(200, {}, $doc("AAAA", "Camille Exemple"))).data == { output: { account_id: "AAAA", account_label: "Camille Exemple" } }
        AND ($call(200, {}, $doc("AAAA", NONE))).data.output.account_label = "AAAA"
        AND ($call(200, {}, $doc("AAAA", string::repeat("x", 201)))).data.output.account_label = "AAAA"
        AND ($call(200, {}, { id: "AAAA", first_name: "Repli" })).data.output.account_label = "Repli"
        AND ($call(200, {}, $doc(NONE, "Camille Exemple"))).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(200, {}, $doc(string::repeat("c", 65), "Camille Exemple"))).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(200, {}, "")).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(204, {}, "")).error.code = "CONNECT_REMOTE_REJECTED"
        AND ($call(401, {}, {})).error.details == { status: 401 }
        AND ($call(429, { "retry-after": "2" }, {})).error.details == { status: 429, retry_after: "2" }
        AND ($call(429, { "retry-after": "une attente trop longue" }, {})).error.details == { status: 429 }
        AND ($call(502, {}, "")).error.code = "CONNECT_REMOTE_UNAVAILABLE";
};

-- test: erreurs : classe et détails lus dans le statut, corps jamais recopié
-- en tant que: runner
{
    LET $err = |$status: int| fn::connect_op_zoom_v0_error({ response: { status: $status, headers: {}, body: { message: "personne@exemple.test" } }, language: "fr" }).error;
    RETURN ($err(429)).code = "CONNECT_REMOTE_RATE_LIMITED" AND ($err(429)).details == { status: 429 }
        AND ($err(401)).code = "CONNECT_REMOTE_AUTH_FAILED"
        AND ($err(503)).code = "CONNECT_REMOTE_UNAVAILABLE"
        AND ($err(422)).code = "CONNECT_REMOTE_REJECTED" AND ($err(422)).details == { status: 422 };
};
