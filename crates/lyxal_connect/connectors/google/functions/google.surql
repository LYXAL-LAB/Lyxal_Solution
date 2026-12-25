-- ============================================================================
-- CONNECTEUR : google, fonctions propres (cas particuliers et aides)
-- MODULE     : lyxal_connect
-- ============================================================================
-- Google : Agenda (lister, créer, modifier, supprimer un événement, disponibilités), Drive
-- (lister, lire les métadonnées, téléverser un petit fichier), Gmail (envoyer, lister, lire),
-- compte de la personne (userinfo : essai et « qui suis-je », la réponse du point de jeton ne le
-- portant pas). Authentification : OAuth 2.0 avec PKCE S256, accès hors ligne (jeton de
-- renouvellement), portées progressives (chaque opération déclare les siennes ;
-- include_granted_scopes). Opérations écrites à la main servies par www.googleapis.com (Agenda,
-- Drive, téléversement Drive, Gmail, userinfo) ; les opérations générées des autres services
-- déclarent leur propre adresse de base (http.base_url). Pagination par nextPageToken. Message
-- Gmail fabriqué par Rust (encodeur mime_base64url, lettre) ; corps du téléversement Drive
-- (multipart/related) par l'encodeur multipart_related. Déclencheurs : calendar_events, canal
-- watch de l'Agenda (schéma google_watch) ; gmail_messages, interrogation de l'historique Gmail
-- (curseur historyId, premier passage par users.getProfile) ; calendar_changes, interrogation
-- de l'Agenda (curseur syncToken, premier passage par une synchronisation complète) ;
-- drive_changes, interrogation de Drive (curseur pageToken, premier passage par
-- changes.getStartPageToken, dernier jeton newStartPageToken). Curseur refusé (historique Gmail :
-- 404 ; Agenda : 410 Gone ; Drive : 404, ou 400 sur pageToken) : CONNECT_POLL_CURSOR_INVALID. Compte de
-- service : moyen oauth2_jwt_bearer (assertion RS256 signée par Rust, délégation à l'échelle du
-- domaine par l'utilisateur incarné de la connexion), mêmes opérations.
--
-- Documentation du fournisseur : https://developers.google.com/identity/protocols/oauth2/web-server,
-- https://developers.google.com/identity/protocols/oauth2/service-account,
-- https://developers.google.com/calendar/api/v3/reference,
-- https://developers.google.com/drive/api/reference/rest/v3,
-- https://developers.google.com/gmail/api/reference/rest,
-- https://developers.google.com/identity/openid-connect/openid-connect#obtaininguserprofileinformation.
--
-- Fonctions pures seulement : ni écriture, ni lecture de table, ni http::*, ni secret
-- (liste blanche de ConnectorChecker, CONNECTORS.md).

-- ----------------------------------------------------------------------------
-- Aides : erreurs, page suivante, événement d'agenda
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_google_v0_error($p: object) -> object {
    LET $language = $p.language ?? "fr";
    LET $status = $p.response.status;
    LET $error = $p.response.body.error;
    LET $reason = $error.errors[0].reason ?? $error.details[0].reason;
    LET $details = { status: $status, provider_code: $reason ?? $error.status };
    IF $status = 401 { RETURN fn::error_result("CONNECT_REMOTE_AUTH_FAILED", $language, $details); };
    IF $status = 429 OR ($status = 403 AND $reason IN ["rateLimitExceeded", "userRateLimitExceeded", "RATE_LIMIT_EXCEEDED"]) {
        RETURN fn::error_result("CONNECT_REMOTE_RATE_LIMITED", $language, object::extend($details, { retry_after: $p.response.headers["retry-after"] }));
    };
    IF $status = 403 AND $reason IN ["insufficientPermissions", "ACCESS_TOKEN_SCOPE_INSUFFICIENT"] {
        RETURN fn::error_result("CONNECT_SCOPE_MISSING", $language, $details);
    };
    IF $status >= 500 { RETURN fn::error_result("CONNECT_REMOTE_UNAVAILABLE", $language, $details); };
    RETURN fn::error_result("CONNECT_REMOTE_REJECTED", $language, $details);
} COMMENT "Google : erreur d'une réponse hors 2xx (jeton refusé, débit (429 ou 403 rateLimitExceeded), portée insuffisante, indisponibilité, autre refus avec la raison de Google)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_google_v0_paged($p: object, $output: object) -> object {
    LET $next_token = $p.response.body.nextPageToken;
    LET $page = { output: $output };
    RETURN fn::result_ok(IF fn::validation_required_string($next_token, 1, NONE).valid { object::extend($page, { next: { page_token: $next_token } }) } ELSE { $page });
} COMMENT "Google : page de résultat ($output) et page suivante (nextPageToken → { page_token })" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_google_v0_with_page($p: object, $query: object) -> object {
    RETURN IF $p.page.page_token IS NONE { $query } ELSE { object::extend($query, { pageToken: $p.page.page_token }) };
} COMMENT "Google : paramètres d'une liste, avec pageToken de la page suivante" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_google_v0_compact($value: object) -> object {
    RETURN object::from_entries(array::filter(object::entries($value), |$e| $e[1] IS NOT NONE));
} COMMENT "Google : objet sans ses champs absents" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_google_v0_instant($at: any, $zone: any) -> any {
    IF $at IS NONE { RETURN NONE; };
    RETURN fn::connect_op_google_v0_compact({ dateTime: $at, timeZone: $zone });
} COMMENT "Google Agenda : début ou fin d'un événement ({ dateTime, timeZone }) ; NONE si l'instant est absent" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_google_v0_event($input: object) -> object {
    RETURN fn::connect_op_google_v0_compact({
        summary: $input.summary,
        description: $input.description,
        location: $input.location,
        start: fn::connect_op_google_v0_instant($input.start, $input.time_zone),
        end: fn::connect_op_google_v0_instant($input.end, $input.time_zone),
        attendees: IF $input.attendees IS NONE { NONE } ELSE { array::map($input.attendees, |$email| { email: $email }) }
    });
} COMMENT "Google Agenda : événement à partir des entrées (titre, description, lieu, début et fin avec le fuseau, participants), champs absents retirés" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_google_v0_event_output($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_google_v0_error($p); };
    LET $saved = $p.response.body;
    RETURN fn::result_ok({ output: { id: $saved.id, html_link: $saved.htmlLink, status: $saved.status } });
} COMMENT "Google Agenda : sortie d'un événement créé ou modifié (identifiant, lien, état)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- userinfo : essai et « qui suis-je »
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_google_v0_userinfo_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_google_v0_error($p); };
    IF !fn::validation_required_string($p.response.body.sub, 1, NONE).valid { RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 }); };
    RETURN fn::result_ok({ output: { account_id: $p.response.body.sub, account_label: $p.response.body.email } });
} COMMENT "Google userinfo : lit la réponse (sub : account_id, adresse : account_label)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- calendar_event_list : lister les événements
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_google_v0_calendar_event_list_request($p: object) -> object {
    LET $query = fn::connect_op_google_v0_compact({
        maxResults: <string> $p.input.page_size,
        singleEvents: "true",
        timeMin: $p.input.time_min,
        timeMax: $p.input.time_max
    });
    RETURN {
        method: "GET",
        path: ["calendar", "v3", "calendars", $p.input.calendar_id, "events"],
        query: fn::connect_op_google_v0_with_page($p, $query),
        auth: "default"
    };
} COMMENT "Google Agenda events.list : construit la requête ({ input : calendar_id, time_min, time_max, page_size ; page : { page_token } })" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_google_v0_calendar_event_list_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_google_v0_error($p); };
    RETURN fn::connect_op_google_v0_paged($p, { events: $p.response.body.items ?? [] });
} COMMENT "Google Agenda events.list : lit la réponse (événements ; page suivante)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- calendar_event_create : créer un événement
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_google_v0_calendar_event_create_request($p: object) -> object {
    RETURN {
        method: "POST",
        path: ["calendar", "v3", "calendars", $p.input.calendar_id, "events"],
        query: { sendUpdates: $p.input.send_updates },
        body: { json: fn::connect_op_google_v0_event($p.input) },
        auth: "default"
    };
} COMMENT "Google Agenda events.insert : construit la requête ({ input : calendar_id, summary, description, location, start, end, time_zone, attendees, send_updates (participants prévenus : all par défaut) })" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_google_v0_calendar_event_create_response($p: object) -> object {
    RETURN fn::connect_op_google_v0_event_output($p);
} COMMENT "Google Agenda events.insert : lit la réponse (identifiant, lien, état)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- calendar_event_update : modifier un événement
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_google_v0_calendar_event_update_request($p: object) -> object {
    RETURN {
        method: "PATCH",
        path: ["calendar", "v3", "calendars", $p.input.calendar_id, "events", $p.input.event_id],
        query: { sendUpdates: $p.input.send_updates },
        body: { json: fn::connect_op_google_v0_event($p.input) },
        auth: "default"
    };
} COMMENT "Google Agenda events.patch : construit la requête (champs donnés seulement ; { input : calendar_id, event_id, summary, description, location, start, end, time_zone, send_updates })" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_google_v0_calendar_event_update_response($p: object) -> object {
    RETURN fn::connect_op_google_v0_event_output($p);
} COMMENT "Google Agenda events.patch : lit la réponse (identifiant, lien, état)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- calendar_event_delete : supprimer un événement
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_google_v0_calendar_event_delete_request($p: object) -> object {
    RETURN {
        method: "DELETE",
        path: ["calendar", "v3", "calendars", $p.input.calendar_id, "events", $p.input.event_id],
        query: { sendUpdates: $p.input.send_updates },
        auth: "default"
    };
} COMMENT "Google Agenda events.delete : construit la requête ({ input : calendar_id, event_id, send_updates })" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_google_v0_calendar_event_delete_response($p: object) -> object {
    -- 204 : supprimé ; 410 : déjà supprimé (même issue pour l'appelant)
    IF $p.response.status IN [200, 204, 410] { RETURN fn::result_ok({ output: { deleted: true } }); };
    RETURN fn::connect_op_google_v0_error($p);
} COMMENT "Google Agenda events.delete : lit la réponse (supprimé, ou déjà supprimé : 410)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- calendar_freebusy : disponibilités
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_google_v0_calendar_freebusy_request($p: object) -> object {
    RETURN {
        method: "POST",
        path: ["calendar", "v3", "freeBusy"],
        body: { json: { timeMin: $p.input.time_min, timeMax: $p.input.time_max, items: array::map($p.input.calendars, |$id| { id: $id }) } },
        auth: "default"
    };
} COMMENT "Google Agenda freebusy.query : construit la requête ({ input : time_min, time_max, calendars })" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_google_v0_calendar_freebusy_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_google_v0_error($p); };
    RETURN fn::result_ok({ output: { calendars: $p.response.body.calendars ?? {} } });
} COMMENT "Google Agenda freebusy.query : lit la réponse (créneaux occupés par agenda)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- drive_file_list : lister les fichiers
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_google_v0_drive_file_list_request($p: object) -> object {
    LET $query = fn::connect_op_google_v0_compact({
        pageSize: <string> $p.input.page_size,
        -- Lecteurs partagés compris (developers.google.com/workspace/drive/api/guides/enable-shareddrives)
        supportsAllDrives: "true",
        includeItemsFromAllDrives: "true",
        fields: "nextPageToken, incompleteSearch, files(id, name, mimeType, modifiedTime, size)",
        q: $p.input.query
    });
    RETURN {
        method: "GET",
        path: ["drive", "v3", "files"],
        query: fn::connect_op_google_v0_with_page($p, $query),
        auth: "default"
    };
} COMMENT "Google Drive files.list : construit la requête ({ input : query (syntaxe de recherche de Drive), page_size ; page : { page_token } })" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_google_v0_drive_file_list_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_google_v0_error($p); };
    LET $listed = { files: $p.response.body.files ?? [] };
    -- Recherche incomplète : dite à l'appelant (des lecteurs partagés n'ont pas été fouillés)
    RETURN fn::connect_op_google_v0_paged($p, IF $p.response.body.incompleteSearch = true { object::extend($listed, { incomplete_search: true }) } ELSE { $listed });
} COMMENT "Google Drive files.list : lit la réponse (fichiers, lecteurs partagés compris ; incomplete_search si Google n'a pas tout fouillé ; page suivante)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- drive_file_upload : téléverser un petit fichier (multipart/related)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_google_v0_drive_file_upload_request($p: object) -> object {
    RETURN {
        method: "POST",
        path: ["upload", "drive", "v3", "files"],
        query: { uploadType: "multipart", supportsAllDrives: "true", fields: "id, name, mimeType" },
        body: { encoder: "multipart_related", value: {
            metadata: fn::connect_op_google_v0_compact({
                name: $p.input.name,
                mimeType: $p.input.mime_type,
                parents: IF $p.input.parent_id IS NONE { NONE } ELSE { [$p.input.parent_id] }
            }),
            content_base64: $p.input.content_base64,
            content_type: $p.input.mime_type
        } },
        auth: "default"
    };
} COMMENT "Google Drive files.create (téléversement multipart, 4 Mio au plus) : construit la requête ; corps multipart/related (métadonnées JSON, contenu) fabriqué par l'encodeur multipart_related ({ input : name, mime_type, content_base64, parent_id })" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_google_v0_drive_file_upload_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_google_v0_error($p); };
    RETURN fn::result_ok({ output: { id: $p.response.body.id, name: $p.response.body.name, mimeType: $p.response.body.mimeType } });
} COMMENT "Google Drive files.create : lit la réponse (identifiant, nom, type du fichier créé)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- gmail_message_send : envoyer un message
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_google_v0_gmail_message_send_request($p: object) -> object {
    RETURN {
        method: "POST",
        path: ["gmail", "v1", "users", "me", "messages", "send"],
        body: { encoder: "mime_base64url", value: fn::connect_op_google_v0_compact({
            from: $p.account.label,
            to: $p.input.to,
            cc: $p.input.cc,
            bcc: $p.input.bcc,
            subject: $p.input.subject,
            text: $p.input.text,
            html: $p.input.html,
            thread_id: $p.input.thread_id
        }) },
        auth: "default"
    };
} COMMENT "Gmail users.messages.send : construit la requête ; message fabriqué par l'encodeur mime_base64url (expéditeur : le compte de la connexion ; { input : to, cc, bcc, subject, text, html, thread_id })" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_google_v0_gmail_message_send_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_google_v0_error($p); };
    RETURN fn::result_ok({ output: { id: $p.response.body.id, thread_id: $p.response.body.threadId } });
} COMMENT "Gmail users.messages.send : lit la réponse (identifiant du message et du fil)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- gmail_message_list : lister les messages
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_google_v0_gmail_message_list_request($p: object) -> object {
    LET $query = fn::connect_op_google_v0_compact({ maxResults: <string> $p.input.page_size, q: $p.input.query });
    RETURN {
        method: "GET",
        path: ["gmail", "v1", "users", "me", "messages"],
        query: fn::connect_op_google_v0_with_page($p, $query),
        auth: "default"
    };
} COMMENT "Gmail users.messages.list : construit la requête ({ input : query (syntaxe de recherche de Gmail), page_size ; page : { page_token } })" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_google_v0_gmail_message_list_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_google_v0_error($p); };
    RETURN fn::connect_op_google_v0_paged($p, { messages: $p.response.body.messages ?? [] });
} COMMENT "Gmail users.messages.list : lit la réponse (identifiants des messages ; page suivante)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- gmail_message_get : lire un message
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_google_v0_gmail_message_get_request($p: object) -> object {
    LET $query = { format: $p.input.format };
    RETURN {
        method: "GET",
        path: ["gmail", "v1", "users", "me", "messages", $p.input.message_id],
        query: IF $p.input.format = "metadata" { object::extend($query, { metadataHeaders: ["From", "To", "Subject", "Date"] }) } ELSE { $query },
        auth: "default"
    };
} COMMENT "Gmail users.messages.get : construit la requête ({ input : message_id, format (metadata : en-têtes From, To, Subject, Date) })" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_google_v0_gmail_message_get_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_google_v0_error($p); };
    LET $message = $p.response.body;
    LET $headers = object::from_entries(array::map($message.payload.headers ?? [], |$h| [$h.name, $h.value]));
    LET $output = {
        id: $message.id,
        thread_id: $message.threadId,
        label_ids: $message.labelIds ?? [],
        snippet: $message.snippet,
        headers: $headers
    };
    RETURN fn::result_ok({ output: IF $p.input.format = "full" { object::extend($output, { payload: $message.payload }) } ELSE { $output } });
} COMMENT "Gmail users.messages.get : lit la réponse (identifiants, étiquettes, extrait, en-têtes ; contenu complet pour format full)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- gmail_history_list : nouveaux messages (déclencheur gmail_messages)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_google_v0_gmail_history_list_request($p: object) -> object {
    -- Premier passage : identifiant d'historique courant, sans rien lister
    IF $p.input.cursor IS NONE {
        RETURN { method: "GET", path: ["gmail", "v1", "users", "me", "profile"], auth: "default" };
    };
    RETURN {
        method: "GET",
        path: ["gmail", "v1", "users", "me", "history"],
        query: fn::connect_op_google_v0_with_page($p, {
            startHistoryId: $p.input.cursor,
            historyTypes: "messageAdded",
            labelId: $p.input.label_id,
            maxResults: <string> $p.input.page_size
        }),
        auth: "default"
    };
} COMMENT "Gmail users.history.list (users.getProfile sans curseur) : construit la requête ({ input : label_id, cursor (historyId), page_size ; page : { page_token } })" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_google_v0_gmail_history_list_response($p: object) -> object {
    -- Identifiant d'historique trop ancien ou inconnu : curseur à reprendre neuf
    IF $p.input.cursor IS NOT NONE AND $p.response.status = 404 {
        RETURN fn::error_result("CONNECT_POLL_CURSOR_INVALID", $p.language ?? "fr", { status: 404 });
    };
    IF $p.response.status != 200 { RETURN fn::connect_op_google_v0_error($p); };
    LET $body = $p.response.body;
    IF $body.historyId IS NONE { RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 }); };
    LET $added = array::flatten(array::map($body.history ?? [], |$h| $h.messagesAdded ?? []));
    LET $items = array::map($added, |$a| {
        key: $a.message.id,
        type: "message_added",
        data: { id: $a.message.id, thread_id: $a.message.threadId, label_ids: $a.message.labelIds ?? [] }
    });
    RETURN fn::connect_op_google_v0_paged($p, { items: $items, cursor: <string> $body.historyId });
} COMMENT "Gmail users.history.list : lit la réponse (messages ajoutés : clé = identifiant du message, entier de 64 bits en hexadécimal, 16 caractères au plus ; curseur = historyId ; page suivante) ; sans curseur, l'historyId du profil seul ; historique inconnu (404) : CONNECT_POLL_CURSOR_INVALID" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- calendar_event_changes : changements d'un agenda (déclencheur calendar_changes)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_google_v0_calendar_event_changes_request($p: object) -> object {
    LET $query = { maxResults: <string> $p.input.page_size };
    RETURN {
        method: "GET",
        path: ["calendar", "v3", "calendars", $p.input.calendar_id, "events"],
        -- Sans curseur : synchronisation complète, jusqu'au nextSyncToken de la dernière page
        query: fn::connect_op_google_v0_with_page($p, IF $p.input.cursor IS NONE { $query } ELSE { object::extend($query, { syncToken: $p.input.cursor }) }),
        auth: "default"
    };
} COMMENT "Google Agenda events.list par syncToken : construit la requête ({ input : calendar_id, cursor (syncToken ; absent : synchronisation complète), page_size ; page : { page_token } })" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_google_v0_calendar_event_changes_response($p: object) -> object {
    -- Jeton de synchronisation périmé : synchronisation complète à refaire
    IF $p.response.status = 410 {
        RETURN fn::error_result("CONNECT_POLL_CURSOR_INVALID", $p.language ?? "fr", { status: 410 });
    };
    IF $p.response.status != 200 { RETURN fn::connect_op_google_v0_error($p); };
    LET $body = $p.response.body;
    -- Clé : empreinte SHA-256 bornée et stable du couple identifiant / date de modification
    -- (identifiant d'événement jusqu'à 1 024 caractères, clé de 256 au plus)
    LET $items = array::map($body.items ?? [], |$e| {
        key: fn::utils_cache_key("calendar", [$e.id, $e.updated ?? ""]),
        at: $e.updated,
        type: $e.status ?? "confirmed",
        data: fn::connect_op_google_v0_compact({
            id: $e.id,
            status: $e.status,
            summary: $e.summary,
            start: $e.start,
            end: $e.end,
            updated: $e.updated,
            html_link: $e.htmlLink
        })
    });
    LET $output = IF fn::validation_required_string($body.nextSyncToken, 1, NONE).valid { { items: $items, cursor: $body.nextSyncToken } } ELSE { { items: $items } };
    RETURN fn::connect_op_google_v0_paged($p, $output);
} COMMENT "Google Agenda events.list par syncToken : lit la réponse (événements changés, supprimés compris : clé = « calendar: » et empreinte SHA-256 du couple identifiant / date de modification (73 caractères, quelle que soit la longueur de l'identifiant), type = état ; curseur = nextSyncToken de la dernière page ; page suivante) ; jeton périmé (410) : CONNECT_POLL_CURSOR_INVALID" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- drive_changes_list : changements de Drive (déclencheur drive_changes)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_google_v0_drive_changes_list_request($p: object) -> object {
    -- Premier passage : jeton de départ courant, sans rien lister
    IF $p.input.cursor IS NONE AND $p.page.page_token IS NONE {
        RETURN { method: "GET", path: ["drive", "v3", "changes", "startPageToken"], query: { supportsAllDrives: "true" }, auth: "default" };
    };
    RETURN {
        method: "GET",
        path: ["drive", "v3", "changes"],
        query: {
            -- Le curseur est le pageToken de la première page d'une passe ; les suivantes
            -- prennent le nextPageToken de la précédente
            pageToken: $p.page.page_token ?? $p.input.cursor,
            pageSize: <string> $p.input.page_size,
            includeRemoved: "true",
            includeItemsFromAllDrives: "true",
            supportsAllDrives: "true",
            fields: "nextPageToken, newStartPageToken, changes(changeType, removed, fileId, time, file(id, name, mimeType, modifiedTime, trashed, parents, webViewLink))"
        },
        auth: "default"
    };
} COMMENT "Google Drive changes.list (changes.getStartPageToken sans curseur) : construit la requête ({ input : cursor (pageToken de départ), page_size ; page : { page_token } })" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_google_v0_drive_changes_list_response($p: object) -> object {
    LET $error = $p.response.body.error;
    -- Jeton de page inconnu ou périmé : curseur à reprendre neuf
    IF ($p.input.cursor IS NOT NONE OR $p.page.page_token IS NOT NONE) AND ($p.response.status = 404 OR ($p.response.status = 400 AND $error.errors[0].location = "pageToken")) {
        RETURN fn::error_result("CONNECT_POLL_CURSOR_INVALID", $p.language ?? "fr", { status: $p.response.status });
    };
    IF $p.response.status != 200 { RETURN fn::connect_op_google_v0_error($p); };
    LET $body = $p.response.body;
    -- Premier passage : jeton de départ seul
    IF $p.input.cursor IS NONE AND $p.page.page_token IS NONE {
        IF !fn::validation_required_string($body.startPageToken, 1, NONE).valid { RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 }); };
        RETURN fn::result_ok({ output: { items: [], cursor: $body.startPageToken } });
    };
    LET $restart = fn::validation_required_string($body.newStartPageToken, 1, NONE).valid;
    IF !$restart AND !fn::validation_required_string($body.nextPageToken, 1, NONE).valid { RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 }); };
    -- Clé : empreinte bornée du fichier et de l'instant du changement
    LET $items = array::map($body.changes ?? [], |$c| {
        key: fn::utils_cache_key("drive", [$c.fileId ?? $c.driveId ?? "", $c.time ?? ""]),
        at: $c.time,
        type: IF $c.removed = true { "removed" } ELSE IF $c.file.trashed = true { "trashed" } ELSE { "changed" },
        data: fn::connect_op_google_v0_compact({
            file_id: $c.fileId,
            change_type: $c.changeType,
            removed: $c.removed ?? false,
            time: $c.time,
            name: $c.file.name,
            mime_type: $c.file.mimeType,
            modified_time: $c.file.modifiedTime,
            trashed: $c.file.trashed,
            parents: $c.file.parents,
            web_view_link: $c.file.webViewLink
        })
    });
    LET $output = IF $restart { { items: $items, cursor: $body.newStartPageToken } } ELSE { { items: $items } };
    RETURN fn::connect_op_google_v0_paged($p, $output);
} COMMENT "Google Drive changes.list : lit la réponse (changements, retraits compris : clé = « drive: » et empreinte du fichier et de l'instant du changement, type changed, trashed ou removed ; curseur = newStartPageToken de la dernière page ; page suivante = nextPageToken) ; sans curseur, le jeton de départ seul (startPageToken) ; jeton refusé (404, ou 400 sur pageToken) : CONNECT_POLL_CURSOR_INVALID" PERMISSIONS FULL;
