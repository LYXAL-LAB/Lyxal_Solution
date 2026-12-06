-- ============================================================================
-- CONNECTEUR : hubspot, fonctions propres (cas particuliers et aides)
-- MODULE     : lyxal_connect
-- ============================================================================
-- HubSpot (api.hubapi.com) : le service est déclaré (services/*.json, généré depuis les
-- descriptions OpenAPI de HubSpot, style d'erreur hubspot). Ici, les seules opérations dont la
-- réponse ne se déclare pas :
--   * account_whoami : essai et « qui suis-je » (compte extérieur = portail HubSpot) ;
--   * crm_object_changes : déclencheur par interrogation des objets du CRM créés ou modifiés
--     (recherche filtrée sur la date de dernière modification).
--
-- Documentation du fournisseur : https://developers.hubspot.com/docs/api-reference/overview
-- (account-info, CRM search), https://developers.hubspot.com/docs/guides/apps/api-usage/usage-details.
--
-- Fonctions pures seulement : ni écriture, ni lecture de table, ni http::*, ni secret
-- (liste blanche de ConnectorChecker, CONNECTORS.md).

-- ----------------------------------------------------------------------------
-- Aide : erreurs (mêmes règles que le style déclaré hubspot)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_hubspot_v0_compact($value: object) -> object {
    RETURN object::from_entries(array::filter(object::entries($value), |$e| $e[1] IS NOT NONE));
} COMMENT "HubSpot : objet sans ses membres absents (sorties sans valeur nulle)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_hubspot_v0_error($p: object) -> object {
    LET $language = $p.language ?? "fr";
    LET $status = $p.response.status;
    LET $category = $p.response.body.category;
    LET $details = IF type::is_string($category) AND string::len($category) <= 64 { { status: $status, provider_code: $category } } ELSE { { status: $status } };
    IF $status = 429 OR $category = "RATE_LIMITS" {
        LET $wait = $p.response.headers["retry-after"];
        RETURN fn::error_result("CONNECT_REMOTE_RATE_LIMITED", $language, IF type::is_string($wait) AND string::len($wait) <= 12 { object::extend($details, { retry_after: $wait }) } ELSE { $details });
    };
    IF $status >= 500 { RETURN fn::error_result("CONNECT_REMOTE_UNAVAILABLE", $language, $details); };
    IF $status = 401 { RETURN fn::error_result("CONNECT_REMOTE_AUTH_FAILED", $language, $details); };
    IF $category = "MISSING_SCOPES" { RETURN fn::error_result("CONNECT_SCOPE_MISSING", $language, $details); };
    RETURN fn::error_result("CONNECT_REMOTE_REJECTED", $language, $details);
} COMMENT "HubSpot : erreur d'une réponse hors 2xx, { category } (débit : 429 ou RATE_LIMITS, avec Retry-After ; indisponibilité ; jeton refusé : 401 ; portée manquante : MISSING_SCOPES ; autre refus)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- account_whoami : essai et « qui suis-je »
-- ----------------------------------------------------------------------------
-- Compte extérieur : identifiant du portail (portalId) ; libellé : « HubSpot <portalId> ».
-- La réponse ne porte ni nom ni adresse de personne.

DEFINE FUNCTION OVERWRITE fn::connect_op_hubspot_v0_account_whoami_request($p: object) -> object {
    RETURN { method: "GET", path: ["account-info", "2026-09", "details"], auth: "default" };
} COMMENT "HubSpot GET /account-info/2026-09/details : construit la requête (aucune entrée)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_hubspot_v0_account_whoami_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_hubspot_v0_error($p); };
    LET $body = $p.response.body;
    IF !type::is_int($body.portalId) OR $body.portalId <= 0 {
        RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 });
    };
    LET $id = <string> $body.portalId;
    RETURN fn::result_ok({ output: fn::connect_op_hubspot_v0_compact({
        account_id: $id,
        account_label: "HubSpot " + $id,
        account_type: IF type::is_string($body.accountType) { string::slice($body.accountType, 0, 64) } ELSE { NONE },
        data_hosting_location: IF type::is_string($body.dataHostingLocation) { string::slice($body.dataHostingLocation, 0, 32) } ELSE { NONE }
    }) });
} COMMENT "HubSpot GET /account-info/2026-09/details : lit la réponse (identifiant du portail, type de compte, région d'hébergement ; ni nom ni adresse)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- crm_object_changes : objets du CRM créés ou modifiés (déclencheur crm_objects)
-- ----------------------------------------------------------------------------
-- Recherche POST /crm/objects/2026-09/{type}/search filtrée sur la date de dernière
-- modification (lastmodifieddate des contacts, hs_lastmodifieddate des autres objets), au moins
-- égale au curseur (millisecondes), triée de la plus ancienne à la plus récente, pages de 100
-- par after. Curseur : plus grand updatedAt vu (ISO 8601 à la milliseconde). Premier passage :
-- l'objet le plus récemment modifié (limit 1, tri décroissant), rien de signalé ; curseur = sa
-- date, sinon l'heure de la passe. Le repère du moteur (dédoublonnage timestamp) écarte les
-- objets plus anciens que le curseur, la clé (identifiant, updatedAt) ceux déjà vus. La
-- recherche de HubSpot rend 10 000 résultats au plus par requête (au-delà : 400) : quand la page
-- suivante dépasserait ce plafond, la passe s'arrête et le curseur prend le plus grand updatedAt
-- vu ; la passe suivante repart de cette date (filtre GTE : les objets de même date encore non
-- lus sont relus, ceux déjà vus écartés par leur clé). Limite connue : plus de 10 000 objets
-- modifiés à la même milliseconde ne font pas avancer le curseur. Résumé sans propriété :
-- l'objet se relit par l'API (<type>_get).

DEFINE FUNCTION OVERWRITE fn::connect_op_hubspot_v0_crm_object_changes_request($p: object) -> object {
    LET $property = IF $p.input.object_type = "contacts" { "lastmodifieddate" } ELSE { "hs_lastmodifieddate" };
    LET $path = ["crm", "objects", "2026-09", $p.input.object_type, "search"];
    IF $p.input.cursor IS NONE {
        RETURN {
            method: "POST",
            path: $path,
            body: { json: { sorts: [{ propertyName: $property, direction: "DESCENDING" }], properties: [$property], limit: 1 } },
            auth: "default"
        };
    };
    LET $body = {
        filterGroups: [{ filters: [{ propertyName: $property, operator: "GTE", value: <string> time::millis(<datetime> $p.input.cursor) }] }],
        sorts: [{ propertyName: $property, direction: "ASCENDING" }],
        properties: [$property],
        limit: 100
    };
    RETURN {
        method: "POST",
        path: $path,
        body: { json: IF type::is_string($p.page.after) { object::extend($body, { after: $p.page.after }) } ELSE { $body } },
        auth: "default"
    };
} COMMENT "HubSpot POST /crm/objects/2026-09/{type}/search (date de dernière modification) : construit la requête ({ input : object_type, cursor (plus grand updatedAt déjà vu ; absent : premier passage) ; page : { after, top } })" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_hubspot_v0_crm_object_changes_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_hubspot_v0_error($p); };
    LET $results = $p.response.body.results;
    IF !type::is_array($results) OR !array::all($results, |$r| type::is_string($r.id) AND string::len($r.id) <= 64 AND type::is_string($r.updatedAt) AND fn::validation_iso8601($r.updatedAt, true).valid) {
        RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 });
    };
    LET $type = $p.input.object_type;
    LET $items = array::map($results, |$r| {
        key: $r.id + "|" + string::slice($r.updatedAt, 0, 40),
        at: $r.updatedAt,
        type: $type,
        data: fn::connect_op_hubspot_v0_compact({
            object_type: $type,
            id: $r.id,
            created_at: IF type::is_string($r.createdAt) { string::slice($r.createdAt, 0, 40) } ELSE { NONE },
            updated_at: $r.updatedAt,
            archived: $r.archived = true
        })
    });
    LET $stamps = array::concat(
        array::map($results, |$r| <datetime> $r.updatedAt),
        array::map(array::filter([$p.page.top, $p.input.cursor], |$v| type::is_string($v)), |$v| <datetime> $v)
    );
    LET $top = time::format(IF array::len($stamps) = 0 { time::now() } ELSE { array::max($stamps) }, "%Y-%m-%dT%H:%M:%S%.3fZ");
    IF $p.input.cursor IS NONE { RETURN fn::result_ok({ output: { items: [], cursor: $top } }); };
    LET $next_after = $p.response.body.paging.next.after;
    LET $has_next = type::is_string($next_after) AND string::len($next_after) > 0 AND string::len($next_after) <= 64;
    -- Plafond de la recherche (10 000 résultats, pages de 100) : la page qui le dépasserait
    -- n'est jamais demandée
    LET $capped = IF $has_next AND string::is_numeric($next_after) {
        string::len($next_after) > 5 OR <int> $next_after + 100 > 10000
    } ELSE { false };
    IF $has_next AND !$capped {
        RETURN fn::result_ok({ output: { items: $items }, next: { after: $next_after, top: $top } });
    };
    RETURN fn::result_ok({ output: { items: $items, cursor: $top } });
} COMMENT "HubSpot POST /crm/objects/2026-09/{type}/search : lit la réponse (objets : clé = identifiant et updatedAt, type = type d'objet, résumé sans propriété ; curseur = plus grand updatedAt, sur la dernière page ; page suivante = { after, top }, sauf au-delà du plafond de 10 000 résultats de la recherche : passe arrêtée, curseur = plus grand updatedAt vu ; premier passage : aucun élément, curseur seul)" PERMISSIONS FULL;
