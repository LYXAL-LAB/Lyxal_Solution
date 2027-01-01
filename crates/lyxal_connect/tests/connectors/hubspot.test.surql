-- lyxal-test: assertions
-- Connecteur hubspot : fonctions propres jouées sous l'identité sans droits des fonctions de
-- connecteurs (« qui suis-je » du portail, déclencheur par interrogation des objets du CRM,
-- erreurs de HubSpot) ; opérations déclarées : chemin versionné, corps JSON, pagination par
-- after, erreurs au style hubspot.
-- connecteurs: hubspot
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : en-tête, moyens, essai et « qui suis-je », déclencheur, opérations déclarées
-- en tant que: runner
{
    LET $pkg = fn::test_connector_hubspot();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    RETURN $pkg.header.id = "hubspot" AND $pkg.header.base_url = "https://api.hubapi.com"
        AND $pkg.header.auth.kind == ["oauth2_code", "bearer"] AND $pkg.header.auth[0].pkce = "none"
        AND $pkg.header.test.operation = "account_whoami" AND $pkg.header.whoami.operation = "account_whoami"
        AND $pkg.header.triggers.id == ["events", "crm_objects"] AND $pkg.header.triggers[1].operation = "crm_object_changes"
        AND $pkg.operations.id CONTAINSALL ["account_whoami", "crm_object_changes", "contact_create", "contact_search", "deal_list", "object_get"]
        AND ($op("deal_list")).pagination == { style: "cursor_param", param: "after", next: "/paging/next/after" }
        AND ($op("contact_create")).errors == { style: "hubspot" };
};

-- test: opérations déclarées : corps JSON, erreurs au style hubspot
-- en tant que: runner
{
    LET $create = array::find(fn::test_connector_hubspot().operations, |$o| $o.id = "contact_create");
    LET $request = fn::connect_declared_request($create, { input: { properties: { firstname: "Marie" } }, config: {}, account: {}, language: "fr" });
    LET $fail = |$status: int, $body: any| fn::connect_declared_response($create, { response: { status: $status, headers: {}, body: $body }, input: {}, language: "fr" });
    RETURN $request.method = "POST" AND $request.path == ["crm", "objects", "2026-09", "contacts"]
        AND $request.body.json.properties == { firstname: "Marie" }
        AND ($fail(409, { status: "error", category: "CONFLICT" })).error.details == { status: 409, provider_code: "CONFLICT" }
        AND ($fail(403, { status: "error", category: "MISSING_SCOPES" })).error.code = "CONNECT_SCOPE_MISSING"
        AND ($fail(429, { status: "error", category: "RATE_LIMITS" })).error.code = "CONNECT_REMOTE_RATE_LIMITED";
};

-- test: account_whoami : requête, portail, erreurs (jeton, portée, débit, indisponibilité, réponse hors contrat)
-- en tant que: runner
{
    LET $call = |$status: int, $headers: object, $body: any| fn::connect_op_hubspot_v0_account_whoami_response({ response: { status: $status, headers: $headers, body: $body }, input: {}, language: "fr" });
    RETURN fn::connect_op_hubspot_v0_account_whoami_request({ input: {}, config: {}, account: {}, language: "fr" })
            == { method: "GET", path: ["account-info", "2026-09", "details"], auth: "default" }
        AND ($call(200, {}, { portalId: 12345678, accountType: "STANDARD", dataHostingLocation: "eu1", timeZone: "Europe/Paris" })).data
            == { output: { account_id: "12345678", account_label: "HubSpot 12345678", account_type: "STANDARD", data_hosting_location: "eu1" } }
        AND ($call(200, {}, { portalId: 7 })).data.output == { account_id: "7", account_label: "HubSpot 7" }
        AND fn::connect_op_hubspot_v0_compact({ a: 1, b: NONE }) == { a: 1 }
        AND ($call(200, {}, { portalId: "7" })).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(401, {}, { category: "INVALID_AUTHENTICATION" })).error.details == { status: 401, provider_code: "INVALID_AUTHENTICATION" }
        AND ($call(403, {}, { category: "MISSING_SCOPES" })).error.code = "CONNECT_SCOPE_MISSING"
        AND ($call(429, { "retry-after": "1" }, { category: "RATE_LIMITS" })).error.details == { status: 429, provider_code: "RATE_LIMITS", retry_after: "1" }
        AND ($call(503, {}, "")).error.code = "CONNECT_REMOTE_UNAVAILABLE"
        AND ($call(400, {}, { category: "VALIDATION_ERROR" })).error.code = "CONNECT_REMOTE_REJECTED";
};

-- test: crm_object_changes : requêtes (premier passage, fenêtre en millisecondes, page), éléments, page suivante, dernière page
-- en tant que: runner
{
    LET $cursor = "2026-11-30T10:15:20.123Z";
    LET $call = |$input: object, $page_arg: any, $status: int, $body: any| fn::connect_op_hubspot_v0_crm_object_changes_response({ response: { status: $status, headers: {}, body: $body }, input: $input, page: $page_arg, language: "fr" });
    LET $object = |$id: string, $updated: string| { id: $id, properties: { hs_lastmodifieddate: $updated }, createdAt: "2026-11-01T08:00:00.000Z", updatedAt: $updated, archived: false };
    LET $first = fn::connect_op_hubspot_v0_crm_object_changes_request({ input: { object_type: "contacts" }, config: {}, account: {}, language: "fr" });
    LET $next = fn::connect_op_hubspot_v0_crm_object_changes_request({ input: { object_type: "deals", cursor: $cursor }, config: {}, account: {}, page: { after: "100", top: $cursor }, language: "fr" });
    LET $more = $call({ object_type: "deals", cursor: $cursor }, NONE, 200, { results: [$object("1", $cursor), $object("2", "2026-12-01T07:45:00.500Z")], paging: { next: { after: "2" } } });
    LET $last = $call({ object_type: "deals", cursor: $cursor }, { after: "2", top: "2026-12-01T07:45:00.500Z" }, 200, { results: [$object("3", "2026-12-01T07:00:00Z")] });
    RETURN $first == { method: "POST", path: ["crm", "objects", "2026-09", "contacts", "search"], body: { json: { sorts: [{ propertyName: "lastmodifieddate", direction: "DESCENDING" }], properties: ["lastmodifieddate"], limit: 1 } }, auth: "default" }
        AND $next.path == ["crm", "objects", "2026-09", "deals", "search"]
        AND $next.body.json == { filterGroups: [{ filters: [{ propertyName: "hs_lastmodifieddate", operator: "GTE", value: "1796033720123" }] }], sorts: [{ propertyName: "hs_lastmodifieddate", direction: "ASCENDING" }], properties: ["hs_lastmodifieddate"], limit: 100, after: "100" }
        AND ($call({ object_type: "contacts" }, NONE, 200, { results: [$object("9", $cursor)] })).data == { output: { items: [], cursor: $cursor } }
        AND ($call({ object_type: "contacts" }, NONE, 200, { results: [] })).data.output.items == []
        AND $more.data.next == { after: "2", top: "2026-12-01T07:45:00.500Z" } AND $more.data.output.cursor IS NONE
        AND $more.data.output.items[1] == { key: "2|2026-12-01T07:45:00.500Z", at: "2026-12-01T07:45:00.500Z", type: "deals",
            data: { object_type: "deals", id: "2", created_at: "2026-11-01T08:00:00.000Z", updated_at: "2026-12-01T07:45:00.500Z", archived: false } }
        AND $last.data == { output: { items: [{ key: "3|2026-12-01T07:00:00Z", at: "2026-12-01T07:00:00Z", type: "deals",
            data: { object_type: "deals", id: "3", created_at: "2026-11-01T08:00:00.000Z", updated_at: "2026-12-01T07:00:00Z", archived: false } }], cursor: "2026-12-01T07:45:00.500Z" } }
        AND ($call({ object_type: "deals", cursor: $cursor }, NONE, 200, { results: [{ id: "1" }] })).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call({ object_type: "deals", cursor: $cursor }, NONE, 200, {})).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call({ object_type: "deals", cursor: $cursor }, NONE, 502, {})).error.code = "CONNECT_REMOTE_UNAVAILABLE";
};

-- test: crm_object_changes : plafond de 10 000 résultats de la recherche : passe arrêtée avant la page refusée, curseur au plus grand updatedAt vu, repris par GTE
-- en tant que: runner
{
    LET $cursor = "2026-11-30T10:15:20.123Z";
    LET $call = |$page_arg: any, $body: any| fn::connect_op_hubspot_v0_crm_object_changes_response({ response: { status: 200, headers: {}, body: $body }, input: { object_type: "deals", cursor: $cursor }, page: $page_arg, language: "fr" });
    LET $object = |$id: string, $updated: string| { id: $id, createdAt: "2026-11-01T08:00:00.000Z", updatedAt: $updated, archived: false };
    LET $found = [$object("41", "2026-12-01T07:00:00.000Z"), $object("42", "2026-12-01T07:30:00.250Z")];
    -- Dernière page permise (résultats 9 900 à 9 999) : la suivante (after 10000) serait refusée
    LET $capped = $call({ after: "9900", top: "2026-12-01T06:00:00.000Z" }, { results: $found, paging: { next: { after: "10000" } } });
    -- Avant-dernière page : la suivante (after 9900) reste permise
    LET $allowed = $call({ after: "9800", top: "2026-12-01T06:00:00.000Z" }, { results: $found, paging: { next: { after: "9900" } } });
    LET $huge = $call(NONE, { results: $found, paging: { next: { after: "123456789012" } } });
    LET $opaque = $call(NONE, { results: $found, paging: { next: { after: "Y3Vyc2V1cg" } } });
    LET $resumed = fn::connect_op_hubspot_v0_crm_object_changes_request({ input: { object_type: "deals", cursor: $capped.data.output.cursor }, config: {}, account: {}, language: "fr" });
    RETURN $capped.data.next IS NONE AND $capped.data.output.cursor = "2026-12-01T07:30:00.250Z"
        AND $capped.data.output.items.key == ["41|2026-12-01T07:00:00.000Z", "42|2026-12-01T07:30:00.250Z"]
        AND $allowed.data.next == { after: "9900", top: "2026-12-01T07:30:00.250Z" } AND $allowed.data.output.cursor IS NONE
        AND $huge.data.next IS NONE AND $huge.data.output.cursor = "2026-12-01T07:30:00.250Z"
        AND $opaque.data.next == { after: "Y3Vyc2V1cg", top: "2026-12-01T07:30:00.250Z" }
        AND $resumed.body.json.after IS NONE
        AND $resumed.body.json.filterGroups[0].filters[0] == { propertyName: "hs_lastmodifieddate", operator: "GTE", value: <string> time::millis(d"2026-12-01T07:30:00.250Z") };
};

-- test: error : débit (429 ou RATE_LIMITS), indisponibilité, jeton refusé, portée manquante, autre refus
-- en tant que: runner
{
    LET $e = |$status: int, $headers: object, $body: any| fn::connect_op_hubspot_v0_error({ response: { status: $status, headers: $headers, body: $body }, language: "fr" }).error;
    RETURN ($e(429, { "retry-after": "10" }, {})).details == { status: 429, retry_after: "10" }
        AND ($e(400, {}, { category: "RATE_LIMITS" })).code = "CONNECT_REMOTE_RATE_LIMITED"
        AND ($e(502, {}, {})).code = "CONNECT_REMOTE_UNAVAILABLE"
        AND ($e(401, {}, { category: "INVALID_AUTHENTICATION" })).code = "CONNECT_REMOTE_AUTH_FAILED"
        AND ($e(403, {}, { category: "MISSING_SCOPES" })).code = "CONNECT_SCOPE_MISSING"
        AND ($e(400, {}, { category: "VALIDATION_ERROR" })).details == { status: 400, provider_code: "VALIDATION_ERROR" }
        AND ($e(404, {}, "absent")).details == { status: 404 };
};

-- test: crm_object_changes : une date impossible (mois 13) ou entourée d'espaces est une réponse refusée, jamais une erreur de la base
-- en tant que: runner
{
    LET $read = |$date: string| fn::connect_op_hubspot_v0_crm_object_changes_response({
        response: { status: 200, headers: {}, body: { total: 3, results: [{ id: "2001", properties: { hs_lastmodifieddate: "2026-11-30T10:15:20.123Z", hs_object_id: "2001" }, createdAt: "2026-11-01T08:00:00.000Z", updatedAt: $date, archived: false }, { id: "2002", properties: { hs_lastmodifieddate: "2026-12-01T07:45:00.500Z", hs_object_id: "2002" }, createdAt: "2026-11-02T08:00:00.000Z", updatedAt: $date, archived: false }], paging: { next: { after: "2", link: "https://api.hubapi.com/crm/objects/2026-09/deals/search?after=2" } } } },
        input: { object_type: "deals", cursor: "2026-11-30T10:15:20.123Z" }, page: {}, language: "fr"
    });
    RETURN ($read("2026-11-30T10:15:20.123Z")).ok
        AND ($read("2026-13-30T10:15:20.123Z")).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($read(" 2026-11-30T10:15:20.123Z")).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($read("2026-11-30T10:15:20.123Z ")).error.code = "CONNECT_RESPONSE_INVALID";
};
