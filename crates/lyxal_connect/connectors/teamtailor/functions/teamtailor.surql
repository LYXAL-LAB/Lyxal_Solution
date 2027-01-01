-- Fonctions propres du connecteur teamtailor (CONNECTORS.md §8) : job_application_changes,
-- déclencheur par interrogation des candidatures créées ou modifiées.
--
-- Documentation du fournisseur : https://docs.teamtailor.com/ (« Job applications », « Pagination »)
--
-- Fonctions pures seulement : ni écriture, ni lecture de table, ni http::*, ni secret
-- (liste blanche de ConnectorChecker, CONNECTORS.md).

DEFINE FUNCTION OVERWRITE fn::connect_op_teamtailor_v0_error($p: object) -> object {
    LET $language = $p.language ?? "fr";
    LET $status = $p.response.status;
    LET $code = fn::validation_required_string($p.response.body.errors[0].code, 1, 128);
    LET $details = IF $code.valid { { status: $status, provider_code: $code.value } } ELSE { { status: $status } };
    IF $status = 429 {
        LET $wait = $p.response.headers["x-rate-limit-reset"];
        RETURN fn::error_result("CONNECT_REMOTE_RATE_LIMITED", $language, IF fn::validation_required_string($wait, 1, 12).valid { object::extend($details, { retry_after: $wait }) } ELSE { $details });
    };
    IF $status = 401 { RETURN fn::error_result("CONNECT_REMOTE_AUTH_FAILED", $language, $details); };
    IF $status >= 500 { RETURN fn::error_result("CONNECT_REMOTE_UNAVAILABLE", $language, $details); };
    RETURN fn::error_result("CONNECT_REMOTE_REJECTED", $language, $details);
} COMMENT "Teamtailor : erreur d'une réponse hors 200 (code de errors[0] ; débit en 429 avec x-rate-limit-reset, identifiants refusés, indisponibilité, autre refus ; jamais son texte)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- job_application_changes (déclencheur job_applications_polled)
-- ----------------------------------------------------------------------------
-- Curseur : updated-at le plus récent déjà vu ; lecture depuis dix minutes avant lui, les
-- candidatures déjà vues étant écartées par leur clé (candidature et date de modification).
-- Pages de 30 (maximum du service), la suivante étant celle que porte links.next (page[number]
-- ou page[after]) ; { param, value, top } est porté d'une page à l'autre et le curseur n'est
-- rendu qu'à la dernière. Premier passage : candidatures modifiées depuis la veille, lues pour le
-- curseur seul.

DEFINE FUNCTION OVERWRITE fn::connect_op_teamtailor_v0_job_application_changes_request($p: object) -> object {
    LET $cursor = $p.input.cursor;
    LET $from = IF $cursor IS NONE { time::now() - 1d } ELSE { <datetime> $cursor - 10m };
    LET $query = { "filter[updated-at][from]": time::format($from, "%Y-%m-%dT%H:%M:%SZ"), "page[size]": "30" };
    RETURN {
        method: "GET",
        path: ["job-applications"],
        query: IF $p.page.param IS NONE { $query } ELSE { object::extend($query, object::from_entries([["page[" + $p.page.param + "]", $p.page.value]])) },
        headers: { accept: "application/vnd.api+json", "x-api-version": "20240904" },
        auth: "default"
    };
} COMMENT "Teamtailor GET /job-applications : construit la requête ({ input : cursor (updated-at le plus récent vu ; absent : premier passage) ; page : param, value })" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_teamtailor_v0_job_application_changes_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_teamtailor_v0_error($p); };
    LET $rows = $p.response.body.data;
    LET $next = $p.response.body.links.next;
    LET $url = IF type::is_string($next) { string::replace(string::replace($next, "%5B", "["), "%5D", "]") } ELSE { NONE };
    LET $param = IF $url IS NONE { NONE } ELSE IF string::contains($url, "page[after]=") { "after" } ELSE { "number" };
    LET $mark = IF $url IS NONE { NONE } ELSE { string::split(array::last(string::split($url, "page[" + $param + "]=")), "&")[0] };
    IF !type::is_array($rows) OR !array::all($rows, |$r| fn::validation_required_string($r.id, 1, 64).valid AND fn::validation_iso8601($r.attributes["updated-at"], true).valid AND string::trim($r.attributes["updated-at"]) = $r.attributes["updated-at"])
        OR ($mark IS NOT NONE AND !fn::validation_regex($mark, "^[0-9A-Za-z_=%-]{1,256}$").valid) {
        RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 });
    };
    LET $first = $p.input.cursor IS NONE;
    LET $known = $p.page.top ?? $p.input.cursor ?? time::format(time::now() - 1d, "%Y-%m-%dT%H:%M:%SZ");
    LET $top = <string> array::max(array::concat([<datetime> $known], array::map($rows, |$r| <datetime> $r.attributes["updated-at"])));
    LET $since = <datetime> ($p.input.cursor ?? $known);
    LET $items = IF $first { [] } ELSE { array::map($rows, |$r| {
        key: $r.id + "|" + $r.attributes["updated-at"],
        type: IF $r.attributes["created-at"] = $r.attributes["updated-at"] OR (fn::validation_iso8601($r.attributes["created-at"], true).valid AND string::trim($r.attributes["created-at"]) = $r.attributes["created-at"] AND <datetime> $r.attributes["created-at"] > $since) { "job_application.created" } ELSE { "job_application.updated" },
        data: { id: $r.id, sourced: $r.attributes.sourced, created_at: $r.attributes["created-at"], updated_at: $r.attributes["updated-at"], changed_stage_at: $r.attributes["changed-stage-at"], rejected_at: $r.attributes["rejected-at"] }
    }) };
    IF $mark IS NOT NONE { RETURN fn::result_ok({ output: { items: $items }, next: { param: $param, value: string::replace($mark, "%3D", "="), top: $top } }); };
    RETURN fn::result_ok({ output: { items: $items, cursor: $top } });
} COMMENT "Teamtailor GET /job-applications : lit la réponse (clé = candidature et date de modification ; type job_application.created ou job_application.updated ; ni lettre de motivation ni candidat ; page suivante = { param, value, top } ; curseur = updated-at le plus récent, à la dernière page seulement)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- company_whoami : essai et « qui suis-je »
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_teamtailor_v0_company_whoami_request($p: object) -> object {
    RETURN { method: "GET", path: ["company"], headers: { accept: "application/vnd.api+json", "x-api-version": "20240904" }, auth: "default" };
} COMMENT "Teamtailor GET /company : construit la requête (aucune entrée)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_teamtailor_v0_company_whoami_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_teamtailor_v0_error($p); };
    LET $row = $p.response.body.data;
    LET $id = fn::validation_required_string($row.id, 1, 128);
    IF !$id.valid { RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 }); };
    LET $name = fn::validation_required_string($row.attributes.name, 1, 200);
    RETURN fn::result_ok({ output: { account_id: $id.value, account_label: IF $name.valid { $name.value } ELSE { $id.value } } });
} COMMENT "Teamtailor GET /company : lit la réponse (identifiant de l'entreprise ; libellé : son nom, sinon l'identifiant ; aucun autre renseignement)" PERMISSIONS FULL;
