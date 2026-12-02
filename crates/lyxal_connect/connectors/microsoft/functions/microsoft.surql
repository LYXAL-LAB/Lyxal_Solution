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
-- mail_messages et calendar_events : abonnements Graph (schéma ms_graph_subscription).
-- Connexion d'application (client_credentials, droits d'application de Graph, portée .default) :
-- point de jeton du locataire de l'application (étiquette d'adresse tenant, réglage de
-- l'application OAuth), sans compte humain ; essai et « qui suis-je » par GET /organization
-- (compte extérieur = le locataire).
--
-- Documentation du fournisseur : https://learn.microsoft.com/graph/api/overview,
-- https://learn.microsoft.com/entra/identity-platform/v2-oauth2-auth-code-flow,
-- https://learn.microsoft.com/graph/paging, https://learn.microsoft.com/graph/throttling.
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
    IF !type::is_string($me.id) { RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 }); };
    RETURN fn::result_ok({ output: { account_id: $me.id, account_label: $me.mail ?? $me.userPrincipalName, display_name: $me.displayName } });
} COMMENT "Microsoft Graph GET /me : lit la réponse (identifiant : account_id ; adresse ou nom principal : account_label ; nom affiché)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- organization_get : organisation (locataire), essai d'une connexion d'application
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_microsoft_v0_organization_get_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_microsoft_v0_error($p); };
    LET $organization = $p.response.body.value[0];
    IF !type::is_string($organization.id) { RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 }); };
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
