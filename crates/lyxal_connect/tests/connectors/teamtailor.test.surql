-- lyxal-test: assertions
-- Connecteur teamtailor (lot P8, ressources humaines) : opérations déclarées (JSON:API),
-- interrogation des candidatures en fonctions propres.
-- connecteurs: teamtailor
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : schéma « Token token= », région européenne ou américaine, adresses signées et adresses d'offre à clé retirées
-- en tant que: runner
{
    LET $pkg = fn::test_connector_teamtailor();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    RETURN $pkg.header.auth[0].kind = "bearer" AND $pkg.header.auth[0].token_template = "Token token={token}"
        AND $pkg.header.base_url = "https://{region.api}/v1" AND $pkg.header.address_labels.region.hosts.na.api = "api.na.teamtailor.com"
        AND $pkg.header.triggers.id == ["job_applications_polled"] AND ($op("candidate_create")).effect = "write"
        AND ["resume", "original-resume"] ALLINSIDE ($op("candidate_get")).output.redact
        AND ["careersite-job-apply-url", "mailbox"] ALLINSIDE ($op("job_get")).output.redact
        AND "/**/attributes/data" IN ($op("trigger_list")).output.redact;
};

-- test: candidate_create : ressource JSON:API composée depuis des entrées à plat, version de l'API posée
-- en tant que: runner
{
    LET $op = array::find(fn::test_connector_teamtailor().operations, |$o| $o.id = "candidate_create");
    LET $sent = (fn::connect_declared_request($op, { input: { first_name: "Camille", last_name: "Exemple", email: "personne@exemple.test" }, page: NONE, config: {}, account: {}, language: "fr" })).body.json;
    RETURN $sent.data.type = "candidates" AND $sent.data.attributes.email = "personne@exemple.test" AND $sent.data.attributes["first-name"] = "Camille";
};

-- test: job_application_changes : premier passage depuis la veille, puis dix minutes avant le curseur ; page rendue par le service
-- en tant que: runner
{
    LET $call = |$given: object, $page: any| fn::connect_op_teamtailor_v0_job_application_changes_request({ input: $given, page: $page, config: {}, account: {}, language: "fr" });
    LET $from = <datetime> ($call({}, NONE)).query["filter[updated-at][from]"];
    RETURN ($call({}, NONE)).path == ["job-applications"] AND ($call({}, NONE)).headers["x-api-version"] = "20240904"
        AND $from > time::now() - 25h AND $from < time::now() - 23h
        AND ($call({ cursor: "2026-12-01T09:30:00Z" }, { param: "number", value: "2", top: "2026-12-01T10:00:00Z" })).query == { "filter[updated-at][from]": "2026-12-01T09:20:00Z", "page[size]": "30", "page[number]": "2" };
};

-- test: job_application_changes : premier passage sans rien signaler, repère porté de page en page, lettre jamais recopiée
-- en tant que: runner
{
    LET $row = |$id: string, $on: string| { id: $id, type: "job-applications", attributes: { "cover-letter": "Motif", sourced: false, "created-at": "2026-12-01T11:00:00.000+01:00", "updated-at": $on, "changed-stage-at": $on, "rejected-at": NULL } };
    LET $read = |$given: object, $page: any, $rows: any, $links: any| fn::connect_op_teamtailor_v0_job_application_changes_response({ response: { status: 200, headers: {}, body: { data: $rows, links: $links } }, input: $given, page: $page, language: "fr" });
    LET $given = { cursor: "2026-12-01T09:00:00Z" };
    LET $head = $read($given, NONE, [$row("9", "2026-12-01T13:00:00.000+01:00")], { next: "https://api.teamtailor.com/v1/job-applications?page%5Bnumber%5D=2&page%5Bsize%5D=30" });
    LET $follow = $read($given, NONE, [], { next: "https://api.teamtailor.com/v1/job-applications?page[after]=Ng%3D%3D&page[size]=30" });
    LET $tail = $read($given, $head.data.next, [$row("8", "2026-12-01T11:00:00.000+01:00")], {});
    RETURN ($read({}, NONE, [$row("8", "2026-12-01T11:00:00.000+01:00")], {})).data.output.items == []
        AND $head.data.output.cursor IS NONE AND $head.data.next == { param: "number", value: "2", top: "2026-12-01T12:00:00Z" }
        AND $follow.data.next.param = "after" AND $follow.data.next.value = "Ng=="
        AND $head.data.output.items[0].type = "job_application.created" AND $tail.data.output.items[0].type = "job_application.created"
        AND $tail.data.output.cursor = "2026-12-01T12:00:00Z" AND !string::contains(<string> $head.data.output.items[0].data, "Motif")
        AND ($read($given, NONE, [], {})).data.output.cursor = "2026-12-01T09:00:00Z"
        AND ($read($given, NONE, [{ id: "9" }], {})).error.code = "CONNECT_RESPONSE_INVALID";
};

-- test: erreurs : code de errors[0], délai du débit, texte jamais recopié
-- en tant que: runner
{
    LET $err = |$status: int| fn::connect_op_teamtailor_v0_error({ response: { status: $status, headers: { "x-rate-limit-reset": "7" }, body: { errors: [{ code: "TRY_AGAIN", detail: "personne@exemple.test" }] } }, language: "fr" }).error;
    RETURN ($err(429)).code = "CONNECT_REMOTE_RATE_LIMITED" AND ($err(429)).details.retry_after = "7"
        AND ($err(401)).code = "CONNECT_REMOTE_AUTH_FAILED" AND ($err(500)).code = "CONNECT_REMOTE_UNAVAILABLE"
        AND ($err(409)).code = "CONNECT_REMOTE_REJECTED" AND ($err(409)).details == { status: 409, provider_code: "TRY_AGAIN" };
};

-- test: company_whoami : identifiant et nom de l'entreprise seulement
-- en tant que: runner
{
    LET $read = |$status: int, $body: any| fn::connect_op_teamtailor_v0_company_whoami_response({ response: { status: $status, headers: {}, body: $body }, input: {}, language: "fr" });
    RETURN fn::connect_op_teamtailor_v0_company_whoami_request({ input: {}, config: { region: "eu" }, language: "fr" }) == { method: "GET", path: ["company"], headers: { accept: "application/vnd.api+json", "x-api-version": "20240904" }, auth: "default" }
        AND ($read(200, { data: { id: "e1", attributes: { name: "Entreprise Exemple", website: "x" } } })).data.output == { account_id: "e1", account_label: "Entreprise Exemple" }
        AND ($read(200, { data: { attributes: { name: "x" } } })).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($read(401, {})).error.code = "CONNECT_REMOTE_AUTH_FAILED";
};

-- test: job_application_changes : une création dite une seule fois : jamais « créé » pour une fiche déjà vue puis modifiée, « créé » pour une création modifiée entre deux passes
-- en tant que: runner
{
    LET $row = |$id: any, $made: any, $changed: any| { id: $id, attributes: { "created-at": $made, "updated-at": $changed } };
    LET $read = fn::connect_op_teamtailor_v0_job_application_changes_response({ response: { status: 200, headers: {}, body: { data: [$row("1", "2026-12-01T09:00:00Z", "2026-12-01T10:05:00Z"), $row("2", "2026-12-01T10:01:00Z", "2026-12-01T10:05:00Z"), $row("3", "2026-12-01T10:00:00Z", "2026-12-01T10:05:00Z"), $row("4", "2026-12-01T10:02:00Z", "2026-12-01T10:02:00Z")], links: {} } }, input: { cursor: "2026-12-01T10:00:00Z" }, page: NONE, language: "fr" });
    LET $types = object::from_entries(array::map($read.data.output.items, |$i| [string::split($i.key, "|")[0], array::last(string::split($i.type, "."))]));
    -- 1 et 3 : créées avant le curseur ou à sa date ; 2 : créée après, modifiée depuis ; 4 : jamais modifiée
    RETURN $types == { "1": "updated", "2": "created", "3": "updated", "4": "created" };
};

-- test: job_application_changes : une date impossible (mois 13) ou entourée d'espaces est une réponse refusée, jamais une erreur de la base
-- en tant que: runner
{
    LET $read = |$date: string| fn::connect_op_teamtailor_v0_job_application_changes_response({
        response: { status: 200, headers: {}, body: { data: [{ id: "1", type: "job-applications", links: { self: "https://api.teamtailor.com/v1/job-applications/1" }, attributes: { "cover-letter": NULL, "created-at": "2026-11-26T09:00:00.000+01:00", "referring-site": NULL, "referring-url": NULL, "rejected-at": NULL, sourced: false, "updated-at": $date, "row-order": 0, "changed-stage-at": "2026-12-01T11:00:00.500+01:00" }, relationships: { candidate: { links: { self: "https://api.teamtailor.com/v1/job-applications/1/relationships/candidate", related: "https://api.teamtailor.com/v1/job-applications/1/candidate" } }, job: { links: { self: "https://api.teamtailor.com/v1/job-applications/1/relationships/job", related: "https://api.teamtailor.com/v1/job-applications/1/job" } }, stage: { links: { self: "https://api.teamtailor.com/v1/job-applications/1/relationships/stage", related: "https://api.teamtailor.com/v1/job-applications/1/stage" } }, "reject-reason": { links: { self: "https://api.teamtailor.com/v1/job-applications/1/relationships/reject-reason", related: "https://api.teamtailor.com/v1/job-applications/1/reject-reason" } } } }], meta: { "record-count": 1, "page-count": 1 }, links: { first: "https://api.teamtailor.com/v1/job-applications?page%5Bnumber%5D=1&page%5Bsize%5D=30" } } },
        input: { cursor: "2026-12-01T09:30:00Z" }, page: {}, language: "fr"
    });
    RETURN ($read("2026-12-01T11:00:00.500+01:00")).ok
        AND ($read("2026-13-01T11:00:00.500+01:00")).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($read(" 2026-12-01T11:00:00.500+01:00")).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($read("2026-12-01T11:00:00.500+01:00 ")).error.code = "CONNECT_RESPONSE_INVALID";
};
