-- Fonctions propres du connecteur mews (CONNECTORS.md §8) : enterprise_whoami (« qui suis-je »,
-- sans les réglages de l'établissement) et reservation_changes, déclencheur par interrogation.
--
-- Documentation du fournisseur :
-- https://docs.mews.com/connector-api/operations/configuration
-- https://docs.mews.com/connector-api/operations/reservations
-- https://docs.mews.com/connector-api/guidelines/pagination
--
-- Fonctions pures seulement : ni écriture, ni lecture de table, ni http::*, ni secret
-- (liste blanche de ConnectorChecker, CONNECTORS.md). ClientToken et AccessToken sont posés dans
-- le corps par Rust, jamais ici.

DEFINE FUNCTION OVERWRITE fn::connect_op_mews_v0_error($p: object) -> object {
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
} COMMENT "Mews : erreur d'une réponse hors 200, lue dans le statut (débit en 429, jeton refusé, indisponibilité, autre refus ; le service ne rend qu'une phrase, jamais recopiée)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- enterprise_whoami : essai et « qui suis-je »
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_mews_v0_enterprise_whoami_request($p: object) -> object {
    RETURN { method: "POST", path: ["api", "connector", "v1", "configuration", "get"], body: { json: { Client: "Lyxal OS 1.0" } }, auth: "default" };
} COMMENT "Mews POST configuration/get : construit la requête (aucune entrée)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_mews_v0_enterprise_whoami_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_mews_v0_error($p); };
    LET $id = fn::validation_required_string($p.response.body.Enterprise.Id, 1, 128);
    IF !$id.valid { RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 }); };
    LET $name = fn::validation_required_string($p.response.body.Enterprise.Name, 1, 200);
    RETURN fn::result_ok({ output: { account_id: $id.value, account_label: IF $name.valid { $name.value } ELSE { $id.value } } });
} COMMENT "Mews POST configuration/get : lit la réponse (identifiant de l'établissement du jeton ; libellé : son nom, sinon l'identifiant ; aucun réglage, compte bancaire compris)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- reservation_changes (déclencheur reservations_polled)
-- ----------------------------------------------------------------------------
-- Réservations modifiées depuis 10 minutes avant le curseur, sur 85 jours au plus (le service refuse
-- plus de trois mois). Mêmes bornes d'une page à l'autre, comme le service l'exige : portées par
-- la page, et arrondies au jour quand elles viennent de l'heure. L'ordre des éléments n'est pas garanti : le curseur, UpdatedUtc le
-- plus récent, n'est rendu qu'à la dernière page. Fenêtre bornée avant maintenant : curseur = sa
-- fin. Éléments déjà vus écartés par leur clé. Premier passage : depuis la veille, pour le
-- curseur seul. Page portée d'une lecture à l'autre : { cursor (de Mews), start, end, top }.

DEFINE FUNCTION OVERWRITE fn::connect_op_mews_v0_reservation_changes_window($p: object) -> object {
    IF $p.page.end IS NOT NONE { RETURN { StartUtc: $p.page.start, EndUtc: $p.page.end }; };
    LET $from = IF $p.input.cursor IS NONE { time::floor(time::now(), 1d) - 1d } ELSE { <datetime> $p.input.cursor - 10m };
    LET $format = "%Y-%m-%dT%H:%M:%SZ";
    RETURN { StartUtc: time::format($from, $format), EndUtc: time::format(array::min([time::ceil(time::now(), 1d), $from + 85d]), $format) };
} COMMENT "Mews : bornes de lecture des réservations modifiées ({ StartUtc, EndUtc }) : celles de la page, sinon du curseur moins 10 minutes (premier passage : début de la veille) à la fin du jour, 85 jours au plus" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_mews_v0_reservation_changes_request($p: object) -> object {
    LET $limit = IF $p.page.cursor IS NONE { { Count: 500 } } ELSE { { Count: 500, Cursor: $p.page.cursor } };
    LET $filter = { Client: "Lyxal OS 1.0", UpdatedUtc: fn::connect_op_mews_v0_reservation_changes_window($p), Limitation: $limit };
    RETURN {
        method: "POST",
        path: ["api", "connector", "v1", "reservations", "getAll", "2023-06-06"],
        body: { json: IF $p.input.service_ids IS NONE { $filter } ELSE { object::extend($filter, { ServiceIds: $p.input.service_ids }) } },
        auth: "default"
    };
} COMMENT "Mews POST reservations/getAll/2023-06-06 : construit la requête ({ input : cursor (UpdatedUtc le plus récent vu ; absent : premier passage), service_ids facultatif ; page : { cursor, start, end, top } })" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_mews_v0_reservation_changes_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_mews_v0_error($p); };
    LET $rows = $p.response.body.Reservations;
    IF !type::is_array($rows) OR !array::all($rows, |$r| fn::validation_required_string($r.Id, 1, 64).valid AND fn::validation_iso8601($r.UpdatedUtc, true).valid AND string::trim($r.UpdatedUtc) = $r.UpdatedUtc AND string::ends_with($r.UpdatedUtc, "Z")) {
        RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 });
    };
    LET $first = $p.input.cursor IS NONE;
    LET $window = fn::connect_op_mews_v0_reservation_changes_window($p);
    LET $known = $p.input.cursor ?? $window.StartUtc;
    -- Comparaison des instants, pas des textes (secondes entières ou fractions)
    LET $dated = array::map(array::concat([$p.page.top ?? $known], $rows.UpdatedUtc), |$u| [<datetime> $u, $u]);
    LET $top = array::max($dated)[1];
    LET $items = IF $first { [] } ELSE { array::map($rows, |$r| {
        key: $r.Id + "|" + $r.UpdatedUtc,
        type: "reservation.updated",
        data: { id: $r.Id, number: $r.Number, state: $r.State, service_id: $r.ServiceId, group_id: $r.GroupId, resource_id: $r.AssignedResourceId, starts_at: $r.ScheduledStartUtc, ends_at: $r.ScheduledEndUtc, created_at: $r.CreatedUtc, updated_at: $r.UpdatedUtc, cancelled_at: $r.CancelledUtc }
    }) };
    LET $next = fn::validation_required_string($p.response.body.Cursor, 1, 256);
    -- Le service rend encore un curseur avec la dernière page : une page vide finit la liste
    IF $next.valid AND array::len($rows) > 0 { RETURN fn::result_ok({ output: { items: $items }, next: { cursor: $next.value, start: $window.StartUtc, end: $window.EndUtc, top: $top } }); };
    LET $capped = <datetime> $window.EndUtc < time::now() AND <datetime> $window.EndUtc > <datetime> $top;
    RETURN fn::result_ok({ output: { items: $items, cursor: IF $capped { $window.EndUtc } ELSE { $top } } });
} COMMENT "Mews POST reservations/getAll/2023-06-06 : lit la réponse (clé = identifiant et date de modification ; identifiants, état et dates du séjour, ni client, ni code de porte, ni note ; page suivante { cursor, start, end, top } tant qu'une page n'est pas vide ; curseur = UpdatedUtc le plus récent, ou fin d'une fenêtre bornée, à la dernière page seulement)" PERMISSIONS FULL;
