-- Fonctions propres du connecteur welcome_to_the_jungle (CONNECTORS.md §8) : candidate_changes,
-- déclencheur par interrogation des candidatures d'une offre.
--
-- Documentation du fournisseur : https://developers.welcomekit.co/ (« List candidates »,
-- « Errors and Status »)
--
-- Fonctions pures seulement : ni écriture, ni lecture de table, ni http::*, ni secret
-- (liste blanche de ConnectorChecker, CONNECTORS.md).

DEFINE FUNCTION OVERWRITE fn::connect_op_welcome_to_the_jungle_v0_error($p: object) -> object {
    LET $language = $p.language ?? "fr";
    LET $status = $p.response.status;
    LET $code = fn::validation_required_string($p.response.body.error, 1, 128);
    LET $details = IF $code.valid { { status: $status, provider_code: $code.value } } ELSE { { status: $status } };
    IF $status = 429 { RETURN fn::error_result("CONNECT_REMOTE_RATE_LIMITED", $language, $details); };
    IF $status = 401 { RETURN fn::error_result("CONNECT_REMOTE_AUTH_FAILED", $language, $details); };
    IF $status >= 500 { RETURN fn::error_result("CONNECT_REMOTE_UNAVAILABLE", $language, $details); };
    RETURN fn::error_result("CONNECT_REMOTE_REJECTED", $language, $details);
} COMMENT "Welcome to the Jungle : erreur d'une réponse hors 200 (code du champ error ; identifiants refusés, débit, indisponibilité, autre refus ; jamais error_description)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- candidate_changes (déclencheur candidates_polled)
-- ----------------------------------------------------------------------------
-- Le service ne liste les candidats que d'une offre (job_reference, configuration de
-- l'abonnement) et ne filtre qu'au jour près : curseur = updated_at le plus récent déjà vu,
-- lecture depuis la veille du curseur, candidatures déjà vues écartées par leur clé (candidat et
-- date de modification). Ordre et taille maximale des pages non publiés : pages de 50 jusqu'à la
-- page vide, { page, top } porté de l'une à l'autre, curseur rendu à la dernière seulement.
-- Premier passage : lecture depuis la veille pour le curseur seul.

DEFINE FUNCTION OVERWRITE fn::connect_op_welcome_to_the_jungle_v0_candidate_changes_request($p: object) -> object {
    LET $cursor = $p.input.cursor;
    LET $from = IF $cursor IS NONE { time::now() - 1d } ELSE { <datetime> $cursor - 1d };
    RETURN {
        method: "GET",
        path: ["candidates"],
        query: { job_reference: $p.input.job_reference, updated_after: time::format($from, "%Y-%m-%d"), per_page: "50", page: <string> ($p.page.page ?? 1) },
        auth: "default"
    };
} COMMENT "Welcome to the Jungle GET /candidates : construit la requête ({ input : job_reference (offre), cursor (updated_at le plus récent vu ; absent : premier passage) ; page : page })" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_welcome_to_the_jungle_v0_candidate_changes_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_welcome_to_the_jungle_v0_error($p); };
    LET $rows = $p.response.body;
    IF !type::is_array($rows) OR !array::all($rows, |$r| fn::validation_required_string($r.reference, 1, 128).valid AND fn::validation_iso8601($r.updated_at, true).valid AND string::trim($r.updated_at) = $r.updated_at) {
        RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 });
    };
    LET $first = $p.input.cursor IS NONE;
    LET $known = $p.page.top ?? $p.input.cursor ?? time::format(time::now() - 1d, "%Y-%m-%dT%H:%M:%SZ");
    LET $top = <string> array::max(array::concat([<datetime> $known], array::map($rows, |$r| <datetime> $r.updated_at)));
    LET $since = <datetime> ($p.input.cursor ?? $known);
    LET $items = IF $first { [] } ELSE { array::map($rows, |$r| {
        key: $r.reference + "|" + $r.updated_at,
        type: IF $r.created_at = $r.updated_at OR (fn::validation_iso8601($r.created_at, true).valid AND string::trim($r.created_at) = $r.created_at AND <datetime> $r.created_at > $since) { "candidate.created" } ELSE { "candidate.updated" },
        data: { reference: $r.reference, job_reference: $r.job_reference, stage_id: $r.stage_id, origin: $r.origin, archived: $r.archived, created_at: $r.created_at, updated_at: $r.updated_at }
    }) };
    IF array::len($rows) > 0 { RETURN fn::result_ok({ output: { items: $items }, next: { page: ($p.page.page ?? 1) + 1, top: $top } }); };
    RETURN fn::result_ok({ output: { items: $items, cursor: $top } });
} COMMENT "Welcome to the Jungle GET /candidates : lit la réponse (clé = candidat et date de modification ; type candidate.created ou candidate.updated ; ni nom, ni coordonnées, ni lettre ; page suivante = { page, top } jusqu'à la page vide ; curseur = updated_at le plus récent, à la dernière page seulement)" PERMISSIONS FULL;
