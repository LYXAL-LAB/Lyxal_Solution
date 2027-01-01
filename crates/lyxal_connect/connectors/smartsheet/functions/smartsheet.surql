-- Fonctions propres du connecteur smartsheet (CONNECTORS.md §8), deux opérations :
--
--   * user_whoami : essai et « qui suis-je » (GET /users/me, permis à tout jeton, quelles que soient
--     ses portées).
--   * sheet_row_changes : déclencheur par interrogation des lignes ajoutées ou modifiées d'une
--     feuille. Smartsheet a des alertes (webhooks), mais contrôle leur adresse par un défi à rendre
--     dans la réponse, à l'activation puis tous les cent envois : la réception ne l'offre pas.
--
-- Documentation du fournisseur : https://developers.smartsheet.com/api/smartsheet/openapi
-- (« Get current user », « Get sheet », « Pagination », « Webhook verification »).
--
-- Fonctions pures seulement : ni écriture, ni lecture de table, ni http::*, ni secret
-- (liste blanche de ConnectorChecker, CONNECTORS.md).

-- ----------------------------------------------------------------------------
-- Aide : erreurs
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_smartsheet_v0_error($p: object) -> object {
    LET $language = $p.language ?? "fr";
    LET $status = $p.response.status;
    LET $code = $p.response.body.errorCode;
    LET $details = IF fn::validation_integer($code).valid { { status: $status, provider_code: <string> $code } } ELSE { { status: $status } };
    IF $status = 429 {
        LET $wait = $p.response.headers["retry-after"];
        RETURN fn::error_result("CONNECT_REMOTE_RATE_LIMITED", $language, IF fn::validation_required_string($wait, 1, 12).valid { object::extend($details, { retry_after: $wait }) } ELSE { $details });
    };
    IF $status = 401 { RETURN fn::error_result("CONNECT_REMOTE_AUTH_FAILED", $language, $details); };
    IF $status >= 500 { RETURN fn::error_result("CONNECT_REMOTE_UNAVAILABLE", $language, $details); };
    RETURN fn::error_result("CONNECT_REMOTE_REJECTED", $language, $details);
} COMMENT "Smartsheet : erreur d'une réponse hors 200 (débit en 429 avec l'attente de Retry-After, jeton refusé, indisponibilité, autre refus ; code du fournisseur au pointeur /errorCode, jamais son texte)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- user_whoami : essai et « qui suis-je »
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_smartsheet_v0_user_whoami_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_smartsheet_v0_error($p); };
    LET $who = $p.response.body;
    IF !fn::validation_integer($who.id).valid { RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 }); };
    LET $id = <string> $who.id;
    LET $names = array::filter([$who.firstName, $who.lastName], |$n| fn::validation_required_string($n, 1, 100).valid);
    RETURN fn::result_ok({ output: { account_id: $id, account_label: IF array::is_empty($names) { $id } ELSE { array::join($names, " ") } } });
} COMMENT "Smartsheet GET /users/me : lit la réponse (identifiant de la personne du jeton ; libellé : son prénom et son nom, sinon son identifiant ; jamais son adresse électronique)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- sheet_row_changes : lignes ajoutées ou modifiées (déclencheur row_changes)
-- ----------------------------------------------------------------------------
-- Curseur : date de modification la plus récente déjà vue (UTC, à la seconde). Premier passage : la
-- feuille avec une seule ligne ; curseur = date de modification de la feuille, donnée par Smartsheet.
-- Passes suivantes : lignes modifiées depuis le curseur, moins une minute de marge (borne comprise ou
-- non : non documenté), gardées à partir du curseur ; la clé (ligne et date) écarte ce qui a déjà été
-- vu. La limite part du curseur, jamais de l'heure de la passe.
-- Pages de 100 lignes : une page au-delà de la dernière rend encore la dernière, et le total compte
-- aussi les lignes écartées par le filtre. La lecture finit donc sur une page non pleine, ou sur une
-- page qui commence par la même ligne que la précédente (first).
-- Résumé sans contenu des cellules : la ligne se relit par sheet_row_get.

DEFINE FUNCTION OVERWRITE fn::connect_op_smartsheet_v0_sheet_row_changes_request($p: object) -> object {
    LET $query = IF $p.input.cursor IS NONE { { pageSize: "1", page: "1" } } ELSE {
        { rowsModifiedSince: time::format(<datetime> $p.input.cursor - 1m, "%Y-%m-%dT%H:%M:%SZ"), pageSize: "100", page: <string> ($p.page.page ?? 1) }
    };
    RETURN { method: "GET", path: ["sheets", <string> $p.input.sheet_id], query: $query, auth: "default" };
} COMMENT "Smartsheet GET /sheets/{sheetId} : construit la requête ({ input : sheet_id, cursor (date de modification la plus récente vue ; absent : premier passage) ; page : { page, top, first } })" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_smartsheet_v0_sheet_row_changes_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_smartsheet_v0_error($p); };
    LET $sheet = $p.response.body;
    LET $rows = $sheet.rows ?? [];
    LET $invalid = fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 });
    IF $p.input.cursor IS NONE {
        IF !fn::validation_iso8601($sheet.modifiedAt, true).valid OR string::trim($sheet.modifiedAt) != $sheet.modifiedAt { RETURN $invalid; };
        RETURN fn::result_ok({ output: { items: [], cursor: time::format(<datetime> $sheet.modifiedAt, "%Y-%m-%dT%H:%M:%SZ") } });
    };
    IF !type::is_array($rows) OR !array::all($rows, |$r| fn::validation_integer($r.id).valid AND fn::validation_iso8601($r.modifiedAt, true).valid AND string::trim($r.modifiedAt) = $r.modifiedAt) { RETURN $invalid; };
    LET $since = <datetime> $p.input.cursor;
    LET $sheet_id = $p.input.sheet_id;
    LET $repeated = !array::is_empty($rows) AND $p.page.first IS NOT NONE AND $rows[0].id = $p.page.first;
    LET $fresh = IF $repeated { [] } ELSE { array::filter($rows, |$r| <datetime> $r.modifiedAt >= $since) };
    LET $items = array::map($fresh, |$r| {
        key: <string> $r.id + "|" + $r.modifiedAt,
        at: $r.modifiedAt,
        type: IF fn::validation_iso8601($r.createdAt, true).valid AND string::trim($r.createdAt) = $r.createdAt AND (time::floor(<datetime> $r.createdAt, 1s) > $since OR $r.createdAt = $r.modifiedAt) { "row.created" } ELSE { "row.updated" },
        data: { id: $r.id, sheet_id: $sheet_id, row_number: $r.rowNumber, created_at: $r.createdAt, modified_at: $r.modifiedAt }
    });
    LET $top = time::format(array::max(array::concat([<datetime> ($p.page.top ?? $p.input.cursor)], array::map($fresh, |$r| <datetime> $r.modifiedAt))), "%Y-%m-%dT%H:%M:%SZ");
    IF array::len($rows) = 100 AND !$repeated {
        RETURN fn::result_ok({ output: { items: $items }, next: { page: ($p.page.page ?? 1) + 1, top: $top, first: $rows[0].id } });
    };
    RETURN fn::result_ok({ output: { items: $items, cursor: $top } });
} COMMENT "Smartsheet GET /sheets/{sheetId} : lit la réponse (lignes modifiées depuis le curseur : clé = ligne et date de modification, type row.created ou row.updated, résumé sans contenu des cellules ; curseur = date la plus récente, sur la dernière page ; page suivante = { page, top, first } tant qu'une page est pleine et nouvelle ; premier passage : curseur seul)" PERMISSIONS FULL;
