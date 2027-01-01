-- lyxal-test: assertions
-- Connecteur welcome_to_the_jungle (lot P8, ressources humaines) : opérations déclarées,
-- interrogation des candidats d'une offre en fonctions propres.
-- connecteurs: welcome_to_the_jungle
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : jeton en Bearer, listes par page, adresses des documents et photographies retirées
-- en tant que: runner
{
    LET $pkg = fn::test_connector_welcome_to_the_jungle();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    RETURN $pkg.header.auth.kind == ["bearer"] AND $pkg.header.base_url = "https://www.welcomekit.co/api/v1/external"
        AND $pkg.header.triggers.id == ["candidates_polled"] AND $pkg.header.triggers[0].config.fields.job_reference.required
        AND ($op("job_list")).pagination.style = "page_number" AND "resume_url" IN ($op("candidate_get")).output.redact
        AND "file_url" IN ($op("document_list")).output.redact;
};

-- test: job_status_update : référence dans le chemin, état dans le corps
-- en tant que: runner
{
    LET $op = array::find(fn::test_connector_welcome_to_the_jungle().operations, |$o| $o.id = "job_status_update");
    LET $sent = fn::connect_declared_request($op, { input: { reference: "WTTJ_KmqkD1Y", status: "published" }, page: NONE, config: {}, account: {}, language: "fr" });
    RETURN $sent.method = "PUT" AND $sent.path == ["jobs", "WTTJ_KmqkD1Y", "update_status"] AND $sent.body.json == { status: "published" };
};

-- test: candidate_changes : offre de l'abonnement, veille au premier passage puis veille du curseur, page demandée
-- en tant que: runner
{
    LET $call = |$given: object, $page: any| fn::connect_op_welcome_to_the_jungle_v0_candidate_changes_request({ input: $given, page: $page, config: {}, account: {}, language: "fr" });
    LET $day = time::format(time::now() - 1d, "%Y-%m-%d");
    RETURN ($call({ job_reference: "WTTJ_1" }, NONE)).query == { job_reference: "WTTJ_1", updated_after: $day, per_page: "50", page: "1" }
        AND ($call({ job_reference: "WTTJ_1", cursor: "2026-12-01T09:30:00Z" }, { page: 3, top: "2026-12-01T10:00:00Z" })).query == { job_reference: "WTTJ_1", updated_after: "2026-11-30", per_page: "50", page: "3" };
};

-- test: candidate_changes : premier passage sans rien signaler, repère porté jusqu'à la page vide, coordonnées jamais recopiées
-- en tant que: runner
{
    LET $row = |$ref: string, $on: string| { reference: $ref, created_at: "2026-12-01T11:00:00.000+01:00", updated_at: $on, job_reference: "WTTJ_1", stage_id: 14600, origin: "external", archived: false, cover_letter: "Motif", profile: { email: "personne@exemple.test" } };
    LET $read = |$given: object, $page: any, $rows: any| fn::connect_op_welcome_to_the_jungle_v0_candidate_changes_response({ response: { status: 200, headers: {}, body: $rows }, input: $given, page: $page, language: "fr" });
    LET $given = { job_reference: "WTTJ_1", cursor: "2026-12-01T09:00:00Z" };
    LET $head = $read($given, NONE, [$row("a-9", "2026-12-01T13:00:00.000+01:00"), $row("a-8", "2026-12-01T11:00:00.000+01:00")]);
    LET $tail = $read($given, $head.data.next, []);
    RETURN ($read({ job_reference: "WTTJ_1" }, NONE, [$row("a-9", "2026-12-01T13:00:00.000+01:00")])).data.output.items == []
        AND $head.data.output.cursor IS NONE AND $head.data.next == { page: 2, top: "2026-12-01T12:00:00Z" }
        AND $head.data.output.items.type == ["candidate.created", "candidate.created"]
        AND !string::contains(<string> $head.data.output.items, "exemple.test") AND !string::contains(<string> $head.data.output.items, "Motif")
        AND $tail.data.output == { items: [], cursor: "2026-12-01T12:00:00Z" } AND $tail.data.next IS NONE
        AND ($read($given, NONE, { candidates: [] })).error.code = "CONNECT_RESPONSE_INVALID";
};

-- test: erreurs : code du champ error, texte jamais recopié
-- en tant que: runner
{
    LET $err = |$status: int| fn::connect_op_welcome_to_the_jungle_v0_error({ response: { status: $status, headers: {}, body: { error: "invalid_scope", error_description: "personne@exemple.test" } }, language: "fr" }).error;
    RETURN ($err(429)).code = "CONNECT_REMOTE_RATE_LIMITED" AND ($err(401)).code = "CONNECT_REMOTE_AUTH_FAILED"
        AND ($err(503)).code = "CONNECT_REMOTE_UNAVAILABLE" AND ($err(403)).code = "CONNECT_REMOTE_REJECTED"
        AND ($err(403)).details == { status: 403, provider_code: "invalid_scope" };
};

-- test: candidate_changes : une création dite une seule fois : jamais « créé » pour une fiche déjà vue puis modifiée, « créé » pour une création modifiée entre deux passes
-- en tant que: runner
{
    LET $row = |$id: any, $made: any, $changed: any| { reference: $id, created_at: $made, updated_at: $changed };
    LET $read = fn::connect_op_welcome_to_the_jungle_v0_candidate_changes_response({ response: { status: 200, headers: {}, body: [$row("1", "2026-12-01T09:00:00Z", "2026-12-01T10:05:00Z"), $row("2", "2026-12-01T10:01:00Z", "2026-12-01T10:05:00Z"), $row("3", "2026-12-01T10:00:00Z", "2026-12-01T10:05:00Z"), $row("4", "2026-12-01T10:02:00Z", "2026-12-01T10:02:00Z")] }, input: { job_reference: "R", cursor: "2026-12-01T10:00:00Z" }, page: NONE, language: "fr" });
    LET $types = object::from_entries(array::map($read.data.output.items, |$i| [string::split($i.key, "|")[0], array::last(string::split($i.type, "."))]));
    -- 1 et 3 : créées avant le curseur ou à sa date ; 2 : créée après, modifiée depuis ; 4 : jamais modifiée
    RETURN $types == { "1": "updated", "2": "created", "3": "updated", "4": "created" };
};

-- test: candidate_changes : une date impossible (mois 13) ou entourée d'espaces est une réponse refusée, jamais une erreur de la base
-- en tant que: runner
{
    LET $read = |$date: string| fn::connect_op_welcome_to_the_jungle_v0_candidate_changes_response({
        response: { status: 200, headers: {}, body: [{ reference: "wttj-exemple-1", job_reference: "WTTJ_KmqkD1Y", created_at: "2026-12-01T10:00:00+01:00", updated_at: $date, stage_id: 14600, origin: "external", archived: false, cover_letter: "", profile: { firstname: "Camille", lastname: "Exemple", email: "camille@exemple.test" } }] },
        input: { job_reference: "WTTJ_KmqkD1Y", cursor: "2026-12-01T09:30:00Z" }, page: {}, language: "fr"
    });
    RETURN ($read("2026-12-02T09:00:00+01:00")).ok
        AND ($read("2026-13-02T09:00:00+01:00")).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($read(" 2026-12-02T09:00:00+01:00")).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($read("2026-12-02T09:00:00+01:00 ")).error.code = "CONNECT_RESPONSE_INVALID";
};
