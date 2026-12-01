-- ============================================================================
-- CONNECTEUR : microsoft, version 0.1.0
-- MODULE     : lyxal_connect
-- ============================================================================
-- Microsoft Graph (Microsoft 365) : courrier Outlook (envoyer, lister), agenda (créer, lister),
-- OneDrive (lister un dossier, téléverser un petit fichier), compte de la personne (/me : essai
-- et « qui suis-je », la réponse du point de jeton ne le portant pas). Authentification :
-- OAuth 2.0 de la plateforme d'identité Microsoft (point « common » : comptes de toute
-- organisation), PKCE S256, offline_access ; le jeton de renouvellement change à chaque usage
-- (renouvellement réservé à génération, plan §8.3) et vit 90 jours glissants
-- (keep_alive_days : renouvellement de fond au-delà de 30 jours sans usage). Pagination par
-- @odata.nextLink, dont les paramètres sont remis tels quels (même chemin). Déclencheurs
-- mail_messages et calendar_events : abonnements Graph (schéma ms_graph_subscription) ;
-- client_credentials par locataire : plus tard (plan §8.4, adresse du locataire à déclarer).
--
-- Documentation du fournisseur : https://learn.microsoft.com/graph/api/overview,
-- https://learn.microsoft.com/entra/identity-platform/v2-oauth2-auth-code-flow,
-- https://learn.microsoft.com/graph/paging, https://learn.microsoft.com/graph/throttling.
--
-- Fonctions pures seulement : ni écriture, ni lecture de table, ni http::*, ni secret
-- (liste blanche de ConnectorChecker, CONNECTORS.md).

-- ----------------------------------------------------------------------------
-- Données du connecteur
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_microsoft_v0_definition() -> object {
    LET $top = { pipeline: [{ rule: "integer", options: { min_value: 1, max_value: 100 } }], default: 25 };
    -- Date et heure ISO 8601, décalage facultatif (heure locale avec le fuseau time_zone)
    LET $instant = { pipeline: [{ rule: "regex", options: { pattern: "^[0-9]{4}-[0-9]{2}-[0-9]{2}T[0-9]{2}:[0-9]{2}(:[0-9]{2}(\\.[0-9]{1,9})?)?(Z|[+-][0-9]{2}:[0-9]{2})?$" } }] };
    LET $text = { pipeline: [{ rule: "required_string", options: { min_length: 1, max_length: 8192 } }] };
    LET $recipients = { pipeline: [{ rule: "array_of_strings", options: { allow_empty: true } }, { rule: "array_length", options: { max_length: 100 } }, { rule: "each", options: { pipeline: [{ rule: "email", options: { max_length: 254 } }] } }], default: [] };
    LET $item = { pipeline: [{ rule: "regex", options: { pattern: "^[A-Za-z0-9!_.-]{1,256}$" } }] };
    RETURN {
        id: "microsoft",
        version: "0.1.0",
        labels: { name: "connect.microsoft.name", description: "connect.microsoft.description" },
        categories: ["email", "calendar", "storage"],
        stability: "beta",
        maintainers: ["équipe noyau"],
        documentation: "https://learn.microsoft.com/graph/api/overview",
        hosts: { exact: ["graph.microsoft.com", "login.microsoftonline.com"], suffixes: [] },
        base_url: "https://graph.microsoft.com/v1.0",
        auth: [{
            kind: "oauth2_code",
            apply: "bearer",
            authorize_url: "https://login.microsoftonline.com/common/oauth2/v2.0/authorize",
            token_url: "https://login.microsoftonline.com/common/oauth2/v2.0/token",
            pkce: "S256",
            scope_separator: " ",
            client_auth: "client_secret_post",
            default_scopes: ["offline_access", "User.Read"],
            authorize_params: { prompt: "select_account" },
            keep_alive_days: 30
        }],
        rate_limit: { per_second: 10, level: "connection" },
        test: { operation: "me" },
        whoami: { operation: "me" },
        operations: [
            {
                id: "me",
                effect: "read",
                scopes: ["User.Read"],
                labels: { name: "connect.microsoft.me" },
                input: { fields: {}, unknown_keys: "reject" },
                output_example: { account_id: "6c2f…", account_label: "marie@dupont.fr", display_name: "Marie Dupont" }
            },
            {
                id: "mail_send",
                effect: "write",
                scopes: ["Mail.Send"],
                labels: { name: "connect.microsoft.mail_send" },
                input: {
                    fields: {
                        to: $recipients,
                        cc: $recipients,
                        subject: { pipeline: [{ rule: "required_string", options: { min_length: 1, max_length: 998 } }], required: true },
                        body: { pipeline: [{ rule: "required_string", options: { min_length: 1, max_length: 1000000 } }], required: true },
                        html: { pipeline: [{ rule: "boolean" }], default: false },
                        save_to_sent_items: { pipeline: [{ rule: "boolean" }], default: true }
                    },
                    unknown_keys: "reject"
                },
                output_example: { sent: true }
            },
            {
                id: "mail_message_list",
                effect: "read",
                scopes: ["Mail.Read"],
                max_pages: 20,
                labels: { name: "connect.microsoft.mail_message_list" },
                input: { fields: { top: $top, folder: { pipeline: [{ rule: "enum", options: { allowed: ["inbox", "sentitems", "drafts", "archive"], case_sensitive: true } }], default: "inbox" } }, unknown_keys: "reject" },
                output_example: { messages: [{ id: "AAMk…", subject: "Devis", from: "client@exemple.fr", receivedDateTime: "2026-11-30T08:00:00Z" }] }
            },
            {
                id: "calendar_event_create",
                effect: "write",
                scopes: ["Calendars.ReadWrite"],
                labels: { name: "connect.microsoft.calendar_event_create" },
                input: {
                    fields: {
                        subject: object::extend($text, { required: true }),
                        body: $text,
                        location: $text,
                        start: object::extend($instant, { required: true }),
                        end: object::extend($instant, { required: true }),
                        time_zone: { pipeline: [{ rule: "timezone", options: { allow_utc: true } }], default: "UTC" },
                        attendees: $recipients
                    },
                    unknown_keys: "reject"
                },
                output_example: { id: "AAMk…", web_link: "https://outlook.office365.com/owa/?itemid=…" }
            },
            {
                id: "calendar_event_list",
                effect: "read",
                scopes: ["Calendars.Read"],
                max_pages: 20,
                labels: { name: "connect.microsoft.calendar_event_list" },
                input: { fields: { start: $instant, end: $instant, top: $top }, unknown_keys: "reject" },
                output_example: { events: [{ id: "AAMk…", subject: "Réunion de chantier", start: { dateTime: "2026-12-01T09:00:00", timeZone: "UTC" } }] }
            },
            {
                id: "drive_item_list",
                effect: "read",
                scopes: ["Files.Read"],
                max_pages: 20,
                labels: { name: "connect.microsoft.drive_item_list" },
                input: { fields: { folder_id: $item, top: $top }, unknown_keys: "reject" },
                output_example: { items: [{ id: "01AB…", name: "Devis.pdf", size: 2048, folder: false }] }
            },
            {
                id: "drive_file_upload",
                effect: "write",
                scopes: ["Files.ReadWrite"],
                labels: { name: "connect.microsoft.drive_file_upload" },
                input: {
                    fields: {
                        name: { pipeline: [{ rule: "filename", options: { min_length: 1, max_length: 255 } }], required: true },
                        folder_id: $item,
                        mime_type: { pipeline: [{ rule: "mime_type" }], default: "application/octet-stream" },
                        content_base64: { pipeline: [{ rule: "max_length", options: { max_length: 4000000 } }, { rule: "base64", options: { url_safe: false, require_padding: false } }], required: true }
                    },
                    unknown_keys: "reject"
                },
                output_example: { id: "01AB…", name: "Devis.pdf", size: 2048, web_url: "https://…" }
            }
        ],
        triggers: [
            {
                -- Abonnement Graph aux messages de la boîte (créés) : poignée de main
                -- validationToken à la création, clientState tiré par Lyxal et comparé dans
                -- chaque élément du lot (value), renouvelé avant son échéance (≈ 3 jours au
                -- plus), notifications de cycle de vie à la même adresse
                id: "mail_messages",
                kind: "webhook_subscription",
                verification: "shared_token",
                signature: { pointer: "/clientState" },
                handshake: "ms_graph_validation_token",
                subscription: "ms_graph_subscription",
                subscription_options: { resource: "me/messages", change_type: "created", ttl_seconds: 252000 },
                scopes: ["Mail.Read"],
                items: "/value",
                event_type: "/changeType",
                labels: { name: "connect.microsoft.mail_messages" }
            },
            {
                -- Abonnement Graph aux événements de l'agenda (créés, modifiés, supprimés)
                id: "calendar_events",
                kind: "webhook_subscription",
                verification: "shared_token",
                signature: { pointer: "/clientState" },
                handshake: "ms_graph_validation_token",
                subscription: "ms_graph_subscription",
                subscription_options: { resource: "me/events", change_type: "created,updated,deleted", ttl_seconds: 252000 },
                scopes: ["Calendars.Read"],
                items: "/value",
                event_type: "/changeType",
                labels: { name: "connect.microsoft.calendar_events" }
            }
        ]
    };
} COMMENT "Microsoft Graph 0.1.0 : données du connecteur (Outlook, agenda, OneDrive ; OAuth 2.0 avec PKCE S256)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- Aides : erreurs, page suivante, destinataires
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_microsoft_v0_error($p: object) -> object {
    LET $language = $p.language ?? "fr";
    LET $status = $p.response.status;
    LET $code = $p.response.body.error.code;
    LET $details = { status: $status, provider_code: $code };
    IF $status = 401 { RETURN fn::error_result("CONNECT_REMOTE_AUTH_FAILED", $language, $details); };
    IF $status = 429 { RETURN fn::error_result("CONNECT_REMOTE_RATE_LIMITED", $language, object::extend($details, { retry_after: $p.response.headers["retry-after"] })); };
    IF $status = 403 AND $code IN ["Authorization_RequestDenied", "ErrorAccessDenied", "AccessDenied"] {
        RETURN fn::error_result("CONNECT_SCOPE_MISSING", $language, $details);
    };
    IF $status >= 500 { RETURN fn::error_result("CONNECT_REMOTE_UNAVAILABLE", $language, object::extend($details, { retry_after: $p.response.headers["retry-after"] })); };
    RETURN fn::error_result("CONNECT_REMOTE_REJECTED", $language, $details);
} COMMENT "Microsoft Graph : erreur d'une réponse hors 2xx (jeton refusé, débit avec Retry-After, droit refusé, indisponibilité, autre refus avec le code de Graph)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_microsoft_v0_next($link: any) -> any {
    IF !type::is_string($link) OR !string::contains($link, "?") { RETURN NONE; };
    LET $pairs = array::filter(string::split(string::split($link, "?")[1], "&"), |$pair| string::contains($pair, "="));
    RETURN { query: object::from_entries(array::map($pairs, |$pair| [
        fn::utils_decode_uri(string::split($pair, "=")[0]),
        fn::utils_decode_uri(array::join(array::slice(string::split($pair, "="), 1), "="))
    ])) };
} COMMENT "Microsoft Graph : page suivante d'un @odata.nextLink ({ query } : ses paramètres décodés, remis tels quels sur le même chemin) ; NONE sur la dernière page" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_microsoft_v0_paged($p: object, $output: object) -> object {
    LET $next = fn::connect_op_microsoft_v0_next($p.response.body["@odata.nextLink"]);
    RETURN fn::result_ok(IF $next IS NONE { { output: $output } } ELSE { { output: $output, next: $next } });
} COMMENT "Microsoft Graph : page de résultat ($output) et page suivante (@odata.nextLink)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_microsoft_v0_query($p: object, $first: object) -> object {
    RETURN IF $p.page.query IS NONE { $first } ELSE { $p.page.query };
} COMMENT "Microsoft Graph : paramètres de la première page, ou ceux de @odata.nextLink pour la suivante" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_microsoft_v0_recipients($addresses: any) -> array {
    RETURN array::map($addresses ?? [], |$address| { emailAddress: { address: $address } });
} COMMENT "Microsoft Graph : destinataires ({ emailAddress: { address } }) d'une liste d'adresses" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- me : essai et « qui suis-je »
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_microsoft_v0_me_request($p: object) -> object {
    RETURN { method: "GET", path: ["me"], query: { "$select": "id,displayName,userPrincipalName,mail" }, auth: "default" };
} COMMENT "Microsoft Graph GET /me : construit la requête (aucune entrée)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_microsoft_v0_me_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_microsoft_v0_error($p); };
    LET $me = $p.response.body;
    IF !type::is_string($me.id) { RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 }); };
    RETURN fn::result_ok({ output: { account_id: $me.id, account_label: $me.mail ?? $me.userPrincipalName, display_name: $me.displayName } });
} COMMENT "Microsoft Graph GET /me : lit la réponse (identifiant : account_id ; adresse ou nom principal : account_label ; nom affiché)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- mail_send : envoyer un courriel
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_microsoft_v0_mail_send_request($p: object) -> object {
    RETURN {
        method: "POST",
        path: ["me", "sendMail"],
        body: { json: {
            message: {
                subject: $p.input.subject,
                body: { contentType: IF $p.input.html { "HTML" } ELSE { "Text" }, content: $p.input.body },
                toRecipients: fn::connect_op_microsoft_v0_recipients($p.input.to),
                ccRecipients: fn::connect_op_microsoft_v0_recipients($p.input.cc)
            },
            saveToSentItems: $p.input.save_to_sent_items
        } },
        auth: "default"
    };
} COMMENT "Microsoft Graph POST /me/sendMail : construit la requête ({ input : to, cc, subject, body, html, save_to_sent_items })" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_microsoft_v0_mail_send_response($p: object) -> object {
    IF $p.response.status = 202 { RETURN fn::result_ok({ output: { sent: true } }); };
    RETURN fn::connect_op_microsoft_v0_error($p);
} COMMENT "Microsoft Graph POST /me/sendMail : lit la réponse (202 : accepté pour l'envoi)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- mail_message_list : lister les messages d'un dossier
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_microsoft_v0_mail_message_list_request($p: object) -> object {
    RETURN {
        method: "GET",
        path: ["me", "mailFolders", $p.input.folder, "messages"],
        query: fn::connect_op_microsoft_v0_query($p, {
            "$top": <string> $p.input.top,
            "$select": "id,subject,from,receivedDateTime,isRead,bodyPreview",
            "$orderby": "receivedDateTime desc"
        }),
        auth: "default"
    };
} COMMENT "Microsoft Graph GET /me/mailFolders/{dossier}/messages : construit la requête ({ input : folder, top ; page : { query } })" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_microsoft_v0_mail_message_list_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_microsoft_v0_error($p); };
    RETURN fn::connect_op_microsoft_v0_paged($p, { messages: array::map($p.response.body.value ?? [], |$m| {
        id: $m.id,
        subject: $m.subject,
        from: $m.from.emailAddress.address,
        received_at: $m.receivedDateTime,
        is_read: $m.isRead,
        preview: $m.bodyPreview
    }) });
} COMMENT "Microsoft Graph GET /me/mailFolders/{dossier}/messages : lit la réponse (messages résumés ; page suivante)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- calendar_event_create : créer un événement
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_microsoft_v0_calendar_event_create_request($p: object) -> object {
    LET $created = {
        subject: $p.input.subject,
        start: { dateTime: $p.input.start, timeZone: $p.input.time_zone },
        end: { dateTime: $p.input.end, timeZone: $p.input.time_zone },
        attendees: array::map($p.input.attendees ?? [], |$address| { emailAddress: { address: $address }, type: "required" })
    };
    LET $described = IF $p.input.body IS NONE { $created } ELSE { object::extend($created, { body: { contentType: "Text", content: $p.input.body } }) };
    RETURN {
        method: "POST",
        path: ["me", "events"],
        body: { json: IF $p.input.location IS NONE { $described } ELSE { object::extend($described, { location: { displayName: $p.input.location } }) } },
        auth: "default"
    };
} COMMENT "Microsoft Graph POST /me/events : construit la requête ({ input : subject, body, location, start, end, time_zone, attendees })" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_microsoft_v0_calendar_event_create_response($p: object) -> object {
    IF $p.response.status != 201 { RETURN fn::connect_op_microsoft_v0_error($p); };
    RETURN fn::result_ok({ output: { id: $p.response.body.id, web_link: $p.response.body.webLink } });
} COMMENT "Microsoft Graph POST /me/events : lit la réponse (201 : identifiant et lien de l'événement)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- calendar_event_list : lister les événements (vue d'agenda si une période est donnée)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_microsoft_v0_calendar_event_list_request($p: object) -> object {
    LET $view = $p.input.start IS NOT NONE AND $p.input.end IS NOT NONE;
    LET $first = { "$top": <string> $p.input.top, "$select": "id,subject,start,end,location,webLink" };
    RETURN {
        method: "GET",
        path: IF $view { ["me", "calendarView"] } ELSE { ["me", "events"] },
        query: fn::connect_op_microsoft_v0_query($p, IF $view { object::extend($first, { startDateTime: $p.input.start, endDateTime: $p.input.end }) } ELSE { $first }),
        auth: "default"
    };
} COMMENT "Microsoft Graph GET /me/events, ou /me/calendarView pour une période : construit la requête ({ input : start, end, top ; page : { query } })" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_microsoft_v0_calendar_event_list_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_microsoft_v0_error($p); };
    RETURN fn::connect_op_microsoft_v0_paged($p, { events: $p.response.body.value ?? [] });
} COMMENT "Microsoft Graph GET /me/events : lit la réponse (événements ; page suivante)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- drive_item_list : lister un dossier OneDrive
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_microsoft_v0_drive_item_list_request($p: object) -> object {
    RETURN {
        method: "GET",
        path: IF $p.input.folder_id IS NONE { ["me", "drive", "root", "children"] } ELSE { ["me", "drive", "items", $p.input.folder_id, "children"] },
        query: fn::connect_op_microsoft_v0_query($p, { "$top": <string> $p.input.top, "$select": "id,name,size,folder,file,webUrl,lastModifiedDateTime" }),
        auth: "default"
    };
} COMMENT "Microsoft Graph GET /me/drive/root/children (ou d'un dossier) : construit la requête ({ input : folder_id, top ; page : { query } })" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_microsoft_v0_drive_item_list_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_microsoft_v0_error($p); };
    RETURN fn::connect_op_microsoft_v0_paged($p, { items: array::map($p.response.body.value ?? [], |$i| {
        id: $i.id,
        name: $i.name,
        size: $i.size,
        folder: $i.folder IS NOT NONE,
        mime_type: $i.file.mimeType,
        web_url: $i.webUrl,
        modified_at: $i.lastModifiedDateTime
    }) });
} COMMENT "Microsoft Graph GET …/children : lit la réponse (éléments résumés ; page suivante)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- drive_file_upload : téléverser un petit fichier (4 Mio au plus, envoi simple)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_microsoft_v0_drive_file_upload_request($p: object) -> object {
    RETURN {
        method: "PUT",
        path: IF $p.input.folder_id IS NONE {
            ["me", "drive", "root:", $p.input.name + ":", "content"]
        } ELSE {
            ["me", "drive", "items", $p.input.folder_id + ":", $p.input.name + ":", "content"]
        },
        query: { "@microsoft.graph.conflictBehavior": "rename" },
        body: { base64: $p.input.content_base64, content_type: $p.input.mime_type },
        auth: "default"
    };
} COMMENT "Microsoft Graph PUT /me/drive/root:/{nom}:/content (ou dans un dossier) : construit la requête ; un nom déjà pris est renommé ({ input : name, folder_id, mime_type, content_base64 })" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_microsoft_v0_drive_file_upload_response($p: object) -> object {
    IF $p.response.status NOT IN [200, 201] { RETURN fn::connect_op_microsoft_v0_error($p); };
    LET $item = $p.response.body;
    RETURN fn::result_ok({ output: { id: $item.id, name: $item.name, size: $item.size, web_url: $item.webUrl } });
} COMMENT "Microsoft Graph PUT …/content : lit la réponse (identifiant, nom, taille, lien du fichier)" PERMISSIONS FULL;
