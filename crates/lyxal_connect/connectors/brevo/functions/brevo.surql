-- ============================================================================
-- CONNECTEUR : brevo, fonctions propres (cas particuliers et aides)
-- MODULE     : lyxal_connect
-- ============================================================================
-- Brevo (api.brevo.com/v3) : le service complet est déclaré (services/*.json, généré depuis la
-- description OpenAPI de Brevo, erreurs au pointeur /code). Ici, les seules opérations dont la
-- réponse ne se déclare pas :
--   * account_whoami : essai et « qui suis-je » (compte extérieur = organisation Brevo) ;
--   * email_event_changes : déclencheur par interrogation des événements des courriels
--     transactionnels.
-- L'envoi d'un fichier du CRM (crm_file_upload) est déclaré (encodeur multipart_form_data).
--
-- Documentation du fournisseur : https://developers.brevo.com/reference (account, transactional
-- emails : statistics/events), https://developers.brevo.com/docs/api-limits.
--
-- Fonctions pures seulement : ni écriture, ni lecture de table, ni http::*, ni secret
-- (liste blanche de ConnectorChecker, CONNECTORS.md).

-- ----------------------------------------------------------------------------
-- Aide : erreurs
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_brevo_v0_compact($value: object) -> object {
    RETURN object::from_entries(array::filter(object::entries($value), |$e| $e[1] IS NOT NONE));
} COMMENT "Brevo : objet sans ses membres absents (sorties sans valeur nulle)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_brevo_v0_error($p: object) -> object {
    LET $language = $p.language ?? "fr";
    LET $status = $p.response.status;
    LET $code = $p.response.body.code;
    LET $details = IF type::is_string($code) AND string::len($code) <= 64 { { status: $status, provider_code: $code } } ELSE { { status: $status } };
    IF $status = 429 {
        LET $wait = $p.response.headers["retry-after"] ?? $p.response.headers["x-sib-ratelimit-reset"];
        RETURN fn::error_result("CONNECT_REMOTE_RATE_LIMITED", $language, IF type::is_string($wait) AND string::len($wait) <= 12 { object::extend($details, { retry_after: $wait }) } ELSE { $details });
    };
    IF $status = 401 { RETURN fn::error_result("CONNECT_REMOTE_AUTH_FAILED", $language, $details); };
    IF $status >= 500 { RETURN fn::error_result("CONNECT_REMOTE_UNAVAILABLE", $language, $details); };
    RETURN fn::error_result("CONNECT_REMOTE_REJECTED", $language, $details);
} COMMENT "Brevo : erreur d'une réponse hors 2xx (débit en 429 avec l'attente de Retry-After ou de x-sib-ratelimit-reset, clé refusée, indisponibilité, autre refus ; code du fournisseur au pointeur /code)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- account_whoami : essai et « qui suis-je »
-- ----------------------------------------------------------------------------
-- Compte extérieur : identifiant de l'organisation Brevo (organization_id), libellé : nom de
-- l'entreprise (companyName), jamais l'adresse de connexion ni le nom de la personne.

DEFINE FUNCTION OVERWRITE fn::connect_op_brevo_v0_account_whoami_request($p: object) -> object {
    RETURN { method: "GET", path: ["account"], auth: "default" };
} COMMENT "Brevo GET /account : construit la requête (aucune entrée)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_brevo_v0_account_whoami_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_brevo_v0_error($p); };
    LET $body = $p.response.body;
    IF !type::is_string($body.organization_id) OR string::len($body.organization_id) = 0 OR string::len($body.organization_id) > 128 {
        RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 });
    };
    LET $label = IF type::is_string($body.companyName) AND string::len($body.companyName) > 0 { string::slice($body.companyName, 0, 200) } ELSE { $body.organization_id };
    RETURN fn::result_ok({ output: { account_id: $body.organization_id, account_label: $label, enterprise: $body.enterprise = true } });
} COMMENT "Brevo GET /account : lit la réponse (identifiant de l'organisation, nom de l'entreprise, compte entreprise ; ni adresse ni nom de personne)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- email_event_changes : événements des courriels transactionnels (déclencheur email_events)
-- ----------------------------------------------------------------------------
-- Brevo ne filtre les événements qu'au jour (startDate / endDate, ou days : nombre de jours
-- jusqu'à aujourd'hui compris, 90 au plus). Curseur : plus grand horodatage vu, ramené à la
-- seconde (UTC). Premier passage : l'événement le plus récent du jour (limit 1, sort desc), rien
-- de signalé ; curseur = son horodatage, sinon l'heure de la passe. Passe suivante : days couvre
-- le jour du curseur et la veille (fuseau du compte), tri croissant, pages de 500 par offset ;
-- le repère du moteur (dédoublonnage timestamp) écarte les événements plus anciens que le
-- curseur, la clé (message, événement, horodatage) écarte ceux déjà vus. Résumé sans adresse,
-- sans IP ni lien : l'événement se relit par l'API (smtp_statistic_event_list, message_id).

DEFINE FUNCTION OVERWRITE fn::connect_op_brevo_v0_email_event_changes_request($p: object) -> object {
    LET $base = IF $p.input.event IS NONE { {} } ELSE { { event: $p.input.event } };
    IF $p.input.cursor IS NONE {
        RETURN { method: "GET", path: ["smtp", "statistics", "events"], query: object::extend($base, { limit: "1", sort: "desc", days: "1" }), auth: "default" };
    };
    LET $elapsed = duration::days(time::now() - <datetime> $p.input.cursor);
    LET $days = math::min([90, math::max([1, $elapsed + 2])]);
    LET $offset = $p.page.offset ?? 0;
    RETURN {
        method: "GET",
        path: ["smtp", "statistics", "events"],
        query: object::extend($base, { limit: "500", offset: <string> $offset, sort: "asc", days: <string> $days }),
        auth: "default"
    };
} COMMENT "Brevo GET /smtp/statistics/events : construit la requête ({ input : cursor (plus grand horodatage déjà vu, à la seconde ; absent : premier passage), event ; page : { offset, top } })" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_brevo_v0_email_event_changes_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_brevo_v0_error($p); };
    -- Aucun événement : Brevo rend un objet vide (ou sans events)
    LET $events = $p.response.body.events ?? [];
    IF !type::is_array($events) OR !array::all($events, |$e| type::is_string($e.date) AND type::is_string($e.event) AND type::is_string($e.messageId) AND fn::validation_iso8601($e.date, true).valid) {
        RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 });
    };
    LET $items = array::map($events, |$e| {
        key: string::slice($e.messageId, 0, 180) + "|" + string::slice($e.event, 0, 24) + "|" + string::slice($e.date, 0, 40),
        at: $e.date,
        type: string::slice($e.event, 0, 64),
        data: fn::connect_op_brevo_v0_compact({
            event: $e.event,
            date: $e.date,
            message_id: string::slice($e.messageId, 0, 512),
            template_id: IF type::is_int($e.templateId) { $e.templateId } ELSE { NONE },
            tag: IF type::is_string($e.tag) { string::slice($e.tag, 0, 256) } ELSE { NONE },
            reason: IF type::is_string($e.reason) { string::slice($e.reason, 0, 512) } ELSE { NONE }
        })
    });
    LET $stamps = array::concat(
        array::map($events, |$e| <datetime> $e.date),
        array::map(array::filter([$p.page.top, $p.input.cursor], |$v| type::is_string($v)), |$v| <datetime> $v)
    );
    LET $top = time::format(IF array::len($stamps) = 0 { time::now() } ELSE { array::max($stamps) }, "%Y-%m-%dT%H:%M:%SZ");
    IF $p.input.cursor IS NONE { RETURN fn::result_ok({ output: { items: [], cursor: $top } }); };
    IF $p.input.cursor IS NOT NONE AND array::len($events) = 500 {
        RETURN fn::result_ok({ output: { items: $items }, next: { offset: ($p.page.offset ?? 0) + 500, top: $top } });
    };
    RETURN fn::result_ok({ output: { items: $items, cursor: $top } });
} COMMENT "Brevo GET /smtp/statistics/events : lit la réponse (événements : clé = message, événement et horodatage, type = événement, résumé sans adresse ; curseur = plus grand horodatage à la seconde, sur la dernière page ; page suivante = { offset, top } ; premier passage : aucun élément, curseur seul)" PERMISSIONS FULL;
