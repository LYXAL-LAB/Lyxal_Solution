-- ============================================================================
-- CONNECTEUR : odoo, fonctions propres (cas particuliers et aides)
-- MODULE     : lyxal_connect
-- ============================================================================
-- API JSON-2 d'Odoo (version 19 et suivantes), à l'adresse saisie par la personne :
-- POST /json/2/<modèle>/<méthode>, paramètres nommés dans un corps JSON. L'API est générique, sans
-- description lisible par machine : services/*.json est écrit à la main. Ici, ce qui ne se déclare
-- pas :
--   * requêtes sur les fiches : la page demandée part dans le corps (offset), le tri est complété
--     par « id » (sans tri total, deux pages peuvent rendre la même fiche et en sauter une autre),
--     et les champs qui portent un secret (jeton de portail d'un document, code d'une personne) ne
--     sont ni lus, ni cherchés, ni écrits ;
--   * user_whoami : essai et « qui suis-je ».
-- Base (config.database, facultative) : en-tête X-Odoo-Database, exigé par un serveur à plusieurs
-- bases.
--
-- Documentation du fournisseur :
-- https://www.odoo.com/documentation/19.0/developer/reference/external_api.html et
-- https://www.odoo.com/documentation/19.0/developer/reference/backend/orm.html.
--
-- Fonctions pures seulement : ni écriture, ni lecture de table, ni http::*, ni secret
-- (liste blanche de ConnectorChecker, CONNECTORS.md).

-- ----------------------------------------------------------------------------
-- Aides
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_odoo_v0_error($p: object) -> object {
    LET $language = $p.language ?? "fr";
    LET $status = $p.response.status;
    -- Nom de l'exception seulement : ni message, ni trace (données de la fiche, chemins du serveur)
    LET $name = fn::validation_required_string($p.response.body.name, 1, 128);
    LET $details = IF $name.valid { { status: $status, provider_code: $name.value } } ELSE { { status: $status } };
    IF $status = 429 {
        LET $wait = $p.response.headers["retry-after"];
        RETURN fn::error_result("CONNECT_REMOTE_RATE_LIMITED", $language, IF fn::validation_required_string($wait, 1, 12).valid { object::extend($details, { retry_after: $wait }) } ELSE { $details });
    };
    IF $status = 401 { RETURN fn::error_result("CONNECT_REMOTE_AUTH_FAILED", $language, $details); };
    IF $status >= 500 { RETURN fn::error_result("CONNECT_REMOTE_UNAVAILABLE", $language, $details); };
    RETURN fn::error_result("CONNECT_REMOTE_REJECTED", $language, $details);
} COMMENT "Odoo : erreur d'une réponse hors 2xx (nom de l'exception ; ni message ni trace ; débit en 429 avec l'attente de Retry-After, clé refusée, indisponibilité, autre refus)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_odoo_v0_allowed($names: array) -> bool {
    RETURN array::all($names, |$name| !type::is_string($name) OR !fn::validation_regex($name, "(?i)(?:token|passw|secret|api_?key|private_key|certificate|signup_url|access_url|(?:^|\\.)pin$)").valid);
} COMMENT "Odoo : vrai si aucun nom de champ ($names, chemins à points compris) ne désigne un secret (jeton, mot de passe, clé, certificat, lien de portail ou d'inscription, code d'une personne)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_odoo_v0_records_request($p: object, $method: string, $body: object, $names: array) -> object {
    LET $domain = $p.input.domain ?? [];
    -- Une condition du domaine est [champ, opérateur, valeur] ; les autres termes sont &, | et !
    LET $terms = array::filter($domain, |$term| type::is_array($term));
    -- « any » porte un domaine imbriqué, dont les champs ne seraient pas contrôlés : refusé
    LET $sound = fn::connect_op_odoo_v0_allowed(array::concat($names, array::map($terms, |$term| $term[0])))
        AND array::all($terms, |$term| fn::validation_forbidden_values($term[1], ["any", "not any", "any!", "not any!"], false, true).valid);
    LET $context = fn::connect_op_odoo_v0_compact({
        lang: $p.input.lang,
        allowed_company_ids: $p.input.company_ids,
        active_test: IF $p.input.include_archived = true { false } ELSE { NONE }
    });
    LET $database = $p.config.database;
    RETURN {
        method: "POST",
        -- Champ refusé : segment absent, requête refusée par Rust (CONNECT_REQUEST_INVALID)
        path: ["json", "2", $p.input.model, IF $sound { $method } ELSE { NONE }],
        headers: IF $database IS NONE { {} } ELSE { { "x-odoo-database": fn::validation_regex($database, "^[A-Za-z0-9][A-Za-z0-9_.-]{0,62}$").value } },
        body: { json: fn::connect_op_odoo_v0_compact(object::extend($body, { context: IF object::is_empty($context) { NONE } ELSE { $context } })) },
        auth: "default"
    };
} COMMENT "Odoo : requête sur les fiches du modèle de l'appel ($method : méthode, $body : paramètres nommés, $names : champs lus ou écrits) avec le contexte (langue, sociétés, fiches archivées) et la base de la connexion ; un champ qui porte un secret, dans $names ou dans le domaine de recherche, et un domaine imbriqué (any) sont refusés (rien n'est envoyé)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_odoo_v0_compact($values: object) -> object {
    RETURN object::from_entries(array::filter(object::entries($values), |$e| $e[1] IS NOT NONE));
} COMMENT "Odoo : objet sans ses champs absents" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- user_whoami : essai et « qui suis-je »
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_odoo_v0_user_whoami_request($p: object) -> object {
    RETURN fn::connect_op_odoo_v0_records_request({ input: { model: "res.users" }, config: $p.config }, "context_get", {}, []);
} COMMENT "Odoo res.users/context_get : construit la requête (sans paramètre)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_odoo_v0_user_whoami_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_odoo_v0_error($p); };
    LET $uid = fn::validation_integer($p.response.body.uid);
    IF !$uid.valid OR $uid.value < 1 { RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 }); };
    LET $id = <string> $uid.value;
    RETURN fn::result_ok({ output: { account_id: $id, account_label: string::concat("Odoo #", $id) } });
} COMMENT "Odoo res.users/context_get : lit la réponse (identifiant de la personne à qui appartient la clé ; son nom n'est pas rendu par cette lecture)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- Fiches
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_odoo_v0_record_list_request($p: object) -> object {
    -- Le tri est contrôlé comme les champs lus : l'ordre des fiches ferait deviner un secret
    RETURN fn::connect_op_odoo_v0_records_request($p, "search_read", {
        domain: $p.input.domain,
        fields: $p.input.fields,
        order: IF $p.input.order IS NONE { "id" } ELSE { string::concat($p.input.order, ", id") },
        limit: $p.input.limit,
        offset: $p.page.offset ?? 0
    }, array::concat($p.input.fields, string::words(string::replace($p.input.order ?? "", ",", " "))));
} COMMENT "Odoo search_read : construit la requête (domaine, champs, tri complété par id, taille, décalage de la page)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_odoo_v0_record_get_request($p: object) -> object {
    RETURN fn::connect_op_odoo_v0_records_request($p, "read", { ids: $p.input.ids, fields: $p.input.fields }, $p.input.fields);
} COMMENT "Odoo read : construit la requête (identifiants et champs)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_odoo_v0_record_count_request($p: object) -> object {
    RETURN fn::connect_op_odoo_v0_records_request($p, "search_count", { domain: $p.input.domain }, []);
} COMMENT "Odoo search_count : construit la requête (domaine)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_odoo_v0_record_name_search_request($p: object) -> object {
    RETURN fn::connect_op_odoo_v0_records_request($p, "name_search", { name: $p.input.name, domain: $p.input.domain, limit: $p.input.limit }, []);
} COMMENT "Odoo name_search : construit la requête (nom cherché, domaine, nombre de noms)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_odoo_v0_record_create_request($p: object) -> object {
    RETURN fn::connect_op_odoo_v0_records_request($p, "create", { vals_list: $p.input.records }, array::flatten(array::map($p.input.records, |$record| object::keys($record))));
} COMMENT "Odoo create : construit la requête (valeurs de chaque fiche)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_odoo_v0_record_update_request($p: object) -> object {
    RETURN fn::connect_op_odoo_v0_records_request($p, "write", { ids: $p.input.ids, vals: $p.input.values }, object::keys($p.input.values));
} COMMENT "Odoo write : construit la requête (identifiants et valeurs)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_odoo_v0_record_delete_request($p: object) -> object {
    RETURN fn::connect_op_odoo_v0_records_request($p, "unlink", { ids: $p.input.ids }, []);
} COMMENT "Odoo unlink : construit la requête (identifiants)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_odoo_v0_field_list_request($p: object) -> object {
    RETURN fn::connect_op_odoo_v0_records_request($p, "fields_get", { attributes: ["string", "type", "required", "readonly", "relation", "selection", "help"] }, []);
} COMMENT "Odoo fields_get : construit la requête (libellé, type, obligation, lecture seule, modèle lié, choix et aide de chaque champ)" PERMISSIONS FULL;
