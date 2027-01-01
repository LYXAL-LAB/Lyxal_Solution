-- lyxal-test: assertions
-- Connecteur synchroteam (lot P6, terrain) : opérations déclarées, déclencheur par interrogation des
-- interventions.
-- connecteurs: synchroteam
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : clé en Basic, mot de passe jamais saisi, lien public retiré, listes par page
-- en tant que: runner
{
    LET $pkg = fn::test_connector_synchroteam();
    LET $by_id = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    LET $list = $by_id("customer_list");
    LET $read = |$rows: any| fn::connect_declared_response($list, { response: { status: 200, headers: {}, body: { page: 2, pageSize: 2, records: 2, recordsTotal: 9, data: $rows } }, input: { page_size: 2 }, page: { page: 2 }, language: "fr" });
    RETURN $pkg.header.auth.kind == ["basic"] AND $pkg.header.triggers.id == ["jobs_polled"]
        AND ($by_id("user_update")).input.fields.password IS NONE AND ($by_id("job_get")).output.redact == ["publicLink"]
        AND ($read([{ id: 1 }, { id: 2 }])).data.next == { page: 3 } AND ($read([{ id: 1 }])).data.next IS NONE;
};

-- test: dates : les deux écritures du service, toute autre refusée
-- en tant que: runner
{
    LET $read = |$date: any| fn::connect_op_synchroteam_v0_stamp($date);
    RETURN $read("19/07/2026 11:11:05") = "2026-07-19 11:11:05" AND $read("2026-07-19 11:11") = "2026-07-19 11:11:00"
        AND $read("31/02/2026 11:11:00") IS NONE AND $read("2026-07-19T11:11:00Z") IS NONE AND $read(NONE) IS NONE;
};

-- test: job_changes : lecture depuis la veille du curseur, suite des pages, premier passage sans rien signaler
-- en tant que: runner
{
    LET $request = |$input: any, $page: any| fn::connect_op_synchroteam_v0_job_changes_request({ input: $input, page: $page }).query;
    LET $read = |$rows: any, $cursor: any, $page: any| fn::connect_op_synchroteam_v0_job_changes_response({ response: { status: 200, headers: {}, body: { data: $rows } }, input: { cursor: $cursor }, page: $page, language: "fr" });
    LET $job = |$n: int, $date: string| { id: "265_" + <string> $n, num: $n, dateCreated: "01/11/2026 08:00:00", dateModified: $date };
    LET $full = array::map(array::range(0, 100), |$n| $job($n, "02/12/2026 09:00:00"));
    LET $next = $read($full, "2026-12-01 10:00:00", NONE);
    LET $last = $read([$job(500, "01/12/2026 11:00:00"), $job(501, "01/12/2026 09:00:00")], "2026-12-01 10:00:00", $next.data.next);
    RETURN $request({ cursor: "2026-12-01 10:00:00" }, { page: 2 }) == { changedSince: "2026-11-30 10:00:00", page: "2", pageSize: "100", sort: "datemodified", sortOrder: "descending" }
        AND ($request({}, NONE)).changedSince IS NONE AND ($request({}, NONE)).pageSize = "1"
        AND $next.data.next == { page: 2, top: "2026-12-02 09:00:00" } AND $next.data.output.cursor IS NONE AND array::len($next.data.output.items) = 100
        AND $last.data.output.items.key == ["265_500|2026-12-01 11:00:00"] AND $last.data.output.cursor = "2026-12-02 09:00:00"
        -- Modifiée pendant la lecture (plus récente que top) : laissée à la passe d'après
        AND ($read([$job(2, "03/12/2026 09:00:00")], "2026-12-01 10:00:00", $next.data.next)).data.output == { items: [], cursor: "2026-12-02 09:00:00" }
        AND ($read([$job(1, "02/12/2026 09:00:00")], NONE, NONE)).data.output == { items: [], cursor: "2026-12-02 09:00:00" }
        AND ($read([], NONE, NONE)).data.output == { items: [], cursor: "2000-01-01 00:00:00" }
        AND ($read([{ id: "265_1", dateModified: "hier" }], NONE, NONE)).error.code = "CONNECT_RESPONSE_INVALID";
};

-- test: job_changes : total annoncé : une page courte n'est pas la dernière, une page pleine peut l'être
-- en tant que: runner
{
    LET $job = { id: "265_1", dateCreated: "01/11/2026 08:00:00", dateModified: "02/12/2026 09:00:00" };
    LET $read = |$size: int, $total: int, $page: any| (fn::connect_op_synchroteam_v0_job_changes_response({ response: { status: 200, headers: {}, body: { data: array::repeat($job, $size), recordsTotal: $total } }, input: { cursor: "2026-12-01 10:00:00" }, page: $page, language: "fr" })).data;
    RETURN ($read(98, 150, NONE)).next == { page: 2, top: "2026-12-02 09:00:00" }
        AND ($read(50, 150, { page: 2, top: "2026-12-02 09:00:00" })).next IS NONE
        AND ($read(100, 100, NONE)).next IS NONE AND ($read(100, 100, NONE)).output.cursor = "2026-12-02 09:00:00";
};

-- test: erreurs : débit, clé refusée, service en panne, autre refus
-- en tant que: runner
{
    LET $code = |$status: int, $headers: object| fn::connect_op_synchroteam_v0_error({ response: { status: $status, headers: $headers, body: { error: "texte" } }, language: "fr" }).error;
    RETURN ($code(429, { "retry-after": "5" })).details == { status: 429, retry_after: "5" }
        AND ($code(401, {})).code = "CONNECT_REMOTE_AUTH_FAILED" AND ($code(503, {})).code = "CONNECT_REMOTE_UNAVAILABLE"
        AND ($code(400, {})).code = "CONNECT_REMOTE_REJECTED";
};

-- test: job_changes : une création dite une seule fois : jamais « créé » pour une fiche déjà vue puis modifiée, « créé » pour une création modifiée entre deux passes
-- en tant que: runner
{
    LET $row = |$id: any, $made: any, $changed: any| { id: $id, dateCreated: $made, dateModified: $changed };
    LET $read = fn::connect_op_synchroteam_v0_job_changes_response({ response: { status: 200, headers: {}, body: { data: [$row("1", "2026-12-01 09:00:00", "2026-12-01 10:05:00"), $row("2", "2026-12-01 10:01:00", "2026-12-01 10:05:00"), $row("3", "2026-12-01 10:00:00", "2026-12-01 10:05:00"), $row("4", "2026-12-01 10:02:00", "2026-12-01 10:02:00")] } }, input: { cursor: "2026-12-01 10:00:00" }, page: NONE, language: "fr" });
    LET $types = object::from_entries(array::map($read.data.output.items, |$i| [string::split($i.key, "|")[0], array::last(string::split($i.type, "."))]));
    -- 1 et 3 : créées avant le curseur ou à sa date ; 2 : créée après, modifiée depuis ; 4 : jamais modifiée
    RETURN $types == { "1": "updated", "2": "created", "3": "updated", "4": "created" };
};

-- test: job_changes : une date impossible (mois 13) ou entourée d'espaces est une réponse refusée, jamais une erreur de la base
-- en tant que: runner
{
    LET $read = |$date: string| fn::connect_op_synchroteam_v0_job_changes_response({
        response: { status: 200, headers: {}, body: { page: 1, pageSize: 100, records: 1, recordsTotal: 1, data: [{ id: "265_501", num: 501, status: "scheduled", dateModified: $date }] } },
        input: {}, page: {}, language: "fr"
    });
    RETURN ($read("02/12/2026 09:30:00")).ok
        AND ($read("02/13/2026 09:30:00")).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($read(" 02/12/2026 09:30:00")).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($read("02/12/2026 09:30:00 ")).error.code = "CONNECT_RESPONSE_INVALID";
};
