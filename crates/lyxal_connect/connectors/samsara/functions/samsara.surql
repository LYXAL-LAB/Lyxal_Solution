-- Fonctions propres du connecteur samsara (CONNECTORS.md §8), trois opérations :
--
--   * organization_whoami : essai et « qui suis-je », organisation du jeton ;
--   * route_changes : déclencheur par interrogation des changements des tournées (arrêt en route,
--     atteint, quitté, sauté) ;
--   * form_submission_changes : déclencheur par interrogation des formulaires remplis ou modifiés.
--
-- Documentation du fournisseur : https://developers.samsara.com/reference/getorganizationinfo,
-- https://developers.samsara.com/reference/getroutesfeed et
-- https://developers.samsara.com/reference/getformsubmissionsstream.
--
-- Fonctions pures seulement : ni écriture, ni lecture de table, ni http::*, ni secret
-- (liste blanche de ConnectorChecker, CONNECTORS.md).

-- ----------------------------------------------------------------------------
-- Aide : erreurs
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_samsara_v0_error($p: object) -> object {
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
} COMMENT "Samsara : erreur d'une réponse hors 200 (débit en 429, jeton refusé, indisponibilité, autre refus ; jamais son texte)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- organization_whoami : organisation à laquelle le jeton appartient
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_samsara_v0_organization_whoami_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_samsara_v0_error($p); };
    LET $organization = $p.response.body.data;
    IF !fn::validation_required_string($organization.id, 1, 128).valid { RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 }); };
    LET $name = $organization.name;
    RETURN fn::result_ok({ output: { account_id: $organization.id, account_label: IF fn::validation_required_string($name, 1, 256).valid { $name } ELSE { $organization.id } } });
} COMMENT "Samsara GET /me : lit la réponse (organisation du jeton : account_id, account_label)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- route_changes : changements des tournées (déclencheur routes_polled)
-- ----------------------------------------------------------------------------
-- Curseur : endCursor du flux, opaque. Sans curseur, le flux rend celui du moment. Un changement
-- n'a pas d'identifiant : la clé est l'empreinte de la tournée, de l'heure, de la sorte et des arrêts.

DEFINE FUNCTION OVERWRITE fn::connect_op_samsara_v0_route_changes_request($p: object) -> object {
    LET $cursor = $p.page.after ?? $p.input.cursor;
    RETURN {
        method: "GET",
        path: ["fleet", "routes", "audit-logs", "feed"],
        query: IF $cursor IS NONE { { expand: "route" } } ELSE { { expand: "route", after: $cursor } },
        auth: "default"
    };
} COMMENT "Samsara GET /fleet/routes/audit-logs/feed : construit la requête ({ input : cursor (endCursor gardé ; absent : premier passage) ; page : { after } })" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_samsara_v0_route_changes_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_samsara_v0_error($p); };
    LET $rows = $p.response.body.data;
    LET $end = $p.response.body.pagination.endCursor;
    IF !type::is_array($rows) OR !array::all($rows, |$r| fn::validation_required_string($r.route.id, 1, 64).valid AND fn::validation_required_string($r.operation, 1, 64).valid AND fn::validation_iso8601($r.time, true).valid AND string::trim($r.time) = $r.time) {
        RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 });
    };
    LET $items = array::map($rows, |$r| {
        LET $stops = array::map(array::slice(IF type::is_array($r.changes.after.stops) { $r.changes.after.stops } ELSE { [] }, 0, 50), |$s| {
            id: $s.id, state: $s.state, eta: $s.eta, en_route_at: $s.enRouteTime, arrived_at: $s.actualArrivalTime, departed_at: $s.actualDepartureTime, skipped_at: $s.skippedTime
        });
        RETURN {
            key: fn::utils_cache_key("samsara_route", [$r.route.id, $r.time, $r.operation, $stops]),
            at: $r.time,
            type: "route." + string::replace(string::lowercase($r.operation), " ", "_"),
            data: { route_id: $r.route.id, route_name: $r.route.name, driver_id: $r.route.driver.id, vehicle_id: $r.route.vehicle.id, operation: $r.operation, source: $r.source, time: $r.time, stops: $stops }
        };
    });
    LET $known = fn::validation_required_string($end, 1, 2048).valid;
    IF $known AND $p.response.body.pagination.hasNextPage = true {
        RETURN fn::result_ok({ output: { items: $items }, next: { after: $end } });
    };
    RETURN fn::result_ok({ output: IF $known { { items: $items, cursor: $end } } ELSE { { items: $items } } });
} COMMENT "Samsara GET /fleet/routes/audit-logs/feed : lit la réponse (changements des tournées : clé = empreinte de la tournée, de l'heure, de la sorte et des arrêts, type route.<sorte> ; curseur = endCursor de la dernière page ; page suivante = { after } ; liens publics de suivi jamais gardés)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- form_submission_changes : formulaires remplis ou modifiés (déclencheur form_submissions_polled)
-- ----------------------------------------------------------------------------
-- Curseur : date de modification la plus récente déjà vue ; la lecture part de lui. Premier
-- passage : lecture depuis l'instant présent, et l'heure de la réponse pour premier curseur.

DEFINE FUNCTION OVERWRITE fn::connect_op_samsara_v0_form_submission_changes_request($p: object) -> object {
    LET $query = { startTime: $p.input.cursor ?? time::format(time::now(), "%Y-%m-%dT%H:%M:%SZ") };
    LET $templates = IF $p.input.form_template_id IS NONE { {} } ELSE { { formTemplateIds: $p.input.form_template_id } };
    RETURN {
        method: "GET",
        path: ["form-submissions", "stream"],
        query: object::extend(object::extend($query, $templates), IF $p.page.after IS NONE { {} } ELSE { { after: $p.page.after } }),
        auth: "default"
    };
} COMMENT "Samsara GET /form-submissions/stream : construit la requête ({ input : form_template_id (facultatif), cursor (date de modification la plus récente vue ; absent : premier passage) ; page : { after, top } })" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_samsara_v0_form_submission_changes_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_samsara_v0_error($p); };
    LET $rows = $p.response.body.data;
    IF !type::is_array($rows) OR !array::all($rows, |$r| fn::validation_required_string($r.id, 1, 64).valid AND fn::validation_iso8601($r.updatedAtTime, true).valid AND string::trim($r.updatedAtTime) = $r.updatedAtTime) {
        RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 });
    };
    LET $since = <datetime> ($p.page.top ?? $p.input.cursor ?? time::now());
    LET $items = array::map($rows, |$r| {
        key: $r.id + "|" + $r.updatedAtTime,
        at: $r.updatedAtTime,
        type: "form_submission.updated",
        data: { id: $r.id, status: $r.status, title: $r.title, form_template_id: $r.formTemplate.id, submitted_by: $r.submittedBy.id, assigned_to: $r.assignedTo.id, route_id: $r.routeId, route_stop_id: $r.routeStopId, submitted_at: $r.submittedAtTime, created_at: $r.createdAtTime, updated_at: $r.updatedAtTime }
    });
    LET $top = time::format(array::max(array::concat([$since], array::map($rows, |$r| <datetime> $r.updatedAtTime))), "%Y-%m-%dT%H:%M:%SZ");
    LET $end = $p.response.body.pagination.endCursor;
    IF $p.response.body.pagination.hasNextPage = true AND fn::validation_required_string($end, 1, 2048).valid {
        RETURN fn::result_ok({ output: { items: $items }, next: { after: $end, top: $top } });
    };
    RETURN fn::result_ok({ output: { items: $items, cursor: $top } });
} COMMENT "Samsara GET /form-submissions/stream : lit la réponse (formulaires modifiés depuis le curseur : clé = formulaire et date de modification ; curseur = date la plus récente, sur la dernière page ; page suivante = { after, top } ; réponses et pièces du formulaire jamais gardées)" PERMISSIONS FULL;
