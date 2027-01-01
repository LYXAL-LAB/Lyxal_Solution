-- Fonctions propres du connecteur miro (CONNECTORS.md §8), deux opérations :
--
--   * token_whoami : essai et « qui suis-je » (GET /v1/oauth-token : contexte du jeton).
--   * board_changes : déclencheur par interrogation des tableaux créés ou modifiés d'une équipe.
--     Miro a retiré ses webhooks le 5 décembre 2025.
--
-- Documentation du fournisseur : https://developers.miro.com/reference/overview
-- (« Get access token information », « Get boards »).
--
-- Fonctions pures seulement : ni écriture, ni lecture de table, ni http::*, ni secret
-- (liste blanche de ConnectorChecker, CONNECTORS.md).

-- ----------------------------------------------------------------------------
-- Aide : erreurs
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_miro_v0_error($p: object) -> object {
    LET $language = $p.language ?? "fr";
    LET $status = $p.response.status;
    LET $code = $p.response.body.code;
    LET $details = IF fn::validation_required_string($code, 1, 128).valid { { status: $status, provider_code: $code } } ELSE { { status: $status } };
    IF $status = 429 {
        LET $wait = $p.response.headers["retry-after"];
        RETURN fn::error_result("CONNECT_REMOTE_RATE_LIMITED", $language, IF fn::validation_required_string($wait, 1, 12).valid { object::extend($details, { retry_after: $wait }) } ELSE { $details });
    };
    IF $status = 401 { RETURN fn::error_result("CONNECT_REMOTE_AUTH_FAILED", $language, $details); };
    IF $status >= 500 { RETURN fn::error_result("CONNECT_REMOTE_UNAVAILABLE", $language, $details); };
    RETURN fn::error_result("CONNECT_REMOTE_REJECTED", $language, $details);
} COMMENT "Miro : erreur d'une réponse hors 200 (débit en 429, jeton refusé, indisponibilité, autre refus ; code du fournisseur au pointeur /code, jamais son texte)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- token_whoami : essai et « qui suis-je »
-- ----------------------------------------------------------------------------
-- Un jeton vaut pour une personne et une équipe : les deux font le compte extérieur.

DEFINE FUNCTION OVERWRITE fn::connect_op_miro_v0_token_whoami_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_miro_v0_error($p); };
    LET $body = $p.response.body;
    IF !fn::validation_required_string($body.user.id, 1, 64).valid OR !fn::validation_required_string($body.team.id, 1, 64).valid {
        RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 });
    };
    LET $id = $body.team.id + ":" + $body.user.id;
    LET $names = array::filter([$body.team.name, $body.user.name], |$n| fn::validation_required_string($n, 1, 100).valid);
    RETURN fn::result_ok({ output: { account_id: $id, account_label: IF array::is_empty($names) { $id } ELSE { array::join($names, " – ") }, team_id: $body.team.id } });
} COMMENT "Miro GET /v1/oauth-token : lit la réponse (compte = équipe et personne du jeton ; libellé : leurs noms, sinon leurs identifiants ; team_id : équipe à donner au déclencheur)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- board_changes : tableaux créés ou modifiés (déclencheur boards_polled)
-- ----------------------------------------------------------------------------
-- Curseur : date de modification la plus récente déjà vue (UTC, à la seconde). L'API n'a pas de
-- filtre de date et ne dit pas dans quel sens sort=last_modified range : chaque passe lit donc tous
-- les tableaux de l'équipe (50 par page, 500 au plus, 50 crédits par page sur 100 000 par minute)
-- et garde ceux dont la date atteint le curseur, jamais comparée à l'heure de la passe ; la clé
-- (tableau et date) écarte ce qui a déjà été vu. Premier passage : même lecture, rien signalé,
-- curseur = date la plus récente (l'an 2000 pour une équipe sans tableau).

DEFINE FUNCTION OVERWRITE fn::connect_op_miro_v0_board_changes_request($p: object) -> object {
    RETURN {
        method: "GET",
        path: ["v2", "boards"],
        query: { team_id: $p.input.team_id, sort: "last_modified", limit: "50", offset: <string> ($p.page.offset ?? 0) },
        auth: "default"
    };
} COMMENT "Miro GET /v2/boards : construit la requête ({ input : team_id, cursor (date de modification la plus récente vue ; absent : premier passage) ; page : { offset, top } })" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_miro_v0_board_changes_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_miro_v0_error($p); };
    LET $boards = $p.response.body.data;
    IF !type::is_array($boards) OR !array::all($boards, |$b| fn::validation_required_string($b.id, 1, 128).valid AND fn::validation_iso8601($b.modifiedAt, true).valid AND string::trim($b.modifiedAt) = $b.modifiedAt) {
        RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 });
    };
    LET $first = $p.input.cursor IS NONE;
    LET $since = <datetime> ($p.input.cursor ?? "2000-01-01T00:00:00Z");
    LET $fresh = IF $first { [] } ELSE { array::filter($boards, |$b| <datetime> $b.modifiedAt >= $since) };
    LET $items = array::map($fresh, |$b| {
        key: $b.id + "|" + $b.modifiedAt,
        at: $b.modifiedAt,
        type: IF fn::validation_iso8601($b.createdAt, true).valid AND string::trim($b.createdAt) = $b.createdAt AND (time::floor(<datetime> $b.createdAt, 1s) > $since OR $b.createdAt = $b.modifiedAt) { "board.created" } ELSE { "board.updated" },
        data: { id: $b.id, name: $b.name, created_at: $b.createdAt, modified_at: $b.modifiedAt }
    });
    LET $top = time::format(array::max(array::concat([<datetime> ($p.page.top ?? $since)], array::map($boards, |$b| <datetime> $b.modifiedAt))), "%Y-%m-%dT%H:%M:%SZ");
    -- Rang demandé, jamais le nombre reçu : le total du service finit la liste, une page peut être courte
    LET $seen = ($p.page.offset ?? 0) + 50;
    LET $total = $p.response.body.total;
    LET $more = IF type::is_int($total) { $seen < $total } ELSE { array::len($boards) = 50 };
    IF !$first AND $more AND $seen < 500 {
        RETURN fn::result_ok({ output: { items: $items }, next: { offset: $seen, top: $top } });
    };
    RETURN fn::result_ok({ output: { items: $items, cursor: $top } });
} COMMENT "Miro GET /v2/boards : lit la réponse (tableaux modifiés depuis le curseur : clé = tableau et date de modification, type board.created ou board.updated ; curseur = date la plus récente, sur la dernière page ; page suivante = { offset, top } tant que total n'est pas atteint, 500 tableaux au plus ; premier passage : curseur seul)" PERMISSIONS FULL;
