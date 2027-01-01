-- lyxal-test: assertions
-- Connecteur smartsheet (lot P5, travail d'équipe) : opérations déclarées, « qui suis-je » et
-- interrogation des lignes modifiées en fonctions propres.
-- connecteurs: smartsheet
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : régions, moyens, portées offertes, déclencheur, secrets retirés
-- en tant que: runner
{
    LET $pkg = fn::test_connector_smartsheet();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    RETURN $pkg.header.base_url = "https://{region.api}/2.0"
        AND $pkg.header.address_labels.region.hosts.eu.api = "api.smartsheet.eu"
        AND $pkg.header.auth.kind == ["bearer", "oauth2_code"] AND $pkg.header.auth[1].client_auth = "client_secret_post"
        AND $pkg.header.auth[1].token_url = "https://{region.api}/2.0/token"
        AND $pkg.header.triggers.id == ["row_changes"] AND $pkg.header.triggers[0].operation = "sheet_row_changes"
        AND array::len($pkg.operations) = 169
        AND ($op("share_create")).scopes IS NONE AND $pkg.header.auth[1].offered_scopes == ["SHARE_SIGHTS"]
        AND ($op("sheet_attachment_get")).output.redact == ["url"]
        AND ($op("webhook_create")) IS NONE;
};

-- test: sheet_list : suite tant que le total n'est pas atteint (une page de trop rendrait encore la dernière), erreur au pointeur /errorCode
-- en tant que: runner
{
    LET $op = array::find(fn::test_connector_smartsheet().operations, |$o| $o.id = "sheet_list");
    LET $read = |$page: any, $total: int| fn::connect_declared_response($op, { response: { status: 200, headers: {}, body: { pageNumber: 1, totalCount: $total, data: [{ id: 1 }, { id: 2 }] } }, input: { page_size: 2 }, page: $page, language: "fr" });
    LET $refused = fn::connect_declared_response($op, { response: { status: 404, headers: {}, body: { errorCode: 1006, message: "texte", refId: "r" } }, input: {}, language: "fr" });
    RETURN <int> ($read(NONE, 5)).data.next.page = 2 AND ($read({ page: 3 }, 6)).data.next IS NONE AND ($read(NONE, 2)).data.next IS NONE
        AND !(fn::connect_input_check({ page_size: 101 }, $op.input)).valid
        AND $refused.error.code = "CONNECT_REMOTE_REJECTED" AND $refused.error.details.provider_code = "1006";
};

-- test: workspace_list : suite par lastKey, absent sur la dernière page
-- en tant que: runner
{
    LET $op = array::find(fn::test_connector_smartsheet().operations, |$o| $o.id = "workspace_list");
    LET $read = |$body: object| fn::connect_declared_response($op, { response: { status: 200, headers: {}, body: $body }, input: {}, language: "fr" });
    RETURN ($read({ data: [{ id: 1 }], lastKey: "repere" })).data.next == { lastKey: "repere" }
        AND ($read({ data: [{ id: 1 }] })).data.next IS NONE;
};

-- test: user_whoami : identifiant, prénom et nom, jamais l'adresse électronique ; réponse sans identifiant refusée
-- en tant que: runner
{
    LET $call = |$status: int, $body: any| fn::connect_op_smartsheet_v0_user_whoami_response({ response: { status: $status, headers: {}, body: $body }, input: {}, language: "fr" });
    RETURN ($call(200, { id: 7, firstName: "Camille", lastName: "Exemple", email: "client@exemple.test" })).data.output == { account_id: "7", account_label: "Camille Exemple" }
        AND ($call(200, { id: 7, email: "client@exemple.test" })).data.output == { account_id: "7", account_label: "7" }
        AND ($call(200, {})).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(401, { errorCode: 1002 })).error.details == { status: 401, provider_code: "1002" };
};

-- test: sheet_row_changes : premier passage sans rien signaler, limite tirée du curseur même ancien, lignes plus vieilles écartées
-- en tant que: runner
{
    LET $ask = |$given: object, $page: any| fn::connect_op_smartsheet_v0_sheet_row_changes_request({ input: $given, page: $page, config: {}, account: {}, language: "fr" });
    LET $call = |$given: object, $page: any, $body: any| fn::connect_op_smartsheet_v0_sheet_row_changes_response({ response: { status: 200, headers: {}, body: $body }, input: $given, page: $page, language: "fr" });
    LET $old = { sheet_id: 45, cursor: "2024-02-29T23:59:59Z" };
    LET $row = { id: 1, rowNumber: 3, createdAt: "2024-02-01T00:00:00Z", modifiedAt: "2024-03-01T08:00:00Z", cells: [{ value: "contenu" }] };
    LET $earlier = { id: 2, rowNumber: 4, createdAt: "2024-02-01T00:00:00Z", modifiedAt: "2024-02-29T23:59:10Z", cells: [] };
    LET $read = $call($old, NONE, { rows: [$row, $earlier] });
    RETURN $ask({ sheet_id: 45 }, NONE) == { method: "GET", path: ["sheets", "45"], query: { pageSize: "1", page: "1" }, auth: "default" }
        AND ($ask($old, { page: 2 })).query == { rowsModifiedSince: "2024-02-29T23:58:59Z", pageSize: "100", page: "2" }
        AND ($call({ sheet_id: 45 }, NONE, { modifiedAt: "2026-12-01T10:00:00Z", rows: [$row] })).data == { output: { items: [], cursor: "2026-12-01T10:00:00Z" } }
        AND ($call({ sheet_id: 45 }, NONE, { rows: [] })).error.code = "CONNECT_RESPONSE_INVALID"
        AND $read.data.output.cursor = "2024-03-01T08:00:00Z" AND array::len($read.data.output.items) = 1
        AND $read.data.output.items[0].type = "row.updated" AND $read.data.output.items[0].data.cells IS NONE
        AND ($call($old, NONE, { rows: [] })).data == { output: { items: [], cursor: "2024-02-29T23:59:59Z" } }
        AND ($call($old, NONE, { rows: [{ id: 1 }] })).error.code = "CONNECT_RESPONSE_INVALID";
};

-- test: sheet_row_changes : page pleine suivie d'une autre ; dernière page rendue une seconde fois : fin sans rien répéter
-- en tant que: runner
{
    LET $given = { sheet_id: 45, cursor: "2026-12-01T00:00:00Z" };
    LET $rows = array::map(array::range(0..100), |$i| { id: 1000 + $i, rowNumber: $i + 1, createdAt: "2026-11-01T00:00:00Z", modifiedAt: "2026-12-02T00:00:00Z", cells: [] });
    LET $call = |$page: any| fn::connect_op_smartsheet_v0_sheet_row_changes_response({ response: { status: 200, headers: {}, body: { rows: $rows } }, input: $given, page: $page, language: "fr" });
    LET $full = $call(NONE);
    LET $again = $call({ page: 2, top: "2026-12-03T00:00:00Z", first: 1000 });
    RETURN array::len($full.data.output.items) = 100 AND $full.data.next == { page: 2, top: "2026-12-02T00:00:00Z", first: 1000 } AND $full.data.output.cursor IS NONE
        AND $again.data == { output: { items: [], cursor: "2026-12-03T00:00:00Z" } };
};

-- test: error : débit avec Retry-After, indisponibilité, refus sans code
-- en tant que: runner
{
    LET $of = |$status: int, $headers: object, $body: any| fn::connect_op_smartsheet_v0_error({ response: { status: $status, headers: $headers, body: $body }, language: "fr" });
    RETURN ($of(429, { "retry-after": "30" }, { errorCode: 4003 })).error.details == { status: 429, provider_code: "4003", retry_after: "30" }
        AND ($of(503, {}, NONE)).error.code = "CONNECT_REMOTE_UNAVAILABLE"
        AND ($of(403, {}, "texte")).error.code = "CONNECT_REMOTE_REJECTED";
};

-- test: sheet_row_changes : une création dite une seule fois : jamais « créé » pour une fiche déjà vue puis modifiée, « créé » pour une création modifiée entre deux passes
-- en tant que: runner
{
    LET $row = |$id: any, $made: any, $changed: any| { id: $id, rowNumber: 1, createdAt: $made, modifiedAt: $changed };
    LET $read = fn::connect_op_smartsheet_v0_sheet_row_changes_response({ response: { status: 200, headers: {}, body: { rows: [$row(1, "2026-12-01T09:00:00Z", "2026-12-01T10:05:00Z"), $row(2, "2026-12-01T10:01:00Z", "2026-12-01T10:05:00Z"), $row(3, "2026-12-01T10:00:00Z", "2026-12-01T10:05:00Z"), $row(4, "2026-12-01T10:02:00Z", "2026-12-01T10:02:00Z")] } }, input: { sheet_id: 5, cursor: "2026-12-01T10:00:00Z" }, page: NONE, language: "fr" });
    LET $types = object::from_entries(array::map($read.data.output.items, |$i| [string::split($i.key, "|")[0], array::last(string::split($i.type, "."))]));
    -- 1 et 3 : créées avant le curseur ou à sa date ; 2 : créée après, modifiée depuis ; 4 : jamais modifiée
    RETURN $types == { "1": "updated", "2": "created", "3": "updated", "4": "created" };
};

-- test: sheet_row_changes : une date impossible (mois 13) ou entourée d'espaces est une réponse refusée, jamais une erreur de la base
-- en tant que: runner
{
    LET $read = |$date: string| fn::connect_op_smartsheet_v0_sheet_row_changes_response({
        response: { status: 200, headers: {}, body: { id: 4583173393803140, name: "Chantier", totalRowCount: 2, modifiedAt: $date, columns: [], rows: [{ id: 2331373580117892, rowNumber: 1, createdAt: "2026-11-30T08:00:00Z", modifiedAt: $date, cells: [] }] } },
        input: { sheet_id: 4583173393803140 }, page: {}, language: "fr"
    });
    RETURN ($read("2026-12-01T10:15:30Z")).ok
        AND ($read("2026-13-01T10:15:30Z")).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($read(" 2026-12-01T10:15:30Z")).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($read("2026-12-01T10:15:30Z ")).error.code = "CONNECT_RESPONSE_INVALID";
};
