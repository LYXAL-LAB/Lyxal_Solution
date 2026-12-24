-- ============================================================================
-- CONNECTEUR : quickbooks, fonctions propres (cas particuliers et aides)
-- MODULE     : lyxal_connect
-- ============================================================================
-- API de comptabilité de QuickBooks Online (Intuit) : le service est déclaré (services/*.json,
-- écrit à la main depuis deux sources publiques d'Intuit sous licence Apache 2.0 : les schémas
-- XSD du SDK Java, https://github.com/intuit/QuickBooks-V3-Java-SDK, et les appels de la ligne
-- de commande officielle, https://github.com/intuit/intuit-cli-for-quickbooks). Ici, ce qui ne
-- se déclare pas :
--   * user_whoami : « qui suis-je » (OpenID Connect userinfo, servi par un autre hôte) ; seuls
--     l'identifiant et l'adresse électronique (libellé) de la personne sont rendus ;
--   * record_list : liste d'une sorte de fiche par le langage de requête de QuickBooks
--     (SELECT … STARTPOSITION … MAXRESULTS …), dont le texte se compose et dont la réponse
--     porte la liste sous le nom de la fiche.
--
-- Fonctions pures seulement : ni écriture, ni lecture de table, ni http::*, ni secret
-- (liste blanche de ConnectorChecker, CONNECTORS.md).

-- ----------------------------------------------------------------------------
-- Aide : erreurs
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_quickbooks_v0_error($p: object) -> object {
    LET $language = $p.language ?? "fr";
    LET $status = $p.response.status;
    LET $code = $p.response.body.Fault.Error[0].code;
    LET $details = IF fn::validation_required_string($code, 1, 64).valid { { status: $status, provider_code: $code } } ELSE { { status: $status } };
    IF $status = 429 {
        LET $wait = $p.response.headers["retry-after"];
        RETURN fn::error_result("CONNECT_REMOTE_RATE_LIMITED", $language, IF fn::validation_required_string($wait, 1, 12).valid { object::extend($details, { retry_after: $wait }) } ELSE { $details });
    };
    IF $status = 401 { RETURN fn::error_result("CONNECT_REMOTE_AUTH_FAILED", $language, $details); };
    IF $status >= 500 { RETURN fn::error_result("CONNECT_REMOTE_UNAVAILABLE", $language, $details); };
    RETURN fn::error_result("CONNECT_REMOTE_REJECTED", $language, $details);
} COMMENT "QuickBooks : erreur d'une réponse hors 200 (code Fault.Error[0].code d'Intuit quand il est rendu ; débit en 429 avec l'attente de Retry-After, jeton refusé, indisponibilité, autre refus)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- user_whoami : « qui suis-je »
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_quickbooks_v0_user_whoami_request($p: object) -> object {
    RETURN { method: "GET", url: "https://accounts.platform.intuit.com/v1/openid_connect/userinfo", auth: "default" };
} COMMENT "QuickBooks GET /v1/openid_connect/userinfo : construit la requête (aucune entrée)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_quickbooks_v0_user_whoami_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_quickbooks_v0_error($p); };
    LET $id = fn::validation_required_string($p.response.body.sub, 1, 128);
    IF !$id.valid { RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 }); };
    LET $name = fn::validation_required_string($p.response.body.email, 1, 200);
    RETURN fn::result_ok({ output: { account_id: $id.value, account_label: IF $name.valid { $name.value } ELSE { $id.value } } });
} COMMENT "QuickBooks GET /v1/openid_connect/userinfo : lit la réponse (identifiant de la personne Intuit, 1 à 128 caractères ; libellé : son adresse électronique, sinon l'identifiant ; aucun autre renseignement)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- record_list : lister ou chercher les fiches d'une sorte
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_quickbooks_v0_record_list_request($p: object) -> object {
    LET $where = IF $p.input.where IS NONE { "" } ELSE { string::concat(" WHERE ", $p.input.where) };
    LET $order = IF $p.input.order_by IS NONE { "" } ELSE { string::concat(" ORDERBY ", $p.input.order_by) };
    LET $start = $p.page.start_position ?? $p.input.start_position ?? 1;
    RETURN {
        method: "GET",
        path: ["query"],
        query: { query: string::concat("SELECT * FROM ", $p.input.entity, $where, $order, " STARTPOSITION ", <string> $start, " MAXRESULTS ", <string> ($p.input.limit ?? 100)) },
        headers: { accept: "application/json" },
        auth: "default"
    };
} COMMENT "QuickBooks : lister les fiches d'une sorte, requête GET /query (SELECT * FROM <sorte> WHERE … ORDERBY … STARTPOSITION … MAXRESULTS … ; la condition est celle de l'appelant, lecture seulement)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_quickbooks_v0_record_list_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_quickbooks_v0_error($p); };
    LET $found = $p.response.body.QueryResponse;
    LET $items = $found[$p.input.entity] ?? [];
    IF !type::is_object($found) OR !type::is_array($items) {
        RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 });
    };
    LET $count = array::len($items);
    IF $count < ($p.input.limit ?? 100) { RETURN fn::result_ok({ output: { records: $items } }); };
    RETURN fn::result_ok({ output: { records: $items }, next: { start_position: ($p.page.start_position ?? $p.input.start_position ?? 1) + $count } });
} COMMENT "QuickBooks : lister les fiches d'une sorte, réponse { records } (liste absente quand rien ne répond ; page suivante au rang suivant quand la page est pleine)" PERMISSIONS FULL;
