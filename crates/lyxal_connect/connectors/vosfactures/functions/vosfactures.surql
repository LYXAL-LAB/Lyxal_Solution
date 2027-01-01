-- Fonctions propres du connecteur vosfactures (CONNECTORS.md §8), deux opérations :
--
--   * department_whoami : essai et « qui suis-je ». Aucune lecture ne nomme le compte sans le code
--     réservé aux partenaires : le compte extérieur est le département vendeur principal.
--   * invoice_changes : déclencheur par interrogation des documents nouveaux ou modifiés. Les
--     alertes de VosFactures ne sont pas signées et la documentation ne dit pas comment le code de
--     l'adresse est remis : l'interrogation les remplace.
--
-- Documentation du fournisseur : https://github.com/vosfactures/api.
--
-- Fonctions pures seulement : ni écriture, ni lecture de table, ni http::*, ni secret
-- (liste blanche de ConnectorChecker, CONNECTORS.md).

-- ----------------------------------------------------------------------------
-- Aide : erreurs
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_vosfactures_v0_error($p: object) -> object {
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
} COMMENT "VosFactures : erreur d'une réponse hors 200, lue dans le statut HTTP (débit en 429 avec l'attente de Retry-After, code refusé, indisponibilité, autre refus ; le texte n'est pas lu)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- department_whoami : essai et « qui suis-je »
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_vosfactures_v0_department_whoami_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_vosfactures_v0_error($p); };
    LET $listed = IF type::is_array($p.response.body) { array::filter($p.response.body, |$d| type::is_int($d.id)) } ELSE { [] };
    IF array::is_empty($listed) { RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 }); };
    LET $who = array::find($listed, |$d| $d.main = true) ?? $listed[0];
    LET $name = fn::validation_required_string($who.name, 1, 200);
    RETURN fn::result_ok({ output: { account_id: <string> $who.id, account_label: IF $name.valid { $name.value } ELSE { <string> $who.id } } });
} COMMENT "VosFactures GET /departments.json : lit la réponse (identifiant du département principal, sinon du premier ; libellé : son nom, sinon son identifiant ; aucun département : refus)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- invoice_changes : documents nouveaux ou modifiés (déclencheur documents_polled)
-- ----------------------------------------------------------------------------
-- Aucun filtre par date de modification : les documents sont lus du plus récemment modifié au plus
-- ancien (order updated_at.desc), par pages de 100, jusqu'à dépasser le curseur. Curseur : plus
-- grand updated_at vu, à la seconde (UTC). Premier passage : une page, que le moteur note sans la
-- signaler. La clé (identifiant et date de modification) écarte ce qui a déjà été vu.
-- Résumé sans nom d'acheteur ni montant : le document se relit par invoice_get.

DEFINE FUNCTION OVERWRITE fn::connect_op_vosfactures_v0_invoice_changes_request($p: object) -> object {
    LET $query = {
        order: "updated_at.desc",
        period: "all",
        per_page: IF $p.input.cursor IS NONE { "25" } ELSE { "100" },
        page: <string> ($p.page.page ?? 1)
    };
    RETURN {
        method: "GET",
        path: ["invoices.json"],
        query: IF $p.input.income IS NONE { $query } ELSE { object::extend($query, { income: $p.input.income }) },
        auth: "default"
    };
} COMMENT "VosFactures GET /invoices.json : construit la requête ({ input : income (1 vente, 0 achat), cursor (plus grand updated_at déjà vu ; absent : premier passage) ; page : { page, top } })" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_vosfactures_v0_invoice_changes_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_vosfactures_v0_error($p); };
    LET $rows = $p.response.body;
    IF !type::is_array($rows) OR !array::all($rows, |$d| type::is_int($d.id) AND fn::validation_iso8601($d.updated_at, true).valid AND string::trim($d.updated_at) = $d.updated_at) {
        RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 });
    };
    LET $since = IF $p.input.cursor IS NONE { NONE } ELSE { <datetime> $p.input.cursor };
    LET $recent = IF $since IS NONE { $rows } ELSE { array::filter($rows, |$d| <datetime> $d.updated_at >= $since) };
    LET $items = array::map($recent, |$d| {
        key: <string> $d.id + "|" + $d.updated_at,
        at: $d.updated_at,
        type: "invoice",
        data: object::from_entries(array::filter([
            ["id", $d.id], ["updated_at", $d.updated_at],
            ["kind", IF fn::validation_required_string($d.kind, 1, 64).valid { $d.kind } ELSE { NONE }],
            ["status", IF fn::validation_required_string($d.status, 1, 64).valid { $d.status } ELSE { NONE }],
            ["number", IF fn::validation_required_string($d.number, 1, 255).valid { $d.number } ELSE { NONE }],
            ["issue_date", IF fn::validation_required_string($d.issue_date, 1, 40).valid { $d.issue_date } ELSE { NONE }]
        ], |$e| $e[1] IS NOT NONE))
    });
    LET $stamps = array::concat(
        array::map($recent, |$d| <datetime> $d.updated_at),
        array::map(array::filter([$p.page.top, $p.input.cursor], |$v| type::is_string($v)), |$v| <datetime> $v)
    );
    LET $top = time::format(IF array::is_empty($stamps) { time::now() } ELSE { array::max($stamps) }, "%Y-%m-%dT%H:%M:%SZ");
    IF $since IS NOT NONE AND array::len($rows) >= 100 AND array::len($recent) = array::len($rows) {
        RETURN fn::result_ok({ output: { items: $items }, next: { page: ($p.page.page ?? 1) + 1, top: $top } });
    };
    RETURN fn::result_ok({ output: { items: $items, cursor: $top } });
} COMMENT "VosFactures GET /invoices.json : lit la réponse (clé = identifiant et date de modification, type invoice, résumé sans acheteur ni montant ; curseur = plus grand updated_at à la seconde, sur la dernière page ; page suivante tant qu'une page pleine est entièrement plus récente que le curseur)" PERMISSIONS FULL;
