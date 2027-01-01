-- Fonctions propres du connecteur hibob (CONNECTORS.md §8) : time_off_request_changes,
-- déclencheur par interrogation des demandes d'absence créées, annulées, supprimées ou en attente.
--
-- Documentation du fournisseur :
-- https://apidocs.hibob.com/reference/get_timeoff-requests-changes
--
-- Fonctions pures seulement : ni écriture, ni lecture de table, ni http::*, ni secret
-- (liste blanche de ConnectorChecker, CONNECTORS.md).

DEFINE FUNCTION OVERWRITE fn::connect_op_hibob_v0_error($p: object) -> object {
    LET $language = $p.language ?? "fr";
    LET $status = $p.response.status;
    LET $code = fn::validation_required_string($p.response.body.key, 1, 128);
    LET $details = IF $code.valid { { status: $status, provider_code: $code.value } } ELSE { { status: $status } };
    IF $status = 429 {
        LET $wait = $p.response.headers["retry-after"];
        RETURN fn::error_result("CONNECT_REMOTE_RATE_LIMITED", $language, IF fn::validation_required_string($wait, 1, 12).valid { object::extend($details, { retry_after: $wait }) } ELSE { $details });
    };
    IF $status = 401 { RETURN fn::error_result("CONNECT_REMOTE_AUTH_FAILED", $language, $details); };
    IF $status >= 500 { RETURN fn::error_result("CONNECT_REMOTE_UNAVAILABLE", $language, $details); };
    RETURN fn::error_result("CONNECT_REMOTE_REJECTED", $language, $details);
} COMMENT "Hibob : erreur d'une réponse hors 200 (code du service ; débit en 429, identifiants refusés, indisponibilité, autre refus ; jamais son texte)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- time_off_request_changes (déclencheur time_off_requests_polled)
-- ----------------------------------------------------------------------------
-- Curseur : createdOn le plus récent déjà vu, tel que le service l'écrit (fuseau non documenté) ;
-- lecture depuis la veille du curseur, les changements déjà vus étant écartés par leur clé
-- (demande, sorte de changement, date). Le service refuse une date de plus de six mois : au-delà,
-- lecture depuis 180 jours. Premier passage : changements depuis la veille, pour le curseur seul.
-- La réponse n'a pas de pages : elle est rendue par tranches de 500, les plus anciens d'abord,
-- { offset, top } étant porté d'une tranche à l'autre.

DEFINE FUNCTION OVERWRITE fn::connect_op_hibob_v0_time_off_request_changes_request($p: object) -> object {
    LET $cursor = $p.input.cursor;
    LET $from = IF $cursor IS NONE { time::now() - 1d } ELSE { array::max([<datetime> ($cursor + "Z") - 1d, time::now() - 180d]) };
    RETURN {
        method: "GET",
        path: ["timeoff", "requests", "changes"],
        query: { since: time::format($from, "%Y-%m-%dT%H:%M:%SZ"), includePending: "true" },
        auth: "default"
    };
} COMMENT "Hibob GET /timeoff/requests/changes : construit la requête ({ input : cursor (createdOn le plus récent vu ; absent : premier passage) })" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_hibob_v0_time_off_request_changes_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_hibob_v0_error($p); };
    LET $rows = $p.response.body.changes;
    IF !type::is_array($rows) OR !array::all($rows, |$r| type::is_int($r.requestId) AND type::is_string($r.changeType) AND type::is_string($r.createdOn) AND string::trim($r.createdOn) = $r.createdOn AND fn::validation_iso8601($r.createdOn + "Z", true).valid) {
        RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 });
    };
    LET $first = $p.input.cursor IS NONE;
    LET $known = $p.input.cursor ?? time::format(time::now() - 1d, "%Y-%m-%dT%H:%M:%S");
    LET $top = $p.page.top ?? array::max(array::concat([$known], $rows.createdOn));
    IF $first { RETURN fn::result_ok({ output: { items: [], cursor: $top } }); };
    LET $offset = $p.page.offset ?? 0;
    LET $kept = array::sort(array::map(array::filter($rows, |$r| $r.createdOn <= $top), |$r| [$r.createdOn, $r.requestId, $r.changeType, $r]));
    LET $items = array::map(array::slice($kept, $offset, $offset + 500), |$k| {
        key: <string> $k[1] + "|" + $k[2] + "|" + $k[0],
        type: "time_off_request." + string::lowercase($k[2]),
        data: { id: $k[3].requestId, original_id: $k[3].originalRequestId, previous_id: $k[3].previousRequestId, employee_id: $k[3].employeeId, change: $k[2], start_date: $k[3].startDate, end_date: $k[3].endDate, start_portion: $k[3].startPortion, end_portion: $k[3].endPortion, duration_unit: $k[3].durationUnit, total_duration: $k[3].totalDuration, created_on: $k[0] }
    });
    IF array::len($kept) > $offset + 500 { RETURN fn::result_ok({ output: { items: $items }, next: { offset: $offset + 500, top: $top } }); };
    RETURN fn::result_ok({ output: { items: $items, cursor: $top } });
} COMMENT "Hibob GET /timeoff/requests/changes : lit la réponse (clé = demande, sorte de changement et date ; type time_off_request.created, canceled, deleted ou pending ; ni nom, ni adresse, ni type d'absence, ni motif ; tranche suivante = { offset, top } ; curseur = createdOn le plus récent, à la dernière tranche seulement)" PERMISSIONS FULL;
