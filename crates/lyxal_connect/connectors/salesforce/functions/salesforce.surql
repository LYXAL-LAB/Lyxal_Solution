-- ============================================================================
-- CONNECTEUR : salesforce, fonctions propres (cas particuliers et aides)
-- MODULE     : lyxal_connect
-- ============================================================================
-- API REST de Salesforce (v67.0), à l'adresse de l'organisation rendue par le point de jeton.
-- L'API est générique (objets et champs de chaque organisation), sans description lisible par
-- machine : services/*.json est écrit à la main. Ici, les requêtes où l'appelant nomme des champs.
--
-- Secrets : certains champs en portent un (OauthToken.AccessToken, TwoFactorInfo.SharedSecret,
-- AuthProvider.ConsumerSecret, ContentDistribution.Password et ses liens publics, champ
-- personnalisé Mot_de_passe_Password__c…). Un alias SOQL ou un filtre échapperait à un retrait
-- dans la réponse. Donc : tout champ lu, cherché, trié, filtré ou écrit est nommé par l'appel
-- (jamais FIELDS(ALL)), et un nom qui désigne un secret est refusé avant l'envoi.
--
-- Documentation du fournisseur :
-- https://developer.salesforce.com/docs/atlas.en-us.api_rest.meta/api_rest/ (API REST) et
-- https://developer.salesforce.com/docs/atlas.en-us.object_reference.meta/object_reference/ (objets).
--
-- Fonctions pures seulement : ni écriture, ni lecture de table, ni http::*, ni secret
-- (liste blanche de ConnectorChecker, CONNECTORS.md).

-- ----------------------------------------------------------------------------
-- Aides
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_salesforce_v0_compact($values: object) -> object {
    RETURN object::from_entries(array::filter(object::entries($values), |$e| $e[1] IS NOT NONE));
} COMMENT "Salesforce : objet sans ses champs absents" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_salesforce_v0_allowed($texts: array) -> bool {
    -- Contenu des textes SOQL ('…', \' compris) retiré : il ne nomme aucun champ
    LET $bare = array::map(array::filter($texts, |$t| $t IS NOT NONE), |$t| string::replace(<string> $t, <regex> "'(?:[^'\\\\]|\\\\.)*'", " 0 "));
    RETURN array::all($bare, |$t| !string::contains($t, "'") AND !fn::validation_regex($t, "(?i)(?:token|secret|passw|credential|api_?key|private_?key|consumer_?key|session_?(?:key|id)|card_?number|access_?code|verification_?code|two_?factor|temp_?code|log_?file|public_?url|download_?url|invitation_?link|signature_?url|recording_?url|\\bfile_?url|\\bfields\\s*\\()").valid);
} COMMENT "Salesforce : vrai si aucun des textes ($texts : noms d'objets et de champs, clauses SOQL) ne désigne un secret (jeton, mot de passe, clé, code, numéro de carte, lien public ou personnel, journal des sessions) ni FIELDS(…), hors du contenu des textes entre apostrophes ; faux aussi quand une apostrophe reste ouverte" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_salesforce_v0_names($record: object) -> array {
    -- Une valeur peut être la fiche liée par son identifiant externe ({ Owner: { Code__c: "7" } })
    RETURN array::flatten(array::map(object::entries($record), |$e| IF type::is_object($e[1]) { array::concat([$e[0]], object::keys($e[1])) } ELSE { [$e[0]] }));
} COMMENT "Salesforce : noms des champs écrits par une fiche, ceux d'une fiche liée compris" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_salesforce_v0_flat($record: object) -> bool {
    -- « attributes » choisirait l'objet écrit, une liste écrirait des fiches enfants ; une fiche
    -- liée n'est que désignée, par un seul identifiant externe
    RETURN array::all(object::keys($record), |$k| string::lowercase($k) != "attributes")
        AND array::all(object::values($record), |$v| !type::is_array($v) AND (!type::is_object($v)
            OR (array::len(object::keys($v)) = 1 AND string::lowercase(object::keys($v)[0]) NOT IN ["attributes", "records"] AND !type::is_array(object::values($v)[0]) AND !type::is_object(object::values($v)[0]))));
} COMMENT "Salesforce : vrai si la fiche n'écrit qu'elle-même : valeurs simples, ou fiche liée désignée par un seul identifiant externe ; ni attributes, ni liste, ni fiche imbriquée" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_salesforce_v0_request($method: string, $path: array, $sound: bool, $parts: object) -> object {
    RETURN object::extend({
        method: $method,
        -- Nom refusé : segment absent, requête refusée par Rust (CONNECT_REQUEST_INVALID)
        path: array::concat(["v67.0"], IF $sound { $path } ELSE { [NONE] }),
        auth: "default"
    }, fn::connect_op_salesforce_v0_compact($parts));
} COMMENT "Salesforce : requête ($path : segments après la version, $parts : query, headers, body) ; $sound faux : requête que Rust refuse" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_salesforce_v0_write($p: object, $method: string, $path: array, $query: option<object>) -> object {
    LET $record = $p.input.record;
    LET $sound = fn::connect_op_salesforce_v0_flat($record) AND fn::connect_op_salesforce_v0_allowed(array::concat([$p.input.external_id_field], fn::connect_op_salesforce_v0_names($record)));
    RETURN fn::connect_op_salesforce_v0_request($method, $path, $sound, { query: $query, body: { json: $record } });
} COMMENT "Salesforce : écriture d'une fiche ($p.input.record)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_salesforce_v0_collection($p: object, $method: string, $path: array) -> object {
    LET $records = $p.input.records;
    LET $sound = array::all($records, |$r| fn::connect_op_salesforce_v0_flat($r))
        AND fn::connect_op_salesforce_v0_allowed(array::concat([$p.input.external_id_field], array::flatten(array::map($records, |$r| fn::connect_op_salesforce_v0_names($r)))));
    LET $type = { type: $p.input.object };
    -- allOrNone : tout ou rien, donc un succès partiel n'existe pas
    RETURN fn::connect_op_salesforce_v0_request($method, $path, $sound, { body: { json: { allOrNone: true, records: array::map($records, |$r| object::extend($r, { attributes: $type })) } } });
} COMMENT "Salesforce : écriture de plusieurs fiches d'un même objet, tout ou rien" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_salesforce_v0_record_count_list_request($p: object) -> object {
    RETURN fn::connect_op_salesforce_v0_request("GET", ["limits", "recordCount"], true, { query: { sObjects: array::join($p.input.objects, ",") } });
} COMMENT "Salesforce GET limits/recordCount : construit la requête (objets séparés par des virgules)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- Fiches
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_salesforce_v0_record_get_request($p: object) -> object {
    RETURN fn::connect_op_salesforce_v0_request("GET", ["sobjects", $p.input.object, $p.input.id], fn::connect_op_salesforce_v0_allowed(array::concat([$p.input.object], $p.input.fields)), { query: { fields: array::join($p.input.fields, ",") } });
} COMMENT "Salesforce GET sobjects/<objet>/<id> : construit la requête (champs nommés)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_salesforce_v0_records_get_request($p: object) -> object {
    RETURN fn::connect_op_salesforce_v0_request("POST", ["composite", "sobjects", $p.input.object], fn::connect_op_salesforce_v0_allowed(array::concat([$p.input.object], $p.input.fields)), { body: { json: { ids: $p.input.ids, fields: $p.input.fields } } });
} COMMENT "Salesforce POST composite/sobjects/<objet> : construit la lecture de plusieurs fiches (champs nommés)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_salesforce_v0_related_record_list_request($p: object) -> object {
    IF $p.page.url IS NOT NONE { RETURN { method: "GET", url: $p.page.url, auth: "default" }; };
    RETURN fn::connect_op_salesforce_v0_request("GET", ["sobjects", $p.input.object, $p.input.id, $p.input.relationship], fn::connect_op_salesforce_v0_allowed(array::concat([$p.input.object, $p.input.relationship], $p.input.fields)), { query: { fields: array::join($p.input.fields, ",") } });
} COMMENT "Salesforce GET sobjects/<objet>/<id>/<relation> : construit la requête (champs nommés), ou celle de la page suivante" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_salesforce_v0_record_create_request($p: object) -> object {
    RETURN fn::connect_op_salesforce_v0_write($p, "POST", ["sobjects", $p.input.object], NONE);
} COMMENT "Salesforce POST sobjects/<objet> : construit la requête" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_salesforce_v0_record_update_request($p: object) -> object {
    RETURN fn::connect_op_salesforce_v0_write($p, "PATCH", ["sobjects", $p.input.object, $p.input.id], NONE);
} COMMENT "Salesforce PATCH sobjects/<objet>/<id> : construit la requête" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_salesforce_v0_record_upsert_request($p: object) -> object {
    RETURN fn::connect_op_salesforce_v0_write($p, "PATCH", ["sobjects", $p.input.object, $p.input.external_id_field, $p.input.external_id], IF $p.input.update_only = true { { updateOnly: "true" } } ELSE { NONE });
} COMMENT "Salesforce PATCH sobjects/<objet>/<champ externe>/<valeur> : construit la requête (updateOnly : ne crée pas)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_salesforce_v0_records_create_request($p: object) -> object {
    RETURN fn::connect_op_salesforce_v0_collection($p, "POST", ["composite", "sobjects"]);
} COMMENT "Salesforce POST composite/sobjects : construit la requête" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_salesforce_v0_records_update_request($p: object) -> object {
    RETURN fn::connect_op_salesforce_v0_collection($p, "PATCH", ["composite", "sobjects"]);
} COMMENT "Salesforce PATCH composite/sobjects : construit la requête (id dans chaque fiche)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_salesforce_v0_records_upsert_request($p: object) -> object {
    RETURN fn::connect_op_salesforce_v0_collection($p, "PATCH", ["composite", "sobjects", $p.input.object, $p.input.external_id_field]);
} COMMENT "Salesforce PATCH composite/sobjects/<objet>/<champ externe> : construit la requête" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- Requêtes et recherche
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_salesforce_v0_soql($p: object, $resource: string) -> object {
    LET $size = $p.input.batch_size;
    LET $headers = IF $size IS NONE { {} } ELSE { { "sforce-query-options": string::concat("batchSize=", <string> $size) } };
    IF $p.page.url IS NOT NONE { RETURN { method: "GET", url: $p.page.url, headers: $headers, auth: "default" }; };
    LET $query = $p.input.query;
    LET $bare = string::replace($query, <regex> "'(?:[^'\\\\]|\\\\.)*'", " 0 ");
    -- Lecture seule : SELECT, sans verrou (FOR UPDATE) ni trace laissée (FOR VIEW, FOR REFERENCE,
    -- UPDATE TRACKING, UPDATE VIEWSTAT)
    LET $reads = fn::validation_regex($bare, "(?i)^\\s*select\\s").valid
        AND !fn::validation_regex($bare, "(?i)\\b(?:for\\s+(?:update|view|reference)|update\\s+(?:tracking|viewstat))\\b").valid;
    RETURN fn::connect_op_salesforce_v0_request("GET", [$resource], $reads AND fn::connect_op_salesforce_v0_allowed([$query]), { query: { q: $query }, headers: $headers });
} COMMENT "Salesforce : requête SOQL de l'appelant (lecture seule, sans champ à secret), ou page suivante ; taille de page dans Sforce-Query-Options" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_salesforce_v0_record_query_request($p: object) -> object {
    RETURN fn::connect_op_salesforce_v0_soql($p, "query");
} COMMENT "Salesforce GET query : construit la requête SOQL" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_salesforce_v0_record_query_all_request($p: object) -> object {
    RETURN fn::connect_op_salesforce_v0_soql($p, "queryAll");
} COMMENT "Salesforce GET queryAll : construit la requête SOQL (fiches supprimées et archivées comprises)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_salesforce_v0_record_search_request($p: object) -> object {
    LET $objects = $p.input.objects;
    LET $texts = array::flatten(array::map($objects, |$o| array::concat([$o.name, $o.where], $o.fields)));
    RETURN fn::connect_op_salesforce_v0_request("POST", ["parameterizedSearch"], fn::connect_op_salesforce_v0_allowed($texts), { body: { json: fn::connect_op_salesforce_v0_compact({
        q: $p.input.text,
        in: $p.input.scope,
        sobjects: array::map($objects, |$o| fn::connect_op_salesforce_v0_compact({ name: $o.name, fields: $o.fields, where: $o.where, limit: $o.limit })),
        defaultLimit: $p.input.limit
    }) } });
} COMMENT "Salesforce POST parameterizedSearch : construit la recherche (objets, champs nommés, filtre SOQL, nombre de fiches)" PERMISSIONS FULL;
