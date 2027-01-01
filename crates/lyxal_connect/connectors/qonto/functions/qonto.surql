-- ============================================================================
-- CONNECTEUR : qonto, fonctions propres (cas particuliers et aides)
-- MODULE     : lyxal_connect
-- ============================================================================
-- Qonto (thirdparty.qonto.com) : le service est déclaré (services/*.json, généré depuis les
-- descriptions OpenAPI de la référence de Qonto, erreurs au pointeur /errors/0/code). Ici, les
-- seules opérations dont la réponse ne se déclare pas :
--   * organization_whoami : essai et « qui suis-je » (compte extérieur = organisation Qonto) ;
--   * transaction_changes : déclencheur par interrogation des transactions nouvelles ou mises
--     à jour d'un compte bancaire.
--
-- Documentation du fournisseur : https://docs.qonto.com/api-reference/business-api
-- (organizations, transactions), https://docs.qonto.com/get-started/business-api/rate-limits.
--
-- Fonctions pures seulement : ni écriture, ni lecture de table, ni http::*, ni secret
-- (liste blanche de ConnectorChecker, CONNECTORS.md).

-- ----------------------------------------------------------------------------
-- Aides : erreurs, objet compact
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_qonto_v0_compact($value: object) -> object {
    RETURN object::from_entries(array::filter(object::entries($value), |$e| $e[1] IS NOT NONE AND $e[1] IS NOT NULL));
} COMMENT "Qonto : objet sans ses membres absents ou nuls (sorties sans valeur nulle)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_qonto_v0_error($p: object) -> object {
    LET $language = $p.language ?? "fr";
    LET $status = $p.response.status;
    LET $errors = $p.response.body.errors;
    LET $code = IF type::is_array($errors) AND array::len($errors) > 0 { $errors[0].code } ELSE { NONE };
    LET $details = IF fn::validation_required_string($code, 1, 64).valid { { status: $status, provider_code: $code } } ELSE { { status: $status } };
    IF $status = 429 {
        LET $wait = $p.response.headers["retry-after"];
        RETURN fn::error_result("CONNECT_REMOTE_RATE_LIMITED", $language, IF fn::validation_required_string($wait, 1, 12).valid { object::extend($details, { retry_after: $wait }) } ELSE { $details });
    };
    IF $status = 401 { RETURN fn::error_result("CONNECT_REMOTE_AUTH_FAILED", $language, $details); };
    IF $status >= 500 { RETURN fn::error_result("CONNECT_REMOTE_UNAVAILABLE", $language, $details); };
    RETURN fn::error_result("CONNECT_REMOTE_REJECTED", $language, $details);
} COMMENT "Qonto : erreur d'une réponse hors 2xx (débit en 429 avec l'attente de Retry-After, jeton ou clé refusés, indisponibilité, autre refus ; code du fournisseur au pointeur /errors/0/code)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- organization_whoami : essai et « qui suis-je »
-- ----------------------------------------------------------------------------
-- Compte extérieur : identifiant de l'organisation Qonto, libellé : raison sociale (legal_name),
-- sinon identifiant court (slug) ; jamais les comptes bancaires ni leurs IBAN.

DEFINE FUNCTION OVERWRITE fn::connect_op_qonto_v0_organization_whoami_request($p: object) -> object {
    RETURN { method: "GET", path: ["v2", "organization"], auth: "default" };
} COMMENT "Qonto GET /v2/organization : construit la requête (aucune entrée)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_qonto_v0_organization_whoami_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_qonto_v0_error($p); };
    LET $org = $p.response.body.organization;
    IF !fn::validation_required_string($org.id, 1, 128).valid {
        RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 });
    };
    LET $name = fn::validation_required_string($org.legal_name, 1, NONE);
    LET $slug = fn::validation_required_string($org.slug, 1, NONE);
    LET $label = IF $name.valid { string::slice($name.value, 0, 200) }
        ELSE IF $slug.valid { string::slice($slug.value, 0, 200) }
        ELSE { $org.id };
    RETURN fn::result_ok({ output: { account_id: $org.id, account_label: $label } });
} COMMENT "Qonto GET /v2/organization : lit la réponse (identifiant de l'organisation, raison sociale sinon identifiant court ; aucun compte bancaire)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- transaction_changes : transactions nouvelles ou mises à jour (déclencheur transactions)
-- ----------------------------------------------------------------------------
-- Qonto filtre les transactions d'un compte bancaire (bank_account_id) par date de mise à jour
-- (updated_at_from, borne comprise) et les trie (sort_by updated_at:asc). Curseur : plus grand
-- updated_at vu, ramené à la seconde (UTC). Premier passage : la transaction la plus récemment
-- mise à jour (per_page 1, updated_at:desc), rendue au moteur qui la note (clé vue, repère) sans
-- la signaler ; curseur = sa date, sinon l'heure de la passe. Passe suivante : pages de 100 depuis le curseur (page suivante d'après
-- meta.next_page) ; le repère du moteur (dédoublonnage timestamp) écarte les transactions plus
-- anciennes que le curseur, la clé (identifiant et date de mise à jour) celles déjà vues.
-- Résumé sans libellé, contrepartie, note ni référence : la transaction se relit par l'API
-- (transaction_get).

DEFINE FUNCTION OVERWRITE fn::connect_op_qonto_v0_transaction_changes_request($p: object) -> object {
    IF $p.input.cursor IS NONE {
        RETURN {
            method: "GET",
            path: ["v2", "transactions"],
            query: { bank_account_id: $p.input.bank_account_id, sort_by: "updated_at:desc", per_page: "1" },
            auth: "default"
        };
    };
    RETURN {
        method: "GET",
        path: ["v2", "transactions"],
        query: {
            bank_account_id: $p.input.bank_account_id,
            updated_at_from: $p.input.cursor,
            sort_by: "updated_at:asc",
            per_page: "100",
            page: <string> ($p.page.page ?? 1)
        },
        auth: "default"
    };
} COMMENT "Qonto GET /v2/transactions : construit la requête ({ input : bank_account_id, cursor (plus grand updated_at déjà vu, à la seconde ; absent : premier passage) ; page : { page, top } })" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_qonto_v0_transaction_changes_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_qonto_v0_error($p); };
    LET $rows = $p.response.body.transactions;
    IF !type::is_array($rows) OR !array::all($rows, |$t| type::is_string($t.id) AND string::len($t.id) <= 64 AND type::is_string($t.updated_at) AND fn::validation_iso8601($t.updated_at, true).valid AND string::trim($t.updated_at) = $t.updated_at) {
        RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 });
    };
    LET $items = array::map($rows, |$t| {
        key: $t.id + "|" + string::slice($t.updated_at, 0, 40),
        at: $t.updated_at,
        type: "transaction",
        data: fn::connect_op_qonto_v0_compact({
            id: $t.id,
            bank_account_id: IF type::is_string($t.bank_account_id) { string::slice($t.bank_account_id, 0, 64) } ELSE { NONE },
            status: IF type::is_string($t.status) { string::slice($t.status, 0, 32) } ELSE { NONE },
            side: IF type::is_string($t.side) { string::slice($t.side, 0, 16) } ELSE { NONE },
            operation_type: IF type::is_string($t.operation_type) { string::slice($t.operation_type, 0, 64) } ELSE { NONE },
            amount_cents: IF type::is_int($t.amount_cents) { $t.amount_cents } ELSE { NONE },
            currency: IF type::is_string($t.currency) { string::slice($t.currency, 0, 8) } ELSE { NONE },
            updated_at: $t.updated_at,
            settled_at: IF type::is_string($t.settled_at) { string::slice($t.settled_at, 0, 40) } ELSE { NONE }
        })
    });
    LET $stamps = array::concat(
        array::map($rows, |$t| <datetime> $t.updated_at),
        array::map(array::filter([$p.page.top, $p.input.cursor], |$v| type::is_string($v)), |$v| <datetime> $v)
    );
    LET $top = time::format(IF array::len($stamps) = 0 { time::now() } ELSE { array::max($stamps) }, "%Y-%m-%dT%H:%M:%SZ");
    IF $p.input.cursor IS NONE { RETURN fn::result_ok({ output: { items: $items, cursor: $top } }); };
    LET $following = $p.response.body.meta.next_page;
    IF type::is_int($following) AND $following > ($p.page.page ?? 1) {
        RETURN fn::result_ok({ output: { items: $items }, next: { page: $following, top: $top } });
    };
    RETURN fn::result_ok({ output: { items: $items, cursor: $top } });
} COMMENT "Qonto GET /v2/transactions : lit la réponse (transactions : clé = identifiant et date de mise à jour, type transaction, résumé sans libellé ni contrepartie ; curseur = plus grand updated_at à la seconde, sur la dernière page ; page suivante = { page, top } d'après meta.next_page ; premier passage : la plus récente rendue, notée sans être signalée)" PERMISSIONS FULL;
