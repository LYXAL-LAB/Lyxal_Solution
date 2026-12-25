-- lyxal-test: assertions
-- Connecteur fintecture (lot CM3, paiement par virement) : connecteur entièrement déclaré (aucune
-- fonction propre) ; API PIS de Fintecture en production, jeton d'application client_credentials
-- dont la demande porte le champ app_id (token_params), chaque requête signée par la clé privée
-- de l'application (request_signature), listes paginées par l'adresse complète links.next,
-- erreurs { code, errors: [{ code }] }.
-- connecteurs: fintecture
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : en-tête, moyen (jeton d'application, champ app_id de la demande de jeton, signature des requêtes), essai, opérations déclarées et exclues
-- en tant que: runner
{
    LET $pkg = fn::test_connector_fintecture();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    LET $means = $pkg.header.auth[0];
    RETURN $pkg.header.id = "fintecture" AND $pkg.header.base_url = "https://{environment.api}"
        -- Production par défaut ; environnement de test : hôtes écrits dans le paquet
        AND $pkg.header.address_labels.environment == { source: "config", default: "production", hosts: { production: { api: "api.fintecture.com" }, sandbox: { api: "api.sandbox.fintecture.com" } } }
        AND $pkg.header.hosts == { exact: ["api.fintecture.com", "api.sandbox.fintecture.com"], suffixes: [] }
        AND $pkg.header.auth.kind == ["oauth2_client_credentials"] AND $means.apply = "bearer"
        AND $means.token_url = "https://{environment.api}/oauth/accesstoken" AND $means.client_auth = "client_secret_basic"
        AND $means.default_scopes == ["pis"]
        AND $means.token_params == [{ name: "app_id", source: "client_id" }]
        AND $means.request_signature == { scheme: "http_signature_rsa_sha256", key_id: "app.client_id", digest: "sha-256", request_id_header: "x-request-id" }
        AND $means.parts IS NONE AND $means.headers IS NONE
        AND $pkg.header.test.operation = "pis_payment_list" AND $pkg.header.whoami IS NONE AND $pkg.header.triggers IS NONE
        AND array::len($pkg.operations) = 11
        AND array::sort($pkg.operations.id) == ["pis_connect_create", "pis_payment_get", "pis_payment_list", "pis_payment_refund_list", "pis_payment_update", "pis_refund_create", "pis_request_to_pay_create", "pis_settlement_get", "pis_settlement_list", "pis_transaction_get", "pis_transaction_list"]
        AND array::all($pkg.operations, |$o| $o.scopes == ["pis"] AND $o.http.base_url IS NONE AND $o.http.auth IS NONE AND $o.functions IS NONE AND $o.errors == { style: "json_pointer", code: "/errors/0/code" })
        AND array::sort(array::filter($pkg.operations, |$o| $o.effect = "write").id) == ["pis_connect_create", "pis_payment_update", "pis_refund_create", "pis_request_to_pay_create"]
        AND array::all($pkg.operations, |$o| $o.idempotency_header IS NONE)
        AND ($op("pis_payment_list")).pagination == { style: "next_url", next: "/links/next" }
        AND ($op("pis_settlement_list")).pagination == { style: "next_url", next: "/links/next" }
        AND ($op("pis_transaction_list")).pagination == { style: "next_url", next: "/links/next" }
        AND ($op("pis_payment_refund_list")).pagination IS NONE;
};

-- test: aucune entrée ne porte un en-tête de la signature, un jeton ou un secret : en-têtes déclarés hors signature, date, digest, x-request-id et authorization
-- en tant que: runner
{
    LET $pkg = fn::test_connector_fintecture();
    LET $headers = array::distinct(array::flatten(array::map($pkg.operations, |$o| object::keys($o.http.headers ?? {}))));
    LET $inputs = array::distinct(array::flatten(array::map($pkg.operations, |$o| object::keys($o.input.fields ?? {}))));
    RETURN array::sort($headers) == ["x-country", "x-language", "x-provider", "x-psu-type"]
        AND !($inputs CONTAINSANY ["signature", "digest", "date", "x_request_id", "authorization", "app_id", "app_secret", "access_token", "client_secret", "password"])
        AND !array::any($inputs, |$n| string::contains($n, "secret") OR string::contains($n, "token") OR string::contains($n, "password"));
};

-- test: opérations déclarées : liste des paiements et page suivante par adresse, session de paiement, remboursement, erreurs
-- en tant que: runner
{
    LET $op = |$id: string| array::find(fn::test_connector_fintecture().operations, |$o| $o.id = $id);
    LET $list = $op("pis_payment_list");
    LET $entries = { filter_status: "payment_created", page_size: 2 };
    LET $request = fn::connect_declared_request($list, { input: $entries, config: {}, account: {}, language: "fr" });
    LET $following = "https://api.fintecture.com/pis/v2/payments?page[number]=2";
    LET $more = fn::connect_declared_response($list, { response: { status: 200, headers: {}, body: { data: [{ id: "s1" }, { id: "s2" }], links: { self: "https://api.fintecture.com/pis/v2/payments?page[number]=1", next: $following }, meta: { totalItems: 3, totalPages: 2 } } }, input: $entries, language: "fr" });
    LET $second = fn::connect_declared_request($list, { input: $entries, config: {}, account: {}, page: $more.data.next, language: "fr" });
    LET $last = fn::connect_declared_response($list, { response: { status: 200, headers: {}, body: { data: [{ id: "s3" }], links: { self: $following }, meta: { totalItems: 3, totalPages: 2 } } }, input: $entries, page: $more.data.next, language: "fr" });
    LET $connect = $op("pis_connect_create");
    LET $payment = { state: "commande-1", x_language: "fr", data: { type: "payments", attributes: { amount: "273.00", currency: "EUR", communication: "Commande 1" } }, meta: { psu_name: "Camille Martin", psu_email: "camille.martin@exemple.test", psu_phone: "0199000000", psu_phone_prefix: "+33", psu_address: { street: "rue de l'Essai", zip: "75002", city: "Paris", country: "FR" } } };
    LET $created = fn::connect_declared_request($connect, { input: $payment, config: {}, account: {}, language: "fr" });
    LET $refund = $op("pis_refund_create");
    LET $refused = fn::connect_declared_response($refund, { response: { status: 403, headers: {}, body: { status: "403", code: "forbidden", log_id: "journal-1", errors: [{ code: "fraud_suspected", title: "Fraud suspected", message: "Fraud suspected." }] } }, input: {}, language: "fr" });
    LET $unsigned = fn::connect_declared_response($list, { response: { status: 400, headers: {}, body: { status: "400", code: "bad_request", errors: [{ code: "invalid_digest", title: "Invalid digest", message: "Digest mismatch." }] } }, input: $entries, language: "fr" });
    LET $expired = fn::connect_declared_response($list, { response: { status: 401, headers: {}, body: { status: "401", code: "unauthorized", errors: [{ code: "invalid_token", title: "Invalid token", message: "Expired." }] } }, input: $entries, language: "fr" });
    LET $limited = fn::connect_declared_response($list, { response: { status: 429, headers: {}, body: { status: "429", code: "too_many_requests", errors: [] } }, input: $entries, language: "fr" });
    RETURN $request.method = "GET" AND $request.path == ["pis", "v2", "payments"]
        AND $request.query == { "filter[status]": "payment_created", "page[size]": "2" }
        AND $request.headers.signature IS NONE AND $request.headers.digest IS NONE AND $request.headers.date IS NONE AND $request.headers["x-request-id"] IS NONE
        AND fn::connect_input_check($entries, $list.input).valid
        AND !fn::connect_input_check({ filter_status: "inconnu" }, $list.input).valid
        AND $more.ok AND $more.data.output == { payments: [{ id: "s1" }, { id: "s2" }] } AND $more.data.next == { url: $following }
        AND $second.url = $following
        AND $last.ok AND $last.data.next IS NONE
        AND fn::connect_input_check($payment, $connect.input).valid
        AND !fn::connect_input_check(object::remove($payment, "state"), $connect.input).valid
        AND !fn::connect_input_check(object::extend($payment, { x_country: "France" }), $connect.input).valid
        AND $created.method = "POST" AND $created.path == ["pis", "v2", "connect"] AND $created.query == { state: "commande-1" }
        AND $created.headers["x-language"] = "fr"
        AND $created.body.json.data == $payment.data AND $created.body.json.meta == $payment.meta
        AND !$refused.ok AND $refused.error.code = "CONNECT_REMOTE_REJECTED" AND $refused.error.details.provider_code = "fraud_suspected"
        AND $unsigned.error.code = "CONNECT_REMOTE_REJECTED" AND $unsigned.error.details.provider_code = "invalid_digest"
        AND $expired.error.code = "CONNECT_REMOTE_AUTH_FAILED"
        AND $limited.error.code = "CONNECT_REMOTE_RATE_LIMITED";
};
