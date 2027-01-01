-- lyxal-test: assertions
-- Connecteur mews (lot P9, hôtellerie) : opérations déclarées, « qui suis-je » et interrogation des
-- réservations modifiées en fonctions propres.
-- connecteurs: mews
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : jetons posés dans le corps par Rust, jamais une entrée ni un membre du gabarit ; curseur gardé dans les réponses des listes ; codes de porte et cartes absents
-- en tant que: runner
{
    LET $pkg = fn::test_connector_mews();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    RETURN $pkg.header.auth[0].body_key == { format: "json", fields: { AccessToken: "access_token", ClientToken: "client_token" } }
        AND array::all($pkg.operations, |$o| $o.http IS NONE OR ($o.http.body.json.Client = "Lyxal OS 1.0" AND $o.http.body.json.ClientToken IS NONE AND $o.http.body.json.AccessToken IS NONE))
        AND ($op("reservation_list")).output IS NONE AND ($op("currency_list")).output.pointer = "/Currencies"
        AND ($op("rate_pricing_get")).effect = "read" AND ($op("credit_card_charge")).effect = "write"
        AND !array::any($pkg.operations.id, |$id| string::starts_with($id, "resource_access_token") OR $id = "credit_card_create");
};

-- test: enterprise_whoami : identifiant et nom de l'établissement, rien d'autre ; erreurs sans le texte du service
-- en tant que: runner
{
    LET $read = |$status: int, $body: any| fn::connect_op_mews_v0_enterprise_whoami_response({ response: { status: $status, headers: { "retry-after": "3" }, body: $body }, language: "fr" });
    LET $named = $read(200, { Enterprise: { Id: "e1", Name: "Hôtel Exemple", AccountingConfiguration: { Iban: "FR00" } } });
    RETURN $named.data.output == { account_id: "e1", account_label: "Hôtel Exemple" }
        AND ($read(200, { Enterprise: { Id: "e1", Name: "" } })).data.output.account_label = "e1"
        AND ($read(200, {})).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($read(429, {})).error.code = "CONNECT_REMOTE_RATE_LIMITED" AND ($read(429, {})).error.details.retry_after = "3"
        AND ($read(401, {})).error.code = "CONNECT_REMOTE_AUTH_FAILED" AND ($read(500, {})).error.code = "CONNECT_REMOTE_UNAVAILABLE"
        AND ($read(403, { Message: "personne@exemple.test" })).error.details == { status: 403 };
};

-- test: reservation_changes : premier passage depuis la veille, puis 10 minutes avant le curseur ; 85 jours au plus ; mêmes bornes sur la page suivante
-- en tant que: runner
{
    LET $ask = |$given: object, $page: any| (fn::connect_op_mews_v0_reservation_changes_request({ input: $given, page: $page, config: {}, account: {}, language: "fr" })).body.json;
    LET $first = $ask({}, NONE);
    LET $recent = time::floor(time::now() - 3d, 1s);
    LET $next = $ask({ cursor: time::format($recent, "%Y-%m-%dT%H:%M:%SZ"), service_ids: ["s1"] }, NONE);
    LET $paged = $ask({ cursor: "2026-01-01T00:10:00Z" }, { cursor: "c2", start: "2026-01-01T00:00:00Z", end: "2026-03-27T00:00:00Z", top: "2026-01-02T00:00:00Z" });
    RETURN <datetime> $first.UpdatedUtc.StartUtc = time::floor(time::now(), 1d) - 1d AND <datetime> $first.UpdatedUtc.EndUtc >= time::now()
        AND $first.Limitation == { Count: 500 } AND $first.ServiceIds IS NONE
        AND <datetime> $next.UpdatedUtc.StartUtc = $recent - 10m AND $next.ServiceIds == ["s1"]
        AND $paged.Limitation == { Count: 500, Cursor: "c2" } AND $paged.UpdatedUtc == { StartUtc: "2026-01-01T00:00:00Z", EndUtc: "2026-03-27T00:00:00Z" }
        AND ($ask({ cursor: "2026-01-01T00:10:00Z" }, NONE)).UpdatedUtc == $paged.UpdatedUtc;
};

-- test: reservation_changes : premier passage sans rien signaler ; curseur à la dernière page seulement, le plus récent même dans le désordre ; fin de la fenêtre bornée ; ni client ni code
-- en tant que: runner
{
    LET $row = |$id: string, $on: string| { Id: $id, UpdatedUtc: $on, State: "Confirmed", AccountId: "client-1", QrCodeData: "client-1" };
    LET $read = |$given: object, $page: any, $rows: any, $cursor: any| fn::connect_op_mews_v0_reservation_changes_response({ response: { status: 200, headers: {}, body: { Reservations: $rows, Cursor: $cursor } }, input: $given, page: $page, language: "fr" });
    LET $since = time::format(time::now() - 2h, "%Y-%m-%dT%H:%M:%SZ");
    LET $late = time::format(time::now() - 1h, "%Y-%m-%dT%H:%M:%SZ");
    LET $head = $read({ cursor: $since }, NONE, [$row("a", $late), $row("b", $since)], "c2");
    LET $tail = $read({ cursor: $since }, $head.data.next, [], "c3");
    LET $first = $read({}, NONE, [$row("a", $late)], NULL);
    LET $old = $read({ cursor: "2026-01-01T00:10:00Z" }, NONE, [$row("a", "2026-01-03T00:00:00Z")], NULL);
    RETURN $first.data.output == { items: [], cursor: $late }
        AND $head.data.output.items.key == ["a|" + $late, "b|" + $since] AND $head.data.output.cursor IS NONE
        AND $head.data.next.cursor = "c2" AND $head.data.next.top = $late
        AND $tail.data.output == { items: [], cursor: $late } AND $tail.data.next IS NONE
        AND $old.data.output.cursor = "2026-03-27T00:00:00Z"
        AND !string::contains(<string> $head.data.output.items, "client-1")
        AND ($read({}, NONE, [{ Id: "a" }], NULL)).error.code = "CONNECT_RESPONSE_INVALID";
};

-- test: fonctions communes : requête du « qui suis-je » sans entrée ; erreur par statut, sans la phrase du service
-- en tant que: runner
{
    LET $r = fn::connect_op_mews_v0_enterprise_whoami_request({ input: {} });
    LET $refused = |$status: int| fn::connect_op_mews_v0_error({ language: "fr", response: { status: $status, headers: {}, body: { message: "phrase du service" } } });
    RETURN $r.method = "POST" AND $r.path = ["api", "connector", "v1", "configuration", "get"] AND $r.body.json = { Client: "Lyxal OS 1.0" }
        AND ($refused(401)).error.code = "CONNECT_REMOTE_AUTH_FAILED" AND ($refused(429)).error.code = "CONNECT_REMOTE_RATE_LIMITED"
        AND ($refused(503)).error.code = "CONNECT_REMOTE_UNAVAILABLE" AND ($refused(404)).error.code = "CONNECT_REMOTE_REJECTED"
        AND !string::contains(<string> $refused(404), "phrase")
        AND fn::connect_op_mews_v0_reservation_changes_window({ input: {}, page: { start: "2026-01-01T00:00:00Z", end: "2026-01-02T00:00:00Z" } }) = { StartUtc: "2026-01-01T00:00:00Z", EndUtc: "2026-01-02T00:00:00Z" };
};
