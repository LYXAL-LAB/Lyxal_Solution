-- ============================================================================
-- CONNECTEUR : pennylane, fonctions propres (cas particuliers et aides)
-- MODULE     : lyxal_connect
-- ============================================================================
-- Pennylane (app.pennylane.com/api/external/v2) : le service est déclaré (services/*.json,
-- généré depuis la description OpenAPI de Pennylane, erreurs au pointeur /code). Ici, les seules
-- opérations dont la réponse ne se déclare pas :
--   * me_whoami : essai et « qui suis-je » (compte extérieur = entreprise Pennylane) ;
--   * changelog_changes : déclencheur par interrogation des journaux de changements
--     (changelogs) d'une ressource.
--
-- Documentation du fournisseur : https://pennylane.readme.io/reference (Users, Changelogs),
-- https://pennylane.readme.io/docs/rate-limiting.
--
-- Fonctions pures seulement : ni écriture, ni lecture de table, ni http::*, ni secret
-- (liste blanche de ConnectorChecker, CONNECTORS.md).

-- ----------------------------------------------------------------------------
-- Aides : erreurs, objet compact
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_pennylane_v0_compact($value: object) -> object {
    RETURN object::from_entries(array::filter(object::entries($value), |$e| $e[1] IS NOT NONE AND $e[1] IS NOT NULL));
} COMMENT "Pennylane : objet sans ses membres absents ou nuls (sorties sans valeur nulle)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_pennylane_v0_error($p: object) -> object {
    LET $language = $p.language ?? "fr";
    LET $status = $p.response.status;
    LET $code = $p.response.body.code;
    LET $details = IF type::is_string($code) AND string::len($code) <= 64 { { status: $status, provider_code: $code } } ELSE { { status: $status } };
    IF $status = 429 {
        LET $wait = $p.response.headers["retry-after"];
        RETURN fn::error_result("CONNECT_REMOTE_RATE_LIMITED", $language, IF type::is_string($wait) AND string::len($wait) <= 12 { object::extend($details, { retry_after: $wait }) } ELSE { $details });
    };
    IF $status = 401 { RETURN fn::error_result("CONNECT_REMOTE_AUTH_FAILED", $language, $details); };
    IF $status >= 500 { RETURN fn::error_result("CONNECT_REMOTE_UNAVAILABLE", $language, $details); };
    RETURN fn::error_result("CONNECT_REMOTE_REJECTED", $language, $details);
} COMMENT "Pennylane : erreur d'une réponse hors 2xx (débit en 429 avec l'attente de Retry-After, jeton refusé, indisponibilité, autre refus ; code du fournisseur au pointeur /code quand il est rendu)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- me_whoami : essai et « qui suis-je »
-- ----------------------------------------------------------------------------
-- Compte extérieur : identifiant numérique de l'entreprise (company.id, en texte), libellé : nom
-- commercial (trade_name), sinon raison sociale (name) ; jamais l'utilisateur (nom, adresse).

DEFINE FUNCTION OVERWRITE fn::connect_op_pennylane_v0_me_whoami_request($p: object) -> object {
    RETURN { method: "GET", path: ["me"], auth: "default" };
} COMMENT "Pennylane GET /me : construit la requête (aucune entrée)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_pennylane_v0_me_whoami_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_pennylane_v0_error($p); };
    LET $company = $p.response.body.company;
    IF !type::is_object($company) OR !type::is_int($company.id) OR $company.id <= 0 {
        RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 });
    };
    LET $label = IF type::is_string($company.trade_name) AND string::len($company.trade_name) > 0 { string::slice($company.trade_name, 0, 200) }
        ELSE IF type::is_string($company.name) AND string::len($company.name) > 0 { string::slice($company.name, 0, 200) }
        ELSE { <string> $company.id };
    RETURN fn::result_ok({ output: { account_id: <string> $company.id, account_label: $label } });
} COMMENT "Pennylane GET /me : lit la réponse (identifiant de l'entreprise en texte, nom commercial sinon raison sociale ; aucun renseignement sur l'utilisateur)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- changelog_changes : changements d'une ressource (déclencheur changes)
-- ----------------------------------------------------------------------------
-- Pennylane rend les changements d'une ressource (insert, update, delete) traités depuis une date
-- (start_date, borne comprise, 4 semaines d'historique au plus), du plus ancien au plus récent,
-- par pages (cursor, has_more, next_cursor ; start_date et cursor jamais ensemble). Curseur : plus
-- grand processed_at vu, ramené à la seconde (UTC). Premier passage : changements de la dernière
-- minute, rien de signalé ; curseur = leur plus grand processed_at, sinon l'heure de la passe.
-- Passe suivante : pages de 1 000 depuis le curseur ; le repère du moteur (dédoublonnage
-- timestamp) écarte les changements plus anciens que le curseur, la clé (identifiant, opération
-- et processed_at) ceux déjà vus. Curseur plus ancien que la rétention (422) :
-- CONNECT_POLL_CURSOR_INVALID (repris neuf). Résumé : ressource, identifiant, opération et dates ;
-- l'enregistrement se relit par l'API.

DEFINE FUNCTION OVERWRITE fn::connect_op_pennylane_v0_changelog_changes_request($p: object) -> object {
    LET $headers = IF $p.input.company_id IS NONE { {} } ELSE { { "x-company-id": $p.input.company_id } };
    LET $path = ["changelogs", $p.input.resource];
    IF $p.page.cursor IS NOT NONE {
        RETURN { method: "GET", path: $path, query: { cursor: $p.page.cursor, limit: "1000" }, headers: $headers, auth: "default" };
    };
    LET $since = IF $p.input.cursor IS NONE { time::format(time::now() - 1m, "%Y-%m-%dT%H:%M:%SZ") } ELSE { $p.input.cursor };
    RETURN { method: "GET", path: $path, query: { start_date: $since, limit: "1000" }, headers: $headers, auth: "default" };
} COMMENT "Pennylane GET /changelogs/<ressource> : construit la requête ({ input : resource, company_id (en-tête X-Company-Id d'un jeton de cabinet), cursor (plus grand processed_at déjà vu, à la seconde ; absent : premier passage, dernière minute) ; page : { cursor, top } })" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_pennylane_v0_changelog_changes_response($p: object) -> object {
    LET $language = $p.language ?? "fr";
    -- Date de départ hors de la rétention (4 semaines) : curseur à reprendre neuf
    IF $p.response.status = 422 AND $p.input.cursor IS NOT NONE AND <datetime> $p.input.cursor < time::now() - 4w {
        RETURN fn::error_result("CONNECT_POLL_CURSOR_INVALID", $language, { status: 422 });
    };
    IF $p.response.status != 200 { RETURN fn::connect_op_pennylane_v0_error($p); };
    LET $body = $p.response.body;
    LET $rows = $body.items;
    IF !type::is_array($rows) OR !array::all($rows, |$c| type::is_int($c.id) AND type::is_string($c.operation) AND string::len($c.operation) <= 16 AND type::is_string($c.processed_at) AND fn::validation_iso8601($c.processed_at, true).valid) {
        RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $language, { status: 200 });
    };
    LET $resource = $p.input.resource;
    LET $items = array::map($rows, |$c| {
        key: <string> $c.id + "|" + $c.operation + "|" + string::slice($c.processed_at, 0, 40),
        at: $c.processed_at,
        type: $resource + "." + $c.operation,
        data: fn::connect_op_pennylane_v0_compact({
            resource: $resource,
            id: $c.id,
            operation: $c.operation,
            processed_at: $c.processed_at,
            updated_at: IF type::is_string($c.updated_at) { string::slice($c.updated_at, 0, 40) } ELSE { NONE },
            created_at: IF type::is_string($c.created_at) { string::slice($c.created_at, 0, 40) } ELSE { NONE }
        })
    });
    LET $stamps = array::concat(
        array::map($rows, |$c| <datetime> $c.processed_at),
        array::map(array::filter([$p.page.top, $p.input.cursor], |$v| type::is_string($v)), |$v| <datetime> $v)
    );
    LET $top = time::format(IF array::len($stamps) = 0 { time::now() } ELSE { array::max($stamps) }, "%Y-%m-%dT%H:%M:%SZ");
    LET $following = $body.next_cursor;
    LET $more = $body.has_more = true AND type::is_string($following) AND string::len($following) > 0 AND string::len($following) <= 512;
    IF $p.input.cursor IS NONE {
        IF $more { RETURN fn::result_ok({ output: { items: [] }, next: { cursor: $following, top: $top } }); };
        RETURN fn::result_ok({ output: { items: [], cursor: $top } });
    };
    IF $more { RETURN fn::result_ok({ output: { items: $items }, next: { cursor: $following, top: $top } }); };
    RETURN fn::result_ok({ output: { items: $items, cursor: $top } });
} COMMENT "Pennylane GET /changelogs/<ressource> : lit la réponse (changements : clé = identifiant, opération et processed_at, type = <ressource>.<opération>, résumé sans donnée de l'enregistrement ; curseur = plus grand processed_at à la seconde, sur la dernière page ; page suivante = { cursor, top } tant que has_more ; premier passage : aucun élément ; date de départ hors rétention : CONNECT_POLL_CURSOR_INVALID)" PERMISSIONS FULL;
