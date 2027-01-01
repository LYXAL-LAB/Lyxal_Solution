-- Fonctions propres du connecteur workable (CONNECTORS.md §8) : candidate_changes, déclencheur
-- par interrogation des candidats créés ou modifiés.
--
-- Documentation du fournisseur : https://workable.readme.io/reference/job-candidates-index
--
-- Fonctions pures seulement : ni écriture, ni lecture de table, ni http::*, ni secret
-- (liste blanche de ConnectorChecker, CONNECTORS.md).

DEFINE FUNCTION OVERWRITE fn::connect_op_workable_v0_error($p: object) -> object {
    LET $language = $p.language ?? "fr";
    LET $status = $p.response.status;
    LET $code = fn::validation_required_string($p.response.body.error, 1, 128);
    LET $details = IF $code.valid { { status: $status, provider_code: $code.value } } ELSE { { status: $status } };
    IF $status = 429 { RETURN fn::error_result("CONNECT_REMOTE_RATE_LIMITED", $language, $details); };
    IF $status = 401 { RETURN fn::error_result("CONNECT_REMOTE_AUTH_FAILED", $language, $details); };
    IF $status >= 500 { RETURN fn::error_result("CONNECT_REMOTE_UNAVAILABLE", $language, $details); };
    RETURN fn::error_result("CONNECT_REMOTE_REJECTED", $language, $details);
} COMMENT "Workable : erreur d'une réponse hors 200 (texte error du service ; débit en 429, identifiants refusés, indisponibilité, autre refus)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- candidate_changes (déclencheur candidates_polled)
-- ----------------------------------------------------------------------------
-- Curseur : updated_at le plus récent déjà vu ; lecture depuis dix minutes avant lui, les
-- candidats déjà vus étant écartés par leur clé (candidat et date de modification). Pages de 100,
-- la suivante partant de l'identifiant que porte l'adresse paging.next ; { since_id, top } est
-- porté d'une page à l'autre et le curseur n'est rendu qu'à la dernière. Premier passage :
-- candidats modifiés depuis la veille, lus pour le curseur seul.

DEFINE FUNCTION OVERWRITE fn::connect_op_workable_v0_candidate_changes_request($p: object) -> object {
    LET $cursor = $p.input.cursor;
    LET $from = IF $cursor IS NONE { time::now() - 1d } ELSE { <datetime> $cursor - 10m };
    LET $query = { limit: "100", updated_after: time::format($from, "%Y-%m-%dT%H:%M:%SZ") };
    RETURN {
        method: "GET",
        path: ["candidates"],
        query: IF $p.page.since_id IS NONE { $query } ELSE { object::extend($query, { since_id: $p.page.since_id }) },
        auth: "default"
    };
} COMMENT "Workable GET /candidates : construit la requête ({ input : cursor (updated_at le plus récent vu ; absent : premier passage) ; page : since_id })" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_workable_v0_candidate_changes_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_workable_v0_error($p); };
    LET $rows = $p.response.body.candidates;
    LET $next = $p.response.body.paging.next;
    LET $since = IF type::is_string($next) { string::split(array::last(string::split($next, "since_id=")), "&")[0] } ELSE { NONE };
    IF !type::is_array($rows) OR !array::all($rows, |$r| fn::validation_required_string($r.id, 1, 64).valid AND fn::validation_iso8601($r.updated_at, true).valid AND string::trim($r.updated_at) = $r.updated_at AND string::ends_with($r.updated_at, "Z"))
        OR ($since IS NOT NONE AND !fn::validation_regex($since, "^[0-9A-Za-z]{1,64}$").valid) {
        RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 });
    };
    LET $first = $p.input.cursor IS NONE;
    LET $known = $p.page.top ?? $p.input.cursor ?? time::format(time::now() - 1d, "%Y-%m-%dT%H:%M:%SZ");
    LET $top = array::max(array::concat([<datetime> $known], array::map($rows, |$r| <datetime> $r.updated_at)));
    LET $mark = <string> $top;
    LET $from = <datetime> ($p.input.cursor ?? $known);
    LET $items = IF $first { [] } ELSE { array::map($rows, |$r| {
        key: $r.id + "|" + $r.updated_at,
        type: IF $r.created_at = $r.updated_at OR (fn::validation_iso8601($r.created_at, true).valid AND string::trim($r.created_at) = $r.created_at AND <datetime> $r.created_at > $from) { "candidate.created" } ELSE { "candidate.updated" },
        data: { id: $r.id, job: $r.job.shortcode, stage: $r.stage, disqualified: $r.disqualified, sourced: $r.sourced, created_at: $r.created_at, updated_at: $r.updated_at }
    }) };
    IF $since IS NOT NONE { RETURN fn::result_ok({ output: { items: $items }, next: { since_id: $since, top: $mark } }); };
    RETURN fn::result_ok({ output: { items: $items, cursor: $mark } });
} COMMENT "Workable GET /candidates : lit la réponse (clé = candidat et date de modification ; type candidate.created ou candidate.updated ; ni nom, ni adresse, ni coordonnées ; page suivante = { since_id, top } ; curseur = updated_at le plus récent, à la dernière page seulement)" PERMISSIONS FULL;
