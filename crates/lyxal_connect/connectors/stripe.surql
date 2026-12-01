-- ============================================================================
-- CONNECTEUR : stripe, version 0.1.0
-- MODULE     : lyxal_connect
-- ============================================================================
-- Stripe : lister les clients et les paiements, créer un client, créer une facture brouillon,
-- lire le compte (essai et « qui suis-je »). Authentification : clé secrète ou, de préférence,
-- clé restreinte (Bearer), mode test (sk_test_…, rk_test_…) ou réel. Corps des écritures en
-- formulaire ; chaque écriture porte un en-tête Idempotency-Key (clé de l'appelant, sinon
-- tirée par Rust), ce qui permet de la reprendre sans double effet. Pagination par
-- starting_after (identifiant du dernier élément). Déclencheur events : signature v1
-- (Stripe-Signature) ; point d'arrivée créé par l'API si la clé le permet (secret rendu une
-- seule fois, rangé dans lyxal_secrets), sinon secret d'un point créé à la main saisi.
--
-- Documentation du fournisseur : https://docs.stripe.com/api (customers, payment_intents,
-- invoices, accounts), https://docs.stripe.com/api/idempotent_requests,
-- https://docs.stripe.com/api/pagination, https://docs.stripe.com/rate-limits.
--
-- Fonctions pures seulement : ni écriture, ni lecture de table, ni http::*, ni secret
-- (liste blanche de ConnectorChecker, CONNECTORS.md).

-- ----------------------------------------------------------------------------
-- Données du connecteur
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_stripe_v0_definition() -> object {
    LET $metadata = { pipeline: [{ rule: "is_object" }, { rule: "max_serialized_length", options: { max_length: 4096 } }] };
    LET $page = {
        limit: { pipeline: [{ rule: "integer", options: { min_value: 1, max_value: 100 } }], default: 20 },
        customer: { pipeline: [{ rule: "regex", options: { pattern: "^cus_[A-Za-z0-9]{1,64}$" } }] }
    };
    RETURN {
        id: "stripe",
        version: "0.1.0",
        labels: { name: "connect.stripe.name", description: "connect.stripe.description" },
        categories: ["payment"],
        stability: "beta",
        maintainers: ["équipe noyau"],
        documentation: "https://docs.stripe.com/api",
        hosts: { exact: ["api.stripe.com"], suffixes: [] },
        base_url: "https://api.stripe.com/v1",
        auth: [{ kind: "bearer", apply: "bearer" }],
        rate_limit: { per_second: 25, level: "connection" },
        test: { operation: "account_get" },
        whoami: { operation: "account_get" },
        operations: [
            {
                id: "account_get",
                effect: "read",
                labels: { name: "connect.stripe.account_get" },
                input: { fields: {}, unknown_keys: "reject" },
                output_example: { account_id: "acct_1", account_label: "Dupont BTP", country: "FR" }
            },
            {
                id: "customer_list",
                effect: "read",
                max_pages: 50,
                labels: { name: "connect.stripe.customer_list" },
                input: {
                    fields: {
                        limit: $page.limit,
                        email: { pipeline: [{ rule: "email", options: { max_length: 254 } }] }
                    },
                    unknown_keys: "reject"
                },
                output_example: { customers: [{ id: "cus_1", email: "client@exemple.fr", name: "Client" }] }
            },
            {
                id: "payment_intent_list",
                effect: "read",
                max_pages: 50,
                labels: { name: "connect.stripe.payment_intent_list" },
                input: { fields: $page, unknown_keys: "reject" },
                output_example: { payment_intents: [{ id: "pi_1", amount: 1000, currency: "eur", status: "succeeded" }] }
            },
            {
                id: "customer_create",
                effect: "write",
                idempotency_header: "idempotency-key",
                labels: { name: "connect.stripe.customer_create" },
                input: {
                    fields: {
                        email: { pipeline: [{ rule: "email", options: { max_length: 254 } }], required: true },
                        name: { pipeline: [{ rule: "required_string", options: { min_length: 1, max_length: 256 } }] },
                        description: { pipeline: [{ rule: "required_string", options: { min_length: 1, max_length: 350 } }] },
                        metadata: $metadata
                    },
                    unknown_keys: "reject"
                },
                output_example: { id: "cus_1", email: "client@exemple.fr", livemode: false }
            },
            {
                id: "invoice_create",
                effect: "write",
                idempotency_header: "idempotency-key",
                labels: { name: "connect.stripe.invoice_create" },
                input: {
                    fields: {
                        customer: { pipeline: [{ rule: "regex", options: { pattern: "^cus_[A-Za-z0-9]{1,64}$" } }], required: true },
                        description: { pipeline: [{ rule: "required_string", options: { min_length: 1, max_length: 500 } }] },
                        days_until_due: { pipeline: [{ rule: "integer", options: { min_value: 0, max_value: 365 } }], default: 30 },
                        metadata: $metadata
                    },
                    unknown_keys: "reject"
                },
                output_example: { id: "in_1", status: "draft", customer: "cus_1", livemode: false }
            }
        ],
        triggers: [{
            -- Événements Stripe (evt_…) : point d'arrivée propre à la connexion, signature v1
            -- (Stripe-Signature : t=<horodatage>,v1=<HMAC-SHA256 de « t.corps »>). Le point est
            -- créé chez Stripe par l'API (webhook_endpoints) si la clé le permet, son secret
            -- whsec_… étant rendu une seule fois ; sinon l'administrateur crée le point à la main
            -- et colle son secret
            id: "events",
            kind: "webhook_manual",
            verification: "stripe_v1",
            secret: "provider",
            subscription: "stripe_webhook_endpoint",
            subscription_options: { enabled_events: ["*"] },
            config: {
                fields: {
                    events: { pipeline: [
                        { rule: "array_of_strings", options: { allow_empty: false } },
                        { rule: "array_length", options: { max_length: 50 } },
                        { rule: "each", options: { pipeline: [{ rule: "regex", options: { pattern: "^(\\*|[a-z_]+(\\.[a-z_]+)*(\\.\\*)?)$" } }] } }
                    ] }
                },
                unknown_keys: "reject"
            },
            event_id: "/id",
            event_type: "/type",
            labels: { name: "connect.stripe.events" }
        }]
    };
} COMMENT "Stripe 0.1.0 : données du connecteur (clé restreinte ou secrète, Bearer)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- Aides : erreurs, métadonnées, page suivante
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_stripe_v0_error($p: object) -> object {
    LET $language = $p.language ?? "fr";
    LET $status = $p.response.status;
    LET $error = $p.response.body.error;
    LET $details = { status: $status, provider_code: $error.code ?? $error.type };
    IF $status = 401 { RETURN fn::error_result("CONNECT_REMOTE_AUTH_FAILED", $language, $details); };
    IF $status = 429 { RETURN fn::error_result("CONNECT_REMOTE_RATE_LIMITED", $language, object::extend($details, { retry_after: $p.response.headers["retry-after"] })); };
    IF $status >= 500 { RETURN fn::error_result("CONNECT_REMOTE_UNAVAILABLE", $language, $details); };
    IF $status = 400 AND $error.type = "invalid_request_error" AND $error.param IS NOT NONE {
        RETURN fn::error_result("CONNECT_INPUT_INVALID", $language, object::extend($details, { param: $error.param }));
    };
    RETURN fn::error_result("CONNECT_REMOTE_REJECTED", $language, $details);
} COMMENT "Stripe : erreur d'une réponse hors 2xx (clé refusée, débit, indisponibilité, paramètre refusé, autre refus avec le code de Stripe)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_stripe_v0_metadata($metadata: any) -> object {
    IF !type::is_object($metadata) { RETURN {}; };
    RETURN object::from_entries(array::map(object::entries($metadata), |$e| ["metadata[" + $e[0] + "]", <string> $e[1]]));
} COMMENT "Stripe : métadonnées d'un objet en champs de formulaire metadata[clé]" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_stripe_v0_list($p: object, $key: string) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_stripe_v0_error($p); };
    LET $data = $p.response.body.data;
    IF !type::is_array($data) { RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 }); };
    LET $page = { output: object::from_entries([[$key, $data]]) };
    RETURN fn::result_ok(IF $p.response.body.has_more = true AND array::len($data) > 0 { object::extend($page, { next: { starting_after: array::last($data).id } }) } ELSE { $page });
} COMMENT "Stripe : page d'une liste (objets sous la clé donnée ; page suivante par starting_after = identifiant du dernier objet si has_more)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_stripe_v0_list_query($p: object) -> object {
    LET $query = { limit: <string> $p.input.limit };
    RETURN IF $p.page.starting_after IS NONE { $query } ELSE { object::extend($query, { starting_after: $p.page.starting_after }) };
} COMMENT "Stripe : paramètres d'une liste (limit ; starting_after de la page suivante)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- account_get : essai et « qui suis-je »
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_stripe_v0_account_get_request($p: object) -> object {
    RETURN { method: "GET", path: ["account"], auth: "default" };
} COMMENT "Stripe GET /v1/account : construit la requête (aucune entrée)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_stripe_v0_account_get_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_stripe_v0_error($p); };
    LET $account = $p.response.body;
    RETURN fn::result_ok({ output: {
        account_id: $account.id,
        account_label: $account.settings.dashboard.display_name ?? $account.business_profile.name ?? $account.email,
        country: $account.country
    } });
} COMMENT "Stripe GET /v1/account : lit la réponse (identifiant du compte, nom affiché, pays)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- customer_list : lister les clients
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_stripe_v0_customer_list_request($p: object) -> object {
    LET $query = fn::connect_op_stripe_v0_list_query($p);
    RETURN {
        method: "GET",
        path: ["customers"],
        query: IF $p.input.email IS NONE { $query } ELSE { object::extend($query, { email: $p.input.email }) },
        auth: "default"
    };
} COMMENT "Stripe GET /v1/customers : construit la requête ({ input : limit, email ; page : { starting_after } })" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_stripe_v0_customer_list_response($p: object) -> object {
    RETURN fn::connect_op_stripe_v0_list($p, "customers");
} COMMENT "Stripe GET /v1/customers : lit la réponse (clients ; page suivante)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- payment_intent_list : lister les paiements
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_stripe_v0_payment_intent_list_request($p: object) -> object {
    LET $query = fn::connect_op_stripe_v0_list_query($p);
    RETURN {
        method: "GET",
        path: ["payment_intents"],
        query: IF $p.input.customer IS NONE { $query } ELSE { object::extend($query, { customer: $p.input.customer }) },
        auth: "default"
    };
} COMMENT "Stripe GET /v1/payment_intents : construit la requête ({ input : limit, customer ; page : { starting_after } })" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_stripe_v0_payment_intent_list_response($p: object) -> object {
    RETURN fn::connect_op_stripe_v0_list($p, "payment_intents");
} COMMENT "Stripe GET /v1/payment_intents : lit la réponse (paiements ; page suivante)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- customer_create : créer un client (écriture idempotente)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_stripe_v0_customer_create_request($p: object) -> object {
    LET $fields = object::from_entries(array::filter(object::entries({
        email: $p.input.email,
        name: $p.input.name,
        description: $p.input.description
    }), |$e| $e[1] IS NOT NONE));
    RETURN {
        method: "POST",
        path: ["customers"],
        body: { form: object::extend($fields, fn::connect_op_stripe_v0_metadata($p.input.metadata)) },
        auth: "default"
    };
} COMMENT "Stripe POST /v1/customers : construit la requête en formulaire ({ input : email, name, description, metadata })" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_stripe_v0_customer_create_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_stripe_v0_error($p); };
    LET $customer = $p.response.body;
    RETURN fn::result_ok({ output: { id: $customer.id, email: $customer.email, livemode: $customer.livemode } });
} COMMENT "Stripe POST /v1/customers : lit la réponse (identifiant du client, mode test ou réel)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- invoice_create : créer une facture brouillon (écriture idempotente)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_stripe_v0_invoice_create_request($p: object) -> object {
    LET $fields = {
        customer: $p.input.customer,
        auto_advance: "false",
        collection_method: "send_invoice",
        days_until_due: <string> $p.input.days_until_due
    };
    LET $described = IF $p.input.description IS NONE { $fields } ELSE { object::extend($fields, { description: $p.input.description }) };
    RETURN {
        method: "POST",
        path: ["invoices"],
        body: { form: object::extend($described, fn::connect_op_stripe_v0_metadata($p.input.metadata)) },
        auth: "default"
    };
} COMMENT "Stripe POST /v1/invoices : construit la requête d'une facture brouillon, jamais finalisée ni envoyée (auto_advance faux) ({ input : customer, description, days_until_due, metadata })" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_stripe_v0_invoice_create_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_stripe_v0_error($p); };
    LET $invoice = $p.response.body;
    RETURN fn::result_ok({ output: { id: $invoice.id, status: $invoice.status, customer: $invoice.customer, livemode: $invoice.livemode } });
} COMMENT "Stripe POST /v1/invoices : lit la réponse (identifiant, état draft, client, mode)" PERMISSIONS FULL;
