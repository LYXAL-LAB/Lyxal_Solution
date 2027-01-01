-- lyxal-test: assertions
-- Connecteur workable (lot P8, ressources humaines) : opérations déclarées, interrogation des
-- candidats en fonctions propres.
-- connecteurs: workable
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : jeton en Bearer, sous-domaine du compte en étiquette d'adresse, décisions sensibles, adresses de fichier retirées
-- en tant que: runner
{
    LET $pkg = fn::test_connector_workable();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    RETURN $pkg.header.auth.kind == ["bearer"] AND $pkg.header.base_url = "https://{subdomain}.workable.com/spi/v3"
        AND $pkg.header.address_labels.subdomain.source = "config" AND $pkg.header.hosts.suffixes == ["workable.com"]
        AND $pkg.header.triggers.id == ["candidates_polled"] AND ($op("offer_approve")).effect = "write"
        AND "resume_url" IN ($op("candidate_get")).output.redact AND ($op("subscription_create")) IS NONE;
};

-- test: candidate_list : page suivante par l'adresse rendue, fin de liste sans elle
-- en tant que: runner
{
    LET $op = array::find(fn::test_connector_workable().operations, |$o| $o.id = "candidate_list");
    LET $read = |$paging: any| fn::connect_declared_response($op, { response: { status: 200, headers: {}, body: { candidates: [{ id: "ce4da98" }], paging: $paging } }, input: {}, language: "fr" });
    RETURN ($read({ next: "https://www.workable.com/spi/v3/candidates?limit=3&since_id=2789d6dg" })).data.next != NONE
        AND ($read({})).ok AND ($read({})).data.next IS NONE;
};

-- test: candidate_changes : premier passage depuis la veille, puis dix minutes avant le curseur ; page suivante par since_id
-- en tant que: runner
{
    LET $call = |$given: object, $page: any| fn::connect_op_workable_v0_candidate_changes_request({ input: $given, page: $page, config: {}, account: {}, language: "fr" });
    LET $since = ($call({}, NONE)).query.updated_after;
    RETURN ($call({}, NONE)).path == ["candidates"] AND ($call({}, NONE)).query.since_id IS NONE
        AND <datetime> $since > time::now() - 25h AND <datetime> $since < time::now() - 23h
        AND ($call({ cursor: "2026-12-01T09:30:00Z" }, { since_id: "2789d6dg", top: "2026-12-01T10:00:00Z" })).query == { limit: "100", updated_after: "2026-12-01T09:20:00Z", since_id: "2789d6dg" };
};

-- test: candidate_changes : premier passage sans rien signaler, repère porté de page en page, ni nom ni adresse
-- en tant que: runner
{
    LET $row = |$id: string, $on: string| { id: $id, name: "Personne Exemple", email: "personne@exemple.test", job: { shortcode: "GROOV005" }, stage: "Applied", disqualified: false, sourced: false, created_at: "2026-12-01T10:00:00Z", updated_at: $on };
    LET $read = |$given: object, $page: any, $rows: any, $paging: any| fn::connect_op_workable_v0_candidate_changes_response({ response: { status: 200, headers: {}, body: { candidates: $rows, paging: $paging } }, input: $given, page: $page, language: "fr" });
    LET $given = { cursor: "2026-12-01T09:00:00Z" };
    LET $next = { next: "https://www.workable.com/spi/v3/candidates?limit=100&since_id=2f8a&updated_after=1" };
    LET $head = $read($given, NONE, [$row("b", "2026-12-01T12:00:00Z")], $next);
    LET $tail = $read($given, $head.data.next, [$row("a", "2026-12-01T10:00:00Z")], NONE);
    RETURN ($read({}, NONE, [$row("a", "2026-12-01T10:00:00Z")], NONE)).data.output.items == [] AND ($read({}, NONE, [], NONE)).data.output.cursor != NONE
        AND $head.data.output.cursor IS NONE AND $head.data.next == { since_id: "2f8a", top: "2026-12-01T12:00:00Z" }
        AND $head.data.output.items[0].type = "candidate.created" AND $head.data.output.items[0].key = "b|2026-12-01T12:00:00Z"
        AND $tail.data.output.items[0].type = "candidate.created" AND $tail.data.output.cursor = "2026-12-01T12:00:00Z"
        AND !string::contains(<string> $head.data.output.items[0].data, "xemple")
        AND ($read($given, NONE, [], NONE)).data.output.cursor = "2026-12-01T09:00:00Z"
        AND ($read($given, NONE, [{ id: "a" }], NONE)).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($read($given, NONE, [], { next: "https://www.workable.com/?since_id=../x" })).error.code = "CONNECT_RESPONSE_INVALID";
};

-- test: erreurs : classes du statut, texte court du service gardé en code
-- en tant que: runner
{
    LET $err = |$status: int| fn::connect_op_workable_v0_error({ response: { status: $status, headers: {}, body: { error: "Not authorized" } }, language: "fr" }).error;
    RETURN ($err(429)).code = "CONNECT_REMOTE_RATE_LIMITED" AND ($err(401)).code = "CONNECT_REMOTE_AUTH_FAILED"
        AND ($err(503)).code = "CONNECT_REMOTE_UNAVAILABLE" AND ($err(403)).code = "CONNECT_REMOTE_REJECTED"
        AND ($err(403)).details == { status: 403, provider_code: "Not authorized" };
};

-- test: candidate_changes : une création dite une seule fois : jamais « créé » pour une fiche déjà vue puis modifiée, « créé » pour une création modifiée entre deux passes
-- en tant que: runner
{
    LET $row = |$id: any, $made: any, $changed: any| { id: $id, created_at: $made, updated_at: $changed };
    LET $read = fn::connect_op_workable_v0_candidate_changes_response({ response: { status: 200, headers: {}, body: { candidates: [$row("1", "2026-12-01T09:00:00Z", "2026-12-01T10:05:00Z"), $row("2", "2026-12-01T10:01:00Z", "2026-12-01T10:05:00Z"), $row("3", "2026-12-01T10:00:00Z", "2026-12-01T10:05:00Z"), $row("4", "2026-12-01T10:02:00Z", "2026-12-01T10:02:00Z")], paging: {} } }, input: { cursor: "2026-12-01T10:00:00Z" }, page: NONE, language: "fr" });
    LET $types = object::from_entries(array::map($read.data.output.items, |$i| [string::split($i.key, "|")[0], array::last(string::split($i.type, "."))]));
    -- 1 et 3 : créées avant le curseur ou à sa date ; 2 : créée après, modifiée depuis ; 4 : jamais modifiée
    RETURN $types == { "1": "updated", "2": "created", "3": "updated", "4": "created" };
};

-- test: candidate_changes : une date impossible (mois 13) ou entourée d'espaces est une réponse refusée, jamais une erreur de la base
-- en tant que: runner
{
    LET $read = |$date: string| fn::connect_op_workable_v0_candidate_changes_response({
        response: { status: 200, headers: {}, body: { candidates: [{ id: "ce4da98", name: "Personne Exemple", firstname: "Personne", lastname: "Exemple", headline: "Responsable", account: { subdomain: "exemple", name: "Exemple" }, job: { shortcode: "GROOV005", title: "Office Manager" }, stage: "Interview", disqualified: false, disqualification_reason: NULL, sourced: false, profile_url: "https://exemple.workable.com/backend/jobs/1/candidates/2", email: "personne@exemple.test", domain: "exemple.test", created_at: "2026-11-26T00:00:00Z", updated_at: $date }], paging: {} } },
        input: { cursor: "2026-12-01T09:30:00Z" }, page: {}, language: "fr"
    });
    RETURN ($read("2026-12-01T10:00:00Z")).ok
        AND ($read("2026-13-01T10:00:00Z")).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($read(" 2026-12-01T10:00:00Z")).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($read("2026-12-01T10:00:00Z ")).error.code = "CONNECT_RESPONSE_INVALID";
};
