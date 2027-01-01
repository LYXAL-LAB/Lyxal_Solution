-- lyxal-test: assertions
-- Connecteur wedof (lot P7, formation) : opérations déclarées, organisme de la clé et interrogation
-- des dossiers de formation et de certification en fonctions propres.
-- connecteurs: wedof
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : clé en en-tête, lecture qui rend les clés d'API absente, liens personnels retirés
-- en tant que: runner
{
    LET $pkg = fn::test_connector_wedof();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    RETURN $pkg.header.auth == [{ kind: "api_key_header", apply: "api_key_header", header: "x-api-key" }]
        AND $pkg.header.triggers.id == ["registration_folders_polled", "certification_folders_polled"]
        AND "attendeeLink" IN ($op("registration_folder_get")).output.redact
        AND ($op("webhook_create")).input.fields.secret IS NONE AND "secret" IN ($op("webhook_get")).output.redact
        AND array::all($pkg.operations, |$o| $o.http.path IS NONE OR $o.http.path != ["users", "me"]);
};

-- test: registration_folder_list : page suivante tant que la page n'est pas vide
-- en tant que: runner
{
    LET $op = array::find(fn::test_connector_wedof().operations, |$o| $o.id = "registration_folder_list");
    LET $read = |$items: any| fn::connect_declared_response($op, { response: { status: 200, headers: {}, body: $items }, input: {}, page: { page: 4 }, language: "fr" });
    RETURN <int> ($read([{ externalId: "A" }])).data.next.page = 5 AND ($read([])).data.next IS NONE;
};

-- test: organism_whoami : SIRET et nom seulement
-- en tant que: runner
{
    LET $read = |$status: int, $body: any| fn::connect_op_wedof_v0_organism_whoami_response({ response: { status: $status, headers: {}, body: $body }, input: {}, language: "fr" });
    RETURN ($read(200, { siret: "12345678900012", name: "", emails: ["personne@exemple.test"] })).data.output == { account_id: "12345678900012", account_label: "12345678900012" }
        AND ($read(200, {})).error.code = "CONNECT_RESPONSE_INVALID" AND ($read(401, {})).error.code = "CONNECT_REMOTE_AUTH_FAILED"
        AND ($read(403, { detail: "texte" })).error.details == { status: 403 };
};

-- test: dossiers modifiés : requête du premier passage puis depuis le curseur, même ancien
-- en tant que: runner
{
    LET $first = (fn::connect_op_wedof_v0_registration_folder_changes_request({ input: {}, language: "fr" })).query;
    LET $next = (fn::connect_op_wedof_v0_certification_folder_changes_request({ input: { cursor: "2024-03-01T08:00:00Z" }, page: { page: 2, top: "2024-03-02T08:00:00Z" }, language: "fr" })).query;
    RETURN $first == { sort: "lastUpdate", order: "desc", limit: "1", page: "1" }
        AND $next == { sort: "stateLastUpdate", order: "desc", limit: "100", page: "2", filterOnStateDate: "stateLastUpdate", since: "2024-03-01T08:00:00Z" };
};

-- test: dossiers modifiés : premier passage sans rien signaler, repère gardé de page en page, ni nom ni coordonnée
-- en tant que: runner
{
    LET $read = |$given: object, $page: any, $rows: any| fn::connect_op_wedof_v0_registration_folder_changes_response({ response: { status: 200, headers: {}, body: $rows }, input: $given, page: $page, language: "fr" });
    LET $new = { externalId: "D-2", state: "accepted", email: "personne@exemple.test", lastUpdate: "2024-03-01T09:00:00+01:00" };
    LET $old = { externalId: "D-1", state: "accepted", lastUpdate: "2024-02-01T09:00:00+01:00" };
    LET $given = { cursor: "2024-02-29T23:59:59Z" };
    RETURN ($read({}, NONE, [$new])).data == { output: { items: [], cursor: "2024-03-01T08:00:00Z" } }
        AND ($read($given, NONE, [$new, $old])).data.output.items.key == ["D-2|2024-03-01T09:00:00+01:00"] AND ($read($given, NONE, [$new, $old])).data.next IS NONE
        AND ($read($given, NONE, [$new])).data.next == { page: 2, top: "2024-03-01T08:00:00Z" } AND ($read($given, NONE, [$new])).data.output.items[0].data.email IS NONE
        AND ($read($given, { page: 2, top: "2024-03-01T07:00:00Z" }, [$new])).data.output.items == []
        AND ($read($given, { page: 2, top: "2024-03-05T00:00:00Z" }, [])).data.output == { items: [], cursor: "2024-03-05T00:00:00Z" }
        AND ($read($given, NONE, [{ externalId: "D-1" }])).error.code = "CONNECT_RESPONSE_INVALID";
};

-- test: dossiers de certification : date de changement d'état, même lecture que les dossiers de formation
-- en tant que: runner
{
    LET $given = { cursor: "2026-12-01T09:00:00Z" };
    LET $folder = { externalId: "CF-1", state: "success", stateLastUpdate: "2026-12-01T10:00:00.000Z", attendee: { lastName: "Exemple" } };
    LET $asked = { response: { status: 200, headers: {}, body: [$folder] }, input: $given, page: { page: 2, top: "2026-12-01T10:00:00Z" }, language: "fr" };
    LET $read = fn::connect_op_wedof_v0_certification_folder_changes_response($asked);
    RETURN (fn::connect_op_wedof_v0_changes_query({ input: $given }, "stateLastUpdate")) == { sort: "stateLastUpdate", order: "desc", limit: "100", page: "1", filterOnStateDate: "stateLastUpdate", since: "2026-12-01T09:00:00Z" }
        AND $read.data.output.items[0].key = "CF-1|2026-12-01T10:00:00.000Z" AND $read.data.output.items[0].type = "certification_folder.state_changed"
        AND $read.data.output.items[0].data.attendee IS NONE AND $read.data.next == { page: 3, top: "2026-12-01T10:00:00Z" }
        AND $read.data == (fn::connect_op_wedof_v0_changes_read($asked, "stateLastUpdate", "certification_folder.state_changed")).data
        AND (fn::connect_op_wedof_v0_organism_whoami_request({ input: {}, language: "fr" })).path == ["organisms", "me"];
};

-- test: erreurs : classées, texte du service jamais recopié
-- en tant que: runner
{
    LET $err = |$status: int| fn::connect_op_wedof_v0_error({ response: { status: $status, headers: { "retry-after": "2" }, body: { message: "personne@exemple.test" } }, language: "fr" }).error;
    RETURN ($err(429)).code = "CONNECT_REMOTE_RATE_LIMITED" AND ($err(429)).details.retry_after = "2"
        AND ($err(401)).code = "CONNECT_REMOTE_AUTH_FAILED" AND ($err(503)).code = "CONNECT_REMOTE_UNAVAILABLE"
        AND ($err(403)).code = "CONNECT_REMOTE_REJECTED" AND ($err(403)).details == { status: 403 };
};

-- test: registration_folder_changes : une date impossible (mois 13) ou entourée d'espaces est une réponse refusée, jamais une erreur de la base
-- en tant que: runner
{
    LET $read = |$date: string| fn::connect_op_wedof_v0_registration_folder_changes_response({
        response: { status: 200, headers: {}, body: [{ externalId: "DOSSIER-2", state: "accepted", type: "cpf", lastUpdate: $date }] },
        input: { cursor: "2026-11-30T00:00:00Z" }, page: {}, language: "fr"
    });
    RETURN ($read("2026-12-01T10:00:00+01:00")).ok
        AND ($read("2026-13-01T10:00:00+01:00")).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($read(" 2026-12-01T10:00:00+01:00")).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($read("2026-12-01T10:00:00+01:00 ")).error.code = "CONNECT_RESPONSE_INVALID";
};

-- test: certification_folder_changes : une date impossible (mois 13) ou entourée d'espaces est une réponse refusée, jamais une erreur de la base
-- en tant que: runner
{
    LET $read = |$date: string| fn::connect_op_wedof_v0_certification_folder_changes_response({
        response: { status: 200, headers: {}, body: [{ externalId: "DOSSIER-2", state: "success", type: "OF", stateLastUpdate: $date }] },
        input: { cursor: "2026-11-30T00:00:00Z" }, page: {}, language: "fr"
    });
    RETURN ($read("2026-12-01T10:00:00+01:00")).ok
        AND ($read("2026-13-01T10:00:00+01:00")).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($read(" 2026-12-01T10:00:00+01:00")).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($read("2026-12-01T10:00:00+01:00 ")).error.code = "CONNECT_RESPONSE_INVALID";
};
