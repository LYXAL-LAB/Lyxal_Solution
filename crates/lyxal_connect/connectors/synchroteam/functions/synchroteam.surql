-- Fonctions propres du connecteur synchroteam (CONNECTORS.md §8), une opération :
--
--   * job_changes : déclencheur par interrogation des interventions créées ou modifiées.
--     Synchroteam ne documente aucun webhook.
--
-- Documentation du fournisseur : https://api.synchroteam.com/ (« List jobs »).
--
-- Fonctions pures seulement : ni écriture, ni lecture de table, ni http::*, ni secret
-- (liste blanche de ConnectorChecker, CONNECTORS.md).

-- ----------------------------------------------------------------------------
-- Aide : erreurs
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_synchroteam_v0_error($p: object) -> object {
    LET $language = $p.language ?? "fr";
    LET $status = $p.response.status;
    LET $details = { status: $status };
    IF $status = 429 {
        LET $wait = $p.response.headers["retry-after"];
        RETURN fn::error_result("CONNECT_REMOTE_RATE_LIMITED", $language, IF fn::validation_required_string($wait, 1, 12).valid { object::extend($details, { retry_after: $wait }) } ELSE { $details });
    };
    IF $status = 401 { RETURN fn::error_result("CONNECT_REMOTE_AUTH_FAILED", $language, $details); };
    IF $status >= 500 { RETURN fn::error_result("CONNECT_REMOTE_UNAVAILABLE", $language, $details); };
    RETURN fn::error_result("CONNECT_REMOTE_REJECTED", $language, $details);
} COMMENT "Synchroteam : erreur d'une réponse hors 200 (débit en 429, jeton refusé, indisponibilité, autre refus ; jamais son texte)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- job_changes : interventions créées ou modifiées (déclencheur jobs_polled)
-- ----------------------------------------------------------------------------
-- Curseur : date de modification la plus récente déjà vue, « AAAA-MM-JJ HH:MM:SS ». La documentation
-- ne dit ni le fuseau de cette date ni celui du filtre changedSince : la lecture part de la veille
-- du curseur, jamais comparée à l'heure de la passe, de la plus récente à la plus ancienne, et
-- s'arrête à la première intervention plus ancienne que lui. La clé (intervention et date) écarte ce
-- qui a déjà été vu. Premier passage : la seule intervention la plus récente, pour le curseur, rien
-- signalé ; aucune intervention : curseur au premier jour de l'an 2000.
-- Les exemples de la documentation écrivent la date de deux façons, « 19/07/2017 11:11:00 » et
-- « 2023-09-05 19:03 » : toutes deux sont lues, une autre forme est refusée.

DEFINE FUNCTION OVERWRITE fn::connect_op_synchroteam_v0_stamp($date: any) -> option<string> {
    LET $day_first = fn::validation_regex($date, "^[0-9]{2}/[0-9]{2}/[0-9]{4} [0-9]{2}:[0-9]{2}(:[0-9]{2})?$").valid;
    IF !$day_first AND !fn::validation_regex($date, "^[0-9]{4}-[0-9]{2}-[0-9]{2} [0-9]{2}:[0-9]{2}(:[0-9]{2})?$").valid { RETURN NONE; };
    LET $day = IF $day_first { string::slice($date, 6, 10) + "-" + string::slice($date, 3, 5) + "-" + string::slice($date, 0, 2) } ELSE { string::slice($date, 0, 10) };
    LET $time = string::slice($date, 11);
    LET $stamp = $day + " " + $time + IF string::len($time) = 5 { ":00" } ELSE { "" };
    RETURN IF fn::validation_iso8601(string::replace($stamp, " ", "T") + "Z", true).valid { $stamp } ELSE { NONE };
} COMMENT "Synchroteam : date « JJ/MM/AAAA HH:MM[:SS] » ou « AAAA-MM-JJ HH:MM[:SS] » en « AAAA-MM-JJ HH:MM:SS » (fuseau jamais interprété) ; NONE pour toute autre forme" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_synchroteam_v0_job_changes_request($p: object) -> object {
    LET $cursor = $p.input.cursor;
    LET $since = IF $cursor IS NONE { {} } ELSE { { changedSince: time::format(<datetime> (string::replace($cursor, " ", "T") + "Z") - 1d, "%Y-%m-%d %H:%M:%S") } };
    RETURN {
        method: "GET",
        path: ["job", "list"],
        query: object::extend({ sort: "datemodified", sortOrder: "descending", pageSize: IF $cursor IS NONE { "1" } ELSE { "100" }, page: <string> ($p.page.page ?? 1) }, $since),
        auth: "default"
    };
} COMMENT "Synchroteam GET /job/list : construit la requête ({ input : cursor (date de modification la plus récente vue ; absent : premier passage) ; page : { page, top } })" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_synchroteam_v0_job_changes_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_synchroteam_v0_error($p); };
    LET $rows = $p.response.body.data;
    LET $jobs = IF type::is_array($rows) { array::map($rows, |$j| { job: $j, updated: fn::connect_op_synchroteam_v0_stamp($j.dateModified), created: fn::connect_op_synchroteam_v0_stamp($j.dateCreated) }) } ELSE { NONE };
    IF $jobs IS NONE OR !array::all($jobs, |$j| $j.updated != NONE AND fn::validation_required_string($j.job.id, 1, 64).valid) {
        RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 });
    };
    LET $first = $p.input.cursor IS NONE;
    LET $since = $p.input.cursor ?? "2000-01-01 00:00:00";
    LET $fresh = IF $first { [] } ELSE { array::filter($jobs, |$j| $j.updated >= $since) };
    -- top : date la plus récente de la première page, gardée de page en page ; ce qui est modifié
    -- pendant la lecture (plus récent que top) est laissé à la passe d'après
    LET $top = $p.page.top ?? array::max(array::concat([$since], $jobs.updated));
    LET $kept = array::filter($fresh, |$j| $j.updated <= $top);
    LET $items = array::map($kept, |$j| {
        key: $j.job.id + "|" + $j.updated,
        type: IF $j.created != NONE AND ($j.created > $since OR $j.created = $j.updated) { "job.created" } ELSE { "job.updated" },
        data: { id: $j.job.id, num: $j.job.num, my_id: $j.job.myId, status: $j.job.status, priority: $j.job.priority, customer_id: $j.job.customer.id, site_id: $j.job.site.id, equipment_id: $j.job.equipment.id, technician_id: $j.job.technician.id, type_id: $j.job.type.id, scheduled_start: $j.job.scheduledStart, scheduled_end: $j.job.scheduledEnd, created_at: $j.created, updated_at: $j.updated }
    });
    -- Le total du service finit la liste, une page peut être courte
    LET $total = $p.response.body.recordsTotal;
    LET $more = IF type::is_int($total) { ($p.page.page ?? 1) * 100 < $total } ELSE { array::len($jobs) >= 100 };
    IF !$first AND $more AND array::len($fresh) = array::len($jobs) {
        RETURN fn::result_ok({ output: { items: $items }, next: { page: ($p.page.page ?? 1) + 1, top: $top } });
    };
    RETURN fn::result_ok({ output: { items: $items, cursor: $top } });
} COMMENT "Synchroteam GET /job/list : lit la réponse (interventions modifiées depuis le curseur : clé = intervention et date de modification, type job.created ou job.updated, dates telles que le service les écrit, fuseau non documenté ; curseur = date la plus récente de la première page, rendue sur la dernière ; page suivante = { page, top } tant que recordsTotal n'est pas atteint et que la page est toute nouvelle ; premier passage : curseur seul)" PERMISSIONS FULL;
