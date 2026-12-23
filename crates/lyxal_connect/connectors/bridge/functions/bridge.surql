-- ============================================================================
-- CONNECTEUR : bridge, fonctions propres (cas particuliers et aides)
-- MODULE     : lyxal_connect
-- ============================================================================
-- Bridge API (https://api.bridgeapi.io) : le service est déclaré (services/*.json, générés
-- depuis les blocs OpenAPI de la référence par scripts/connect/generate.py). Ici, ce qui ne se
-- déclare pas :
--   * réponses des listes : le service rend { resources, pagination: { next_uri } }, où
--     next_uri est l'adresse relative de la page suivante
--     (« /v3/aggregation/transactions?after=…&limit=50 »). Le style déclaré next_url demande une
--     adresse complète : la fonction de réponse de chaque liste la compose avec l'adresse du
--     service. La requête reste déclarée (pagination next_url : la page suivante est appelée à
--     l'adresse rendue ici, contrôlée par Rust contre les hôtes déclarés).
--
-- Documentation du fournisseur : https://docs.bridgeapi.io/reference (version 2025-01-15) et
-- https://docs.bridgeapi.io/docs/basics (pagination, erreurs, débit).
--
-- Fonctions pures seulement : ni écriture, ni lecture de table, ni http::*, ni secret
-- (liste blanche de ConnectorChecker, CONNECTORS.md).

-- ----------------------------------------------------------------------------
-- Aides : erreurs et réponse d'une liste
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_bridge_v0_error($p: object) -> object {
    LET $language = $p.language ?? "fr";
    LET $status = $p.response.status;
    LET $found = $p.response.body.errors[0].code;
    LET $details = IF type::is_string($found) AND string::len($found) <= 128 { { status: $status, provider_code: $found } } ELSE { { status: $status } };
    IF $status = 429 {
        LET $wait = $p.response.headers["retry-after"];
        RETURN fn::error_result("CONNECT_REMOTE_RATE_LIMITED", $language, IF type::is_string($wait) AND string::len($wait) <= 12 { object::extend($details, { retry_after: $wait }) } ELSE { $details });
    };
    IF $status >= 500 { RETURN fn::error_result("CONNECT_REMOTE_UNAVAILABLE", $language, $details); };
    IF $status = 401 { RETURN fn::error_result("CONNECT_REMOTE_AUTH_FAILED", $language, $details); };
    RETURN fn::error_result("CONNECT_REMOTE_REJECTED", $language, $details);
} COMMENT "Bridge : erreur d'une réponse hors 2xx d'une liste, comme le style déclaré des autres opérations (débit dépassé en 429 avec Retry-After, indisponibilité, identifiants ou jeton refusés en 401, autre refus ; code du service lu dans errors[0].code)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_bridge_v0_list_response($p: object, $key: string) -> object {
    LET $status = $p.response.status;
    IF $status < 200 OR $status >= 300 { RETURN fn::connect_op_bridge_v0_error($p); };
    LET $items = $p.response.body.resources;
    IF !type::is_array($items) {
        RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: $status });
    };
    LET $output = object::from_entries([[$key, $items]]);
    LET $uri = $p.response.body.pagination.next_uri;
    -- Suite : adresse relative du service (« /v3/… », 2 000 caractères au plus), rendue complète ;
    -- une adresse égale à celle de la page lue ne fait pas tourner l'appelant en rond
    IF type::is_string($uri) AND string::starts_with($uri, "/v3/") AND string::len($uri) <= 2000 {
        LET $url = "https://api.bridgeapi.io" + $uri;
        IF $url != $p.page.url { RETURN fn::result_ok({ output: $output, next: { url: $url } }); };
    };
    RETURN fn::result_ok({ output: $output });
} COMMENT "Bridge : réponse d'une liste (éléments de resources rendus sous la clé $key ; page suivante { url } composée de l'adresse du service et de l'adresse relative pagination.next_uri, absente si next_uri manque, n'est pas un chemin /v3/… ou n'avance pas ; corps sans liste resources refusé)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- Listes : une fonction de réponse par opération
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_bridge_v0_account_list_response($p: object) -> object {
    RETURN fn::connect_op_bridge_v0_list_response($p, "accounts");
} COMMENT "Bridge GET /v3/aggregation/accounts : lit la réponse ({ accounts }, page suivante par pagination.next_uri)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_bridge_v0_beneficiary_list_response($p: object) -> object {
    RETURN fn::connect_op_bridge_v0_list_response($p, "beneficiaries");
} COMMENT "Bridge GET /v3/payment/payment-account/beneficiaries : lit la réponse ({ beneficiaries }, page suivante par pagination.next_uri)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_bridge_v0_category_list_response($p: object) -> object {
    RETURN fn::connect_op_bridge_v0_list_response($p, "categories");
} COMMENT "Bridge GET /v3/aggregation/categories : lit la réponse ({ categories }, page suivante par pagination.next_uri)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_bridge_v0_item_list_response($p: object) -> object {
    RETURN fn::connect_op_bridge_v0_list_response($p, "items");
} COMMENT "Bridge GET /v3/aggregation/items : lit la réponse ({ items }, page suivante par pagination.next_uri)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_bridge_v0_payment_link_list_response($p: object) -> object {
    RETURN fn::connect_op_bridge_v0_list_response($p, "payment_links");
} COMMENT "Bridge GET /v3/payment/payment-links : lit la réponse ({ payment_links }, page suivante par pagination.next_uri)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_bridge_v0_payment_request_list_response($p: object) -> object {
    RETURN fn::connect_op_bridge_v0_list_response($p, "payment_requests");
} COMMENT "Bridge GET /v3/payment/payment-requests : lit la réponse ({ payment_requests }, page suivante par pagination.next_uri)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_bridge_v0_payout_list_response($p: object) -> object {
    RETURN fn::connect_op_bridge_v0_list_response($p, "payouts");
} COMMENT "Bridge GET /v3/payment/payment-account/payouts : lit la réponse ({ payouts }, page suivante par pagination.next_uri)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_bridge_v0_provider_list_response($p: object) -> object {
    RETURN fn::connect_op_bridge_v0_list_response($p, "providers");
} COMMENT "Bridge GET /v3/providers : lit la réponse ({ providers }, page suivante par pagination.next_uri)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_bridge_v0_refund_list_response($p: object) -> object {
    RETURN fn::connect_op_bridge_v0_list_response($p, "refunds");
} COMMENT "Bridge GET /v3/payment/payment-account/refunds : lit la réponse ({ refunds }, page suivante par pagination.next_uri)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_bridge_v0_stock_list_response($p: object) -> object {
    RETURN fn::connect_op_bridge_v0_list_response($p, "stocks");
} COMMENT "Bridge GET /v3/aggregation/stocks : lit la réponse ({ stocks }, page suivante par pagination.next_uri)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_bridge_v0_transaction_list_response($p: object) -> object {
    RETURN fn::connect_op_bridge_v0_list_response($p, "transactions");
} COMMENT "Bridge GET /v3/aggregation/transactions : lit la réponse ({ transactions }, page suivante par pagination.next_uri)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_bridge_v0_user_list_response($p: object) -> object {
    RETURN fn::connect_op_bridge_v0_list_response($p, "users");
} COMMENT "Bridge GET /v3/aggregation/users : lit la réponse ({ users }, page suivante par pagination.next_uri)" PERMISSIONS FULL;
