// SPDX-License-Identifier: AGPL-3.0-only

//! Suites de requêtes des logiciels JMAP (lot 12, sous-lot 12j), rejouées telles qu'ils les
//! envoient, en HTTPS réel. Celles d'aerc, de meli et de jmapc ont été relevées en lançant ces
//! logiciels contre l'hôte ; celles de Bulwark et de Twake ont été lues dans leur code.
//! Versions : `scripts/conformance/README.md`.

use serde_json::{json, Value};

use crate::jmap::{key, report, short, Client, Host};

/// Compte de jean : trois messages reçus, dont le premier a une réponse.
struct Scene<'a> {
    jean: Client<'a>,
    account: String,
    inbox: String,
    drafts: String,
    sent: String,
    trash: String,
    /// Identifiants JMAP, du plus ancien au plus récent.
    mails: Vec<String>,
}

impl<'a> Scene<'a> {
    async fn open(host: &'a Host) -> Scene<'a> {
        let store = host.store().await;
        let inbox = host.mailbox("inbox").await;
        let mut mails = Vec::new();
        for raw in [report(b"<p>"), short(2, 1), short(7, 6)] {
            mails.push(host.deliver(&store, &inbox, raw).await.email);
        }
        Scene {
            jean: host.jean(),
            account: key(&host.account),
            inbox: key(&inbox),
            drafts: key(&host.mailbox("drafts").await),
            sent: key(&host.mailbox("sent").await),
            trash: key(&host.mailbox("trash").await),
            mails,
        }
    }

    /// Réponses d'une requête, `accountId` ajouté à chaque appel ; aucune n'est une erreur.
    async fn calls(&self, mut calls: Value) -> Vec<Value> {
        for call in calls.as_array_mut().unwrap() {
            if call[0] != "Core/echo" {
                call[1]["accountId"] = json!(self.account);
            }
        }
        let replies = self.jean.calls(calls).await;
        for reply in &replies {
            assert!(reply["type"].is_null(), "{reply}");
        }
        replies
    }

    async fn identity(&self) -> Value {
        let mut found = self.calls(json!([["Identity/get", {}, "0"]])).await;
        found[0]["list"][0]["id"].take()
    }

    /// Dossier d'un message, et ses mots-clés.
    async fn place(&self, email: &Value) -> (Value, Value) {
        let get = json!([["Email/get", { "ids": [email], "properties": ["mailboxIds", "keywords"] }, "0"]]);
        let mut mail = self.calls(get).await[0]["list"][0].take();
        (mail["mailboxIds"].take(), mail["keywords"].take())
    }
}

fn reference(of: &str, name: &str, path: &str) -> Value {
    json!({ "resultOf": of, "name": name, "path": path })
}

fn ids(list: &Value) -> Vec<&str> {
    let list = list.as_array().unwrap();
    list.iter()
        .map(|mail| mail["id"].as_str().unwrap())
        .collect()
}

#[tokio::test]
async fn aerc_follows_a_mailbox_and_sends() {
    let host = Host::start("jmap_aerc", "").await;
    let scene = Scene::open(&host).await;
    let [root, reply, other] = &scene.mails[..] else {
        unreachable!()
    };
    let properties = json!([
        "id",
        "blobId",
        "threadId",
        "mailboxIds",
        "keywords",
        "size",
        "receivedAt",
        "headers",
        "messageId",
        "inReplyTo",
        "references",
        "from",
        "to",
        "cc",
        "bcc",
        "replyTo",
        "subject",
        "bodyStructure"
    ]);
    let parts = json!([
        "blobId",
        "charset",
        "cid",
        "disposition",
        "language",
        "location",
        "name",
        "partId",
        "size",
        "subParts",
        "type"
    ]);
    let listed = json!({
        "filter": { "inMailbox": scene.inbox },
        "sort": [{ "property": "receivedAt", "isAscending": true }]
    });
    let list = scene
        .calls(json!([["Email/query", listed, "0"]]))
        .await
        .remove(0);
    assert_eq!(list["ids"], json!(scene.mails));
    let state = list["queryState"].clone();
    let get = json!({ "ids": scene.mails, "properties": properties, "bodyProperties": parts });
    let mails = scene.calls(json!([["Email/get", get, "0"]])).await;
    let body = &mails[0]["list"][0]["bodyStructure"];
    assert_eq!(body["subParts"][0]["subParts"][1]["type"], "text/html");

    // Un message lu et un autre effacé par un autre logiciel : tout revient en une requête
    scene
        .calls(json!([["Email/set", {
            "update": { root: { "keywords/$seen": true } }, "destroy": [other]
        }, "0"]]))
        .await;
    let changed = scene
        .calls(json!([
            ["Mailbox/changes", { "sinceState": state }, "0"],
            ["Mailbox/get", { "#ids": reference("0", "Mailbox/changes", "/created") }, "1"],
            ["Mailbox/get", { "#ids": reference("0", "Mailbox/changes", "/updated") }, "2"],
            ["Email/queryChanges", { "filter": listed["filter"], "sort": listed["sort"], "sinceQueryState": state }, "3"],
            ["Email/changes", { "sinceState": state }, "4"],
            ["Email/get", { "properties": properties, "bodyProperties": parts,
                "#ids": reference("4", "Email/changes", "/updated") }, "5"],
            ["Thread/changes", { "sinceState": state }, "6"],
            ["Thread/get", { "#ids": reference("6", "Thread/changes", "/updated") }, "7"]
        ]))
        .await;
    assert_eq!(ids(&changed[2]["list"]), [&scene.inbox]);
    assert!(changed[3]["removed"]
        .as_array()
        .unwrap()
        .contains(&json!(other)));
    assert_eq!(ids(&changed[5]["list"]), [root]);

    // Recherche, puis fils du dossier
    let found = scene
        .calls(
            json!([["Email/query", { "filter": { "operator": "AND", "conditions": [
            { "inMailbox": scene.inbox, "subject": "Relevé" }
        ] } }, "0"]]),
        )
        .await;
    assert_eq!(found[0]["ids"], json!([reply, root]));
    let thread = &mails[0]["list"][0]["threadId"];
    let threads = scene
        .calls(json!([
            ["Thread/get", { "ids": [thread, thread] }, "0"],
            ["Email/get", { "properties": properties, "bodyProperties": parts,
                "#ids": reference("0", "Thread/get", "/list/*/emailIds") }, "1"]
        ]))
        .await;
    assert_eq!(ids(&threads[1]["list"]), [root, reply]);

    // Message composé par aerc, téléversé, importé puis envoyé et rangé
    let raw = "From: jean@alpha.test\r\nTo: paul@alpha.test\r\nSubject: Bonjour\r\n\r\nSalut\r\n";
    let path = format!("/jmap/upload/{}/", scene.account);
    let blob = scene.jean.send("POST", &path, "", raw).await;
    let blob: Value = serde_json::from_str(&blob.body).unwrap();
    let (drafts, sent) = (&scene.drafts, &scene.sent);
    let replies = scene
        .calls(json!([
            ["Email/import", { "emails": { "aerc": {
                "blobId": blob["blobId"], "mailboxIds": { drafts: true },
                "keywords": { "$draft": true, "$seen": true }
            } } }, "0"],
            ["EmailSubmission/set", {
                "create": { "sub": { "identityId": scene.identity().await, "emailId": "#aerc", "envelope": {
                    "mailFrom": { "email": "jean@alpha.test" }, "rcptTo": [{ "email": "paul@alpha.test" }]
                } } },
                "onSuccessUpdateEmail": { "#sub": {
                    "keywords/$draft": null, format!("mailboxIds/{drafts}"): null, format!("mailboxIds/{sent}"): true
                } }
            }, "1"]
        ]))
        .await;
    assert!(
        replies[1]["created"]["sub"]["id"].is_string(),
        "{replies:?}"
    );
    let filed = scene.place(&replies[0]["created"]["aerc"]["id"]).await;
    assert_eq!(filed, (json!({ sent: true }), json!({ "$seen": true })));
    host.stop().await;
}

#[tokio::test]
async fn meli_reads_then_marks_only_what_it_has_seen() {
    let host = Host::start("jmap_meli", "").await;
    let scene = Scene::open(&host).await;
    let quiet = json!({ "fetchAllBodyValues": false, "fetchHTMLBodyValues": false, "fetchTextBodyValues": false });
    let mut get = quiet.clone();
    get["#ids"] = reference("m3", "Email/query", "/ids");
    let list = scene
        .calls(json!([
            ["Email/query", {
                "calculateTotal": false, "collapseThreads": false, "filter": { "inMailbox": scene.inbox },
                "limit": 500, "position": 0, "sort": [{ "isAscending": false, "property": "receivedAt" }]
            }, "m3"],
            ["Email/get", get, "m4"]
        ]))
        .await;
    assert!(list[0].get("total").is_none());
    assert_eq!(list[1]["list"].as_array().unwrap().len(), 3);

    let mark = |state: &Value| {
        let mail = &scene.mails[0];
        let mut read = quiet.clone();
        read["ids"] = json!([mail]);
        read["properties"] = json!(["keywords", "mailboxIds"]);
        json!([
            ["Email/set", { "accountId": scene.account, "ifInState": state,
                "update": { mail: { "keywords/$seen": true } } }, "m11"],
            ["Email/get", read, "m12"]
        ])
    };
    let state = &list[1]["state"];
    let marked = scene.calls(mark(state)).await;
    assert_eq!(marked[1]["list"][0]["keywords"], json!({ "$seen": true }));
    // État dépassé : rien n'est écrit
    let mut stale = mark(state);
    stale[1][1]["accountId"] = json!(scene.account);
    assert_eq!(scene.jean.calls(stale).await[0]["type"], "stateMismatch");

    // Envoi d'un brouillon : `undoStatus` donné par le logiciel
    let (drafts, sent) = (&scene.drafts, &scene.sent);
    let draft = scene
        .calls(json!([["Email/set", { "create": { "newid": {
            "mailboxIds": { drafts: true }, "keywords": { "$draft": true, "$seen": true },
            "from": [{ "email": "jean@alpha.test" }], "to": [{ "email": "paul@alpha.test" }],
            "bodyValues": { "t": { "value": "Bonjour" } }, "textBody": [{ "partId": "t", "type": "text/plain" }]
        } } }, "m19"]]))
        .await;
    let email = &draft[0]["created"]["newid"]["id"];
    let replies = scene
        .calls(json!([["EmailSubmission/set", {
            "create": { "k1490": { "emailId": email, "identityId": scene.identity().await, "envelope": null, "undoStatus": "final" } },
            "onSuccessDestroyEmail": null,
            "onSuccessUpdateEmail": { "#k1490": {
                "keywords/$draft": null, format!("mailboxIds/{sent}"): true, format!("mailboxIds/{drafts}"): null
            } }
        }, "m20"]]))
        .await;
    assert_eq!(
        replies[0]["created"]["k1490"]["undoStatus"], "pending",
        "{replies:?}"
    );
    assert_eq!(scene.place(email).await.0, json!({ sent: true }));
    host.stop().await;
}

#[tokio::test]
async fn jmapc_sends_and_sorts() {
    let host = Host::start("jmap_jmapc", "").await;
    let scene = Scene::open(&host).await;
    // Brouillon détruit une fois envoyé
    let replies = scene
        .calls(json!([
            ["Email/set", { "create": { "draft": {
                "mailboxIds": { &scene.drafts: true }, "keywords": { "$draft": true },
                "from": [{ "name": "Jean", "email": "jean@alpha.test" }], "to": [{ "email": "paul@alpha.test" }],
                "subject": "Essai", "bodyValues": { "body": { "value": "Bonjour" } },
                "textBody": [{ "partId": "body", "type": "text/plain" }]
            } } }, "0"],
            ["EmailSubmission/set", {
                "create": { "emailToSend": { "identityId": scene.identity().await, "emailId": "#draft", "envelope": {
                    "mailFrom": { "email": "jean@alpha.test", "parameters": null },
                    "rcptTo": [{ "email": "paul@alpha.test", "parameters": null }]
                } } },
                "onSuccessDestroyEmail": ["#emailToSend"]
            }, "1"]
        ]))
        .await;
    let email = &replies[0]["created"]["draft"]["id"];
    assert_eq!(replies[2]["destroyed"], json!([email]), "{replies:?}");

    // Chaque critère de tri répète des membres de la requête, à leur valeur neutre
    let found = scene
        .calls(json!([
            ["Email/query", {
                "collapseThreads": true, "filter": { "inMailbox": scene.inbox }, "limit": 5,
                "sort": [{ "property": "receivedAt", "isAscending": false, "position": 0, "anchorOffset": 0, "calculateTotal": false }]
            }, "0"],
            ["Email/get", { "#ids": reference("0", "Email/query", "/ids"), "properties": ["threadId"] }, "1"],
            ["Thread/get", { "#ids": reference("1", "Email/get", "/list/*/threadId") }, "2"]
        ]))
        .await;
    assert_eq!(found[0]["ids"], json!([scene.mails[2], scene.mails[1]]));
    assert_eq!(found[2]["list"].as_array().unwrap().len(), 2);
    host.stop().await;
}

#[tokio::test]
async fn bulwark_paints_a_folder_opens_a_message_and_searches() {
    let host = Host::start("jmap_bulwark", "").await;
    let scene = Scene::open(&host).await;
    let row = json!([
        "id",
        "threadId",
        "mailboxIds",
        "keywords",
        "size",
        "receivedAt",
        "sentAt",
        "from",
        "to",
        "cc",
        "subject",
        "preview",
        "hasAttachment",
        "blobId"
    ]);
    let newest = json!({ "property": "receivedAt", "isAscending": false });
    let seen = |up: bool| json!([{ "property": "hasKeyword", "keyword": "$seen", "isAscending": up }, newest]);
    scene
        .calls(json!([["Email/set", { "update": { &scene.mails[1]: { "keywords/$seen": true } } }, "0"]]))
        .await;
    // Page d'un dossier, taille des fils, brouillons et sens du tri par mot-clé, en une requête
    let page = scene
        .calls(json!([
            ["Email/query", { "filter": { "inMailbox": scene.inbox }, "sort": seen(true),
                "limit": 50, "position": 0, "calculateTotal": true }, "0"],
            ["Email/get", { "#ids": reference("0", "Email/query", "/ids"), "properties": row }, "1"],
            ["Thread/get", { "#ids": reference("1", "Email/get", "/list/*/threadId") }, "2"],
            ["Email/query", { "filter": { "hasKeyword": "$draft" }, "sort": [newest], "limit": 200 }, "draftIds"],
            ["Email/get", { "#ids": reference("draftIds", "Email/query", "/ids"),
                "properties": ["id", "threadId", "mailboxIds"] }, "draftThreads"],
            ["Mailbox/query", { "filter": { "role": "trash" } }, "draftTrash"],
            ["Email/query", { "sort": seen(true), "limit": 1 }, "asc"],
            ["Email/query", { "sort": seen(false), "limit": 1 }, "desc"],
            ["Email/get", { "#ids": reference("asc", "Email/query", "/ids"), "properties": ["id", "keywords"] }, "get"]
        ]))
        .await;
    let [root, reply, other] = &scene.mails[..] else {
        unreachable!()
    };
    assert_eq!(page[0]["ids"], json!([other, root, reply]));
    assert_eq!(page[0]["total"], 3);
    assert_eq!(page[1]["list"].as_array().unwrap().len(), 3);
    assert_eq!(page[5]["ids"], json!([scene.trash]));
    // `false` avant `true` dans l'ordre croissant : Bulwark en déduit le sens du tri
    assert_eq!(page[6]["ids"], json!([other]));
    assert_eq!(page[7]["ids"], json!([reply]));

    // Message ouvert : `bodyStructure` demandé sans `bodyProperties`, ses parties parcourues
    let opened = scene
        .calls(json!([["Email/get", {
            "ids": [root],
            "properties": ["id", "threadId", "textBody", "htmlBody", "bodyValues", "hasAttachment",
                "attachments", "messageId", "inReplyTo", "references", "headers", "bodyStructure", "blobId"],
            "fetchTextBodyValues": true, "fetchHTMLBodyValues": true, "fetchAllBodyValues": true,
            "maxBodyValueBytes": 256_000
        }, "0"]]))
        .await;
    let mail = &opened[0]["list"][0];
    let parts = mail["bodyStructure"]["subParts"].as_array().unwrap();
    assert_eq!(parts[0]["subParts"].as_array().unwrap().len(), 2);
    assert_eq!(parts[1]["name"], "page.html");
    let text = mail["textBody"][0]["partId"].as_str().unwrap();
    assert!(mail["bodyValues"][text]["value"]
        .as_str()
        .unwrap()
        .contains("relevé"));

    // Recherche avec ses extraits, puis une recherche sans mot à mettre en évidence
    let found = scene
        .calls(json!([
            ["Email/query", { "filter": { "text": "releve" }, "sort": [newest], "limit": 50, "position": 0, "calculateTotal": true }, "0"],
            ["Email/get", { "#ids": reference("0", "Email/query", "/ids"), "properties": row }, "1"],
            ["SearchSnippet/get", { "filter": { "text": "releve" }, "#emailIds": reference("0", "Email/query", "/ids") }, "snippets"],
            ["Core/echo", {}, "echo"]
        ]))
        .await;
    assert_eq!(found[2]["list"][0]["subject"], "Re: <mark>Relevé</mark>");

    // Envoi : copie créée dans Brouillons, dossier remplacé d'un bloc. Bulwark relit l'état par
    // `#1`, que la norme ne prévoit pas dans `/get` : refusé, et il n'en tient pas compte
    let account = &scene.account;
    let replies = scene
        .jean
        .calls(json!([
            ["Email/set", { "accountId": account, "create": { "copy": {
                "mailboxIds": { &scene.drafts: true }, "keywords": { "$draft": true, "$seen": true },
                "from": [{ "email": "jean@alpha.test" }], "to": [{ "email": "paul@alpha.test" }], "subject": "Plan",
                "bodyValues": { "text": { "value": "Ci-joint" }, "html": { "value": "<p>Ci-joint</p>" } },
                "textBody": [{ "partId": "text", "type": "text/plain" }], "htmlBody": [{ "partId": "html", "type": "text/html" }]
            } } }, "0"],
            ["EmailSubmission/set", { "accountId": account,
                "create": { "1": { "identityId": scene.identity().await, "emailId": "#copy" } },
                "onSuccessUpdateEmail": { "#1": { "mailboxIds": { &scene.sent: true }, "keywords/$draft": null } }
            }, "1"],
            ["EmailSubmission/get", { "accountId": account, "ids": ["#1"], "properties": ["deliveryStatus"] }, "status"]
        ]))
        .await;
    assert!(replies[1]["created"]["1"]["id"].is_string(), "{replies:?}");
    assert_eq!(replies.last().unwrap()["type"], "invalidArguments");
    let filed = scene.place(&replies[0]["created"]["copy"]["id"]).await;
    assert_eq!(filed.0, json!({ &scene.sent: true }));
    host.stop().await;
}

#[tokio::test]
async fn twake_searches_with_threads_together_and_follows_changes() {
    let host = Host::start("jmap_twake", "").await;
    let scene = Scene::open(&host).await;
    let row = json!([
        "id",
        "blobId",
        "subject",
        "from",
        "to",
        "cc",
        "bcc",
        "keywords",
        "size",
        "receivedAt",
        "sentAt",
        "preview",
        "hasAttachment",
        "replyTo",
        "mailboxIds",
        "threadId"
    ]);
    let filter = json!({ "operator": "AND", "conditions": [{ "text": "releve" }, { "inMailbox": scene.inbox }] });
    let found = scene
        .calls(json!([
            ["Email/query", { "limit": 20, "position": 0, "filter": filter, "collapseThreads": true,
                "sort": [{ "property": "receivedAt", "isAscending": false }] }, "c0"],
            ["SearchSnippet/get", { "filter": filter, "#emailIds": reference("c0", "Email/query", "/ids") }, "c1"],
            ["Email/get", { "#ids": reference("c0", "Email/query", "/ids"), "properties": row }, "c2"]
        ]))
        .await;
    let [root, reply, other] = &scene.mails[..] else {
        unreachable!()
    };
    assert_eq!(found[0]["ids"], json!([other, reply]));
    assert_eq!(found[1]["list"].as_array().unwrap().len(), 2);

    // Changements relus par référence ; un message disparu entre-temps serait dans `notFound`
    let state = &found[2]["state"];
    scene
        .calls(json!([["Email/set", {
            "update": { root: { "keywords/$flagged": true } }, "destroy": [other]
        }, "c0"]]))
        .await;
    let changed = scene
        .calls(json!([
            ["Email/changes", { "sinceState": state, "maxChanges": 500 }, "c0"],
            ["Email/get", { "#ids": reference("c0", "Email/changes", "/updated"), "properties": row }, "c1"],
            ["Email/get", { "#ids": reference("c0", "Email/changes", "/created"), "properties": row }, "c2"]
        ]))
        .await;
    assert_eq!(changed[0]["destroyed"], json!([other]));
    assert_eq!(changed[0]["newState"], changed[1]["state"]);
    assert_eq!(ids(&changed[1]["list"]), [root]);
    assert_eq!(changed[2]["list"], json!([]));
    host.stop().await;
}
