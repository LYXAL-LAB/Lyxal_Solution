-- ============================================================================
-- CONNECTEUR : shopify, fonctions propres (cas particuliers et aides)
-- MODULE     : lyxal_connect
-- ============================================================================
-- Shopify (API GraphQL d'administration, https://{shop}.myshopify.com/admin/api/2026-10) : le
-- service est déclaré (services/*.json, généré depuis le schéma d'introspection de Shopify,
-- erreurs du style graphql_errors). Ici, la seule opération dont la réponse ne se déclare pas :
--   * shop_whoami : essai et « qui suis-je » (compte extérieur = boutique), réponse réduite à
--     l'identifiant, au nom et au domaine myshopify.com de la boutique.
--
-- Documentation du fournisseur : https://shopify.dev/docs/api/admin-graphql/2026-10/queries/shop,
-- https://shopify.dev/docs/api/usage/limits (limite par coût, THROTTLED).
--
-- Fonctions pures seulement : ni écriture, ni lecture de table, ni http::*, ni secret
-- (liste blanche de ConnectorChecker, CONNECTORS.md).

-- ----------------------------------------------------------------------------
-- Aide : erreurs
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_shopify_v0_error($p: object) -> object {
    LET $language = $p.language ?? "fr";
    LET $status = $p.response.status;
    LET $errors = $p.response.body.errors;
    LET $code = IF type::is_array($errors) AND array::len($errors) > 0 AND type::is_object($errors[0]) { $errors[0].extensions.code } ELSE { NONE };
    LET $details = IF type::is_string($code) AND string::len($code) <= 64 { { status: $status, provider_code: $code } } ELSE { { status: $status } };
    IF $status = 429 OR $code = "THROTTLED" {
        LET $wait = $p.response.headers["retry-after"];
        RETURN fn::error_result("CONNECT_REMOTE_RATE_LIMITED", $language, IF type::is_string($wait) AND string::len($wait) <= 12 { object::extend($details, { retry_after: $wait }) } ELSE { $details });
    };
    IF $status = 401 OR $code = "UNAUTHENTICATED" { RETURN fn::error_result("CONNECT_REMOTE_AUTH_FAILED", $language, $details); };
    IF $code = "ACCESS_DENIED" { RETURN fn::error_result("CONNECT_SCOPE_MISSING", $language, $details); };
    IF $status >= 500 { RETURN fn::error_result("CONNECT_REMOTE_UNAVAILABLE", $language, $details); };
    RETURN fn::error_result("CONNECT_REMOTE_REJECTED", $language, $details);
} COMMENT "Shopify : erreur d'une réponse hors 2xx ou d'une réponse GraphQL à errors non vide (débit en 429 ou THROTTLED, avec l'attente de Retry-After ; jeton refusé en 401 ou UNAUTHENTICATED ; portée manquante ACCESS_DENIED ; indisponibilité ; autre refus ; code de Shopify errors[0].extensions.code quand il est rendu)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- shop_whoami : essai et « qui suis-je »
-- ----------------------------------------------------------------------------
-- Compte extérieur : identifiant global de la boutique (gid://shopify/Shop/…), libellé : nom de
-- la boutique, sinon son domaine myshopify.com ; jamais le propriétaire ni ses adresses.

DEFINE FUNCTION OVERWRITE fn::connect_op_shopify_v0_shop_whoami_request($p: object) -> object {
    RETURN {
        method: "POST",
        path: ["graphql.json"],
        body: { json: { query: "query LyxalShopWhoami { shop { id name myshopifyDomain } }", variables: {} } },
        auth: "default"
    };
} COMMENT "Shopify POST graphql.json (requête shop) : construit la requête (aucune entrée ; identifiant, nom et domaine de la boutique seulement)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_shopify_v0_shop_whoami_response($p: object) -> object {
    LET $errors = $p.response.body.errors;
    IF $p.response.status != 200 OR (type::is_array($errors) AND array::len($errors) > 0) { RETURN fn::connect_op_shopify_v0_error($p); };
    LET $shop = $p.response.body.data.shop;
    IF !type::is_object($shop) OR !type::is_string($shop.id) OR !string::starts_with($shop.id, "gid://shopify/Shop/") OR string::len($shop.id) > 64 {
        RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 });
    };
    LET $label = IF type::is_string($shop.name) AND string::len($shop.name) > 0 { string::slice($shop.name, 0, 200) }
        ELSE IF type::is_string($shop.myshopifyDomain) AND string::len($shop.myshopifyDomain) > 0 { string::slice($shop.myshopifyDomain, 0, 200) }
        ELSE { $shop.id };
    RETURN fn::result_ok({ output: { account_id: $shop.id, account_label: $label } });
} COMMENT "Shopify POST graphql.json (requête shop) : lit la réponse (identifiant global de la boutique, nom sinon domaine myshopify.com ; erreurs GraphQL lues par fn::connect_op_shopify_v0_error)" PERMISSIONS FULL;
