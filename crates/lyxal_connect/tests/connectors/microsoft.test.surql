-- lyxal-test: assertions
-- Connecteur microsoft (Graph) : opérations écrites à la main et une opération générée
-- (user_list) ; les cas enregistrés des 2 669 opérations sont rejoués par tests/it/execute.rs.
-- Joués sous l'identité sans droits des fonctions de connecteurs : requêtes attendues (chemins
-- sous /v1.0, paramètres $select et $top, vue d'agenda pour une période, téléversement par
-- chemin), réponses (succès, 202 de sendMail, 201 d'un événement, page suivante par
-- @odata.nextLink décodée, jeton refusé, débit avec Retry-After, droit refusé, indisponibilité).
-- connecteurs: microsoft
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : OAuth de la plateforme d'identité (common, PKCE), renouvellement de fond, opérations
-- en tant que: runner
{
    LET $pkg = fn::test_connector_microsoft();
    LET $data = object::extend($pkg.header, { operations: $pkg.operations });
    RETURN $data.id = "microsoft" AND $data.version = "0.2.0"
        AND array::len($data.operations) = 2671 AND array::len($data.services) = 29
        AND array::all(["me", "organization_get", "mail_send", "mail_message_list", "mail_message_changes", "calendar_event_create", "calendar_event_list", "calendar_event_changes", "drive_item_list", "drive_file_upload", "drive_item_changes"], |$id| $id IN $data.operations.id)
        AND $data.test.operation = "me" AND $data.whoami.operation = "me"
        AND $data.auth[0].keep_alive_days = 30 AND $data.auth[0].default_scopes == ["offline_access", "User.Read"]
        AND array::len($data.auth[0].offered_scopes) > 0 AND array::len($data.auth[0].offered_scopes) <= 500
        AND "Group.ReadBasic.All" IN $data.auth[0].offered_scopes AND $data.auth[1].offered_scopes IS NONE
        AND $data.auth[1].kind = "oauth2_client_credentials" AND $data.auth[1].token_url = "https://login.microsoftonline.com/{tenant}/oauth2/v2.0/token"
        AND $data.auth[1].default_scopes == ["https://graph.microsoft.com/.default"] AND $data.auth[1].test.operation = "organization_get"
        AND $data.address_labels.tenant.source = "app"
        AND $data.base_url = "https://graph.microsoft.com/v1.0";
};

-- test: user_list (opération générée) : $select en texte à virgules, $top en texte, en-tête facultatif absent, page suivante par @odata.nextLink, permission de moindre privilège exigée
-- en tant que: runner
{
    LET $op = array::find(fn::test_connector_microsoft().operations, |$o| $o.id = "user_list");
    RETURN fn::connect_declared_request($op, { input: { select: "id,displayName", top: 5 }, config: {}, account: {}, language: "fr" })
            == { method: "GET", path: ["users"], query: { "$select": "id,displayName", "$top": "5" }, headers: {}, auth: "default" }
        AND $op.pagination == { style: "next_url", next: "/@odata.nextLink" } AND $op.errors.style = "graph"
        AND $op.scopes == ["User.ReadBasic.All"] AND $op.output.pointer = "/value" AND $op.output.key = "users" AND $op.output.redact CONTAINSALL ["password", "secretKey"];
};

-- test: opérations générées : ressource unique rendue entière (lecteur), membres d'une conversation gardés et exigés, liaisons OData d'un groupe
-- en tant que: runner
{
    LET $ops = fn::test_connector_microsoft().operations;
    LET $drive = array::find($ops, |$o| $o.id = "me_default_drive_get");
    LET $chat = array::find($ops, |$o| $o.id = "chat_create");
    LET $group = array::find($ops, |$o| $o.id = "group_create");
    LET $members = [{ "@odata.type": "#microsoft.graph.aadUserConversationMember", roles: ["owner"], "user@odata.bind": "https://graph.microsoft.com/v1.0/users('u1')" }];
    RETURN $drive.output.pointer IS NONE AND "@microsoft.graph.downloadUrl" INSIDE $drive.output.redact AND $drive.scopes == ["Files.Read"]
        AND $chat.input.fields.members.required = true AND $chat.scopes == ["Chat.Create"]
        AND fn::connect_declared_request($chat, { input: { chat_type: "oneOnOne", members: $members }, config: {}, account: {}, language: "fr" }).body
            == { json: { chatType: "oneOnOne", members: $members } }
        AND fn::connect_declared_request($group, { input: { display_name: "Chantier", mail_enabled: false, mail_nickname: "chantier", security_enabled: true, owners_odata_bind: ["https://graph.microsoft.com/v1.0/users('u1')"] }, config: {}, account: {}, language: "fr" }).body.json["owners@odata.bind"]
            == ["https://graph.microsoft.com/v1.0/users('u1')"];
};

-- test: me : requête et compte (identifiant, adresse, sinon nom principal) ; réponse illisible
-- en tant que: runner
RETURN fn::connect_op_microsoft_v0_me_request({ input: {}, config: {}, account: {}, language: "fr" })
        == { method: "GET", path: ["me"], query: { "$select": "id,displayName,userPrincipalName,mail" }, auth: "default" }
    AND fn::connect_op_microsoft_v0_me_response({ response: { status: 200, headers: {}, body: { id: "6c2f", displayName: "Marie Dupont", userPrincipalName: "marie@dupont.onmicrosoft.com" } }, input: {}, language: "fr" }).data
        == { output: { account_id: "6c2f", account_label: "marie@dupont.onmicrosoft.com", display_name: "Marie Dupont" } }
    AND fn::connect_op_microsoft_v0_me_response({ response: { status: 200, headers: {}, body: {} }, input: {}, language: "fr" }).error.code == "CONNECT_RESPONSE_INVALID";

-- test: organization_get (essai d'une connexion d'application) : requête déclarée, locataire lu, réponse illisible, droit refusé
-- en tant que: runner
{
    LET $op = array::find(fn::test_connector_microsoft().operations, |$o| $o.id = "organization_get");
    RETURN fn::connect_declared_request($op, { input: {}, config: {}, account: {}, language: "fr" })
            == { method: "GET", path: ["organization"], query: { "$select": "id,displayName" }, headers: {}, auth: "default" }
        AND fn::connect_op_microsoft_v0_organization_get_response({ response: { status: 200, headers: {}, body: { value: [{ id: "8c1d2c7e-0b6a-4f5e-9a51-3c2d1e0f9a8b", displayName: "Dupont BTP" }] } }, input: {}, language: "fr" }).data
            == { output: { account_id: "8c1d2c7e-0b6a-4f5e-9a51-3c2d1e0f9a8b", account_label: "Dupont BTP" } }
        AND fn::connect_op_microsoft_v0_organization_get_response({ response: { status: 200, headers: {}, body: { value: [] } }, input: {}, language: "fr" }).error.code == "CONNECT_RESPONSE_INVALID"
        AND fn::connect_op_microsoft_v0_organization_get_response({ response: { status: 403, headers: {}, body: { error: { code: "Authorization_RequestDenied" } } }, input: {}, language: "fr" }).error.code == "CONNECT_SCOPE_MISSING";
};

-- test: mail_send : message (texte ou HTML, destinataires) ; accepté (202) ; débit
-- en tant que: runner
RETURN fn::connect_op_microsoft_v0_mail_send_request({ input: { to: ["paul@exemple.fr"], cc: [], subject: "Devis", body: "<p>Bonjour</p>", html: true, save_to_sent_items: true }, config: {}, account: {}, language: "fr" })
        == {
            method: "POST",
            path: ["me", "sendMail"],
            body: { json: {
                message: {
                    subject: "Devis",
                    body: { contentType: "HTML", content: "<p>Bonjour</p>" },
                    toRecipients: [{ emailAddress: { address: "paul@exemple.fr" } }],
                    ccRecipients: []
                },
                saveToSentItems: true
            } },
            auth: "default"
        }
    AND fn::connect_op_microsoft_v0_mail_send_response({ response: { status: 202, headers: {} }, input: {}, language: "fr" }).data == { output: { sent: true } }
    AND fn::connect_op_microsoft_v0_mail_send_response({ response: { status: 429, headers: { "retry-after": "10" }, body: { error: { code: "TooManyRequests" } } }, input: {}, language: "fr" }).error.details
        == { status: 429, provider_code: "TooManyRequests", retry_after: "10" };

-- test: mail_message_list : première page ; page suivante (paramètres de @odata.nextLink)
-- en tant que: runner
RETURN fn::connect_op_microsoft_v0_mail_message_list_request({ input: { folder: "inbox", top: 25 }, config: {}, account: {}, language: "fr" })
        == {
            method: "GET",
            path: ["me", "mailFolders", "inbox", "messages"],
            query: { "$top": "25", "$select": "id,subject,from,receivedDateTime,isRead,bodyPreview", "$orderby": "receivedDateTime desc" },
            auth: "default"
        }
    AND fn::connect_op_microsoft_v0_mail_message_list_request({ input: { folder: "inbox", top: 25 }, config: {}, account: {}, page: { query: { "$skiptoken": "abc=" } }, language: "fr" }).query == { "$skiptoken": "abc=" };

-- test: mail_message_list : messages résumés et page suivante décodée ; droit refusé
-- en tant que: runner
{
    LET $call = |$status: int, $body: any| fn::connect_op_microsoft_v0_mail_message_list_response({ response: { status: $status, headers: {}, body: $body }, input: {}, language: "fr" });
    LET $body = {
        value: [{ id: "m1", subject: "Devis", from: { emailAddress: { address: "client@exemple.fr" } }, receivedDateTime: "2026-11-30T08:00:00Z", isRead: false, bodyPreview: "Bonjour" }],
        "@odata.nextLink": "https://graph.microsoft.com/v1.0/me/mailFolders/inbox/messages?%24top=25&%24skiptoken=ab%3Dcd=="
    };
    RETURN ($call(200, $body)).data == {
            output: { messages: [{ id: "m1", subject: "Devis", from: "client@exemple.fr", received_at: "2026-11-30T08:00:00Z", is_read: false, preview: "Bonjour" }] },
            next: { query: { "$top": "25", "$skiptoken": "ab=cd==" } }
        }
        AND ($call(200, { value: [] })).data == { output: { messages: [] } }
        AND ($call(403, { error: { code: "ErrorAccessDenied" } })).error.code == "CONNECT_SCOPE_MISSING";
};

-- test: calendar_event_create : événement (corps, lieu, participants) ; créé (201) ; jeton refusé
-- en tant que: runner
RETURN fn::connect_op_microsoft_v0_calendar_event_create_request({ input: { subject: "Réunion", body: "Ordre du jour", location: "Chantier", start: "2026-12-01T09:00:00", end: "2026-12-01T10:00:00", time_zone: "Europe/Paris", attendees: ["paul@exemple.fr"] }, config: {}, account: {}, language: "fr" })
        == {
            method: "POST",
            path: ["me", "events"],
            body: { json: {
                subject: "Réunion",
                start: { dateTime: "2026-12-01T09:00:00", timeZone: "Europe/Paris" },
                end: { dateTime: "2026-12-01T10:00:00", timeZone: "Europe/Paris" },
                attendees: [{ emailAddress: { address: "paul@exemple.fr" }, type: "required" }],
                body: { contentType: "Text", content: "Ordre du jour" },
                location: { displayName: "Chantier" }
            } },
            auth: "default"
        }
    AND fn::connect_op_microsoft_v0_calendar_event_create_response({ response: { status: 201, headers: {}, body: { id: "e1", webLink: "https://outlook.office365.com/owa/?itemid=e1" } }, input: {}, language: "fr" }).data
        == { output: { id: "e1", web_link: "https://outlook.office365.com/owa/?itemid=e1" } }
    AND fn::connect_op_microsoft_v0_calendar_event_create_response({ response: { status: 401, headers: {}, body: { error: { code: "InvalidAuthenticationToken" } } }, input: {}, language: "fr" }).error.code == "CONNECT_REMOTE_AUTH_FAILED";

-- test: calendar_event_list : liste simple ou vue d'agenda d'une période ; événements ; panne
-- en tant que: runner
RETURN fn::connect_op_microsoft_v0_calendar_event_list_request({ input: { top: 10 }, config: {}, account: {}, language: "fr" })
        == { method: "GET", path: ["me", "events"], query: { "$top": "10", "$select": "id,subject,start,end,location,webLink" }, auth: "default" }
    AND fn::connect_op_microsoft_v0_calendar_event_list_request({ input: { top: 10, start: "2026-12-01T00:00:00Z", end: "2026-12-08T00:00:00Z" }, config: {}, account: {}, language: "fr" })
        == { method: "GET", path: ["me", "calendarView"], query: { "$top": "10", "$select": "id,subject,start,end,location,webLink", startDateTime: "2026-12-01T00:00:00Z", endDateTime: "2026-12-08T00:00:00Z" }, auth: "default" }
    AND fn::connect_op_microsoft_v0_calendar_event_list_response({ response: { status: 200, headers: {}, body: { value: [{ id: "e1" }] } }, input: {}, language: "fr" }).data == { output: { events: [{ id: "e1" }] } }
    AND fn::connect_op_microsoft_v0_calendar_event_list_response({ response: { status: 503, headers: { "retry-after": "5" }, body: { error: { code: "ServiceNotAvailable" } } }, input: {}, language: "fr" }).error.details.retry_after == "5";

-- test: drive_item_list : racine ou dossier ; éléments résumés
-- en tant que: runner
RETURN fn::connect_op_microsoft_v0_drive_item_list_request({ input: { top: 50 }, config: {}, account: {}, language: "fr" }).path == ["me", "drive", "root", "children"]
    AND fn::connect_op_microsoft_v0_drive_item_list_request({ input: { top: 50, folder_id: "01AB!12" }, config: {}, account: {}, language: "fr" })
        == { method: "GET", path: ["me", "drive", "items", "01AB!12", "children"], query: { "$top": "50", "$select": "id,name,size,folder,file,webUrl,lastModifiedDateTime" }, auth: "default" }
    AND fn::connect_op_microsoft_v0_drive_item_list_response({ response: { status: 200, headers: {}, body: { value: [
            { id: "1", name: "Devis.pdf", size: 2048, file: { mimeType: "application/pdf" }, webUrl: "https://onedrive/1", lastModifiedDateTime: "2026-11-30T08:00:00Z" },
            { id: "2", name: "Plans", size: 0, folder: { childCount: 3 } }
        ] } }, input: {}, language: "fr" }).data.output.items.folder == [false, true];

-- test: drive_file_upload : chemin à la racine ou dans un dossier, contenu en Base64 ; réponse
-- en tant que: runner
RETURN fn::connect_op_microsoft_v0_drive_file_upload_request({ input: { name: "Devis.pdf", mime_type: "application/pdf", content_base64: "JVBERi0=" }, config: {}, account: {}, language: "fr" })
        == {
            method: "PUT",
            path: ["me", "drive", "root:", "Devis.pdf:", "content"],
            query: { "@microsoft.graph.conflictBehavior": "rename" },
            body: { base64: "JVBERi0=", content_type: "application/pdf" },
            auth: "default"
        }
    AND fn::connect_op_microsoft_v0_drive_file_upload_request({ input: { name: "Devis.pdf", folder_id: "01AB", mime_type: "application/pdf", content_base64: "JVBERi0=" }, config: {}, account: {}, language: "fr" }).path
        == ["me", "drive", "items", "01AB:", "Devis.pdf:", "content"]
    AND fn::connect_op_microsoft_v0_drive_file_upload_response({ response: { status: 201, headers: {}, body: { id: "1", name: "Devis.pdf", size: 6, webUrl: "https://onedrive/1" } }, input: {}, language: "fr" }).data
        == { output: { id: "1", name: "Devis.pdf", size: 6, web_url: "https://onedrive/1" } }
    AND fn::connect_op_microsoft_v0_drive_file_upload_response({ response: { status: 409, headers: {}, body: { error: { code: "nameAlreadyExists" } } }, input: {}, language: "fr" }).error.code == "CONNECT_REMOTE_REJECTED";

-- test: aides : page suivante (aucune, décodage), page, paramètres de page, destinataires, erreurs
-- en tant que: runner
RETURN fn::connect_op_microsoft_v0_next(NONE) IS NONE
    AND fn::connect_op_microsoft_v0_next("https://graph.microsoft.com/v1.0/me/events") IS NONE
    AND fn::connect_op_microsoft_v0_next("https://graph.microsoft.com/v1.0/me/events?%24skip=10") == { query: { "$skip": "10" } }
    AND fn::connect_op_microsoft_v0_paged({ response: { body: {} } }, { a: 1 }).data == { output: { a: 1 } }
    AND fn::connect_op_microsoft_v0_query({ page: NONE }, { a: "1" }) == { a: "1" }
    AND fn::connect_op_microsoft_v0_recipients(NONE) == []
    AND fn::connect_op_microsoft_v0_error({ response: { status: 400, headers: {}, body: { error: { code: "BadRequest" } } }, language: "fr" }).error.details == { status: 400, provider_code: "BadRequest" };

-- test: déclencheurs par interrogation (requêtes delta) : opérations de liste, déduplication par clé, configuration
-- en tant que: runner
{
    LET $triggers = fn::test_connector_microsoft().header.triggers;
    LET $mail = array::find($triggers, |$t| $t.id = "mail_changes");
    LET $calendar = array::find($triggers, |$t| $t.id = "calendar_changes");
    LET $drive = array::find($triggers, |$t| $t.id = "drive_changes");
    RETURN $mail.kind = "polling" AND $mail.operation = "mail_message_changes" AND $mail.dedup = "key" AND $mail.scopes == ["Mail.Read"]
        AND object::keys($mail.config.fields) == ["folder"]
        AND $calendar.operation = "calendar_event_changes" AND object::keys($calendar.config.fields) == ["future_days", "past_days"] AND $calendar.scopes == ["Calendars.Read"]
        AND $drive.operation = "drive_item_changes" AND object::keys($drive.config.fields) == ["drive_id"] AND $drive.scopes == ["Files.Read"];
};

-- test: mail_message_changes : début de la synchronisation d'un dossier, curseur (adresse complète), page suivante
-- en tant que: runner
RETURN fn::connect_op_microsoft_v0_mail_message_changes_request({ input: { folder: "inbox", page_size: 50 }, config: {}, account: {}, language: "fr" })
        == { method: "GET", path: ["me", "mailFolders", "inbox", "messages", "delta"], query: { "$select": "id,changeKey,subject,from,receivedDateTime,lastModifiedDateTime,isRead,conversationId,parentFolderId,hasAttachments,bodyPreview" }, headers: { prefer: "odata.maxpagesize=50" }, auth: "default" }
    AND fn::connect_op_microsoft_v0_mail_message_changes_request({ input: { folder: "inbox", page_size: 50, cursor: "https://graph.microsoft.com/v1.0/me/mailFolders/inbox/messages/delta?$deltatoken=d1" }, config: {}, account: {}, language: "fr" })
        == { method: "GET", url: "https://graph.microsoft.com/v1.0/me/mailFolders/inbox/messages/delta?$deltatoken=d1", headers: { prefer: "odata.maxpagesize=50" }, auth: "default" }
    AND fn::connect_op_microsoft_v0_mail_message_changes_request({ input: { folder: "inbox", page_size: 10, cursor: "https://graph.microsoft.com/v1.0/x?$deltatoken=d1" }, page: { url: "https://graph.microsoft.com/v1.0/x?$skiptoken=s2" }, config: {}, account: {}, language: "fr" }).url
        == "https://graph.microsoft.com/v1.0/x?$skiptoken=s2";

-- test: mail_message_changes : versions signalées une fois (clé bornée de l'identifiant et de changeKey), retrait, curseur de la dernière page, page suivante ; jeton périmé (410), réponse sans lien, débit
-- en tant que: runner
{
    LET $call = |$status: int, $body: any, $cursor: any| fn::connect_op_microsoft_v0_mail_message_changes_response({ response: { status: $status, headers: { "retry-after": "7" }, body: $body }, input: { cursor: $cursor }, language: "fr" });
    LET $last = $call(200, { value: [{ id: "m1", changeKey: "k1", subject: "Devis", from: { emailAddress: { address: "a@b.fr" } }, lastModifiedDateTime: "2026-12-01T09:00:00Z", isRead: true }, { id: "m2", "@removed": { reason: "deleted" } }], "@odata.deltaLink": "https://graph.microsoft.com/v1.0/d?$deltatoken=d2" }, "https://graph.microsoft.com/v1.0/d?$deltatoken=d1");
    LET $middle = $call(200, { value: [], "@odata.nextLink": "https://graph.microsoft.com/v1.0/d?$skiptoken=s2" }, NONE);
    RETURN $last.data.output.cursor = "https://graph.microsoft.com/v1.0/d?$deltatoken=d2" AND $last.data.next IS NONE
        AND $last.data.output.items[0] == { key: fn::utils_cache_key("mail", ["m1", "k1"]), at: "2026-12-01T09:00:00Z", type: "changed", data: { id: "m1", removed: false, subject: "Devis", from: "a@b.fr", modified_at: "2026-12-01T09:00:00Z", is_read: true } }
        AND $last.data.output.items[1].key = fn::utils_cache_key("mail", ["m2", "removed"]) AND $last.data.output.items[1].type = "removed"
        AND $last.data.output.items[1].data == { id: "m2", removed: true }
        AND string::len($last.data.output.items[0].key) = 69
        AND $middle.data == { output: { items: [] }, next: { url: "https://graph.microsoft.com/v1.0/d?$skiptoken=s2" } }
        AND ($call(410, { error: { code: "SyncStateNotFound" } }, "https://graph.microsoft.com/v1.0/d?$deltatoken=d1")).error.code = "CONNECT_POLL_CURSOR_INVALID"
        AND ($call(200, { value: [] }, NONE)).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(429, { error: { code: "TooManyRequests" } }, NONE)).error.details.retry_after = "7";
};

-- test: calendar_event_changes : fenêtre de dates (calendarView/delta, minuit UTC d'il y a past_days jours, past_days + future_days jours), curseur « <début>|<deltaLink> », page suivante avec sa fenêtre ; événements changés, annulés, retirés
-- en tant que: runner
{
    LET $start = time::format(time::floor(time::now(), 1d) - 30d, "%Y-%m-%dT%H:%M:%SZ");
    LET $end = time::format(time::floor(time::now(), 1d) + 365d, "%Y-%m-%dT%H:%M:%SZ");
    LET $base = { page_size: 20, past_days: 30, future_days: 365 };
    LET $first = fn::connect_op_microsoft_v0_calendar_event_changes_request({ input: $base, config: {}, account: {}, language: "fr" });
    LET $cursor = $start + "|https://graph.microsoft.com/v1.0/me/calendarView/delta?$deltatoken=e1";
    LET $next = fn::connect_op_microsoft_v0_calendar_event_changes_request({ input: object::extend($base, { cursor: $cursor }), config: {}, account: {}, language: "fr" });
    LET $page = fn::connect_op_microsoft_v0_calendar_event_changes_request({ input: object::extend($base, { cursor: $cursor }), config: {}, account: {}, page: { url: "https://graph.microsoft.com/v1.0/me/calendarView/delta?$skiptoken=s1", window: $start }, language: "fr" });
    LET $read = fn::connect_op_microsoft_v0_calendar_event_changes_response({ response: { status: 200, headers: {}, body: { value: [
        { id: "e1", changeKey: "c1", subject: "Chantier", isCancelled: false, type: "occurrence", seriesMasterId: "s1", lastModifiedDateTime: "2026-12-01T08:00:00Z", organizer: { emailAddress: { address: "m@d.fr" } } },
        { id: "e2", changeKey: "c2", isCancelled: true },
        { id: "e3", "@removed": { reason: "deleted" } }
    ], "@odata.deltaLink": "https://graph.microsoft.com/v1.0/me/calendarView/delta?$deltatoken=e2" } }, input: object::extend($base, { cursor: $cursor }), language: "fr" });
    -- Première page d'une synchronisation : fenêtre du jour, gardée dans la page suivante puis dans le curseur
    LET $sync = fn::connect_op_microsoft_v0_calendar_event_changes_response({ response: { status: 200, headers: {}, body: { value: [{ id: "e9", changeKey: "c9" }],
        "@odata.nextLink": "https://graph.microsoft.com/v1.0/me/calendarView/delta?$skiptoken=s1" } }, input: $base, language: "fr" });
    LET $last = fn::connect_op_microsoft_v0_calendar_event_changes_response({ response: { status: 200, headers: {}, body: { value: [],
        "@odata.deltaLink": "https://graph.microsoft.com/v1.0/me/calendarView/delta?$deltatoken=e3" } }, input: $base, page: { url: "https://graph.microsoft.com/v1.0/me/calendarView/delta?$skiptoken=s1", window: "2026-11-01T00:00:00Z" }, language: "fr" });
    RETURN $first == { method: "GET", path: ["me", "calendarView", "delta"], query: { startDateTime: $start, endDateTime: $end }, headers: { prefer: "odata.maxpagesize=20" }, auth: "default" }
        AND $next == { method: "GET", url: "https://graph.microsoft.com/v1.0/me/calendarView/delta?$deltatoken=e1", headers: { prefer: "odata.maxpagesize=20" }, auth: "default" }
        AND $page.url = "https://graph.microsoft.com/v1.0/me/calendarView/delta?$skiptoken=s1"
        AND $read.data.output.items.type == ["changed", "cancelled", "removed"]
        AND $read.data.output.items[0].key = fn::utils_cache_key("calendar", ["e1", "c1"])
        AND $read.data.output.items[0].data == { id: "e1", removed: false, subject: "Chantier", cancelled: false, event_type: "occurrence", series_id: "s1", organizer: "m@d.fr", modified_at: "2026-12-01T08:00:00Z" }
        AND $read.data.output.cursor = $start + "|https://graph.microsoft.com/v1.0/me/calendarView/delta?$deltatoken=e2"
        AND $sync.data.next == { url: "https://graph.microsoft.com/v1.0/me/calendarView/delta?$skiptoken=s1", window: $start } AND $sync.data.output.cursor IS NONE
        AND $last.data.output.cursor = "2026-11-01T00:00:00Z|https://graph.microsoft.com/v1.0/me/calendarView/delta?$deltatoken=e3" AND $last.data.next IS NONE;
};

-- test: calendar_event_changes : glissement de la fenêtre au premier appel d'une passe (1 jour de retard sans changement, ou 7 jours de retard : curseur à reprendre) ; sinon changements lus ; pages d'une passe jamais refusées ; 410 et 429
-- en tant que: runner
{
    LET $base = { page_size: 20, past_days: 30, future_days: 365 };
    LET $day = |$n: int| time::format(time::floor(time::now(), 1d) - duration::from_days($n), "%Y-%m-%dT%H:%M:%SZ");
    LET $link = "|https://graph.microsoft.com/v1.0/me/calendarView/delta?$deltatoken=e1";
    LET $quiet = { status: 200, headers: {}, body: { value: [], "@odata.deltaLink": "https://graph.microsoft.com/v1.0/me/calendarView/delta?$deltatoken=e2" } };
    LET $busy = { status: 200, headers: {}, body: { value: [{ id: "e1", changeKey: "c1" }], "@odata.deltaLink": "https://graph.microsoft.com/v1.0/me/calendarView/delta?$deltatoken=e2" } };
    LET $call = |$response: object, $cursor: string, $page: any| fn::connect_op_microsoft_v0_calendar_event_changes_response({ response: $response, input: object::extend($base, { cursor: $cursor }), page: $page, language: "fr" });
    RETURN ($call($quiet, $day(30) + $link, NONE)).data.output.cursor = $day(30) + "|https://graph.microsoft.com/v1.0/me/calendarView/delta?$deltatoken=e2"
        AND ($call($quiet, $day(31) + $link, NONE)).error.code = "CONNECT_POLL_CURSOR_INVALID"
        AND ($call($quiet, $day(31) + $link, NONE)).error.details == { status: 200, provider_code: "window_moved" }
        AND ($call($busy, $day(31) + $link, NONE)).data.output.items.len() = 1
        AND ($call($busy, $day(36) + $link, NONE)).data.output.cursor = $day(36) + "|https://graph.microsoft.com/v1.0/me/calendarView/delta?$deltatoken=e2"
        AND ($call($busy, $day(37) + $link, NONE)).error.code = "CONNECT_POLL_CURSOR_INVALID"
        AND ($call($quiet, $day(40) + $link, { url: "https://graph.microsoft.com/v1.0/me/calendarView/delta?$skiptoken=s1", window: $day(40) })).data.output.cursor = $day(40) + "|https://graph.microsoft.com/v1.0/me/calendarView/delta?$deltatoken=e2"
        AND ($call($quiet, $day(29) + $link, NONE)).ok
        AND ($call({ status: 410, headers: {}, body: { error: { code: "SyncStateNotFound" } } }, $day(30) + $link, NONE)).error.code = "CONNECT_POLL_CURSOR_INVALID"
        AND ($call({ status: 429, headers: { "retry-after": "3" }, body: {} }, $day(30) + $link, NONE)).error.code = "CONNECT_REMOTE_RATE_LIMITED"
        AND fn::connect_op_microsoft_v0_calendar_cursor_window(NONE) IS NONE
        AND fn::connect_op_microsoft_v0_calendar_window(30) = $day(30) AND fn::connect_op_microsoft_v0_calendar_window(0) = $day(0);
};

-- test: drive_item_changes : premier passage par token=latest (lecteur de la personne ou désigné), curseur ; fichiers, dossiers, suppressions
-- en tant que: runner
{
    LET $mine = fn::connect_op_microsoft_v0_drive_item_changes_request({ input: {}, config: {}, account: {}, language: "fr" });
    LET $other = fn::connect_op_microsoft_v0_drive_item_changes_request({ input: { drive_id: "b!x" }, config: {}, account: {}, language: "fr" });
    LET $read = fn::connect_op_microsoft_v0_drive_item_changes_response({ response: { status: 200, headers: {}, body: { value: [
        { id: "i1", name: "plan.pdf", eTag: "t1", size: 10, file: { mimeType: "application/pdf" }, parentReference: { id: "p", driveId: "d" }, lastModifiedDateTime: "2026-12-01T10:00:00Z" },
        { id: "i2", name: "Dossier", eTag: "t2", folder: { childCount: 1 } },
        { id: "i3", deleted: { state: "deleted" } }
    ], "@odata.deltaLink": "https://graph.microsoft.com/v1.0/me/drive/root/delta?token=t3" } }, input: {}, language: "fr" });
    RETURN $mine == { method: "GET", path: ["me", "drive", "root", "delta"], query: { token: "latest" }, headers: {}, auth: "default" }
        AND $other.path == ["drives", "b!x", "root", "delta"]
        AND $read.data.output.items.type == ["file", "folder", "deleted"]
        AND $read.data.output.items[0].key = fn::utils_cache_key("drive", ["i1", "t1"])
        AND $read.data.output.items[2].key = fn::utils_cache_key("drive", ["i3", "deleted"])
        AND $read.data.output.items[0].data == { id: "i1", deleted: false, name: "plan.pdf", folder: false, size: 10, mime_type: "application/pdf", parent_id: "p", drive_id: "d", modified_at: "2026-12-01T10:00:00Z" }
        AND $read.data.output.cursor = "https://graph.microsoft.com/v1.0/me/drive/root/delta?token=t3";
};

-- test: aides des requêtes delta : requête, réponse, objet compact
-- en tant que: runner
RETURN fn::connect_op_microsoft_v0_delta_request({ input: {}, page: NONE }, ["a"], { b: "1" }, {}) == { method: "GET", path: ["a"], query: { b: "1" }, headers: {}, auth: "default" }
    AND fn::connect_op_microsoft_v0_delta_response({ response: { status: 200, headers: {}, body: { "@odata.deltaLink": "https://graph.microsoft.com/v1.0/a" } }, language: "fr" }, []).data == { output: { items: [], cursor: "https://graph.microsoft.com/v1.0/a" } }
    AND fn::connect_op_microsoft_v0_delta_response({ response: { status: 401, headers: {}, body: {} }, language: "fr" }, []).error.code == "CONNECT_REMOTE_AUTH_FAILED"
    AND fn::connect_op_microsoft_v0_compact({ a: 1, b: NONE, c: NULL }) == { a: 1 };

-- test: adresse gardée d'une lecture delta : chaque opération n'accepte que sa collection, aux formes documentées par Microsoft ; toute autre collection, sortie de chemin, version bêta ou autre hôte est refusée
-- en tant que: runner
{
    LET $base = "https://graph.microsoft.com/v1.0/";
    LET $kept = {
        application_delta: ["applications/delta?$deltatoken=R0usmcMDNGg0J1E"],
        calendar_delta: ["me/calendars/delta?$deltatoken=R0usmcMDNGg0J1E"],
        calendar_event_changes: ["me/calendarView/delta?$deltatoken=R0usmcMDNGg0J1E"],
        channel_message_delta: ["teams/fbe2/channels/19:4a95@thread.skype/messages/delta?$deltatoken=R0usmcMDNGg0J1E", "teams('fbe2')/channels('19%3A4a95%40thread.skype')/messages/microsoft.graph.delta()?$deltatoken=R0usmcMDNGg0J1E"],
        channel_message_reply_delta: ["teams/fbe2/channels/19:4a95@thread.skype/messages/1616/replies/delta?$deltatoken=R0usmcMDNGg0J1E"],
        chat_message_delta: ["chats/19:8ea0@unq.gbl.spaces/messages/delta?$deltatoken=R0usmcMDNGg0J1E"],
        contact_delta: ["contacts/delta?$deltatoken=R0usmcMDNGg0J1E"],
        contact_folder_delta: ["me/contactfolders/delta?$deltatoken=R0usmcMDNGg0J1E"],
        device_delta: ["devices/delta?$deltatoken=R0usmcMDNGg0J1E"],
        directory_object_delta: ["directoryObjects/delta?$deltatoken=R0usmcMDNGg0J1E"],
        drive_item_changes: ["me/drive/root/delta?token=t3", "drives/b!x-1/root/delta?token=t1"],
        drive_item_delta: ["me/drive/root/delta(token='MzslMjM0OyUy')", "me/drive/delta(token=1230919asd190410jlka)", "me/drive/root/delta?(token='1230919asd')", "drives/b!x-1/root/delta(token='a')", "drives/b!x-1/items/01AB/delta?token=a"],
        event_delta: ["me/calendarView/delta?$deltatoken=R0usmcMDNGg0J1E", "me/events/delta()?$deltatoken=R0usmcMDNGg0J1E"],
        group_delta: ["groups/delta?$deltatoken=R0usmcMDNGg0J1E"],
        list_item_delta: ["sites/contoso.sharepoint.com,2C71-1,2D22-2/lists/22e0/items/delta?token=1230919asd"],
        list_task_delta: ["me/todo/lists/gDbc8U7HGwADDZocJgAAAA==/tasks/delta?$deltatoken=R0usmcMDNGg0J1E"],
        mail_folder_child_folder_delta: ["me/mailFolders/AAMkAGVm_x-1AAA=/childFolders/delta?$deltatoken=R0usmcMDNGg0J1E"],
        mail_folder_delta: ["me/mailFolders/delta?$deltatoken=R0usmcMDNGg0J1E"],
        mail_message_changes: ["me/mailFolders/inbox/messages/delta?$deltatoken=R0usmcMDNGg0J1E"],
        me_contact_delta: ["me/contactfolders/AAMk=/contacts/delta?$deltatoken=R0usmcMDNGg0J1E", "me/contacts/delta?$deltatoken=R0usmcMDNGg0J1E"],
        message_delta: ["me/mailfolders('AQMkADNkNAAAgEMAAAA')/messages/delta?$deltatoken=R0usmcMDNGg0J1E", "me/mailFolders/AAMkAGVm_x-1AAA=/messages/delta?$deltatoken=R0usmcMDNGg0J1E", "users/5ed12dd6/messages/delta()?$deltatoken=R0usmcMDNGg0J1E"],
        oauth2_permission_grant_delta: ["oauth2permissiongrants/delta?$deltatoken=R0usmcMDNGg0J1E"],
        primary_channel_message_delta: ["teams/fbe2/primaryChannel/messages/delta?$deltatoken=R0usmcMDNGg0J1E"],
        primary_channel_message_reply_delta: ["teams/fbe2/primaryChannel/messages/1616/replies/delta?$deltatoken=R0usmcMDNGg0J1E"],
        service_principal_delta: ["servicePrincipals/delta?$deltatoken=R0usmcMDNGg0J1E"],
        site_delta: ["sites/delta?$deltatoken=R0usmcMDNGg0J1E"],
        todo_list_delta: ["me/todo/lists/delta?$deltatoken=R0usmcMDNGg0J1E"],
        user_delta: ["users/delta?$deltatoken=R0usmcMDNGg0J1E"]
    };
    LET $strays = [
        "me/messages", "me/messages?x=/users/delta", "me/messages#/users/delta", "users", "users/../me/messages/delta", "users/%2e%2e/me/messages/delta",
        "users/a%2F..%2Fme/messages/delta", "me\\messages/delta", "users/delta/../../me/messages", "users/delta(token='a')/messages", "users/delta/x", "xusers/delta", "me/onenote/pages/delta"
    ];
    LET $names = object::keys($kept);
    LET $delta = array::filter(fn::test_connector_microsoft().operations, |$o| $o.pagination.resume IS NOT NONE OR $o.id IN ["mail_message_changes", "drive_item_changes", "calendar_event_changes"]);
    LET $patterns = object::from_entries(array::map($delta, |$o| [$o.id, array::find($o.input.fields.cursor.pipeline, |$s| $s.rule = "regex").options.pattern]));
    LET $accepts = |$name: string, $address: string| string::matches((IF $name = "calendar_event_changes" { "2026-12-01T00:00:00Z|" } ELSE { "" }) + $address, $patterns[$name]);
    LET $shared = [["message_delta", "mail_message_changes"], ["drive_item_delta", "drive_item_changes"], ["event_delta", "calendar_event_changes"]];
    RETURN array::sort($names) == array::sort($delta.id) AND array::len($delta) = 28
        AND array::all(object::entries($kept), |$e| array::all($e[1], |$path| $accepts($e[0], $base + $path)))
        AND array::all($names, |$name| array::all($strays, |$path| !$accepts($name, $base + $path))
            AND !$accepts($name, "https://graph.microsoft.com/beta/" + $kept[$name][0])
            AND !$accepts($name, "https://ailleurs.test/v1.0/" + $kept[$name][0])
            AND array::all(object::entries($kept), |$e| $e[0] = $name OR array::any($shared, |$pair| $name IN $pair AND $e[0] IN $pair)
                OR array::all($e[1], |$path| !$accepts($name, $base + $path))));
};

-- test: extensions ouvertes : nom exigé à la création, données à la racine du corps ; membre réservé ou objet imbriqué refusé avant tout envoi
-- en tant que: runner
{
    LET $op = array::find(fn::test_connector_microsoft().operations, |$o| $o.id = "contact_extension_create");
    LET $given = { contact_id: "c1", extension_name: "com.exemple.suivi", data: { client: "C-204", tags: ["a", "b"] } };
    RETURN $op.input.fields.extension_name.required = true AND $op.input.fields.data.required = true AND $op.input.fields.body IS NONE
        AND fn::connect_op_microsoft_v0_contact_extension_create_request({ input: $given, config: {}, account: {}, language: "fr" })
            == { method: "POST", path: ["me", "contacts", "c1", "extensions"], query: {}, auth: "default",
                body: { json: { "@odata.type": "microsoft.graph.openTypeExtension", extensionName: "com.exemple.suivi", client: "C-204", tags: ["a", "b"] } } }
        AND fn::connect_op_microsoft_v0_contact_extension_update_request({ input: { contact_id: "c1", extension_id: "x1", data: { client: NULL } }, config: {}, account: {}, language: "fr" })
            == { method: "PATCH", path: ["me", "contacts", "c1", "extensions", "x1"], query: {}, auth: "default",
                body: { json: { "@odata.type": "#microsoft.graph.openTypeExtension", client: NULL } } }
        AND array::all([{ id: "autre" }, { extensionName: "autre" }, { "@odata.type": "autre" }, { "contact@odata.bind": "autre" }, { fiche: { id: "autre" } }, { fiches: [{ id: "autre" }] }],
            |$data| fn::connect_op_microsoft_v0_contact_extension_create_request({ input: { contact_id: "c1", extension_name: "n", data: $data }, config: {}, account: {}, language: "fr" }).path == [NONE]);
};

-- test: extensions ouvertes : chemin de chaque écriture ; méthode et corps communs
-- en tant que: runner
{
    LET $p = { input: { contact_id: "c", device_id: "d", event_id: "e", message_id: "m", mail_folder_id: "f", todo_task_list_id: "l", todo_task_id: "t", extension_id: "x", extension_name: "n", data: { a: 1 } }, config: {}, account: {}, language: "fr" };
    RETURN fn::connect_op_microsoft_v0_contact_extension_create_request($p).path == ["me", "contacts", "c", "extensions"]
        AND fn::connect_op_microsoft_v0_contact_extension_update_request($p).path == ["me", "contacts", "c", "extensions", "x"]
        AND fn::connect_op_microsoft_v0_device_extension_create_request($p).path == ["devices", "d", "extensions"]
        AND fn::connect_op_microsoft_v0_device_extension_update_request($p).path == ["devices", "d", "extensions", "x"]
        AND fn::connect_op_microsoft_v0_event_extension_create_request($p).path == ["me", "events", "e", "extensions"]
        AND fn::connect_op_microsoft_v0_event_extension_update_request($p).path == ["me", "events", "e", "extensions", "x"]
        AND fn::connect_op_microsoft_v0_list_extension_create_request($p).path == ["me", "todo", "lists", "l", "extensions"]
        AND fn::connect_op_microsoft_v0_list_extension_update_request($p).path == ["me", "todo", "lists", "l", "extensions", "x"]
        AND fn::connect_op_microsoft_v0_mail_folder_message_extension_create_request($p).path == ["me", "mailFolders", "f", "messages", "m", "extensions"]
        AND fn::connect_op_microsoft_v0_me_message_extension_create_request($p).path == ["me", "messages", "m", "extensions"]
        AND fn::connect_op_microsoft_v0_message_extension_update_request($p).path == ["me", "messages", "m", "extensions", "x"]
        AND fn::connect_op_microsoft_v0_task_extension_create_request($p).path == ["me", "todo", "lists", "l", "tasks", "t", "extensions"]
        AND fn::connect_op_microsoft_v0_task_extension_update_request($p).path == ["me", "todo", "lists", "l", "tasks", "t", "extensions", "x"]
        AND fn::connect_op_microsoft_v0_extension_write($p, "PATCH", ["me"]) == { method: "PATCH", path: ["me"], query: {}, body: { json: { a: 1, "@odata.type": "#microsoft.graph.openTypeExtension" } }, auth: "default" };
};
