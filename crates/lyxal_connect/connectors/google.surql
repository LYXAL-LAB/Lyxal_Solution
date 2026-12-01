-- ============================================================================
-- CONNECTEUR : google, version 0.1.0
-- MODULE     : lyxal_connect
-- ============================================================================
-- Google : Agenda (lister, créer, modifier, supprimer un événement, disponibilités), Drive
-- (lister, lire les métadonnées, téléverser un petit fichier), Gmail (envoyer, lister, lire),
-- compte de la personne (userinfo : essai et « qui suis-je », la réponse du point de jeton ne le
-- portant pas). Authentification : OAuth 2.0 avec PKCE S256, accès hors ligne (jeton de
-- renouvellement), portées progressives (chaque opération déclare les siennes ;
-- include_granted_scopes). Une seule adresse de base (www.googleapis.com) : Agenda, Drive,
-- téléversement Drive, Gmail et userinfo y sont servis. Pagination par nextPageToken. Message
-- Gmail fabriqué par Rust (encodeur mime_base64url, lettre) ; corps du téléversement Drive
-- (multipart/related) par l'encodeur multipart_related. Déclencheurs : calendar_events, canal
-- watch de l'Agenda (schéma google_watch) ; gmail_messages, interrogation de l'historique Gmail
-- (curseur historyId, premier passage par users.getProfile) ; calendar_changes, interrogation
-- de l'Agenda (curseur syncToken, premier passage par une synchronisation complète). Curseur
-- refusé (historique Gmail : 404 ; Agenda : 410 Gone) : CONNECT_POLL_CURSOR_INVALID. Compte de
-- service (JWT) : V1.1.
--
-- Documentation du fournisseur : https://developers.google.com/identity/protocols/oauth2/web-server,
-- https://developers.google.com/calendar/api/v3/reference,
-- https://developers.google.com/drive/api/reference/rest/v3,
-- https://developers.google.com/gmail/api/reference/rest,
-- https://developers.google.com/identity/openid-connect/openid-connect#obtaininguserprofileinformation.
--
-- Fonctions pures seulement : ni écriture, ni lecture de table, ni http::*, ni secret
-- (liste blanche de ConnectorChecker, CONNECTORS.md).

-- ----------------------------------------------------------------------------
-- Données du connecteur
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_google_v0_definition() -> object {
    LET $calendar = { pipeline: [{ rule: "required_string", options: { min_length: 1, max_length: 256 } }], default: "primary" };
    LET $event_id = { pipeline: [{ rule: "regex", options: { pattern: "^[A-Za-z0-9_-]{1,1024}$" } }], required: true };
    -- Date et heure ISO 8601, décalage facultatif (heure locale avec le fuseau time_zone)
    LET $instant = { pipeline: [{ rule: "regex", options: { pattern: "^[0-9]{4}-[0-9]{2}-[0-9]{2}T[0-9]{2}:[0-9]{2}(:[0-9]{2}(\\.[0-9]{1,9})?)?(Z|[+-][0-9]{2}:[0-9]{2})?$" } }] };
    LET $text = { pipeline: [{ rule: "required_string", options: { min_length: 1, max_length: 8192 } }] };
    LET $timezone = { pipeline: [{ rule: "timezone", options: { allow_utc: true } }] };
    LET $attendees = { pipeline: [{ rule: "array_of_strings", options: { allow_empty: true } }, { rule: "array_length", options: { max_length: 100 } }, { rule: "each", options: { pipeline: [{ rule: "email", options: { max_length: 254 } }] } }] };
    LET $recipients = { pipeline: [{ rule: "array_of_strings", options: { allow_empty: true } }, { rule: "array_length", options: { max_length: 100 } }, { rule: "each", options: { pipeline: [{ rule: "email", options: { max_length: 254 } }] } }], default: [] };
    LET $page_size = { pipeline: [{ rule: "integer", options: { min_value: 1, max_value: 250 } }], default: 50 };
    LET $file_id = { pipeline: [{ rule: "regex", options: { pattern: "^[A-Za-z0-9_-]{1,256}$" } }], required: true };
    LET $events = "https://www.googleapis.com/auth/calendar.events";
    -- Curseurs des déclencheurs par interrogation : identifiant d'historique Gmail (entier non
    -- signé rendu en texte), jeton de synchronisation de l'Agenda (texte opaque)
    LET $history_id = { pipeline: [{ rule: "regex", options: { pattern: "^[0-9]{1,20}$" } }] };
    LET $sync_token = { pipeline: [{ rule: "optional_string", options: { min_length: 1, max_length: 2048 } }] };
    LET $label = { pipeline: [{ rule: "regex", options: { pattern: "^[A-Za-z0-9_-]{1,128}$" } }], default: "INBOX" };
    RETURN {
        id: "google",
        version: "0.1.0",
        labels: { name: "connect.google.name", description: "connect.google.description" },
        categories: ["calendar", "storage", "email"],
        stability: "beta",
        maintainers: ["équipe noyau"],
        documentation: "https://developers.google.com/workspace",
        hosts: { exact: ["www.googleapis.com", "oauth2.googleapis.com", "accounts.google.com"], suffixes: [] },
        base_url: "https://www.googleapis.com",
        auth: [{
            kind: "oauth2_code",
            apply: "bearer",
            authorize_url: "https://accounts.google.com/o/oauth2/v2/auth",
            token_url: "https://oauth2.googleapis.com/token",
            revoke_url: "https://oauth2.googleapis.com/revoke",
            pkce: "S256",
            scope_separator: " ",
            client_auth: "client_secret_post",
            default_scopes: ["openid", "email"],
            authorize_params: { access_type: "offline", prompt: "consent", include_granted_scopes: "true" },
            issuer: "https://accounts.google.com",
            keep_alive_days: 90
        }],
        rate_limit: { per_second: 10, level: "connection" },
        test: { operation: "userinfo" },
        whoami: { operation: "userinfo" },
        operations: [
            {
                id: "userinfo",
                effect: "read",
                scopes: ["openid", "email"],
                labels: { name: "connect.google.userinfo" },
                input: { fields: {}, unknown_keys: "reject" },
                output_example: { account_id: "1234567890", account_label: "marie@dupont.fr" }
            },
            {
                id: "calendar_event_list",
                effect: "read",
                scopes: [$events],
                max_pages: 20,
                labels: { name: "connect.google.calendar_event_list" },
                input: {
                    fields: { calendar_id: $calendar, time_min: $instant, time_max: $instant, page_size: $page_size },
                    unknown_keys: "reject"
                },
                output_example: { events: [{ id: "evt1", summary: "Réunion de chantier", start: { dateTime: "2026-12-01T09:00:00+01:00" } }] }
            },
            {
                id: "calendar_event_create",
                effect: "write",
                scopes: [$events],
                labels: { name: "connect.google.calendar_event_create" },
                input: {
                    fields: {
                        calendar_id: $calendar,
                        summary: object::extend($text, { required: true }),
                        description: $text,
                        location: $text,
                        start: object::extend($instant, { required: true }),
                        end: object::extend($instant, { required: true }),
                        time_zone: $timezone,
                        attendees: $attendees
                    },
                    unknown_keys: "reject"
                },
                output_example: { id: "evt1", html_link: "https://www.google.com/calendar/event?eid=…", status: "confirmed" }
            },
            {
                id: "calendar_event_update",
                effect: "write",
                scopes: [$events],
                labels: { name: "connect.google.calendar_event_update" },
                input: {
                    fields: {
                        calendar_id: $calendar,
                        event_id: $event_id,
                        summary: $text,
                        description: $text,
                        location: $text,
                        start: $instant,
                        end: $instant,
                        time_zone: $timezone
                    },
                    unknown_keys: "reject"
                },
                output_example: { id: "evt1", html_link: "https://www.google.com/calendar/event?eid=…", status: "confirmed" }
            },
            {
                id: "calendar_event_delete",
                effect: "write",
                scopes: [$events],
                labels: { name: "connect.google.calendar_event_delete" },
                input: { fields: { calendar_id: $calendar, event_id: $event_id }, unknown_keys: "reject" },
                output_example: { deleted: true }
            },
            {
                id: "calendar_freebusy",
                effect: "read",
                scopes: ["https://www.googleapis.com/auth/calendar.freebusy"],
                labels: { name: "connect.google.calendar_freebusy" },
                input: {
                    fields: {
                        time_min: object::extend($instant, { required: true }),
                        time_max: object::extend($instant, { required: true }),
                        calendars: { pipeline: [{ rule: "array_of_strings", options: { allow_empty: false } }, { rule: "array_length", options: { max_length: 50 } }], default: ["primary"] }
                    },
                    unknown_keys: "reject"
                },
                output_example: { calendars: { primary: { busy: [{ start: "2026-12-01T09:00:00Z", end: "2026-12-01T10:00:00Z" }] } } }
            },
            {
                id: "drive_file_list",
                effect: "read",
                scopes: ["https://www.googleapis.com/auth/drive.metadata.readonly"],
                max_pages: 20,
                labels: { name: "connect.google.drive_file_list" },
                input: {
                    fields: {
                        query: { pipeline: [{ rule: "required_string", options: { min_length: 1, max_length: 2048 } }] },
                        page_size: $page_size
                    },
                    unknown_keys: "reject"
                },
                output_example: { files: [{ id: "f1", name: "Devis.pdf", mimeType: "application/pdf" }] }
            },
            {
                id: "drive_file_get",
                effect: "read",
                scopes: ["https://www.googleapis.com/auth/drive.metadata.readonly"],
                labels: { name: "connect.google.drive_file_get" },
                input: { fields: { file_id: $file_id }, unknown_keys: "reject" },
                output_example: { id: "f1", name: "Devis.pdf", mimeType: "application/pdf", size: "2048" }
            },
            {
                id: "drive_file_upload",
                effect: "write",
                scopes: ["https://www.googleapis.com/auth/drive.file"],
                labels: { name: "connect.google.drive_file_upload" },
                input: {
                    fields: {
                        name: { pipeline: [{ rule: "filename", options: { min_length: 1, max_length: 255 } }], required: true },
                        mime_type: { pipeline: [{ rule: "mime_type" }], required: true },
                        content_base64: { pipeline: [{ rule: "max_length", options: { max_length: 4000000 } }, { rule: "base64", options: { url_safe: false, require_padding: false } }], required: true },
                        parent_id: { pipeline: [{ rule: "regex", options: { pattern: "^[A-Za-z0-9_-]{1,256}$" } }] }
                    },
                    unknown_keys: "reject"
                },
                output_example: { id: "f1", name: "Devis.pdf", mimeType: "application/pdf" }
            },
            {
                id: "gmail_message_send",
                effect: "write",
                scopes: ["https://www.googleapis.com/auth/gmail.send"],
                labels: { name: "connect.google.gmail_message_send" },
                input: {
                    fields: {
                        to: $recipients,
                        cc: $recipients,
                        bcc: $recipients,
                        subject: { pipeline: [{ rule: "required_string", options: { min_length: 1, max_length: 998 } }], required: true },
                        text: { pipeline: [{ rule: "required_string", options: { min_length: 1, max_length: 1000000 } }] },
                        html: { pipeline: [{ rule: "required_string", options: { min_length: 1, max_length: 1000000 } }] },
                        thread_id: { pipeline: [{ rule: "regex", options: { pattern: "^[A-Za-z0-9]{1,64}$" } }] }
                    },
                    unknown_keys: "reject"
                },
                output_example: { id: "18c…", thread_id: "18c…" }
            },
            {
                id: "gmail_message_list",
                effect: "read",
                scopes: ["https://www.googleapis.com/auth/gmail.readonly"],
                max_pages: 20,
                labels: { name: "connect.google.gmail_message_list" },
                input: {
                    fields: {
                        query: { pipeline: [{ rule: "required_string", options: { min_length: 1, max_length: 1024 } }] },
                        page_size: { pipeline: [{ rule: "integer", options: { min_value: 1, max_value: 500 } }], default: 50 }
                    },
                    unknown_keys: "reject"
                },
                output_example: { messages: [{ id: "18c…", threadId: "18c…" }] }
            },
            {
                id: "gmail_message_get",
                effect: "read",
                scopes: ["https://www.googleapis.com/auth/gmail.readonly"],
                labels: { name: "connect.google.gmail_message_get" },
                input: {
                    fields: {
                        message_id: { pipeline: [{ rule: "regex", options: { pattern: "^[A-Za-z0-9]{1,64}$" } }], required: true },
                        format: { pipeline: [{ rule: "enum", options: { allowed: ["metadata", "full", "minimal"], case_sensitive: true } }], default: "metadata" }
                    },
                    unknown_keys: "reject"
                },
                output_example: { id: "18c…", threadId: "18c…", snippet: "Bonjour…", headers: { From: "client@exemple.fr", Subject: "Devis" } }
            },
            {
                -- Opération de liste du déclencheur gmail_messages : sans curseur, l'identifiant
                -- d'historique courant (users.getProfile) ; avec, les messages ajoutés depuis
                -- (users.history.list, historyTypes=messageAdded)
                id: "gmail_history_list",
                effect: "read",
                scopes: ["https://www.googleapis.com/auth/gmail.readonly"],
                max_pages: 20,
                labels: { name: "connect.google.gmail_history_list" },
                input: {
                    fields: { label_id: $label, cursor: $history_id, page_size: { pipeline: [{ rule: "integer", options: { min_value: 1, max_value: 500 } }], default: 100 } },
                    unknown_keys: "reject"
                },
                output_example: { items: [{ key: "18c…", type: "message_added", data: { id: "18c…", thread_id: "18c…", label_ids: ["INBOX"] } }], cursor: "123456" }
            },
            {
                -- Opération de liste du déclencheur calendar_changes : sans curseur, synchronisation
                -- complète (events.list paginé jusqu'au nextSyncToken) ; avec, les changements
                -- depuis (syncToken)
                id: "calendar_event_changes",
                effect: "read",
                scopes: [$events],
                max_pages: 50,
                labels: { name: "connect.google.calendar_event_changes" },
                input: {
                    fields: { calendar_id: $calendar, cursor: $sync_token, page_size: { pipeline: [{ rule: "integer", options: { min_value: 1, max_value: 250 } }], default: 250 } },
                    unknown_keys: "reject"
                },
                output_example: { items: [{ key: "calendar:fbc0…", at: "2026-12-01T09:00:00.000Z", type: "confirmed", data: { id: "evt1", status: "confirmed", summary: "Réunion de chantier" } }], cursor: "CPDAlvWDx70CEPDAlvWDx70CGAU=" }
            }
        ],
        triggers: [{
            -- Canal watch de Google Agenda (events.watch) : une adresse par canal, jeton du canal
            -- tiré par Lyxal (X-Goog-Channel-Token), canal recréé avant son échéance (7 jours
            -- au plus) puis l'ancien arrêté (channels.stop) ; message sync de création accepté
            -- sans être rangé ; la notification ne porte pas les événements changés (à relire
            -- par events.list).
            id: "calendar_events",
            kind: "webhook_subscription",
            verification: "shared_token",
            signature: { header: "x-goog-channel-token" },
            handshake: "google_channel_sync",
            subscription: "google_watch",
            subscription_options: {
                path: ["calendar", "v3", "calendars", ":calendar_id", "events", "watch"],
                stop_path: ["calendar", "v3", "channels", "stop"],
                ttl_seconds: 604800
            },
            scopes: [$events],
            config: { fields: { calendar_id: $calendar }, unknown_keys: "reject" },
            event_id_headers: ["x-goog-channel-id", "x-goog-message-number"],
            event_type_header: "x-goog-resource-state",
            keep_headers: ["x-goog-channel-id", "x-goog-resource-id", "x-goog-resource-state", "x-goog-resource-uri", "x-goog-channel-expiration", "x-goog-message-number"],
            labels: { name: "connect.google.calendar_events" }
        }, {
            -- Interrogation de l'historique Gmail (plan §9.2) : la poussée Pub/Sub demanderait
            -- la vérification d'un JWT OIDC (décision L26) ; chaque message ajouté au libellé
            -- suivi est signalé une fois (clé : identifiant du message)
            id: "gmail_messages",
            kind: "polling",
            operation: "gmail_history_list",
            dedup: "key",
            interval_seconds: 300,
            scopes: ["https://www.googleapis.com/auth/gmail.readonly"],
            config: { fields: { label_id: $label }, unknown_keys: "reject" },
            labels: { name: "connect.google.gmail_messages" }
        }, {
            -- Interrogation de l'Agenda par syncToken, en complément ou à la place du canal watch
            -- (adresse publique inutile) ; chaque version d'un événement est signalée une fois
            -- (clé : identifiant et date de modification)
            id: "calendar_changes",
            kind: "polling",
            operation: "calendar_event_changes",
            dedup: "key",
            interval_seconds: 300,
            scopes: [$events],
            config: { fields: { calendar_id: $calendar }, unknown_keys: "reject" },
            labels: { name: "connect.google.calendar_changes" }
        }]
    };
} COMMENT "Google 0.1.0 : données du connecteur (Agenda, Drive, Gmail ; OAuth 2.0 avec PKCE S256)" PERMISSIONS FULL;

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
    RETURN fn::result_ok(IF type::is_string($next_token) AND string::len($next_token) > 0 { object::extend($page, { next: { page_token: $next_token } }) } ELSE { $page });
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

DEFINE FUNCTION OVERWRITE fn::connect_op_google_v0_userinfo_request($p: object) -> object {
    RETURN { method: "GET", path: ["oauth2", "v3", "userinfo"], auth: "default" };
} COMMENT "Google userinfo (OpenID Connect) : construit la requête (aucune entrée)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_google_v0_userinfo_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_google_v0_error($p); };
    IF !type::is_string($p.response.body.sub) { RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 }); };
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
        query: { sendUpdates: "all" },
        body: { json: fn::connect_op_google_v0_event($p.input) },
        auth: "default"
    };
} COMMENT "Google Agenda events.insert : construit la requête ({ input : calendar_id, summary, description, location, start, end, time_zone, attendees } ; participants prévenus)" PERMISSIONS FULL;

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
        query: { sendUpdates: "all" },
        body: { json: fn::connect_op_google_v0_event($p.input) },
        auth: "default"
    };
} COMMENT "Google Agenda events.patch : construit la requête (champs donnés seulement ; { input : calendar_id, event_id, summary, description, location, start, end, time_zone })" PERMISSIONS FULL;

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
        query: { sendUpdates: "all" },
        auth: "default"
    };
} COMMENT "Google Agenda events.delete : construit la requête ({ input : calendar_id, event_id })" PERMISSIONS FULL;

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
        fields: "nextPageToken, files(id, name, mimeType, modifiedTime, size)",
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
    RETURN fn::connect_op_google_v0_paged($p, { files: $p.response.body.files ?? [] });
} COMMENT "Google Drive files.list : lit la réponse (fichiers ; page suivante)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- drive_file_get : métadonnées d'un fichier
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_google_v0_drive_file_get_request($p: object) -> object {
    RETURN {
        method: "GET",
        path: ["drive", "v3", "files", $p.input.file_id],
        query: { fields: "id, name, mimeType, modifiedTime, size, parents, webViewLink" },
        auth: "default"
    };
} COMMENT "Google Drive files.get : construit la requête des métadonnées ({ input : file_id })" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_google_v0_drive_file_get_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_google_v0_error($p); };
    RETURN fn::result_ok({ output: $p.response.body });
} COMMENT "Google Drive files.get : lit la réponse (métadonnées du fichier)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- drive_file_upload : téléverser un petit fichier (multipart/related)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_google_v0_drive_file_upload_request($p: object) -> object {
    RETURN {
        method: "POST",
        path: ["upload", "drive", "v3", "files"],
        query: { uploadType: "multipart", fields: "id, name, mimeType" },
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
    LET $output = IF type::is_string($body.nextSyncToken) { { items: $items, cursor: $body.nextSyncToken } } ELSE { { items: $items } };
    RETURN fn::connect_op_google_v0_paged($p, $output);
} COMMENT "Google Agenda events.list par syncToken : lit la réponse (événements changés, supprimés compris : clé = « calendar: » et empreinte SHA-256 du couple identifiant / date de modification (73 caractères, quelle que soit la longueur de l'identifiant), type = état ; curseur = nextSyncToken de la dernière page ; page suivante) ; jeton périmé (410) : CONNECT_POLL_CURSOR_INVALID" PERMISSIONS FULL;
