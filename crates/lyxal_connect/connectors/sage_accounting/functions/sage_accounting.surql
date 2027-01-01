-- Fonctions propres du connecteur sage_accounting (CONNECTORS.md §8), deux opérations :
--
--   * user_whoami : essai et « qui suis-je ». L'autorisation est donnée par une personne, qui peut
--     avoir accès à plusieurs entreprises : le compte extérieur est cette personne (GET /user) ;
--     l'entreprise de chaque appel se choisit par l'entrée x_business.
--   * document_changes : déclencheur par interrogation des documents nouveaux ou modifiés. Sage
--     Accounting n'offre pas d'alerte (webhook).
--
-- Documentation du fournisseur : https://developer.sage.com/accounting (guides « Multi Business »,
-- « Attributes », « Pagination », « Best Practices »).
--
-- Fonctions pures seulement : ni écriture, ni lecture de table, ni http::*, ni secret
-- (liste blanche de ConnectorChecker, CONNECTORS.md).

-- ----------------------------------------------------------------------------
-- Aide : erreurs
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_sage_accounting_v0_error($p: object) -> object {
    LET $language = $p.language ?? "fr";
    LET $status = $p.response.status;
    LET $listed = $p.response.body;
    LET $code = IF type::is_array($listed) AND array::len($listed) > 0 AND type::is_object($listed[0]) { $listed[0]["$dataCode"] } ELSE { NONE };
    LET $details = IF fn::validation_required_string($code, 1, 64).valid { { status: $status, provider_code: $code } } ELSE { { status: $status } };
    IF $status = 429 {
        LET $wait = $p.response.headers["retry-after"];
        RETURN fn::error_result("CONNECT_REMOTE_RATE_LIMITED", $language, IF fn::validation_required_string($wait, 1, 12).valid { object::extend($details, { retry_after: $wait }) } ELSE { $details });
    };
    IF $status = 401 { RETURN fn::error_result("CONNECT_REMOTE_AUTH_FAILED", $language, $details); };
    IF $status >= 500 { RETURN fn::error_result("CONNECT_REMOTE_UNAVAILABLE", $language, $details); };
    RETURN fn::error_result("CONNECT_REMOTE_REJECTED", $language, $details);
} COMMENT "Sage Accounting : erreur d'une réponse hors 200 (débit en 429 avec l'attente de Retry-After, jeton refusé, indisponibilité, autre refus ; code du fournisseur au pointeur /0/$dataCode, jamais son texte)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- user_whoami : essai et « qui suis-je »
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_sage_accounting_v0_user_whoami_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_sage_accounting_v0_error($p); };
    LET $who = $p.response.body;
    LET $id = fn::validation_required_string($who.id, 1, 128);
    IF !$id.valid { RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 }); };
    LET $name = fn::validation_required_string($who.displayed_as, 1, 200);
    RETURN fn::result_ok({ output: { account_id: $id.value, account_label: IF $name.valid { $name.value } ELSE { $id.value } } });
} COMMENT "Sage Accounting GET /user : lit la réponse (identifiant de l'utilisateur, texte de 1 à 128 caractères ; libellé : son nom affiché, sinon son identifiant ; jamais son adresse électronique)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- document_changes : documents nouveaux ou modifiés (déclencheur documents_polled)
-- ----------------------------------------------------------------------------
-- Sage filtre chaque sorte de document par updated_or_created_since (borne comprise) et la trie
-- par updated_at. Curseur : plus grand updated_at vu, à la seconde (UTC). Premier passage : le
-- document modifié le plus récemment, que le moteur note sans le signaler ; curseur = sa date,
-- sinon l'heure de la passe. Passes suivantes : pages de 100 depuis le curseur, jusqu'au nombre
-- total ; la clé (identifiant et date de modification) écarte ce qui a déjà été vu. Un document
-- modifié pendant la lecture passe en fin de liste et décale les numéros de page : la page suivante
-- est donc relue depuis la dernière date rendue, et le numéro de page n'avance que si la page entière
-- porte cette même date. Dès qu'une page n'est pas dans l'ordre demandé, la passe finit par numéro de page.
-- Résumé sans libellé, contact ni montant : le document se relit par son opération _get.

DEFINE FUNCTION OVERWRITE fn::connect_op_sage_accounting_v0_document_changes_request($p: object) -> object {
    LET $first = $p.input.cursor IS NONE;
    LET $paging = IF $first { { sort: "updated_at:desc", items_per_page: "1" } } ELSE {
        { updated_or_created_since: $p.page.since ?? $p.input.cursor, sort: "updated_at:asc", items_per_page: "100", page: <string> ($p.page.page ?? 1) }
    };
    RETURN {
        method: "GET",
        path: [$p.input.resource],
        query: object::extend({ attributes: "updated_at,date" }, $paging),
        headers: IF $p.input.x_business IS NONE { {} } ELSE { { "x-business": $p.input.x_business } },
        auth: "default"
    };
} COMMENT "Sage Accounting GET /{ressource} : construit la requête ({ input : resource, x_business, cursor (plus grand updated_at déjà vu ; absent : premier passage) ; page : { top, since, page, unordered (ordre demandé ignoré par le service) } })" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_sage_accounting_v0_document_changes_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_sage_accounting_v0_error($p); };
    LET $rows = $p.response.body["$items"];
    LET $total = $p.response.body["$total"];
    IF !type::is_array($rows) OR !type::is_int($total) OR !array::all($rows, |$d| fn::validation_required_string($d.id, 1, 128).valid AND fn::validation_iso8601($d.updated_at, true).valid AND string::trim($d.updated_at) = $d.updated_at) {
        RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 });
    };
    LET $resource = $p.input.resource;
    LET $items = array::map($rows, |$d| {
        key: $d.id + "|" + $d.updated_at,
        at: $d.updated_at,
        type: $resource,
        data: IF fn::validation_required_string($d.date, 1, 40).valid {
            { id: $d.id, resource: $resource, updated_at: $d.updated_at, date: $d.date }
        } ELSE {
            { id: $d.id, resource: $resource, updated_at: $d.updated_at }
        }
    });
    LET $stamps = array::concat(
        array::map($rows, |$d| <datetime> $d.updated_at),
        array::map(array::filter([$p.page.top, $p.input.cursor], |$v| type::is_string($v)), |$v| <datetime> $v)
    );
    LET $top = time::format(IF array::is_empty($stamps) { time::now() } ELSE { array::max($stamps) }, "%Y-%m-%dT%H:%M:%SZ");
    LET $page_number = $p.page.page ?? 1;
    IF $p.input.cursor IS NOT NONE AND !array::is_empty($rows) AND $page_number * 100 < $total {
        LET $from = $p.page.since ?? $p.input.cursor;
        LET $dates = array::map($rows, |$d| <datetime> $d.updated_at);
        -- Ordre ignoré une fois : par numéro de page jusqu'à la fin de la passe, même si une page suivante est rangée
        IF $p.page.unordered = true OR $dates != array::sort($dates) {
            RETURN fn::result_ok({ output: { items: $items }, next: { top: $top, since: $from, page: $page_number + 1, unordered: true } });
        };
        RETURN fn::result_ok({ output: { items: $items }, next: IF <datetime> $top > <datetime> $from { { top: $top, since: $top, page: 1 } } ELSE { { top: $top, since: $from, page: $page_number + 1 } } });
    };
    RETURN fn::result_ok({ output: { items: $items, cursor: $top } });
} COMMENT "Sage Accounting GET /{ressource} : lit la réponse ($items : clé = identifiant et date de modification, type = ressource, résumé sans contact ni montant ; curseur = plus grand updated_at à la seconde, sur la dernière page ; page suivante tant que $total n'est pas atteint, relue depuis la dernière date rendue)" PERMISSIONS FULL;
