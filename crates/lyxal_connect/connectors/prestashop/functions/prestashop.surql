-- ============================================================================
-- CONNECTEUR : prestashop, fonctions propres (cas particuliers et aides)
-- MODULE     : lyxal_connect
-- ============================================================================
-- Opérations déclarées de l'Admin API : services/*.json (générées, generate.toml). Ici, ce qui ne se
-- déclare pas :
--   * client_whoami : « qui suis-je » et essai de l'Admin API (GET /admin-api/api-clients/infos) :
--     l'accès à l'API est le compte ; ses portées ne sont pas recopiées ;
--   * webservice_access_get, webservice_record_list : webservice en lecture, clé en Basic,
--     réponse demandée en JSON (output_format=JSON). La page part dans un seul paramètre
--     (limit=départ,nombre), les filtres sont nommés par l'appelant (filter[champ]), la liste vide
--     est rendue [] et non sous le nom de la ressource.
-- Le webservice répond aussi 401 quand la clé est bonne mais n'a pas la permission demandée
-- (code 26) : c'est un refus, jamais une clé à refaire.
--
-- Documentation du fournisseur : https://devdocs.prestashop-project.org/9/admin-api/ et
-- https://devdocs.prestashop-project.org/9/webservice/cheat-sheet/.
--
-- Fonctions pures seulement : ni écriture, ni lecture de table, ni http::*, ni secret
-- (liste blanche de ConnectorChecker, CONNECTORS.md).

-- ----------------------------------------------------------------------------
-- Aide
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_prestashop_v0_error($p: object) -> object {
    LET $language = $p.language ?? "fr";
    LET $status = $p.response.status;
    -- Webservice : { errors: [{ code, message }] } ; le message n'est jamais recopié
    LET $code = fn::validation_integer($p.response.body.errors[0].code);
    LET $details = IF $code.valid { { status: $status, provider_code: <string> $code.value } } ELSE { { status: $status } };
    IF $status = 429 {
        LET $wait = $p.response.headers["retry-after"];
        RETURN fn::error_result("CONNECT_REMOTE_RATE_LIMITED", $language, IF fn::validation_required_string($wait, 1, 12).valid { object::extend($details, { retry_after: $wait }) } ELSE { $details });
    };
    IF $status = 401 AND $code.value != 26 { RETURN fn::error_result("CONNECT_REMOTE_AUTH_FAILED", $language, $details); };
    IF $status >= 500 { RETURN fn::error_result("CONNECT_REMOTE_UNAVAILABLE", $language, $details); };
    RETURN fn::error_result("CONNECT_REMOTE_REJECTED", $language, $details);
} COMMENT "PrestaShop : erreur d'une réponse hors 2xx (code du webservice ; débit en 429 avec l'attente de Retry-After, clé refusée, indisponibilité, autre refus dont la permission absente, code 26 rendu en 401)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- client_whoami : essai et « qui suis-je » de l'Admin API
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_prestashop_v0_client_whoami_request($p: object) -> object {
    RETURN { method: "GET", path: ["admin-api", "api-clients", "infos"], auth: "bearer" };
} COMMENT "PrestaShop api-clients/infos : construit la requête (sans paramètre)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_prestashop_v0_client_whoami_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_prestashop_v0_error($p); };
    LET $id = fn::validation_required_string($p.response.body.clientId, 1, 255);
    IF !$id.valid { RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 }); };
    LET $name = fn::validation_required_string($p.response.body.clientName, 1, 255);
    RETURN fn::result_ok({ output: { account_id: $id.value, account_label: IF $name.valid { $name.value } ELSE { $id.value } } });
} COMMENT "PrestaShop api-clients/infos : lit la réponse (identifiant et nom de l'accès à l'API)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- Webservice en lecture
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_prestashop_v0_webservice_access_get_request($p: object) -> object {
    RETURN { method: "GET", path: ["api"], query: { output_format: "JSON" }, auth: "basic" };
} COMMENT "PrestaShop webservice, racine : construit la requête (réponse en JSON)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_prestashop_v0_webservice_access_get_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_prestashop_v0_error($p); };
    IF !fn::validation_array_of_strings($p.response.body, true).valid { RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 }); };
    RETURN fn::result_ok({ output: { resources: $p.response.body } });
} COMMENT "PrestaShop webservice, racine : lit la réponse (noms des ressources ouvertes à la clé)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_prestashop_v0_webservice_record_list_request($p: object) -> object {
    LET $filters = object::entries($p.input.filters ?? {});
    -- Champs lus, cherchés ou triés : noms simples, jamais un secret (mot de passe, clé de sécurité)
    LET $names = array::concat(array::map($filters, |$f| $f[0]), $p.input.fields ?? [], $p.input.sort ?? []);
    LET $sound = array::all($names, |$name| fn::validation_regex($name, "^[a-z][a-z0-9_]{0,63}(?:_ASC|_DESC)?$").valid AND !fn::validation_regex($name, "passw|secure_key|token").valid);
    LET $optional = {
        language: IF $p.input.language_id IS NONE { NONE } ELSE { <string> $p.input.language_id },
        id_shop: IF $p.input.shop_id IS NONE { NONE } ELSE { <string> $p.input.shop_id }
    };
    RETURN {
        method: "GET",
        -- Champ refusé : segment absent, requête refusée par Rust (CONNECT_REQUEST_INVALID)
        path: ["api", IF $sound { $p.input.resource } ELSE { NONE }],
        query: object::extend(object::from_entries(array::filter(object::entries($optional), |$e| $e[1] IS NOT NONE)), object::extend(object::from_entries(array::map($filters, |$f| [string::concat("filter[", $f[0], "]"), $f[1]])), {
            output_format: "JSON",
            -- Dates de création et de modification admises dans les filtres et le tri
            date: "1",
            -- Tri complété par id : sans tri total, deux pages peuvent rendre la même fiche
            display: IF $p.input.fields IS NONE { "full" } ELSE { string::concat("[", array::join($p.input.fields, ","), "]") },
            sort: string::concat("[", array::join(IF array::any($p.input.sort ?? [], |$s| $s IN ["id_ASC", "id_DESC"]) { $p.input.sort } ELSE { array::concat($p.input.sort ?? [], ["id_ASC"]) }, ","), "]"),
            limit: string::concat(<string> ($p.page.offset ?? 0), ",", <string> $p.input.limit)
        })),
        auth: "basic"
    };
} COMMENT "PrestaShop webservice, liste d'une ressource : construit la requête (champs, filtres, tri, langue, boutique, départ et taille de la page) ; un champ mal nommé ou qui porte un secret est refusé (rien n'est envoyé)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_prestashop_v0_webservice_record_list_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_prestashop_v0_error($p); };
    LET $body = $p.response.body;
    -- Liste vide : [] ; sinon un objet d'une seule clé, la ressource (order_slips pour order_slip)
    LET $records = IF type::is_array($body) { $body } ELSE IF type::is_object($body) AND $body.errors IS NONE AND object::len($body) = 1 { object::values($body)[0] } ELSE { NONE };
    IF !type::is_array($records) OR (type::is_array($body) AND array::len($body) > 0) { RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 }); };
    LET $output = { records: $records };
    IF array::len($records) < $p.input.limit { RETURN fn::result_ok({ output: $output }); };
    RETURN fn::result_ok({ output: $output, next: { offset: ($p.page.offset ?? 0) + array::len($records) } });
} COMMENT "PrestaShop webservice, liste d'une ressource : lit la réponse (fiches ; page suivante tant que la page est pleine ; liste vide rendue [] ; erreurs rendues dans un 200 refusées)" PERMISSIONS FULL;
