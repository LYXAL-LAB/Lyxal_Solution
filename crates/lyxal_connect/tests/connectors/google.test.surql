-- lyxal-test: assertions
-- Connecteur google : opérations écrites à la main (Agenda, Drive, Gmail, userinfo) et une
-- opération générée (drive_file_get) ; les cas enregistrés des 1 769 opérations sont rejoués par
-- tests/it/execute.rs. Joués sous l'identité sans droits des fonctions de connecteurs :
-- requêtes attendues (chemins sous www.googleapis.com, pagination par pageToken, message Gmail confié à l'encodeur
-- mime_base64url, téléversement multipart), réponses (succès, jeton refusé, débit en 403,
-- portée insuffisante, indisponibilité).
-- connecteurs: google
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : OAuth avec PKCE et accès hors ligne, hôtes, opérations, essai et « qui suis-je »
-- en tant que: runner
{
    LET $pkg = fn::test_connector_google();
    LET $data = object::extend($pkg.header, { operations: $pkg.operations });
    RETURN $data.id = "google" AND $data.version = "0.1.2"
        AND array::len($data.operations) = 1762
        AND $data.test.operation = "userinfo" AND $data.whoami.operation = "userinfo"
        AND $data.auth[0].pkce = "S256" AND $data.auth[0].authorize_params.access_type = "offline"
        AND $data.auth[0].default_scopes == ["openid", "email"]
        AND array::map($data.auth, |$a| $a.kind) == ["oauth2_code", "oauth2_jwt_bearer", "api_key_header"]
        AND array::len($data.hosts.exact) = 43
        AND array::all(["www.googleapis.com", "oauth2.googleapis.com", "accounts.google.com", "sheets.googleapis.com", "gmail.googleapis.com"], |$h| $h IN $data.hosts.exact);
};

-- test: userinfo : requête, compte (sub, adresse), réponse sans sub, jeton refusé
-- en tant que: runner
RETURN fn::connect_declared_request(array::find(fn::test_connector_google().operations, |$o| $o.id = "userinfo"), { input: {}, config: {}, account: {}, language: "fr" }) == { method: "GET", path: ["oauth2", "v3", "userinfo"], query: {}, headers: {}, auth: "default" }
    AND fn::connect_op_google_v0_userinfo_response({ response: { status: 200, headers: {}, body: { sub: "1078", email: "marie@dupont.fr" } }, input: {}, language: "fr" }).data
        == { output: { account_id: "1078", account_label: "marie@dupont.fr" } }
    AND fn::connect_op_google_v0_userinfo_response({ response: { status: 200, headers: {}, body: {} }, input: {}, language: "fr" }).error.code == "CONNECT_RESPONSE_INVALID"
    AND fn::connect_op_google_v0_userinfo_response({ response: { status: 401, headers: {}, body: { error: { status: "UNAUTHENTICATED" } } }, input: {}, language: "fr" }).error.code == "CONNECT_REMOTE_AUTH_FAILED";

-- test: calendar_event_list : requête (période, fuseau des événements uniques), page suivante
-- en tant que: runner
RETURN fn::connect_op_google_v0_calendar_event_list_request({ input: { calendar_id: "primary", time_min: "2026-12-01T00:00:00Z", page_size: 50 }, config: {}, account: {}, language: "fr" })
        == { method: "GET", path: ["calendar", "v3", "calendars", "primary", "events"], query: { maxResults: "50", singleEvents: "true", timeMin: "2026-12-01T00:00:00Z" }, auth: "default" }
    AND fn::connect_op_google_v0_calendar_event_list_request({ input: { calendar_id: "équipe@group.calendar.google.com", page_size: 10 }, config: {}, account: {}, page: { page_token: "p2" }, language: "fr" })
        == { method: "GET", path: ["calendar", "v3", "calendars", "équipe@group.calendar.google.com", "events"], query: { maxResults: "10", singleEvents: "true", pageToken: "p2" }, auth: "default" };

-- test: calendar_event_list : événements et page suivante ; dernière page ; débit (403 rateLimitExceeded)
-- en tant que: runner
{
    LET $call = |$status: int, $body: any| fn::connect_op_google_v0_calendar_event_list_response({ response: { status: $status, headers: {}, body: $body }, input: {}, language: "fr" });
    RETURN ($call(200, { items: [{ id: "e1" }], nextPageToken: "p2" })).data == { output: { events: [{ id: "e1" }] }, next: { page_token: "p2" } }
        AND ($call(200, { items: [] })).data == { output: { events: [] } }
        AND ($call(403, { error: { errors: [{ reason: "rateLimitExceeded" }] } })).error.code == "CONNECT_REMOTE_RATE_LIMITED";
};

-- test: calendar_event_create : événement (fuseau, participants), participants prévenus
-- en tant que: runner
RETURN fn::connect_op_google_v0_calendar_event_create_request({ input: {
        calendar_id: "primary", summary: "Réunion de chantier", location: "12 rue des Lilas",
        start: "2026-12-01T09:00:00", end: "2026-12-01T10:00:00", time_zone: "Europe/Paris", attendees: ["paul@exemple.fr"], send_updates: "all"
    }, config: {}, account: {}, language: "fr" })
    == {
        method: "POST",
        path: ["calendar", "v3", "calendars", "primary", "events"],
        query: { sendUpdates: "all" },
        body: { json: {
            summary: "Réunion de chantier",
            location: "12 rue des Lilas",
            start: { dateTime: "2026-12-01T09:00:00", timeZone: "Europe/Paris" },
            end: { dateTime: "2026-12-01T10:00:00", timeZone: "Europe/Paris" },
            attendees: [{ email: "paul@exemple.fr" }]
        } },
        auth: "default"
    };

-- test: calendar_event_create : événement créé ; portée insuffisante
-- en tant que: runner
RETURN fn::connect_op_google_v0_calendar_event_create_response({ response: { status: 200, headers: {}, body: { id: "e1", htmlLink: "https://www.google.com/calendar/event?eid=e1", status: "confirmed" } }, input: {}, language: "fr" }).data
        == { output: { id: "e1", html_link: "https://www.google.com/calendar/event?eid=e1", status: "confirmed" } }
    AND fn::connect_op_google_v0_calendar_event_create_response({ response: { status: 403, headers: {}, body: { error: { errors: [{ reason: "insufficientPermissions" }] } } }, input: {}, language: "fr" }).error.code == "CONNECT_SCOPE_MISSING";

-- test: calendar_event_update : seulement les champs donnés ; réponse ; événement absent
-- en tant que: runner
RETURN fn::connect_op_google_v0_calendar_event_update_request({ input: { calendar_id: "primary", event_id: "e1", summary: "Réunion déplacée", send_updates: "none" }, config: {}, account: {}, language: "fr" })
        == { method: "PATCH", path: ["calendar", "v3", "calendars", "primary", "events", "e1"], query: { sendUpdates: "none" }, body: { json: { summary: "Réunion déplacée" } }, auth: "default" }
    AND fn::connect_op_google_v0_calendar_event_update_response({ response: { status: 200, headers: {}, body: { id: "e1", status: "confirmed" } }, input: {}, language: "fr" }).data.output.id == "e1"
    AND fn::connect_op_google_v0_calendar_event_update_response({ response: { status: 404, headers: {}, body: { error: { errors: [{ reason: "notFound" }] } } }, input: {}, language: "fr" }).error.details == { status: 404, provider_code: "notFound" };

-- test: calendar_event_delete : requête ; supprimé (204) ou déjà supprimé (410) ; panne
-- en tant que: runner
RETURN fn::connect_op_google_v0_calendar_event_delete_request({ input: { calendar_id: "primary", event_id: "e1", send_updates: "all" }, config: {}, account: {}, language: "fr" })
        == { method: "DELETE", path: ["calendar", "v3", "calendars", "primary", "events", "e1"], query: { sendUpdates: "all" }, auth: "default" }
    AND fn::connect_op_google_v0_calendar_event_delete_response({ response: { status: 204, headers: {} }, input: {}, language: "fr" }).data == { output: { deleted: true } }
    AND fn::connect_op_google_v0_calendar_event_delete_response({ response: { status: 410, headers: {}, body: {} }, input: {}, language: "fr" }).ok
    AND fn::connect_op_google_v0_calendar_event_delete_response({ response: { status: 503, headers: {}, body: {} }, input: {}, language: "fr" }).error.code == "CONNECT_REMOTE_UNAVAILABLE";

-- test: calendar_freebusy : requête et créneaux occupés
-- en tant que: runner
RETURN fn::connect_op_google_v0_calendar_freebusy_request({ input: { time_min: "2026-12-01T00:00:00Z", time_max: "2026-12-02T00:00:00Z", calendars: ["primary", "salle@group.calendar.google.com"] }, config: {}, account: {}, language: "fr" })
        == { method: "POST", path: ["calendar", "v3", "freeBusy"], body: { json: { timeMin: "2026-12-01T00:00:00Z", timeMax: "2026-12-02T00:00:00Z", items: [{ id: "primary" }, { id: "salle@group.calendar.google.com" }] } }, auth: "default" }
    AND fn::connect_op_google_v0_calendar_freebusy_response({ response: { status: 200, headers: {}, body: { calendars: { primary: { busy: [] } } } }, input: {}, language: "fr" }).data == { output: { calendars: { primary: { busy: [] } } } };

-- test: drive_file_list : requête (recherche, champs), fichiers et page suivante
-- en tant que: runner
RETURN fn::connect_op_google_v0_drive_file_list_request({ input: { query: "name contains 'Devis'", page_size: 20 }, config: {}, account: {}, language: "fr" })
        == { method: "GET", path: ["drive", "v3", "files"], query: { pageSize: "20", supportsAllDrives: "true", includeItemsFromAllDrives: "true", fields: "nextPageToken, incompleteSearch, files(id, name, mimeType, modifiedTime, size)", q: "name contains 'Devis'" }, auth: "default" }
    AND fn::connect_op_google_v0_drive_file_list_response({ response: { status: 200, headers: {}, body: { files: [{ id: "f1" }], nextPageToken: "n" } }, input: {}, language: "fr" }).data
        == { output: { files: [{ id: "f1" }] }, next: { page_token: "n" } }
    AND fn::connect_op_google_v0_drive_file_list_response({ response: { status: 429, headers: { "retry-after": "4" }, body: {} }, input: {}, language: "fr" }).error.details.retry_after == "4";

-- test: drive_file_get (générée) : requête des métadonnées, masque des champs en entrée, et réponse
-- en tant que: runner
RETURN fn::connect_declared_request(array::find(fn::test_connector_google().operations, |$o| $o.id = "drive_file_get"), { input: { file_id: "f1", fields: "id, name", supports_all_drives: true }, config: {}, account: {}, language: "fr" })
        == { method: "GET", path: ["drive", "v3", "files", "f1"], query: { fields: "id, name", supportsAllDrives: "true" }, headers: {}, auth: "default" }
    AND fn::connect_declared_response(array::find(fn::test_connector_google().operations, |$o| $o.id = "drive_file_get"), { response: { status: 200, headers: {}, body: { id: "f1", name: "Devis.pdf" } }, input: {}, language: "fr" }).data == { output: { id: "f1", name: "Devis.pdf" } };

-- test: drive_file_upload : corps confié à l'encodeur multipart_related (métadonnées, contenu) ; réponse
-- en tant que: runner
RETURN fn::connect_op_google_v0_drive_file_upload_request({ input: { name: "Devis.pdf", mime_type: "application/pdf", content_base64: "JVBERi0=", parent_id: "dossier1" }, config: {}, account: {}, language: "fr" })
        == {
            method: "POST",
            path: ["upload", "drive", "v3", "files"],
            query: { uploadType: "multipart", supportsAllDrives: "true", fields: "id, name, mimeType" },
            body: { encoder: "multipart_related", value: { metadata: { name: "Devis.pdf", mimeType: "application/pdf", parents: ["dossier1"] }, content_base64: "JVBERi0=", content_type: "application/pdf" } },
            auth: "default"
        }
    AND fn::connect_op_google_v0_drive_file_upload_request({ input: { name: "Devis.pdf", mime_type: "application/pdf", content_base64: "JVBERi0=" }, config: {}, account: {}, language: "fr" }).body.value.metadata == { name: "Devis.pdf", mimeType: "application/pdf" }
    AND fn::connect_op_google_v0_drive_file_upload_response({ response: { status: 200, headers: {}, body: { id: "f2", name: "Devis.pdf", mimeType: "application/pdf", kind: "drive#file" } }, input: {}, language: "fr" }).data
        == { output: { id: "f2", name: "Devis.pdf", mimeType: "application/pdf" } };

-- test: gmail_message_send : message confié à l'encodeur, expéditeur = compte de la connexion
-- en tant que: runner
RETURN fn::connect_op_google_v0_gmail_message_send_request({ input: { to: ["paul@exemple.fr"], cc: [], bcc: [], subject: "Devis", text: "Bonjour" }, config: {}, account: { id: "1078", label: "marie@dupont.fr" }, language: "fr" })
    == {
        method: "POST",
        path: ["gmail", "v1", "users", "me", "messages", "send"],
        body: { encoder: "mime_base64url", value: { from: "marie@dupont.fr", to: ["paul@exemple.fr"], cc: [], bcc: [], subject: "Devis", text: "Bonjour" } },
        auth: "default"
    };

-- test: gmail_message_send : envoyé ; portée insuffisante (ACCESS_TOKEN_SCOPE_INSUFFICIENT)
-- en tant que: runner
RETURN fn::connect_op_google_v0_gmail_message_send_response({ response: { status: 200, headers: {}, body: { id: "m1", threadId: "t1", labelIds: ["SENT"] } }, input: {}, language: "fr" }).data
        == { output: { id: "m1", thread_id: "t1" } }
    AND fn::connect_op_google_v0_gmail_message_send_response({ response: { status: 403, headers: {}, body: { error: { status: "PERMISSION_DENIED", details: [{ reason: "ACCESS_TOKEN_SCOPE_INSUFFICIENT" }] } } }, input: {}, language: "fr" }).error.code == "CONNECT_SCOPE_MISSING";

-- test: gmail_message_list : requête, messages et page suivante
-- en tant que: runner
RETURN fn::connect_op_google_v0_gmail_message_list_request({ input: { query: "is:unread", page_size: 50 }, config: {}, account: {}, page: { page_token: "g2" }, language: "fr" })
        == { method: "GET", path: ["gmail", "v1", "users", "me", "messages"], query: { maxResults: "50", q: "is:unread", pageToken: "g2" }, auth: "default" }
    AND fn::connect_op_google_v0_gmail_message_list_response({ response: { status: 200, headers: {}, body: { messages: [{ id: "m1", threadId: "t1" }], resultSizeEstimate: 1 } }, input: {}, language: "fr" }).data
        == { output: { messages: [{ id: "m1", threadId: "t1" }] } };

-- test: gmail_message_get : en-têtes demandés (format metadata) ; message lu ; contenu complet (format full)
-- en tant que: runner
{
    LET $message = { id: "m1", threadId: "t1", labelIds: ["INBOX"], snippet: "Bonjour", payload: { mimeType: "text/plain", headers: [{ name: "From", value: "client@exemple.fr" }, { name: "Subject", value: "Devis" }] } };
    RETURN fn::connect_op_google_v0_gmail_message_get_request({ input: { message_id: "m1", format: "metadata" }, config: {}, account: {}, language: "fr" })
            == { method: "GET", path: ["gmail", "v1", "users", "me", "messages", "m1"], query: { format: "metadata", metadataHeaders: ["From", "To", "Subject", "Date"] }, auth: "default" }
        AND fn::connect_op_google_v0_gmail_message_get_request({ input: { message_id: "m1", format: "full" }, config: {}, account: {}, language: "fr" }).query == { format: "full" }
        AND fn::connect_op_google_v0_gmail_message_get_response({ response: { status: 200, headers: {}, body: $message }, input: { format: "metadata" }, language: "fr" }).data
            == { output: { id: "m1", thread_id: "t1", label_ids: ["INBOX"], snippet: "Bonjour", headers: { From: "client@exemple.fr", Subject: "Devis" } } }
        AND fn::connect_op_google_v0_gmail_message_get_response({ response: { status: 200, headers: {}, body: $message }, input: { format: "full" }, language: "fr" }).data.output.payload.mimeType == "text/plain"
        AND fn::connect_op_google_v0_gmail_message_get_response({ response: { status: 404, headers: {}, body: {} }, input: { format: "full" }, language: "fr" }).error.code == "CONNECT_REMOTE_REJECTED";
};

-- test: gmail_history_list : premier passage (profil, historyId seul), messages ajoutés depuis le curseur, page suivante, historique inconnu
-- en tant que: runner
{
    LET $base = { label_id: "INBOX", page_size: 100 };
    LET $history = {
        history: [
            { id: "11", messagesAdded: [{ message: { id: "m1", threadId: "t1", labelIds: ["INBOX", "UNREAD"] } }] },
            { id: "12", messagesAdded: [{ message: { id: "m2", threadId: "t2" } }, { message: { id: "m3", threadId: "t2", labelIds: ["INBOX"] } }] },
            { id: "13", labelsAdded: [{ message: { id: "m1" } }] }
        ],
        historyId: "13",
        nextPageToken: "p2"
    };
    RETURN fn::connect_op_google_v0_gmail_history_list_request({ input: $base, config: {}, account: {}, language: "fr" })
            == { method: "GET", path: ["gmail", "v1", "users", "me", "profile"], auth: "default" }
        AND fn::connect_op_google_v0_gmail_history_list_request({ input: object::extend($base, { cursor: "10" }), config: {}, account: {}, page: { page_token: "p2" }, language: "fr" })
            == { method: "GET", path: ["gmail", "v1", "users", "me", "history"], query: { startHistoryId: "10", historyTypes: "messageAdded", labelId: "INBOX", maxResults: "100", pageToken: "p2" }, auth: "default" }
        AND fn::connect_op_google_v0_gmail_history_list_response({ response: { status: 200, headers: {}, body: { emailAddress: "marie@dupont.fr", historyId: 10 } }, input: $base, language: "fr" }).data
            == { output: { items: [], cursor: "10" } }
        AND fn::connect_op_google_v0_gmail_history_list_response({ response: { status: 200, headers: {}, body: $history }, input: object::extend($base, { cursor: "10" }), language: "fr" }).data
            == { output: { items: [
                    { key: "m1", type: "message_added", data: { id: "m1", thread_id: "t1", label_ids: ["INBOX", "UNREAD"] } },
                    { key: "m2", type: "message_added", data: { id: "m2", thread_id: "t2", label_ids: [] } },
                    { key: "m3", type: "message_added", data: { id: "m3", thread_id: "t2", label_ids: ["INBOX"] } }
                ], cursor: "13" }, next: { page_token: "p2" } }
        AND fn::connect_op_google_v0_gmail_history_list_response({ response: { status: 200, headers: {}, body: { historyId: "13" } }, input: object::extend($base, { cursor: "13" }), language: "fr" }).data
            == { output: { items: [], cursor: "13" } }
        AND fn::connect_op_google_v0_gmail_history_list_response({ response: { status: 404, headers: {}, body: { error: { code: 404 } } }, input: object::extend($base, { cursor: "1" }), language: "fr" }).error.code == "CONNECT_POLL_CURSOR_INVALID"
        AND fn::connect_op_google_v0_gmail_history_list_response({ response: { status: 404, headers: {}, body: {} }, input: $base, language: "fr" }).error.code == "CONNECT_REMOTE_REJECTED"
        AND fn::connect_op_google_v0_gmail_history_list_response({ response: { status: 200, headers: {}, body: {} }, input: $base, language: "fr" }).error.code == "CONNECT_RESPONSE_INVALID"
        AND fn::connect_op_google_v0_gmail_history_list_response({ response: { status: 401, headers: {}, body: {} }, input: $base, language: "fr" }).error.code == "CONNECT_REMOTE_AUTH_FAILED";
};

-- test: calendar_event_changes : synchronisation complète, changements depuis le syncToken, curseur de la dernière page, jeton périmé (410) ; clé bornée (empreinte de l'identifiant et de la date de modification)
-- en tant que: runner
{
    LET $base = { calendar_id: "primary", page_size: 250 };
    LET $page = {
        items: [
            { id: "e1", status: "confirmed", summary: "Réunion", updated: "2026-12-01T09:00:00.000Z", start: { dateTime: "2026-12-02T09:00:00Z" }, end: { dateTime: "2026-12-02T10:00:00Z" }, htmlLink: "https://www.google.com/calendar/event?eid=e1", attendees: [{ email: "x@exemple.fr" }] },
            { id: "e2", status: "cancelled", updated: "2026-12-01T10:00:00.000Z" }
        ],
        nextSyncToken: "sync-2"
    };
    LET $changes = fn::connect_op_google_v0_calendar_event_changes_response({ response: { status: 200, headers: {}, body: $page }, input: object::extend($base, { cursor: "sync-1" }), language: "fr" });
    -- Identifiant de 1 024 caractères (limite de Google) en deux versions : clés de 73 caractères, distinctes
    LET $long_id = string::repeat("0123456789abcdefghijklmnopqrstuv", 32);
    LET $long = fn::connect_op_google_v0_calendar_event_changes_response({ response: { status: 200, headers: {}, body: { items: [
        { id: $long_id, updated: "2026-12-01T09:00:00.000Z" },
        { id: $long_id, updated: "2026-12-01T09:05:00.000Z" }
    ] } }, input: $base, language: "fr" }).data.output.items;
    RETURN fn::connect_op_google_v0_calendar_event_changes_request({ input: $base, config: {}, account: {}, language: "fr" })
            == { method: "GET", path: ["calendar", "v3", "calendars", "primary", "events"], query: { maxResults: "250" }, auth: "default" }
        AND fn::connect_op_google_v0_calendar_event_changes_request({ input: object::extend($base, { cursor: "sync-1" }), config: {}, account: {}, page: { page_token: "p2" }, language: "fr" }).query
            == { maxResults: "250", syncToken: "sync-1", pageToken: "p2" }
        AND $changes.data == { output: { items: [
                { key: "calendar:2a6a9dbf4de1780aa96e257f315d3c8e083182b0bf4eecd81185e1ce62e6258a", at: "2026-12-01T09:00:00.000Z", type: "confirmed", data: { id: "e1", status: "confirmed", summary: "Réunion", start: { dateTime: "2026-12-02T09:00:00Z" }, end: { dateTime: "2026-12-02T10:00:00Z" }, updated: "2026-12-01T09:00:00.000Z", html_link: "https://www.google.com/calendar/event?eid=e1" } },
                { key: "calendar:32ac17a62279ebfe5b63bf0e3fbd36d9be3f297ac9bedf8e36cafe25a91e5ee4", at: "2026-12-01T10:00:00.000Z", type: "cancelled", data: { id: "e2", status: "cancelled", updated: "2026-12-01T10:00:00.000Z" } }
            ], cursor: "sync-2" } }
        AND fn::connect_op_google_v0_calendar_event_changes_response({ response: { status: 200, headers: {}, body: { items: [{ id: "e3", updated: "2026-12-01T11:00:00Z" }], nextPageToken: "p2" } }, input: $base, language: "fr" }).data
            == { output: { items: [{ key: "calendar:31edf2b099af257c8f017257e4b5317838641b349c0ae111ad38fab1d33677b8", at: "2026-12-01T11:00:00Z", type: "confirmed", data: { id: "e3", updated: "2026-12-01T11:00:00Z" } }] }, next: { page_token: "p2" } }
        AND array::all($long, |$i| string::len($i.key) = 73) AND $long[0].key != $long[1].key AND $long[0].data.id = $long_id
        AND fn::connect_op_google_v0_calendar_event_changes_response({ response: { status: 410, headers: {}, body: { error: { code: 410, errors: [{ reason: "fullSyncRequired" }] } } }, input: object::extend($base, { cursor: "sync-0" }), language: "fr" }).error.code == "CONNECT_POLL_CURSOR_INVALID"
        AND fn::connect_op_google_v0_calendar_event_changes_response({ response: { status: 429, headers: { "retry-after": "5" }, body: {} }, input: $base, language: "fr" }).error.code == "CONNECT_REMOTE_RATE_LIMITED";
};

-- test: déclencheurs par interrogation de Gmail et de l'Agenda : opération de liste, déduplication, configuration, portées
-- en tant que: runner
{
    LET $pkg = fn::test_connector_google();
    LET $data = object::extend($pkg.header, { operations: $pkg.operations });
    LET $gmail = array::find($data.triggers, |$t| $t.id = "gmail_messages");
    LET $calendar = array::find($data.triggers, |$t| $t.id = "calendar_changes");
    LET $drive = array::find($data.triggers, |$t| $t.id = "drive_changes");
    RETURN $drive.kind = "polling" AND $drive.operation = "drive_changes_list" AND $drive.dedup = "key" AND $drive.config IS NONE
        AND $drive.scopes == ["https://www.googleapis.com/auth/drive.metadata.readonly"]
        AND $gmail.kind = "polling" AND $gmail.operation = "gmail_history_list" AND $gmail.dedup = "key" AND $gmail.interval_seconds = 300
        AND $gmail.scopes == ["https://www.googleapis.com/auth/gmail.readonly"] AND object::keys($gmail.config.fields) == ["label_id"]
        AND $calendar.kind = "polling" AND $calendar.operation = "calendar_event_changes" AND $calendar.dedup = "key"
        AND object::keys($calendar.config.fields) == ["calendar_id"];
};

-- test: aides : page, paramètres de page, objet compact, instant, événement, sortie d'événement, erreurs
-- en tant que: runner
RETURN fn::connect_op_google_v0_paged({ response: { body: {} } }, { a: 1 }).data == { output: { a: 1 } }
    AND fn::connect_op_google_v0_with_page({ page: NONE }, { a: "1" }) == { a: "1" }
    AND fn::connect_op_google_v0_compact({ a: 1, b: NONE }) == { a: 1 }
    AND fn::connect_op_google_v0_instant(NONE, "UTC") IS NONE
    AND fn::connect_op_google_v0_instant("2026-12-01T09:00:00Z", NONE) == { dateTime: "2026-12-01T09:00:00Z" }
    AND fn::connect_op_google_v0_event({ summary: "x" }) == { summary: "x" }
    AND fn::connect_op_google_v0_event_output({ response: { status: 401, headers: {}, body: {} }, language: "fr" }).error.code == "CONNECT_REMOTE_AUTH_FAILED"
    AND fn::connect_op_google_v0_error({ response: { status: 400, headers: {}, body: { error: { status: "INVALID_ARGUMENT" } } }, language: "fr" }).error.details == { status: 400, provider_code: "INVALID_ARGUMENT" };

-- test: drive_changes_list : premier passage (jeton de départ), passe au curseur, page suivante
-- en tant que: runner
{
    LET $fields = "nextPageToken, newStartPageToken, changes(changeType, removed, fileId, time, file(id, name, mimeType, modifiedTime, trashed, parents, webViewLink))";
    RETURN fn::connect_op_google_v0_drive_changes_list_request({ input: { page_size: 100 }, config: {}, account: {}, language: "fr" })
            == { method: "GET", path: ["drive", "v3", "changes", "startPageToken"], query: { supportsAllDrives: "true" }, auth: "default" }
        AND fn::connect_op_google_v0_drive_changes_list_request({ input: { page_size: 100, cursor: "120" }, config: {}, account: {}, language: "fr" })
            == { method: "GET", path: ["drive", "v3", "changes"], query: { pageToken: "120", pageSize: "100", includeRemoved: "true", includeItemsFromAllDrives: "true", supportsAllDrives: "true", fields: $fields }, auth: "default" }
        AND fn::connect_op_google_v0_drive_changes_list_request({ input: { page_size: 100, cursor: "120" }, page: { page_token: "121" }, config: {}, account: {}, language: "fr" }).query.pageToken = "121";
};

-- test: drive_changes_list : jeton de départ, changements (retirés, mis à la corbeille), dernier jeton ; jeton refusé (404, 400 sur pageToken), autre 400, réponse hors contrat
-- en tant que: runner
{
    LET $call = |$status: int, $body: any, $cursor: any| fn::connect_op_google_v0_drive_changes_list_response({ response: { status: $status, headers: {}, body: $body }, input: { cursor: $cursor }, language: "fr" });
    LET $read = $call(200, { changes: [
        { changeType: "file", fileId: "f1", time: "2026-12-01T10:00:00.000Z", removed: false, file: { name: "a", trashed: true } },
        { changeType: "file", fileId: "f2", time: "2026-12-01T10:01:00.000Z", removed: true }
    ], newStartPageToken: "130" }, "120");
    RETURN ($call(200, { startPageToken: "120" }, NONE)).data == { output: { items: [], cursor: "120" } }
        AND ($call(200, {}, NONE)).error.code = "CONNECT_RESPONSE_INVALID"
        AND $read.data.output.items.type == ["trashed", "removed"] AND $read.data.output.cursor = "130" AND $read.data.next IS NONE
        AND $read.data.output.items[0].key = fn::utils_cache_key("drive", ["f1", "2026-12-01T10:00:00.000Z"])
        AND $read.data.output.items[1].data == { file_id: "f2", change_type: "file", removed: true, time: "2026-12-01T10:01:00.000Z" }
        AND ($call(200, { changes: [], nextPageToken: "121" }, "120")).data == { output: { items: [] }, next: { page_token: "121" } }
        AND ($call(200, { changes: [] }, "120")).error.code = "CONNECT_RESPONSE_INVALID"
        AND ($call(404, { error: { code: 404 } }, "120")).error.code = "CONNECT_POLL_CURSOR_INVALID"
        AND ($call(400, { error: { errors: [{ reason: "invalid", location: "pageToken" }] } }, "120")).error.code = "CONNECT_POLL_CURSOR_INVALID"
        AND ($call(400, { error: { errors: [{ reason: "invalid", location: "pageSize" }] } }, "120")).error.code = "CONNECT_REMOTE_REJECTED"
        AND ($call(404, { error: { code: 404 } }, NONE)).error.code = "CONNECT_REMOTE_REJECTED";
};
