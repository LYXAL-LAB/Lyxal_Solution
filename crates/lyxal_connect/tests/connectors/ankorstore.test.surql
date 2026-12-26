-- lyxal-test: assertions
-- Connecteur Ankorstore (lot C7 septies, place de marché de gros) : fonctions propres jouées sous
-- l'identité sans droits des fonctions de connecteurs (« qui suis-je » de la marque, erreurs) ;
-- corps JSON:API composé par la déclaration quand il porte une ressource seule, enveloppe gardée
-- sinon, page suivante par l'adresse links.next, secrets et adresses de téléchargement
-- déclarés retirés (retrait par Rust, joué par les cas enregistrés),
-- déclencheur à signature HMAC.
-- connecteurs: ankorstore
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : en-tête, moyen, débit, essai, déclencheur, services, opérations, secrets écartés
-- en tant que: runner
{
    LET $pkg = fn::test_connector_ankorstore();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    RETURN $pkg.header.id = "ankorstore" AND $pkg.header.base_url = "https://{environment.api}"
        -- Production par défaut ; environnement de test : hôtes écrits dans le paquet
        AND $pkg.header.address_labels.environment == { source: "config", default: "production", hosts: { production: { api: "www.ankorstore.com" }, sandbox: { api: "www.public.ankorstore-sandbox.com" } } }
        AND $pkg.header.hosts == { exact: ["www.ankorstore.com", "www.public.ankorstore-sandbox.com"], suffixes: [] }
        AND $pkg.header.categories == ["ecommerce"]
        AND $pkg.header.auth == [{ kind: "oauth2_client_credentials", apply: "bearer", token_url: "https://{environment.api}/oauth/token", client_auth: "client_secret_post", default_scopes: ["*"] }]
        AND $pkg.header.rate_limit == { per_second: 6, level: "connection" }
        AND $pkg.header.test.operation = "brand_whoami" AND $pkg.header.whoami.operation = "brand_whoami"
        AND $pkg.header.triggers == [{ id: "events", kind: "webhook_manual", verification: "hmac", signature: { header: "signature" }, secret: "supplied", event_id: "/meta/event/id", event_type: "/meta/event/type", labels: { name: "connect.ankorstore.events" } }]
        AND array::sort($pkg.header.services.id) == ["account", "brands", "catalog", "orders", "shipping", "stock", "webhooks"]
        AND array::len($pkg.operations) = 67
        AND array::len(array::filter($pkg.operations, |$o| $o.effect = "read")) = 38
        -- Inscription d'une marque, codes de vérification, création de webhook : absents
        AND array::len(array::filter($pkg.operations, |$o| $o.http.path CONTAINSANY ["brand-registration", "email-verifications", "outbound-brand-registrations", "testing"])) = 0
        AND array::len(array::filter($pkg.operations, |$o| object::keys($o.input.fields) CONTAINSANY ["password", "url", "email_verification_token"])) = 0
        AND ($op("application_list")).output.redact == ["clientSecret", "signingSecret", "webhookUrl"]
        AND array::all(["order_list", "order_get", "order_transition", "order_pickup_schedule", "master_order_list", "master_order_get", "master_order_update"], |$id| ($op($id)).output.redact CONTAINS "labelUrl")
        AND array::all(["error_report_list", "error_report_get", "error_report_create"], |$id| ($op($id)).output.redact CONTAINS "downloadUrl")
        AND array::all(["billing_export_list", "billing_export_create"], |$id| ($op($id)).output.redact CONTAINS "downloadLink")
        AND ($op("import_job_list")).http.path == ["api", "pim", "v1", "import-jobs"]
        AND ($op("order_list")).pagination == { style: "next_url", next: "/links/next" }
        AND ($op("brand_payout_list")).pagination == { style: "offset_limit", param: "page[offset]", size: "input.page_limit", total: "/meta/page/total", items: "/data" };
};

-- test: opérations déclarées : ressource seule sans enveloppe, union gardée entière, entrées refusées
-- en tant que: runner
{
    LET $op = |$id: string| array::find(fn::test_connector_ankorstore().operations, |$o| $o.id = $id);
    LET $request = |$id: string, $input: object| fn::connect_declared_request($op($id), { input: $input, config: {}, account: {}, language: "fr" });
    LET $id = "0190a2b4-7c1e-7d3a-9f00-1234567890ab";
    LET $promo = $request("promo_code_create", { name: "PRINTEMPS", benefit: { type: "percentage", value: 10 } });
    LET $contact = $request("brand_contact_update", { id: $id, email: "comptabilite@exemple.test" });
    LET $move = { type: "brand-rejects", attributes: { rejectType: "PRODUCT_OUT_OF_STOCK" } };
    LET $transition = $request("order_transition", { order: $id, data: $move });
    LET $orders = $request("order_list", { filter_status: "shipped", include: "retailer,billingItems", page_limit: 15 });
    LET $prices = $request("product_variant_price_list", { filter_id: [$id] });
    RETURN $promo.headers["content-type"] = "application/vnd.api+json"
        AND $promo.body.json == { data: { type: "promo-codes", attributes: { name: "PRINTEMPS", benefit: { type: "percentage", value: 10 } } } }
        AND $contact.path == ["api", "v1", "brands", "brand-contacts", $id]
        AND $contact.body.json == { data: { type: "brand-contacts", id: $id, attributes: { email: "comptabilite@exemple.test" } } }
        AND $transition.path == ["api", "v1", "orders", $id, "-actions", "transition"] AND $transition.body.json == { data: $move }
        AND $orders.query == { "filter[status]": "shipped", include: "retailer,billingItems", "page[limit]": "15" }
        AND object::keys($prices.query) == ["filter[id][]"]
        AND fn::connect_input_check({ id: $id, email: "comptabilite@exemple.test" }, ($op("brand_contact_update")).input).valid
        AND !fn::connect_input_check({ id: "marque", email: "comptabilite@exemple.test" }, ($op("brand_contact_update")).input).valid
        AND !fn::connect_input_check({ id: $id, email: "comptabilite" }, ($op("brand_contact_update")).input).valid
        AND !fn::connect_input_check({ filter_status: "inconnu" }, ($op("order_list")).input).valid
        AND !fn::connect_input_check({ page_before: $id }, ($op("order_list")).input).valid;
};

-- test: réponses : page suivante, versements par décalage, erreur JSON:API
-- en tant que: runner
{
    LET $op = |$id: string| array::find(fn::test_connector_ankorstore().operations, |$o| $o.id = $id);
    LET $read = |$id: string, $input: object, $body: any| fn::connect_declared_response($op($id), { response: { status: 200, headers: {}, body: $body }, input: $input, language: "fr" });
    LET $orders = $read("order_list", {}, { data: [{ type: "orders", id: "ord_1" }], included: [{ type: "retailers", id: "ret_1" }], links: { next: "https://www.ankorstore.com/api/v1/orders?page%5Bafter%5D=ord_1" } });
    LET $end = $read("order_list", {}, { data: [], links: { first: "https://www.ankorstore.com/api/v1/orders" } });
    LET $payouts = $read("brand_payout_list", { page_limit: 1 }, { data: [{ type: "payouts", id: "pay_1" }], meta: { page: { total: 2 } } });
    LET $refused = fn::connect_declared_response($op("promo_code_create"), { response: { status: 422, headers: {}, body: { errors: [{ status: "422", code: "validation", detail: "personne@exemple.test" }] } }, input: {}, language: "fr" });
    RETURN $orders.ok AND $orders.data.output.data == [{ type: "orders", id: "ord_1" }]
        AND $orders.data.output.included == [{ type: "retailers", id: "ret_1" }]
        AND $orders.data.next IS NOT NONE AND $end.ok AND $end.data.next IS NONE
        AND $payouts.ok AND $payouts.data.next IS NOT NONE
        AND !$refused.ok AND $refused.error.code = "CONNECT_REMOTE_REJECTED" AND $refused.error.details.provider_code = "validation"
        AND !string::contains(<string> $refused, "personne@exemple.test");
};

-- test: brand_whoami : requête, compte (première marque), libellé de repli, erreurs
-- en tant que: runner
{
    LET $call = |$status: int, $headers: object, $body: any| fn::connect_op_ankorstore_v0_brand_whoami_response({ response: { status: $status, headers: $headers, body: $body }, input: {}, config: {}, language: "fr" });
    LET $doc = |$id: any, $name: any| { jsonapi: { version: "1.0" }, data: [{ type: "brands", id: $id, attributes: { name: $name } }] };
    RETURN fn::connect_op_ankorstore_v0_brand_whoami_request({ input: {}, config: {}, account: {}, language: "fr" })
            == { method: "GET", path: ["api", "v1", "brands", "me"], headers: { accept: "application/vnd.api+json" }, auth: "default" }
        AND ($call(200, {}, $doc("bra_1", "Marque Exemple"))).data == { output: { account_id: "bra_1", account_label: "Marque Exemple" } }
        AND ($call(200, {}, $doc("bra_1", NONE))).data.output.account_label = "bra_1"
        AND ($call(200, {}, $doc("bra_1", string::repeat("x", 201)))).data.output.account_label = "bra_1"
        AND ($call(200, {}, $doc(NONE, "Marque Exemple"))).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(200, {}, $doc(string::repeat("c", 129), "Marque Exemple"))).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(200, {}, { data: [] })).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(200, {}, { data: [{ type: "retailers", id: "ret_1" }] })).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(200, {}, "")).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(204, {}, "")).error.code = "CONNECT_REMOTE_REJECTED"
        AND ($call(401, {}, {})).error.code = "CONNECT_REMOTE_AUTH_FAILED" AND ($call(401, {}, {})).error.details == { status: 401 }
        AND ($call(429, { "retry-after": "2" }, {})).error.code = "CONNECT_REMOTE_RATE_LIMITED"
        AND ($call(429, { "retry-after": "2" }, {})).error.details == { status: 429, retry_after: "2" }
        AND ($call(429, { "retry-after": "une attente trop longue" }, {})).error.details == { status: 429 }
        AND ($call(502, {}, "")).error.code = "CONNECT_REMOTE_UNAVAILABLE"
        AND ($call(403, {}, { errors: [{ detail: "personne@exemple.test" }] })).error.details == { status: 403 };
};

-- test: erreurs : classe et détails lus dans le statut, corps jamais recopié
-- en tant que: runner
{
    LET $err = |$status: int| fn::connect_op_ankorstore_v0_error({ response: { status: $status, headers: {}, body: { errors: [{ title: "personne@exemple.test" }] } }, language: "fr" }).error;
    RETURN ($err(429)).code = "CONNECT_REMOTE_RATE_LIMITED" AND ($err(429)).details == { status: 429 }
        AND ($err(401)).code = "CONNECT_REMOTE_AUTH_FAILED"
        AND ($err(503)).code = "CONNECT_REMOTE_UNAVAILABLE"
        AND ($err(422)).code = "CONNECT_REMOTE_REJECTED" AND ($err(422)).details == { status: 422 };
};
