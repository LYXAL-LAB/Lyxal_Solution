-- lyxal-test: assertions
-- Connecteur qonto : fonctions propres jouées sous l'identité sans droits des fonctions de
-- connecteurs (« qui suis-je » de l'organisation, déclencheur par interrogation des transactions,
-- erreurs de Qonto) ; en-tête (moyens OAuth 2.0 et clé composée, abonnement de webhook) ;
-- opérations déclarées : erreur au pointeur /errors/0/code, page suivante par numéro.
-- connecteurs: qonto
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : en-tête, moyens, essai et « qui suis-je », déclencheurs, opérations déclarées
-- en tant que: runner
{
    LET $pkg = fn::test_connector_qonto();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    RETURN $pkg.header.id = "qonto" AND $pkg.header.base_url = "https://{environment.api}"
        -- Production par défaut ; environnement de test : hôtes écrits dans le paquet
        AND $pkg.header.address_labels.environment == { source: "config", default: "production", hosts: { production: { api: "thirdparty.qonto.com", oauth: "oauth.qonto.com" }, sandbox: { api: "thirdparty-sandbox.staging.qonto.co", oauth: "oauth-sandbox.staging.qonto.co" } } }
        AND $pkg.header.auth.kind == ["oauth2_code", "composite_key"]
        -- Jeton du bac à sable : réservé à ses hôtes, demandes de jeton comprises
        AND $pkg.header.auth[0].headers == [{ name: "x-qonto-staging-token", template: "{staging_token}", hosts: ["thirdparty-sandbox.staging.qonto.co", "oauth-sandbox.staging.qonto.co"], token_request: true }]
        AND $pkg.header.auth[1].headers == [{ name: "authorization", template: "{login}:{secret_key}" }, { name: "x-qonto-staging-token", template: "{staging_token}", hosts: ["thirdparty-sandbox.staging.qonto.co"] }]
        AND $pkg.header.test.operation = "organization_whoami" AND $pkg.header.whoami.operation = "organization_whoami"
        AND $pkg.header.triggers.id == ["events", "transactions"]
        AND $pkg.header.triggers[0].subscription = "qonto_webhook_subscription" AND $pkg.header.triggers[1].operation = "transaction_changes"
        AND $pkg.operations.id CONTAINSALL ["organization_whoami", "transaction_changes", "transaction_list", "sepa_transfer_create"]
        -- Rend son secret : créé par Rust (qonto_webhook_subscription), lot F4
        AND $op("webhook_subscription_create") IS NONE
        AND ($op("sepa_transfer_create")).scopes == ["payment.write"]
        AND ($op("transaction_list")).pagination == { style: "page_number", param: "page" }
        AND ($op("transaction_list")).errors == { style: "json_pointer", code: "/errors/0/code" };
};

-- test: opérations déclarées : erreur au pointeur /errors/0/code, page suivante par numéro
-- en tant que: runner
{
    LET $list = array::find(fn::test_connector_qonto().operations, |$o| $o.id = "label_list");
    LET $refused = fn::connect_declared_response($list, { response: { status: 422, headers: {}, body: { errors: [{ code: "invalid_parameter", detail: "per_page" }] } }, input: {}, language: "fr" });
    LET $full = fn::connect_declared_response($list, { response: { status: 200, headers: {}, body: { labels: [{ id: "l1" }, { id: "l2" }], meta: { next_page: 2 } } }, input: { per_page: 2 }, page: NONE, language: "fr" });
    LET $short = fn::connect_declared_response($list, { response: { status: 200, headers: {}, body: { labels: [{ id: "l3" }], meta: { next_page: NONE } } }, input: { per_page: 2 }, page: { page: 2 }, language: "fr" });
    LET $empty = fn::connect_declared_response($list, { response: { status: 200, headers: {}, body: { labels: [], meta: { next_page: NONE } } }, input: { per_page: 2 }, page: { page: 3 }, language: "fr" });
    RETURN $refused.error.code = "CONNECT_REMOTE_REJECTED" AND $refused.error.details.provider_code = "invalid_parameter"
        AND $list.input.fields.per_page.pipeline[0].rule = "integer"
        AND $full.data.next == { page: 2 } AND $short.data.next == { page: 3 } AND $empty.data.next IS NONE;
};

-- test: organization_whoami : requête, compte (raison sociale, sinon identifiant court, sinon identifiant), erreurs
-- en tant que: runner
{
    LET $call = |$status: int, $headers: object, $body: any| fn::connect_op_qonto_v0_organization_whoami_response({ response: { status: $status, headers: $headers, body: $body }, input: {}, language: "fr" });
    RETURN fn::connect_op_qonto_v0_organization_whoami_request({ input: {}, config: {}, account: {}, language: "fr" })
            == { method: "GET", path: ["v2", "organization"], auth: "default" }
        AND ($call(200, {}, { organization: { id: "org-1", slug: "atelier-1", legal_name: "Atelier d'essai", bank_accounts: [{ iban: "FR76" }] } })).data
            == { output: { account_id: "org-1", account_label: "Atelier d'essai" } }
        AND ($call(200, {}, { organization: { id: "org-1", slug: "atelier-1", legal_name: "" } })).data.output.account_label = "atelier-1"
        AND ($call(200, {}, { organization: { id: "org-1" } })).data.output.account_label = "org-1"
        AND ($call(200, {}, { organization: { slug: "atelier-1" } })).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(200, {}, {})).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(401, {}, { errors: [{ code: "unauthorized" }] })).error.details == { status: 401, provider_code: "unauthorized" }
        AND ($call(429, { "retry-after": "3" }, {})).error.details == { status: 429, retry_after: "3" }
        AND ($call(502, {}, "")).error.code = "CONNECT_REMOTE_UNAVAILABLE"
        AND ($call(403, {}, { errors: [{ code: "forbidden" }] })).error.code = "CONNECT_REMOTE_REJECTED";
};

-- test: transaction_changes : requêtes (premier passage, depuis le curseur, page), éléments sans libellé, page suivante, dernière page
-- en tant que: runner
{
    LET $account = "018f71db-c635-78b5-b90a-ea05de98c2bf";
    LET $call = |$input: object, $page_arg: any, $status: int, $body: any| fn::connect_op_qonto_v0_transaction_changes_response({ response: { status: $status, headers: {}, body: $body }, input: $input, page: $page_arg, language: "fr" });
    LET $sample = { id: "t1", bank_account_id: $account, amount_cents: 4300, currency: "EUR", side: "debit", status: "completed", operation_type: "card", label: "Fournitures", note: "Note", updated_at: "2026-12-01T10:00:00.500Z", settled_at: NULL };
    LET $more = $call({ bank_account_id: $account, cursor: "2026-12-01T08:00:00Z" }, NONE, 200, { transactions: [$sample], meta: { current_page: 1, next_page: 2 } });
    LET $last = $call({ bank_account_id: $account, cursor: "2026-12-01T08:00:00Z" }, { page: 2, top: "2026-12-01T09:30:00Z" }, 200, { transactions: [$sample], meta: { current_page: 2, next_page: NULL } });
    RETURN fn::connect_op_qonto_v0_transaction_changes_request({ input: { bank_account_id: $account }, config: {}, account: {}, language: "fr" })
            == { method: "GET", path: ["v2", "transactions"], query: { bank_account_id: $account, sort_by: "updated_at:desc", per_page: "1" }, auth: "default" }
        AND (fn::connect_op_qonto_v0_transaction_changes_request({ input: { bank_account_id: $account, cursor: "2026-12-01T08:00:00Z" }, config: {}, account: {}, page: { page: 3 }, language: "fr" })).query
            == { bank_account_id: $account, updated_at_from: "2026-12-01T08:00:00Z", sort_by: "updated_at:asc", per_page: "100", page: "3" }
        AND ($call({ bank_account_id: $account }, NONE, 200, { transactions: [$sample] })).data.output.cursor = "2026-12-01T10:00:00Z"
        AND ($call({ bank_account_id: $account }, NONE, 200, { transactions: [$sample] })).data.output.items.key == ["t1|2026-12-01T10:00:00.500Z"]
        AND ($call({ bank_account_id: $account, cursor: "2026-12-01T08:00:00Z" }, NONE, 200, { transactions: [] })).data == { output: { items: [], cursor: "2026-12-01T08:00:00Z" } }
        AND $more.data.next == { page: 2, top: "2026-12-01T10:00:00Z" } AND $more.data.output.cursor IS NONE
        AND $more.data.output.items[0] == { key: "t1|2026-12-01T10:00:00.500Z", at: "2026-12-01T10:00:00.500Z", type: "transaction",
            data: { id: "t1", bank_account_id: $account, status: "completed", side: "debit", operation_type: "card", amount_cents: 4300, currency: "EUR", updated_at: "2026-12-01T10:00:00.500Z" } }
        AND fn::connect_op_qonto_v0_compact({ a: 1, b: NONE, c: NULL }) == { a: 1 }
        AND $last.data.output.cursor = "2026-12-01T10:00:00Z" AND $last.data.next IS NONE
        AND ($call({ bank_account_id: $account, cursor: "2026-12-01T08:00:00Z" }, NONE, 200, { transactions: [{ id: "t1" }] })).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call({ bank_account_id: $account, cursor: "2026-12-01T08:00:00Z" }, NONE, 500, {})).error.code = "CONNECT_REMOTE_UNAVAILABLE";
};

-- test: error : débit avec Retry-After, jeton refusé, indisponibilité, autre refus avec code
-- en tant que: runner
{
    LET $e = |$status: int, $headers: object, $body: any| fn::connect_op_qonto_v0_error({ response: { status: $status, headers: $headers, body: $body }, language: "fr" }).error;
    RETURN ($e(429, { "retry-after": "12" }, {})).details == { status: 429, retry_after: "12" }
        AND ($e(429, {}, {})).code = "CONNECT_REMOTE_RATE_LIMITED"
        AND ($e(401, {}, { errors: [{ code: "unauthorized" }] })).code = "CONNECT_REMOTE_AUTH_FAILED"
        AND ($e(503, {}, {})).code = "CONNECT_REMOTE_UNAVAILABLE"
        AND ($e(422, {}, { errors: [{ code: "invalid_parameter" }] })).details == { status: 422, provider_code: "invalid_parameter" }
        AND ($e(400, {}, { errors: [{ code: string::repeat("x", 65) }] })).details == { status: 400 }
        AND ($e(400, {}, { errors: "texte" })).details == { status: 400 };
};

-- test: clé composée : jeton du bac à sable facultatif, identifiant et clé toujours exigés, partie inconnue refusée
{
    LET $means = array::find(fn::test_connector_qonto().header.auth, |$a| $a.kind = "composite_key");
    LET $check = |$parts: array| fn::connect_catalog_auth_check({ auth_mode: "composite_key", language: "fr", credential_parts: $parts }, $means, false, {});
    RETURN $check(["login", "secret_key"]) == { app_installation: NONE }
        AND $check(["staging_token", "secret_key", "login"]) == { app_installation: NONE }
        AND ($check(["login", "staging_token"])).error.error.details.fields == { credential_parts: ["CORE_VALIDATION_REQUIRED"] }
        AND ($check(["login"])).error.error.code = "CONNECT_INVALID_PARAMETERS"
        AND ($check(["login", "autre"])).error.error.code = "CONNECT_INVALID_PARAMETERS";
};

-- test: transaction_changes : une date impossible (mois 13) ou entourée d'espaces est une réponse refusée, jamais une erreur de la base
-- en tant que: runner
{
    LET $read = |$date: string| fn::connect_op_qonto_v0_transaction_changes_response({
        response: { status: 200, headers: {}, body: { transactions: [{ id: "df346899-3595-421a-8b26-f9d9616ce496", bank_account_id: "018f71db-c635-78b5-b90a-ea05de98c2bf", amount_cents: 4300, currency: "EUR", side: "debit", status: "completed", operation_type: "card", label: "Fournitures", note: "Note interne", updated_at: $date, settled_at: "2026-12-01T10:15:29.000Z" }, { id: "7b7a5ed6-3903-4782-889d-b4f64bd7bef9", bank_account_id: "018f71db-c635-78b5-b90a-ea05de98c2bf", amount_cents: 125000, currency: "EUR", side: "credit", status: "pending", operation_type: "transfer", label: "Client", updated_at: $date, settled_at: NULL }], meta: { current_page: 1, next_page: NULL, prev_page: NULL, total_pages: 1, total_count: 2, per_page: 100 } } },
        input: { bank_account_id: "018f71db-c635-78b5-b90a-ea05de98c2bf", cursor: "2026-12-01T10:15:30Z" }, page: {}, language: "fr"
    });
    RETURN ($read("2026-12-01T10:15:30.123Z")).ok
        AND ($read("2026-13-01T10:15:30.123Z")).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($read(" 2026-12-01T10:15:30.123Z")).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($read("2026-12-01T10:15:30.123Z ")).error.code = "CONNECT_RESPONSE_INVALID";
};
