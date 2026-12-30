-- lyxal-test: assertions
-- Connecteur mollie (lot P3, encaissement) : services déclarés, « qui suis-je » en fonctions
-- propres ; API v2 de Mollie, clé d'API, jeton d'organisation ou OAuth 2.0 par code, montants en
-- texte, listes par lien de page suivante, clé d'idempotence, alertes signées.
-- connecteurs: mollie
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : en-tête, moyens, essai, alerte, opérations déclarées
-- en tant que: runner
{
    LET $pkg = fn::test_connector_mollie();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    RETURN $pkg.header.id = "mollie" AND $pkg.header.base_url = "https://api.mollie.com"
        AND $pkg.header.auth.kind == ["bearer", "oauth2_code"]
        AND $pkg.header.auth[1].pkce = "none" AND $pkg.header.auth[1].whoami.operation = "organization_whoami"
        AND $pkg.header.test.operation = "account_whoami" AND $pkg.header.whoami.operation = "account_whoami"
        AND $pkg.header.triggers[0].signature == { header: "x-mollie-signature", prefix: "sha256=" }
        AND array::len($pkg.operations) = 155
        AND ($op("payment_list")).pagination.style = "next_url"
        AND ($op("payment_create")).idempotency_header = "idempotency-key"
        AND ($op("payment_refund_create")).idempotency_header = "idempotency-key"
        -- Jetons de carte : jamais une entrée ; secret d'une alerte et virement signé : exclus
        AND ($op("payment_create")).input.fields.card_token IS NONE AND ($op("payment_create")).input.fields.voucher_pin IS NONE
        AND ($op("webhook_create")) IS NONE AND ($op("transfer_create")) IS NONE;
};

-- test: opérations déclarées : montant en texte, page suivante, refus et débit
-- en tant que: runner
{
    LET $op = |$id: string| array::find(fn::test_connector_mollie().operations, |$o| $o.id = $id);
    LET $pay = { description: "Commande 1", amount: { currency: "EUR", value: "10.00" }, redirect_url: "https://boutique.example/merci" };
    LET $create = $op("payment_create");
    LET $sent = fn::connect_declared_request($create, { input: $pay, config: {}, account: {}, language: "fr" });
    LET $list = $op("payment_list");
    LET $page = fn::connect_declared_response($list, { response: { status: 200, headers: {}, body: { count: 1, _embedded: { payments: [{ id: "tr_1" }] }, _links: { next: { href: "https://api.mollie.com/v2/payments?from=tr_2&limit=1" } } } }, input: { limit: 1 }, language: "fr" });
    LET $last = fn::connect_declared_response($list, { response: { status: 200, headers: {}, body: { count: 0, _embedded: { payments: [] }, _links: { next: NULL } } }, input: { limit: 1 }, language: "fr" });
    LET $refused = fn::connect_declared_response($create, { response: { status: 422, headers: {}, body: { status: 422, title: "Unprocessable Entity", detail: "montant trop élevé", field: "amount" } }, input: $pay, language: "fr" });
    LET $limited = fn::connect_declared_response($create, { response: { status: 429, headers: {}, body: {} }, input: $pay, language: "fr" });
    RETURN fn::connect_input_check($pay, $create.input).valid
        AND !fn::connect_input_check({ description: "x", amount: { currency: "EUR", value: 10 } }, $create.input).valid
        AND !fn::connect_input_check({ limit: 251 }, $list.input).valid
        AND $sent.method = "POST" AND $sent.path == ["v2", "payments"]
        AND $sent.body.json.amount == { currency: "EUR", value: "10.00" } AND $sent.body.json.redirectUrl = "https://boutique.example/merci"
        AND $page.data.next.url = "https://api.mollie.com/v2/payments?from=tr_2&limit=1"
        AND $last.ok AND $last.data.next IS NONE
        AND $refused.error.code = "CONNECT_REMOTE_REJECTED" AND $refused.error.details.provider_code = "amount"
        AND $limited.error.code = "CONNECT_REMOTE_RATE_LIMITED";
};

-- test: qui suis-je : profil d'une clé, organisation d'un jeton, genre d'objet contrôlé, erreurs sans contenu
-- en tant que: runner
{
    LET $call = |$status: int, $body: any| fn::connect_op_mollie_v0_account_whoami_response({ response: { status: $status, headers: { "retry-after": "2" }, body: $body }, input: {}, language: "fr" });
    LET $oauth = |$body: any| fn::connect_op_mollie_v0_organization_whoami_response({ response: { status: 200, headers: {}, body: $body }, input: {}, language: "fr" });
    LET $profile = { resource: "profile", id: "pfl_1", name: "Boutique", email: "personne@exemple.test" };
    LET $org = { resource: "organization", id: "org_1", name: "Atelier" };
    RETURN (fn::connect_op_mollie_v0_account_whoami_request({ config: {} })).path == ["v2", "profiles", "me"]
        AND (fn::connect_op_mollie_v0_account_whoami_request({ config: { credential: "access_token" } })).path == ["v2", "organizations", "me"]
        AND ($call(200, $profile)).data == { output: { account_id: "pfl_1", account_label: "Boutique" } }
        AND ($call(200, { resource: "profile", id: "pfl_1" })).data.output.account_label = "pfl_1"
        AND ($call(200, $org)).data.output == { account_id: "org_1", account_label: "Atelier" }
        AND ($call(200, { resource: "customer", id: "cst_1" })).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(200, { resource: "profile" })).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($oauth($org)).data.output.account_id = "org_1" AND ($oauth($profile)).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(401, {})).error.code = "CONNECT_REMOTE_AUTH_FAILED"
        AND ($call(403, { detail: "personne@exemple.test" })).error.details == { status: 403 }
        AND ($call(429, {})).error.details == { status: 429, retry_after: "2" }
        AND ($call(503, "")).error.code = "CONNECT_REMOTE_UNAVAILABLE";
};

-- test: erreurs communes : statut lu, corps jamais recopié
-- en tant que: runner
{
    LET $read = |$status: int| fn::connect_op_mollie_v0_error({ response: { status: $status, headers: { "retry-after": "2" }, body: { message: "texte du service" } }, language: "fr" });
    RETURN ($read(401)).error.code = "CONNECT_REMOTE_AUTH_FAILED" AND ($read(404)).error.details == { status: 404 }
        AND ($read(429)).error.details == { status: 429, retry_after: "2" } AND ($read(500)).error.code = "CONNECT_REMOTE_UNAVAILABLE"
        AND !string::contains(<string> $read(404), "texte du service");
};

-- test: compte : un objet d'un autre genre que celui attendu est refusé
-- en tant que: runner
{
    LET $p = { response: { status: 200, headers: {}, body: { resource: "profile", id: "pfl_1", name: "Boutique" } }, input: {}, language: "fr" };
    RETURN fn::connect_op_mollie_v0_account($p, ["profile"]).data == { output: { account_id: "pfl_1", account_label: "Boutique" } }
        AND fn::connect_op_mollie_v0_account($p, ["organization"]).error.code = "CONNECT_RESPONSE_INVALID";
};
