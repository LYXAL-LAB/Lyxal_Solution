-- lyxal-test: assertions
-- Connecteur helloasso (lot C6, banque et paiement) : connecteur entièrement déclaré (aucune
-- fonction propre) ; API v5 de HelloAsso, connexion d'application ou OAuth 2.0 par code avec PKCE,
-- listes { data, pagination } par pages comptées depuis 1, recherches de l'annuaire par POST et
-- associations d'un partenaire suivies par jeton jusqu'à la page vide (stop_on_empty, lot F1),
-- notifications signées (x-ha-signature, secret saisi).
-- connecteurs: helloasso
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : en-tête, moyens, essai sans « qui suis-je », opérations déclarées
-- en tant que: runner
{
    LET $pkg = fn::test_connector_helloasso();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    RETURN $pkg.header.id = "helloasso" AND $pkg.header.base_url = "https://{environment.api}/v5"
        -- Production par défaut ; environnement de test : hôtes écrits dans le paquet
        AND $pkg.header.address_labels.environment == { source: "config", default: "production", hosts: { production: { api: "api.helloasso.com", oauth: "auth.helloasso.com" }, sandbox: { api: "api.helloasso-sandbox.com", oauth: "auth.helloasso-sandbox.com" } } }
        AND $pkg.header.hosts == { exact: ["api.helloasso-sandbox.com", "api.helloasso.com", "auth.helloasso-sandbox.com", "auth.helloasso.com"], suffixes: [] }
        AND $pkg.header.auth.kind == ["oauth2_client_credentials", "oauth2_code"]
        AND $pkg.header.auth[0].token_url = "https://{environment.api}/oauth2/token" AND $pkg.header.auth[0].client_auth = "client_secret_post"
        AND $pkg.header.auth[1].authorize_url = "https://{environment.oauth}/authorize" AND $pkg.header.auth[1].pkce = "S256"
        AND $pkg.header.auth[1].token_fields == { account_id: "/organization_slug", account_label: "/organization_slug" }
        AND $pkg.header.test.operation = "organization_category_list" AND $pkg.header.whoami IS NONE
        AND array::len($pkg.operations) = 32
        AND $pkg.operations.id CONTAINSALL ["checkout_intent_create", "checkout_intent_get", "form_list", "form_get", "order_list", "order_get", "order_cancel", "item_list", "payment_list", "payment_get", "organization_get", "directory_organization_search", "partner_organization_list"]
        AND !($pkg.operations.id CONTAINSANY ["payment_refund", "partner_get", "partner_notification_update"])
        AND array::all($pkg.operations, |$o| $o.http.base_url IS NONE)
        AND ($op("payment_list")).pagination == { style: "page_number", param: "pageIndex", start: 1 }
        AND ($op("item_list")).pagination == { style: "page_number", param: "pageIndex", start: 1 }
        AND ($op("directory_organization_search")).pagination == { style: "cursor_param", param: "continuationToken", next: "/pagination/continuationToken", stop_on_empty: true } AND ($op("directory_organization_search")).effect = "read"
        AND ($op("directory_form_search")).pagination == ($op("directory_organization_search")).pagination AND ($op("partner_organization_list")).pagination == ($op("directory_organization_search")).pagination
        AND ($op("directory_organization_search")).output == { pointer: "/data", key: "organizations" }
        AND $pkg.header.triggers == [{ id: "notifications", kind: "webhook_manual", verification: "hmac", signature: { header: "x-ha-signature" }, secret: "supplied", event_type: "/eventType", labels: { name: "connect.helloasso.notifications" } }]
        AND fn::connect_trigger_problems($pkg.header.triggers[0]) == []
        AND ($op("order_cancel")).effect = "write";
};

-- test: opérations déclarées : paiements d'une association par pages, annuaire, paiement Checkout, erreurs
-- en tant que: runner
{
    LET $op = |$id: string| array::find(fn::test_connector_helloasso().operations, |$o| $o.id = $id);
    LET $list = $op("payment_list");
    LET $entries = { organization_slug: "association-exemple", page_size: 2 };
    LET $request = fn::connect_declared_request($list, { input: $entries, config: {}, account: {}, language: "fr" });
    LET $more = fn::connect_declared_response($list, { response: { status: 200, headers: {}, body: { data: [{ id: 1 }, { id: 2 }], pagination: { pageSize: 2, pageIndex: 1, continuationToken: "suite" } } }, input: $entries, language: "fr" });
    LET $second = fn::connect_declared_request($list, { input: $entries, config: {}, account: {}, page: $more.data.next, language: "fr" });
    LET $last = fn::connect_declared_response($list, { response: { status: 200, headers: {}, body: { data: [], pagination: { pageSize: 2, pageIndex: 2, continuationToken: "suite" } } }, input: $entries, page: $more.data.next, language: "fr" });
    LET $search = $op("directory_organization_search");
    LET $found = fn::connect_declared_response($search, { response: { status: 200, headers: {}, body: { data: [{ name: "Association exemple" }], pagination: { continuationToken: "suite" } } }, input: { name: "exemple" }, language: "fr" });
    LET $searched = fn::connect_declared_request($search, { input: { name: "exemple", page_size: 5 }, config: {}, account: {}, language: "fr" });
    LET $followed = fn::connect_declared_request($search, { input: { name: "exemple", page_size: 5 }, config: {}, account: {}, page: $found.data.next, language: "fr" });
    -- Fin de liste : page vide, le service rend pourtant encore un jeton
    LET $ended = fn::connect_declared_response($search, { response: { status: 200, headers: {}, body: { data: [], pagination: { continuationToken: "suite" } } }, input: { name: "exemple" }, page: $found.data.next, language: "fr" });
    LET $intent = { organization_slug: "association-exemple", total_amount: 1000, initial_amount: 1000, item_name: "Adhésion", back_url: "https://exemple.test/retour", error_url: "https://exemple.test/erreur", return_url: "https://exemple.test/merci", contains_donation: false };
    LET $create = fn::connect_declared_request($op("checkout_intent_create"), { input: $intent, config: {}, account: {}, language: "fr" });
    LET $refused = fn::connect_declared_response($op("payment_get"), { response: { status: 403, headers: {}, body: {} }, input: {}, language: "fr" });
    LET $limited = fn::connect_declared_response($op("payment_get"), { response: { status: 429, headers: {}, body: {} }, input: {}, language: "fr" });
    RETURN $request.method = "GET" AND $request.path == ["organizations", "association-exemple", "payments"] AND $request.query.pageSize = "2"
        AND fn::connect_input_check($entries, $list.input).valid
        AND !fn::connect_input_check({ page_size: 2 }, $list.input).valid
        AND $more.ok AND $more.data.output == { payments: [{ id: 1 }, { id: 2 }] } AND $more.data.next IS NOT NONE
        AND $second.query.pageIndex = "2"
        AND $last.ok AND $last.data.next IS NONE
        AND $found.ok AND $found.data.next == { continuationToken: "suite" } AND $found.data.output == { organizations: [{ name: "Association exemple" }] }
        AND $followed.method = "POST" AND $followed.query.continuationToken = "suite" AND $followed.query.pageSize = "5" AND $followed.body.json.name = "exemple"
        AND $ended.ok AND $ended.data.output == { organizations: [] } AND $ended.data.next IS NONE
        AND $searched.method = "POST" AND $searched.path == ["directory", "organizations"] AND $searched.query.pageSize = "5" AND $searched.body.json.name = "exemple"
        AND fn::connect_input_check($intent, ($op("checkout_intent_create")).input).valid
        AND $create.method = "POST" AND $create.path == ["organizations", "association-exemple", "checkout-intents"] AND $create.body.json.totalAmount = 1000 AND $create.body.json.containsDonation = false
        AND !$refused.ok
        AND $limited.error.code = "CONNECT_REMOTE_RATE_LIMITED";
};
