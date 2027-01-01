-- Fonctions propres du connecteur mention (CONNECTORS.md §8) :
--
--   * account_whoami  : essai et « qui suis-je » ; la réponse du point de jeton ne porte aucun identifiant ;
--   * mention_changes : mentions nouvellement trouvées d'une alerte (déclencheur par interrogation).
--
-- Documentation du fournisseur : https://dev.mention.com/current/.
--
-- Fonctions pures seulement : ni écriture, ni lecture de table, ni http::*, ni secret
-- (liste blanche de ConnectorChecker, CONNECTORS.md).

-- ----------------------------------------------------------------------------
-- Aides : erreurs, dates
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_mention_v0_error($p: object) -> object {
    LET $language = $p.language ?? "fr";
    LET $status = $p.response.status;
    IF $status = 429 { RETURN fn::error_result("CONNECT_REMOTE_RATE_LIMITED", $language, { status: $status }); };
    IF $status = 401 { RETURN fn::error_result("CONNECT_REMOTE_AUTH_FAILED", $language, { status: $status }); };
    IF $status >= 500 { RETURN fn::error_result("CONNECT_REMOTE_UNAVAILABLE", $language, { status: $status }); };
    RETURN fn::error_result("CONNECT_REMOTE_REJECTED", $language, { status: $status });
} COMMENT "Mention : erreur d'une réponse hors 200 (débit en 429, clé refusée, indisponibilité, autre refus ; jamais son texte)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_mention_v0_date($date: any) -> option<string> {
    RETURN IF fn::validation_iso8601($date, true).valid AND string::trim($date) = $date { time::format(<datetime> $date, "%Y-%m-%dT%H:%M:%SZ") } ELSE { NONE };
} COMMENT "Mention : date reçue, en UTC à la seconde ; NONE si ce n'est pas une date" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_mention_v0_number($id: any) -> option<int> {
    LET $text = IF type::is_int($id) { <string> $id } ELSE { $id };
    RETURN IF fn::validation_required_string($text, 1, 18).valid AND string::matches($text, "^[0-9]+$") { <int> $text } ELSE { NONE };
} COMMENT "Mention : identifiant reçu d'une mention, nombre écrit en texte ou en entier ; NONE sinon" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- account_whoami : essai et « qui suis-je »
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_mention_v0_account_whoami_request($p: object) -> object {
    RETURN { method: "GET", path: ["api", "accounts", "me"], headers: { "accept-version": "1.21" }, auth: "default" };
} COMMENT "Mention GET /api/accounts/me : construit la requête (aucune entrée)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_mention_v0_account_whoami_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_mention_v0_error($p); };
    LET $account = $p.response.body.account;
    IF !fn::validation_required_string($account.id, 1, 128).valid {
        RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 });
    };
    LET $name = fn::validation_required_string($account.name, 1, 200);
    RETURN fn::result_ok({ output: { account_id: $account.id, account_label: IF $name.valid { $name.value } ELSE { $account.id } } });
} COMMENT "Mention GET /api/accounts/me : lit la réponse (identifiant du compte ; libellé : son nom, sinon l'identifiant ; jamais l'adresse électronique)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- Mentions trouvées (déclencheur mentions_polled)
-- ----------------------------------------------------------------------------
-- Curseur : plus grand identifiant vu. Mention numérote ses mentions dans l'ordre où elle les trouve, et since_id
-- rend celles trouvées après (documenté) : aucune heure n'entre en jeu. Le sens de la liste n'est pas dit : une page
-- pleine qui ne monte pas est refusée, car des mentions plus anciennes manqueraient. Premier passage : les 1000
-- dernières mentions publiées donnent le départ, rien signalé.

DEFINE FUNCTION OVERWRITE fn::connect_op_mention_v0_mention_changes_request($p: object) -> object {
    LET $since = $p.page.since ?? $p.input.cursor;
    RETURN {
        method: "GET",
        path: ["api", "accounts", $p.input.account_id, "alerts", $p.input.alert_id, "mentions"],
        query: IF $since IS NONE { { limit: "1000" } } ELSE { { since_id: $since, limit: "100" } },
        headers: { "accept-version": "1.21" },
        auth: "default"
    };
} COMMENT "Mention GET /api/accounts/<compte>/alerts/<alerte>/mentions : construit la requête ({ input : account_id, alert_id, cursor (plus grand identifiant vu ; absent : premier passage) ; page : { since } })" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_mention_v0_mention_changes_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_mention_v0_error($p); };
    LET $language = $p.language ?? "fr";
    LET $list = $p.response.body.mentions;
    IF !type::is_array($list) { RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $language, { status: 200 }); };
    LET $rows = array::map($list, |$m| { mention: $m, number: fn::connect_op_mention_v0_number($m.id), found: fn::connect_op_mention_v0_date($m.created_at) });
    IF !array::all($rows, |$r| $r.number IS NOT NONE AND $r.found IS NOT NONE) { RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $language, { status: 200 }); };
    LET $numbers = $rows.number;
    LET $since = $p.page.since ?? $p.input.cursor;
    LET $top = array::max(array::concat([<int> ($since ?? "0")], $numbers));
    IF $p.input.cursor IS NONE { RETURN fn::result_ok({ output: { items: [], cursor: <string> $top } }); };
    LET $full = array::len($rows) >= 100;
    IF $full AND ($numbers != array::sort($numbers) OR $numbers[0] <= <int> $since) { RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $language, { status: 200 }); };
    LET $items = array::map($rows, |$r| {
        key: <string> $r.number,
        at: $r.found,
        type: "mention.found",
        data: {
            mention_id: <string> $r.number, alert_id: $p.input.alert_id, title: $r.mention.title ?? NULL, description: $r.mention.description ?? NULL,
            url: $r.mention.original_url ?? NULL, source_type: $r.mention.source_type ?? NULL, source_name: $r.mention.source_name ?? NULL,
            language: $r.mention.language_code ?? NULL, country: $r.mention.country ?? NULL, tone: $r.mention.tone ?? NULL,
            published_at: fn::connect_op_mention_v0_date($r.mention.published_at) ?? NULL, found_at: $r.found
        }
    });
    IF !$full { RETURN fn::result_ok({ output: { items: $items, cursor: <string> $top } }); };
    RETURN fn::result_ok({ output: { items: $items }, next: { since: <string> $top } });
} COMMENT "Mention GET /api/accounts/<compte>/alerts/<alerte>/mentions : lit la réponse (mentions : clé = identifiant ; curseur = plus grand identifiant, sur la dernière page ; page suivante = { since } quand la page est pleine ; premier passage : curseur seul ; jamais l'adresse à jeton clickable_url)" PERMISSIONS FULL;
