-- lyxal-test: assertions
-- Connecteur weezevent (lot C7 bis, événementiel) : connecteur entièrement déclaré (aucune
-- fonction propre) ; API WeezTicket (/ticket), WeezAccess (/access) et WeezPay (/pay/v2) du même
-- hôte, connexion d'application OAuth 2.0 sans portée, essai écrit à la main (service_check).
-- connecteurs: weezevent
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : en-tête, moyen, essai sans « qui suis-je », services et opérations déclarées
-- en tant que: runner
{
    LET $pkg = fn::test_connector_weezevent();
    LET $op = |$id: string| array::find($pkg.operations, |$o| $o.id = $id);
    RETURN $pkg.header.id = "weezevent" AND $pkg.header.base_url = "https://api.weezevent.com"
        AND $pkg.header.hosts == { exact: ["accounts.weezevent.com", "api.weezevent.com"], suffixes: [] }
        AND $pkg.header.categories == ["events"]
        AND $pkg.header.auth.kind == ["oauth2_client_credentials"]
        AND $pkg.header.auth[0].token_url = "https://accounts.weezevent.com/realms/accounts/protocol/openid-connect/token"
        AND $pkg.header.auth[0].client_auth = "client_secret_post" AND $pkg.header.auth[0].default_scopes == []
        AND $pkg.header.test.operation = "service_check" AND $pkg.header.whoami IS NONE AND $pkg.header.triggers IS NONE
        AND array::sort($pkg.header.services.id) == ["access", "pay_catalog", "pay_events", "pay_transactions", "pay_wallets", "ticket"]
        AND array::len($pkg.operations) = 122
        AND $pkg.operations.id CONTAINSALL ["ticket_event_list", "ticket_event_attendee_list", "ticket_event_order_list", "access_scan_list", "pay_wallet_list", "pay_top_up_create", "pay_transaction_list", "pay_transfer_create", "service_check"]
        -- Chaque opération appelle une des trois API ; aucune portée exigée
        AND array::all($pkg.operations, |$o| $o.http.path[0] INSIDE ["ticket", "access", "pay"] AND ($o.scopes IS NONE OR $o.scopes == []))
        AND ($op("pay_wallet_list")).pagination == { style: "link_header" }
        AND ($op("ticket_discount_code_list")).pagination == { style: "offset_limit", param: "offset", size: "input.limit" }
        AND ($op("pay_price_list")).output IS NONE
        AND array::len(array::filter($pkg.operations, |$o| $o.effect = "read")) = 57
        AND ($op("service_check")).input == { fields: {}, unknown_keys: "reject" }
        AND ($op("pay_wallet_get")).labels.fr = "Lire un porte-monnaie (WeezPay)";
};

-- test: opérations déclarées : essai, porte-monnaie, événements, entrées refusées, erreurs
-- en tant que: runner
{
    LET $op = |$id: string| array::find(fn::test_connector_weezevent().operations, |$o| $o.id = $id);
    LET $check = fn::connect_declared_request($op("service_check"), { input: {}, config: {}, account: {}, language: "fr" });
    LET $empty = fn::connect_declared_response($op("service_check"), { response: { status: 200, headers: {}, body: { count: 0, next: NONE, previous: NONE, results: [] } }, input: {}, language: "fr" });
    LET $wallet = fn::connect_declared_request($op("pay_wallet_get"), { input: { organization_id: 818075, wallet_id: 42 }, config: {}, account: {}, language: "fr" });
    LET $events = $op("ticket_event_list");
    LET $request = fn::connect_declared_request($events, { input: { organization_id: 818075, name: "Festival" }, config: {}, account: {}, language: "fr" });
    LET $list = fn::connect_declared_response($events, { response: { status: 200, headers: {}, body: [{ id: 2464005, name: "Festival" }] }, input: { organization_id: 818075 }, language: "fr" });
    LET $forbidden = fn::connect_declared_response($events, { response: { status: 403, headers: {}, body: {} }, input: { organization_id: 818075 }, language: "fr" });
    LET $expired = fn::connect_declared_response($events, { response: { status: 401, headers: {}, body: {} }, input: { organization_id: 818075 }, language: "fr" });
    RETURN $check.method = "GET" AND $check.path == ["ticket", "async-tasks", "actions"] AND $check.query.task_id = "00000000-0000-4000-8000-000000000000"
        AND $empty.ok AND $empty.data.output == { actions: [] }
        AND $wallet.method = "GET" AND $wallet.path == ["pay", "v2", "organizations", "818075", "wallets", "42"]
        AND fn::connect_input_check({ organization_id: 818075, wallet_id: 42 }, ($op("pay_wallet_get")).input).valid
        AND !fn::connect_input_check({ wallet_id: 42 }, ($op("pay_wallet_get")).input).valid
        AND !fn::connect_input_check({ organization_id: "abc", wallet_id: 42 }, ($op("pay_wallet_get")).input).valid
        AND $request.path == ["ticket", "organizations", "818075", "events"] AND $request.query.name = "Festival"
        AND $list.ok AND $list.data.output == [{ id: 2464005, name: "Festival" }]
        AND !$forbidden.ok AND $forbidden.error.code = "CONNECT_REMOTE_REJECTED"
        AND !$expired.ok AND $expired.error.code = "CONNECT_REMOTE_AUTH_FAILED";
};
