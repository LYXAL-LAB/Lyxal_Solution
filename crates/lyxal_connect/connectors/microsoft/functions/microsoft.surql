-- ============================================================================
-- CONNECTEUR : microsoft, fonctions propres (cas particuliers et aides)
-- MODULE     : lyxal_connect
-- ============================================================================
-- Microsoft Graph (Microsoft 365) : courrier Outlook (envoyer, lister), agenda (créer, lister),
-- OneDrive (lister un dossier, téléverser un petit fichier), compte de la personne (/me : essai
-- et « qui suis-je », la réponse du point de jeton ne le portant pas). Authentification :
-- OAuth 2.0 de la plateforme d'identité Microsoft (point « common » : comptes de toute
-- organisation), PKCE S256, offline_access ; le jeton de renouvellement change à chaque usage
-- (renouvellement réservé à génération) et vit 90 jours glissants
-- (keep_alive_days : renouvellement de fond au-delà de 30 jours sans usage). Pagination par
-- @odata.nextLink, dont les paramètres sont remis tels quels (même chemin). Déclencheurs
-- mail_messages et calendar_events : abonnements Graph (schéma ms_graph_subscription) ;
-- mail_changes, calendar_changes et drive_changes : interrogation par requête delta (curseur =
-- @odata.deltaLink, précédé du début de la fenêtre pour l'agenda (calendarView/delta), pages par
-- @odata.nextLink en adresse complète, 410 : curseur repris neuf).
-- Connexion d'application (client_credentials, droits d'application de Graph, portée .default) :
-- point de jeton du locataire de l'application (étiquette d'adresse tenant, réglage de
-- l'application OAuth), sans compte humain ; essai et « qui suis-je » par GET /organization
-- (compte extérieur = le locataire).
--
-- Documentation du fournisseur : https://learn.microsoft.com/graph/api/overview,
-- https://learn.microsoft.com/entra/identity-platform/v2-oauth2-auth-code-flow,
-- https://learn.microsoft.com/graph/paging, https://learn.microsoft.com/graph/throttling,
-- https://learn.microsoft.com/graph/delta-query-overview.
--
-- Fonctions pures seulement : ni écriture, ni lecture de table, ni http::*, ni secret
-- (liste blanche de ConnectorChecker, CONNECTORS.md).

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
    IF !fn::validation_required_string($me.id, 1, NONE).valid { RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 }); };
    RETURN fn::result_ok({ output: { account_id: $me.id, account_label: $me.mail ?? $me.userPrincipalName, display_name: $me.displayName } });
} COMMENT "Microsoft Graph GET /me : lit la réponse (identifiant : account_id ; adresse ou nom principal : account_label ; nom affiché)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- organization_get : organisation (locataire), essai d'une connexion d'application
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_microsoft_v0_organization_get_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_microsoft_v0_error($p); };
    LET $organization = $p.response.body.value[0];
    IF !fn::validation_required_string($organization.id, 1, NONE).valid { RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 }); };
    RETURN fn::result_ok({ output: { account_id: $organization.id, account_label: $organization.displayName } });
} COMMENT "Microsoft Graph GET /organization : lit la réponse (identifiant du locataire : account_id ; nom de l'organisation : account_label) ; requête déclarée" PERMISSIONS FULL;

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

-- ----------------------------------------------------------------------------
-- Requêtes delta (déclencheurs mail_changes, calendar_changes, drive_changes)
-- ----------------------------------------------------------------------------
-- Première passe : début d'une synchronisation (tout l'existant, rien n'est signalé ; OneDrive :
-- token=latest, curseur seul). Pages : @odata.nextLink, adresse complète (next_url). Dernière
-- page : @odata.deltaLink, adresse complète gardée comme curseur et appelée telle quelle à la
-- passe suivante. Jeton d'état périmé (410 Gone) : CONNECT_POLL_CURSOR_INVALID (synchronisation
-- refaite). Clé : empreinte bornée de l'identifiant et de la version (changeKey, eTag), pour que
-- chaque version d'un élément soit signalée une fois, suppressions comprises.

DEFINE FUNCTION OVERWRITE fn::connect_op_microsoft_v0_delta_request($p: object, $path: array, $query: object, $headers: object) -> object {
    -- Page suivante d'une passe, puis curseur d'une passe précédente : adresses complètes rendues
    -- par Graph (hôte contrôlé par Rust)
    IF type::is_string($p.page.url) { RETURN { method: "GET", url: $p.page.url, headers: $headers, auth: "default" }; };
    IF $p.input.cursor IS NOT NONE { RETURN { method: "GET", url: $p.input.cursor, headers: $headers, auth: "default" }; };
    RETURN { method: "GET", path: $path, query: $query, headers: $headers, auth: "default" };
} COMMENT "Microsoft Graph, requête delta : page suivante (page.url : @odata.nextLink), sinon curseur (input.cursor : @odata.deltaLink de la passe précédente), sinon début d'une synchronisation ($path, $query) ; en-têtes $headers" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_microsoft_v0_delta_response($p: object, $items: array) -> object {
    -- Jeton d'état inconnu ou périmé : synchronisation à refaire
    IF $p.response.status = 410 { RETURN fn::error_result("CONNECT_POLL_CURSOR_INVALID", $p.language ?? "fr", { status: 410, provider_code: $p.response.body.error.code }); };
    IF $p.response.status != 200 { RETURN fn::connect_op_microsoft_v0_error($p); };
    LET $next = $p.response.body["@odata.nextLink"];
    LET $delta = $p.response.body["@odata.deltaLink"];
    LET $has_next = fn::validation_required_string($next, 1, NONE).valid;
    LET $has_delta = fn::validation_required_string($delta, 1, NONE).valid;
    IF !$has_next AND !$has_delta { RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 }); };
    LET $output = IF $has_delta { { items: $items, cursor: $delta } } ELSE { { items: $items } };
    RETURN fn::result_ok(IF $has_next { { output: $output, next: { url: $next } } } ELSE { { output: $output } });
} COMMENT "Microsoft Graph, requête delta : éléments ($items, { key, at, type, data }), curseur (@odata.deltaLink de la dernière page), page suivante ({ url } : @odata.nextLink) ; ni l'un ni l'autre : CONNECT_RESPONSE_INVALID ; 410 Gone : CONNECT_POLL_CURSOR_INVALID" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_microsoft_v0_compact($value: object) -> object {
    RETURN object::from_entries(array::filter(object::entries($value), |$e| $e[1] IS NOT NONE AND $e[1] IS NOT NULL));
} COMMENT "Microsoft Graph : objet sans ses champs absents ou nuls" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- mail_message_changes : changements des courriels d'un dossier (déclencheur mail_changes)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_microsoft_v0_mail_message_changes_request($p: object) -> object {
    RETURN fn::connect_op_microsoft_v0_delta_request($p,
        ["me", "mailFolders", $p.input.folder, "messages", "delta"],
        { "$select": "id,changeKey,subject,from,receivedDateTime,lastModifiedDateTime,isRead,conversationId,parentFolderId,hasAttachments,bodyPreview" },
        { prefer: "odata.maxpagesize=" + <string> $p.input.page_size });
} COMMENT "Microsoft Graph GET /me/mailFolders/{dossier}/messages/delta : construit la requête ({ input : folder, cursor (@odata.deltaLink ; absent : synchronisation du dossier), page_size (Prefer: odata.maxpagesize) ; page : { url } })" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_microsoft_v0_mail_message_changes_response($p: object) -> object {
    LET $items = array::map($p.response.body.value ?? [], |$m| {
        LET $removed = $m["@removed"] IS NOT NONE;
        RETURN {
            key: fn::utils_cache_key("mail", [$m.id, IF $removed { "removed" } ELSE { $m.changeKey ?? $m.lastModifiedDateTime ?? "" }]),
            at: $m.lastModifiedDateTime,
            type: IF $removed { "removed" } ELSE { "changed" },
            data: fn::connect_op_microsoft_v0_compact({
                id: $m.id,
                removed: $removed,
                subject: $m.subject,
                from: $m.from.emailAddress.address,
                received_at: $m.receivedDateTime,
                modified_at: $m.lastModifiedDateTime,
                is_read: $m.isRead,
                conversation_id: $m.conversationId,
                folder_id: $m.parentFolderId,
                has_attachments: $m.hasAttachments,
                preview: $m.bodyPreview
            })
        };
    });
    RETURN fn::connect_op_microsoft_v0_delta_response($p, $items);
} COMMENT "Microsoft Graph GET …/messages/delta : lit la réponse (messages créés, modifiés ou retirés : clé = « mail: » et empreinte de l'identifiant et de changeKey, type changed ou removed, résumé sans corps ; curseur = @odata.deltaLink ; page suivante = @odata.nextLink ; 410 : CONNECT_POLL_CURSOR_INVALID)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- calendar_event_changes : changements de l'agenda (déclencheur calendar_changes)
-- ----------------------------------------------------------------------------
-- Graph v1.0 ne suit les changements d'un agenda que dans une vue bornée
-- (/me/calendarView/delta?startDateTime=…&endDateTime=…, fenêtre fixée par la première requête
-- et gardée dans le deltaLink ; /me/events/delta sans fenêtre n'existe qu'en beta). Fenêtre :
-- début = jour (UTC) d'il y a past_days jours, fin = début + past_days + future_days jours.
-- Curseur = « <début de la fenêtre>|<@odata.deltaLink> » (le début, absent du deltaLink opaque,
-- sert à faire glisser la fenêtre) ; page suivante = { url (@odata.nextLink), window (début) }.
-- Glissement : au premier appel d'une passe, si la fenêtre a pris 1 jour de retard sur celle du
-- jour et que la réponse n'apporte aucun changement, ou si elle a pris 7 jours de retard,
-- CONNECT_POLL_CURSOR_INVALID : curseur repris neuf (connect.trigger.cursor_reset), premier
-- passage sur la nouvelle fenêtre sans rien signaler.

DEFINE FUNCTION OVERWRITE fn::connect_op_microsoft_v0_calendar_window($past_days: int) -> string {
    RETURN time::format(time::floor(time::now(), 1d) - duration::from_days($past_days), "%Y-%m-%dT%H:%M:%SZ");
} COMMENT "Microsoft Graph, agenda : début de la fenêtre suivie aujourd'hui (minuit UTC d'il y a $past_days jours, AAAA-MM-JJT00:00:00Z)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_microsoft_v0_calendar_cursor_window($cursor: option<string>) -> option<string> {
    IF $cursor IS NONE { RETURN NONE; };
    RETURN string::split($cursor, "|")[0];
} COMMENT "Microsoft Graph, agenda : début de la fenêtre porté par le curseur (« <début>|<deltaLink> ») ; NONE sans curseur" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_microsoft_v0_calendar_event_changes_request($p: object) -> object {
    LET $headers = { prefer: "odata.maxpagesize=" + <string> $p.input.page_size };
    -- Page suivante d'une passe, puis lien delta d'une passe précédente : adresses complètes
    -- rendues par Graph (hôte contrôlé par Rust), fenêtre gardée par Graph
    IF type::is_string($p.page.url) { RETURN { method: "GET", url: $p.page.url, headers: $headers, auth: "default" }; };
    IF $p.input.cursor IS NOT NONE {
        LET $window = fn::connect_op_microsoft_v0_calendar_cursor_window($p.input.cursor);
        RETURN { method: "GET", url: string::slice($p.input.cursor, string::len($window) + 1), headers: $headers, auth: "default" };
    };
    LET $start = fn::connect_op_microsoft_v0_calendar_window($p.input.past_days);
    LET $end = time::format(<datetime> $start + duration::from_days($p.input.past_days + $p.input.future_days), "%Y-%m-%dT%H:%M:%SZ");
    RETURN { method: "GET", path: ["me", "calendarView", "delta"], query: { startDateTime: $start, endDateTime: $end }, headers: $headers, auth: "default" };
} COMMENT "Microsoft Graph GET /me/calendarView/delta : construit la requête ({ input : past_days, future_days (fenêtre : minuit UTC d'il y a past_days jours, sur past_days + future_days jours), cursor (« <début>|<@odata.deltaLink> » ; absent : synchronisation de la fenêtre du jour), page_size (Prefer: odata.maxpagesize) ; page : { url, window } })" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_microsoft_v0_calendar_event_changes_response($p: object) -> object {
    LET $body = $p.response.body;
    LET $window = $p.page.window ?? fn::connect_op_microsoft_v0_calendar_cursor_window($p.input.cursor) ?? fn::connect_op_microsoft_v0_calendar_window($p.input.past_days);
    -- Glissement de la fenêtre, au premier appel d'une passe : 1 jour de retard et rien de changé
    -- (aucun changement perdu), ou 7 jours de retard
    IF $p.response.status = 200 AND $p.page IS NONE AND $p.input.cursor IS NOT NONE {
        LET $today = <datetime> fn::connect_op_microsoft_v0_calendar_window($p.input.past_days);
        LET $lag = IF $today > <datetime> $window { $today - <datetime> $window } ELSE { 0s };
        LET $quiet = array::len($body.value ?? []) = 0 AND type::is_string($body["@odata.deltaLink"]) AND !type::is_string($body["@odata.nextLink"]);
        IF $lag >= 7d OR ($lag >= 1d AND $quiet) {
            RETURN fn::error_result("CONNECT_POLL_CURSOR_INVALID", $p.language ?? "fr", { status: 200, provider_code: "window_moved" });
        };
    };
    LET $items = array::map($body.value ?? [], |$e| {
        LET $removed = $e["@removed"] IS NOT NONE;
        RETURN {
            key: fn::utils_cache_key("calendar", [$e.id, IF $removed { "removed" } ELSE { $e.changeKey ?? $e.lastModifiedDateTime ?? "" }]),
            at: $e.lastModifiedDateTime,
            type: IF $removed { "removed" } ELSE IF $e.isCancelled = true { "cancelled" } ELSE { "changed" },
            data: fn::connect_op_microsoft_v0_compact({
                id: $e.id,
                removed: $removed,
                subject: $e.subject,
                start: $e.start,
                end: $e.end,
                cancelled: $e.isCancelled,
                event_type: $e.type,
                series_id: $e.seriesMasterId,
                organizer: $e.organizer.emailAddress.address,
                modified_at: $e.lastModifiedDateTime,
                web_link: $e.webLink
            })
        };
    });
    LET $read = fn::connect_op_microsoft_v0_delta_response($p, $items);
    IF !$read.ok { RETURN $read; };
    LET $output = IF $read.data.output.cursor IS NONE { $read.data.output } ELSE { object::extend($read.data.output, { cursor: $window + "|" + $read.data.output.cursor }) };
    RETURN fn::result_ok(IF $read.data.next IS NONE { { output: $output } } ELSE { { output: $output, next: { url: $read.data.next.url, window: $window } } });
} COMMENT "Microsoft Graph GET /me/calendarView/delta : lit la réponse (événements et occurrences de la fenêtre créés, modifiés, annulés ou retirés : clé = « calendar: » et empreinte de l'identifiant et de changeKey, type changed, cancelled ou removed, résumé sans corps ni participants ; curseur = « <début de la fenêtre>|<@odata.deltaLink> » ; page suivante = { url (@odata.nextLink), window } ; 410 ou fenêtre à faire glisser (1 jour de retard sans changement, 7 jours de retard) : CONNECT_POLL_CURSOR_INVALID)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- drive_item_changes : changements de OneDrive (déclencheur drive_changes)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_microsoft_v0_drive_item_changes_request($p: object) -> object {
    -- Premier passage : token=latest, curseur seul (l'existant n'est pas énuméré)
    RETURN fn::connect_op_microsoft_v0_delta_request($p,
        IF $p.input.drive_id IS NONE { ["me", "drive", "root", "delta"] } ELSE { ["drives", $p.input.drive_id, "root", "delta"] },
        { token: "latest" },
        {});
} COMMENT "Microsoft Graph GET /me/drive/root/delta (ou /drives/{id}/root/delta) : construit la requête ({ input : drive_id, cursor (@odata.deltaLink ; absent : token=latest, curseur seul) ; page : { url } })" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_microsoft_v0_drive_item_changes_response($p: object) -> object {
    LET $items = array::map($p.response.body.value ?? [], |$i| {
        LET $deleted = $i.deleted IS NOT NONE;
        RETURN {
            key: fn::utils_cache_key("drive", [$i.id, IF $deleted { "deleted" } ELSE { $i.eTag ?? $i.cTag ?? $i.lastModifiedDateTime ?? "" }]),
            at: $i.lastModifiedDateTime,
            type: IF $deleted { "deleted" } ELSE IF $i.folder IS NOT NONE { "folder" } ELSE { "file" },
            data: fn::connect_op_microsoft_v0_compact({
                id: $i.id,
                deleted: $deleted,
                name: $i.name,
                folder: $i.folder IS NOT NONE,
                size: $i.size,
                mime_type: $i.file.mimeType,
                parent_id: $i.parentReference.id,
                drive_id: $i.parentReference.driveId,
                modified_at: $i.lastModifiedDateTime,
                web_url: $i.webUrl
            })
        };
    });
    RETURN fn::connect_op_microsoft_v0_delta_response($p, $items);
} COMMENT "Microsoft Graph GET …/root/delta : lit la réponse (fichiers et dossiers créés, modifiés ou supprimés : clé = « drive: » et empreinte de l'identifiant et de l'eTag, type file, folder ou deleted, résumé ; curseur = @odata.deltaLink ; page suivante = @odata.nextLink ; 410 : CONNECT_POLL_CURSOR_INVALID)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- Extensions ouvertes (opentypeextension-post, opentypeextension-update) : le nom est une entrée,
-- les données de l'appelant se mettent à la racine du corps, à côté de lui
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_microsoft_v0_extension_write($p: object, $method: string, $path: array) -> object {
    -- Graph : valeurs simples ou listes de valeurs simples ; membres réservés donnés par le connecteur
    LET $sound = array::all(object::entries($p.input.data), |$e| $e[0] NOT IN ["id", "extensionName"] AND !string::contains($e[0], "@") AND !type::is_object($e[1])
        AND (!type::is_array($e[1]) OR array::all($e[1], |$v| !type::is_array($v) AND !type::is_object($v))));
    LET $fixed = IF $method = "POST" { { "@odata.type": "microsoft.graph.openTypeExtension", extensionName: $p.input.extension_name } } ELSE { { "@odata.type": "#microsoft.graph.openTypeExtension" } };
    RETURN {
        method: $method,
        -- Donnée refusée : segment absent, requête refusée par Rust (CONNECT_REQUEST_INVALID)
        path: IF $sound { $path } ELSE { [NONE] },
        query: {},
        body: { json: object::extend($p.input.data, $fixed) },
        auth: "default"
    };
} COMMENT "Microsoft Graph : écrit une extension ouverte (nom et données de l'appelant à la racine du corps)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_microsoft_v0_contact_extension_create_request($p: object) -> object {
    RETURN fn::connect_op_microsoft_v0_extension_write($p, "POST", ["me", "contacts", $p.input.contact_id, "extensions"]);
} COMMENT "Microsoft Graph POST /me/contacts/{contact-id}/extensions : construit la requête" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_microsoft_v0_contact_extension_update_request($p: object) -> object {
    RETURN fn::connect_op_microsoft_v0_extension_write($p, "PATCH", ["me", "contacts", $p.input.contact_id, "extensions", $p.input.extension_id]);
} COMMENT "Microsoft Graph PATCH /me/contacts/{contact-id}/extensions/{extension-id} : construit la requête" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_microsoft_v0_device_extension_create_request($p: object) -> object {
    RETURN fn::connect_op_microsoft_v0_extension_write($p, "POST", ["devices", $p.input.device_id, "extensions"]);
} COMMENT "Microsoft Graph POST /devices/{device-id}/extensions : construit la requête" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_microsoft_v0_device_extension_update_request($p: object) -> object {
    RETURN fn::connect_op_microsoft_v0_extension_write($p, "PATCH", ["devices", $p.input.device_id, "extensions", $p.input.extension_id]);
} COMMENT "Microsoft Graph PATCH /devices/{device-id}/extensions/{extension-id} : construit la requête" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_microsoft_v0_event_extension_create_request($p: object) -> object {
    RETURN fn::connect_op_microsoft_v0_extension_write($p, "POST", ["me", "events", $p.input.event_id, "extensions"]);
} COMMENT "Microsoft Graph POST /me/events/{event-id}/extensions : construit la requête" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_microsoft_v0_event_extension_update_request($p: object) -> object {
    RETURN fn::connect_op_microsoft_v0_extension_write($p, "PATCH", ["me", "events", $p.input.event_id, "extensions", $p.input.extension_id]);
} COMMENT "Microsoft Graph PATCH /me/events/{event-id}/extensions/{extension-id} : construit la requête" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_microsoft_v0_list_extension_create_request($p: object) -> object {
    RETURN fn::connect_op_microsoft_v0_extension_write($p, "POST", ["me", "todo", "lists", $p.input.todo_task_list_id, "extensions"]);
} COMMENT "Microsoft Graph POST /me/todo/lists/{todoTaskList-id}/extensions : construit la requête" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_microsoft_v0_list_extension_update_request($p: object) -> object {
    RETURN fn::connect_op_microsoft_v0_extension_write($p, "PATCH", ["me", "todo", "lists", $p.input.todo_task_list_id, "extensions", $p.input.extension_id]);
} COMMENT "Microsoft Graph PATCH /me/todo/lists/{todoTaskList-id}/extensions/{extension-id} : construit la requête" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_microsoft_v0_mail_folder_message_extension_create_request($p: object) -> object {
    RETURN fn::connect_op_microsoft_v0_extension_write($p, "POST", ["me", "mailFolders", $p.input.mail_folder_id, "messages", $p.input.message_id, "extensions"]);
} COMMENT "Microsoft Graph POST /me/mailFolders/{mailFolder-id}/messages/{message-id}/extensions : construit la requête" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_microsoft_v0_me_message_extension_create_request($p: object) -> object {
    RETURN fn::connect_op_microsoft_v0_extension_write($p, "POST", ["me", "messages", $p.input.message_id, "extensions"]);
} COMMENT "Microsoft Graph POST /me/messages/{message-id}/extensions : construit la requête" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_microsoft_v0_message_extension_update_request($p: object) -> object {
    RETURN fn::connect_op_microsoft_v0_extension_write($p, "PATCH", ["me", "messages", $p.input.message_id, "extensions", $p.input.extension_id]);
} COMMENT "Microsoft Graph PATCH /me/messages/{message-id}/extensions/{extension-id} : construit la requête" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_microsoft_v0_task_extension_create_request($p: object) -> object {
    RETURN fn::connect_op_microsoft_v0_extension_write($p, "POST", ["me", "todo", "lists", $p.input.todo_task_list_id, "tasks", $p.input.todo_task_id, "extensions"]);
} COMMENT "Microsoft Graph POST /me/todo/lists/{todoTaskList-id}/tasks/{todoTask-id}/extensions : construit la requête" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_microsoft_v0_task_extension_update_request($p: object) -> object {
    RETURN fn::connect_op_microsoft_v0_extension_write($p, "PATCH", ["me", "todo", "lists", $p.input.todo_task_list_id, "tasks", $p.input.todo_task_id, "extensions", $p.input.extension_id]);
} COMMENT "Microsoft Graph PATCH /me/todo/lists/{todoTaskList-id}/tasks/{todoTask-id}/extensions/{extension-id} : construit la requête" PERMISSIONS FULL;
