-- lyxal-test: assertions
-- Connecteur square (lot P3, encaissement) : services déclarés, « qui suis-je » en fonction propre ;
-- API de Square, jeton d'accès ou OAuth 2.0, environnement en étiquette d'adresse, montants en
-- centimes, recherches en POST lues comme des lectures.
-- connecteurs: square
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : en-tête, moyens, version, déclencheur, secrets retirés, moyens de paiement refusés
-- en tant que: runner
{
    LET $pkg = fn::test_connector_square();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    LET $http = array::filter($pkg.operations, |$o| $o.http IS NOT NONE);
    RETURN $pkg.header.id = "square" AND $pkg.header.base_url = "https://{environment.api}"
        AND $pkg.header.address_labels.environment.hosts.sandbox.api = "connect.squareupsandbox.com"
        AND $pkg.header.auth.kind == ["bearer", "oauth2_code"] AND $pkg.header.auth[1].authorize_params == { session: "false" }
        AND $pkg.header.triggers[0].signature == { header: "x-square-hmacsha256-signature", algorithm: "sha256", encoding: "base64", content: "url+body" }
        AND array::len($pkg.operations) = 294
        AND array::all($http, |$o| $o.http.headers["square-version"] = "2026-12-16")
        AND ($op("customer_search")).effect = "read" AND ($op("customer_search")).pagination == { style: "body_cursor", field: "cursor", next: "/cursor" }
        AND "signature_key" INSIDE ($op("webhook_subscription_get")).output.redact AND "gan" INSIDE ($op("gift_card_get")).output.redact
        AND ($op("payment_create")).input.fields.verification_token IS NONE AND ($op("webhook_subscription_create")) IS NONE;
};

-- test: payment_create : moyens de paiement admis et refusés, corps, refus traduit
-- en tant que: runner
{
    LET $op = array::find(fn::test_connector_square().operations, |$o| $o.id = "payment_create");
    LET $pay = |$source: string| { source_id: $source, idempotency_key: "cle-1", amount_money: { amount: 1050, currency: "EUR" } };
    LET $valid = |$source: string| fn::connect_input_check($pay($source), $op.input).valid;
    LET $sent = fn::connect_declared_request($op, { input: $pay("EXTERNAL"), config: {}, account: {}, language: "fr" });
    LET $refused = fn::connect_declared_response($op, { response: { status: 402, headers: {}, body: { errors: [{ category: "PAYMENT_METHOD_ERROR", code: "GENERIC_DECLINE", detail: "personne@exemple.test" }] } }, input: $pay("EXTERNAL"), language: "fr" });
    RETURN $valid("EXTERNAL") AND $valid("CASH") AND $valid("ccof:carte1") AND !$valid("cnon:exemple") AND !$valid("wnon:exemple")
        AND $sent.method = "POST" AND $sent.path == ["v2", "payments"] AND $sent.body.json == $pay("EXTERNAL")
        AND $refused.error.code = "CONNECT_REMOTE_REJECTED" AND $refused.error.details.provider_code = "GENERIC_DECLINE"
        AND !string::contains(<string> $refused, "personne");
};

-- test: merchant_whoami : commerce du jeton, sans nom, zéro ou plusieurs commerces, erreurs
-- en tant que: runner
{
    LET $call = |$status: int, $body: any| fn::connect_op_square_v0_merchant_whoami_response({ response: { status: $status, headers: { "retry-after": "2" }, body: $body }, input: {}, language: "fr" });
    LET $one = { id: "M1", business_name: "Boutique" };
    RETURN ($call(200, { merchant: [$one] })).data == { output: { account_id: "M1", account_label: "Boutique" } }
        AND ($call(200, { merchant: [{ id: "M1", business_name: "" }] })).data.output.account_label = "M1"
        AND ($call(200, { merchant: [] })).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(200, { merchant: [$one, { id: "M2" }] })).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(200, "")).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(401, {})).error.code = "CONNECT_REMOTE_AUTH_FAILED" AND ($call(403, {})).error.details == { status: 403 }
        AND ($call(429, {})).error.details == { status: 429, retry_after: "2" } AND ($call(503, "")).error.code = "CONNECT_REMOTE_UNAVAILABLE";
};

-- test: erreurs communes : statut lu, corps jamais recopié
-- en tant que: runner
{
    LET $read = |$status: int| fn::connect_op_square_v0_error({ response: { status: $status, headers: { "retry-after": "2" }, body: { message: "texte du service" } }, language: "fr" });
    RETURN ($read(401)).error.code = "CONNECT_REMOTE_AUTH_FAILED" AND ($read(404)).error.details == { status: 404 }
        AND ($read(429)).error.details == { status: 429, retry_after: "2" } AND ($read(500)).error.code = "CONNECT_REMOTE_UNAVAILABLE"
        AND !string::contains(<string> $read(404), "texte du service");
};
