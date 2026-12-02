-- lyxal-test: assertions
-- Connecteur microsoft (Graph) : cas enregistrés de chaque opération, joués sous l'identité sans
-- droits des fonctions de connecteurs : requêtes attendues (chemins sous /v1.0, paramètres
-- $select et $top, vue d'agenda pour une période, téléversement par chemin), réponses (succès,
-- 202 de sendMail, 201 d'un événement, page suivante par @odata.nextLink décodée, jeton refusé,
-- débit avec Retry-After, droit refusé, indisponibilité).
-- connecteurs: microsoft
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : OAuth de la plateforme d'identité (common, PKCE), renouvellement de fond, opérations
-- en tant que: runner
{
    LET $pkg = fn::test_connector_microsoft();
    LET $data = object::extend($pkg.header, { operations: $pkg.operations });
    RETURN $data.id = "microsoft" AND $data.version = "0.1.0"
        AND $data.operations.id == ["me", "organization_get", "mail_send", "mail_message_list", "calendar_event_create", "calendar_event_list", "drive_item_list", "drive_file_upload"]
        AND $data.test.operation = "me" AND $data.whoami.operation = "me"
        AND $data.auth[0].keep_alive_days = 30 AND $data.auth[0].default_scopes == ["offline_access", "User.Read"]
        AND $data.auth[1].kind = "oauth2_client_credentials" AND $data.auth[1].token_url = "https://login.microsoftonline.com/{tenant}/oauth2/v2.0/token"
        AND $data.auth[1].default_scopes == ["https://graph.microsoft.com/.default"] AND $data.auth[1].test.operation = "organization_get"
        AND $data.address_labels.tenant.source = "app"
        AND $data.base_url = "https://graph.microsoft.com/v1.0";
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
