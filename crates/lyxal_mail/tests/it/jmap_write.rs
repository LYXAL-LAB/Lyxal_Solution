// SPDX-License-Identifier: AGPL-3.0-only

//! Écriture JMAP (sous-lot 12e), sans HTTP : `Email/set`, `Mailbox/set`, `Email/import`,
//! `Email/copy`, `Blob/copy` et téléversement, sur une vraie base et un vrai stockage chiffré.

use std::sync::Arc;

use bytes::Bytes;
use lyxal_jmap::request::CoreLimits;
use lyxal_jmap::service::{JmapServer, JmapSession, JmapUrls, Login, Meter};
use lyxal_mail::content::MailContent;
use lyxal_mail::jmap::{MailJmap, MailParts, UploadError};
use lyxal_mail::net::{MemoryBudget, MemoryClass};
use lyxal_surreal::SurrealPool;
use serde_json::{json, Value};
use surrealdb::types::RecordId;

use crate::support::{bench, Bench, Person};

const USING: [&str; 6] = [
    "urn:ietf:params:jmap:core",
    "urn:ietf:params:jmap:mail",
    "urn:ietf:params:jmap:submission",
    "urn:ietf:params:jmap:vacationresponse",
    "urn:ietf:params:jmap:sieve",
    "urn:ietf:params:jmap:quota",
];
/// Budget du nœud des essais.
const BUDGET: u64 = 256 << 20;

/// Clé d'une fiche.
fn key(record: &str) -> String {
    record.split_once(':').expect("fiche").1.to_owned()
}

/// Logiciel JMAP d'une personne.
pub struct Jmap {
    server: JmapServer,
    session: JmapSession,
    mail: MailJmap,
    user: Login,
    budget: MemoryBudget,
    pub account: String,
}

impl Jmap {
    pub async fn open(bench: &Bench, person: &Person) -> Self {
        Self::open_with(bench, person, true).await
    }

    /// `filters` : le nœud exécute les filtres.
    pub async fn open_with(bench: &Bench, person: &Person, filters: bool) -> Self {
        let budget = MemoryBudget::new(BUDGET);
        let limits = CoreLimits::default();
        let mail = MailJmap::new(
            MailParts {
                store: bench.system.clone(),
                content: MailContent::new(bench.storage.clone()),
                ingest: bench.ingest.clone(),
                search: None,
                scanner: None,
                hostname: "mail.example.test".into(),
                filters,
                push: None,
            },
            budget.clone(),
            limits,
        );
        let url = String::new;
        let urls = JmapUrls {
            api: url(),
            download: url(),
            upload: url(),
            event_source: url(),
            web_socket: url(),
        };
        let server = JmapServer::new(vec![Arc::new(mail.clone())], limits, urls);
        let user = Login {
            client: SurrealPool::from(person.client.clone()),
            credential: RecordId::new("auth_app_password", "essai"),
        };
        Self {
            session: server.open(user.clone()).await.expect("session"),
            server,
            mail,
            user,
            budget,
            account: key(&person.account),
        }
    }

    pub fn mail(&self) -> &MailJmap {
        &self.mail
    }

    /// Réponses `[nom, arguments]` d'une suite d'appels.
    pub async fn calls(&self, calls: Value) -> Vec<Value> {
        self.calls_within(calls, 32 << 20).await
    }

    /// Comme [`Self::calls`], avec `limit` octets pour la requête.
    async fn calls_within(&self, calls: Value, limit: u64) -> Vec<Value> {
        let body = json!({ "using": USING, "methodCalls": calls }).to_string();
        let request = self.server.parse(body.as_bytes()).expect("requête");
        let mut meter = Meter::new(self.budget.reservation(MemoryClass::Read, limit));
        let text = self.server.run(&self.session, request, &mut meter).await;
        let mut response: Value = serde_json::from_slice(&text.expect("réponse")).unwrap();
        let responses = response["methodResponses"]
            .as_array_mut()
            .unwrap()
            .drain(..);
        responses
            .map(|mut response| {
                response.as_array_mut().unwrap().pop();
                response
            })
            .collect()
    }

    /// Réponse d'un appel sur le compte de la personne.
    pub async fn call(&self, method: &str, mut arguments: Value) -> Value {
        arguments["accountId"] = json!(self.account);
        let mut responses = self.calls(json!([[method, arguments, "0"]])).await;
        responses.remove(0)[1].take()
    }

    pub async fn upload(&self, media_type: &str, content: &[u8]) -> Result<Value, UploadError> {
        self.upload_to(&self.account, media_type, content).await
    }

    async fn upload_to(
        &self,
        account: &str,
        media_type: &str,
        content: &[u8],
    ) -> Result<Value, UploadError> {
        let chunks = content
            .chunks(1_000)
            .map(|c| Ok::<_, String>(Bytes::copy_from_slice(c)));
        let stored = self.mail.upload(
            self.user.clone(),
            account,
            Some(media_type.to_owned()),
            None,
            futures::stream::iter(chunks.collect::<Vec<_>>()),
        );
        Ok(serde_json::to_value(stored.await?).unwrap())
    }

    async fn get(&self, id: &Value, properties: &[&str]) -> Value {
        let arguments =
            json!({ "ids": [id], "properties": properties, "fetchAllBodyValues": true });
        self.call("Email/get", arguments).await["list"][0].take()
    }

    pub async fn state(&self, kind: &str) -> Value {
        self.call(&format!("{kind}/get"), json!({ "ids": [] }))
            .await["state"]
            .take()
    }

    /// Objet session.
    pub fn session(&self) -> Value {
        serde_json::to_value(self.session.session()).unwrap()
    }

    /// Texte d'un `blobId` du compte, par la voie du téléchargement.
    pub async fn text(&self, blob: &Value) -> Option<String> {
        let meter = Meter::new(self.budget.reservation(MemoryClass::Read, 32 << 20));
        let blob = blob.as_str().unwrap();
        let session = self
            .server
            .open(self.user.clone())
            .await
            .expect("ouverture");
        let download = self
            .server
            .download(&session, &self.account, blob, meter)
            .await
            .expect("téléchargement")?;
        let chunks: Vec<_> = futures::TryStreamExt::try_collect(download.content)
            .await
            .expect("contenu");
        let bytes: Vec<u8> = chunks
            .iter()
            .flat_map(|chunk: &Bytes| chunk.to_vec())
            .collect();
        assert_eq!(bytes.len() as u64, download.size);
        Some(String::from_utf8(bytes).unwrap())
    }

    pub fn assert_no_memory(&self) {
        assert_eq!(self.budget.used(), 0, "mémoire non rendue");
    }
}

const MESSAGE: &[u8] = b"Received: from a by b; Tue, 01 Dec 2026 09:30:00 +0000\r\nFrom: anais@ailleurs.test\r\nTo: jean@alpha.test\r\nSubject: Import\r\nMessage-ID: <i1@ailleurs.test>\r\nDate: Mon, 30 Nov 2026 08:00:00 +0000\r\n\r\nBonjour\r\n";

async fn jean(bench: &Bench) -> Person {
    let domain = bench.domain("alpha").await;
    bench.person("jean", "alpha", &domain).await
}

#[tokio::test]
async fn a_draft_is_written_changed_and_destroyed() {
    let bench = bench().await;
    let person = jean(&bench).await;
    let jmap = Jmap::open(&bench, &person).await;
    let (inbox, archive) = (key(&person.inbox), key(&person.archive));
    let blob = jmap
        .upload("Image/PNG", b"\x89PNG octets\x00\xff")
        .await
        .unwrap();
    assert_eq!(
        (&blob["type"], &blob["size"]),
        (&json!("image/png"), &json!(13))
    );

    let start = jmap.state("Email").await;
    let draft = json!({
        "mailboxIds": { &inbox: true },
        "keywords": { "$draft": true, "$seen": true, "Projet": true },
        "receivedAt": "2026-12-01T10:00:00Z",
        "from": [{ "name": "Jean Été", "email": "jean@alpha.test" }],
        "to": [{ "name": null, "email": "anais@ailleurs.test" }],
        "subject": "Relevé d'été",
        "bodyValues": { "t": { "value": "Bonjour\nà vous" }, "h": { "value": "<p>Bonjour</p>" } },
        "textBody": [{ "partId": "t", "type": "text/plain" }],
        "htmlBody": [{ "partId": "h", "type": "text/html" }],
        "attachments": [{ "blobId": blob["blobId"], "type": "image/png", "name": "été.png", "disposition": "attachment" }],
    });
    // Créer, relire et modifier par référence, dans la même requête
    let replies = jmap
        .calls(json!([
            ["Email/set", { "accountId": jmap.account, "ifInState": start, "create": { "k1": draft } }, "0"],
            ["Email/set", { "accountId": jmap.account, "update": { "#k1": { "keywords/$flagged": true } } }, "1"],
        ]))
        .await;
    let made = &replies[0][1]["created"]["k1"];
    assert_eq!(replies[0][1]["oldState"], start, "{replies:?}");
    assert_eq!(replies[1][1]["oldState"], replies[0][1]["newState"]);
    let id = &made["id"];
    assert_eq!(
        replies[1][1]["updated"],
        json!({ id.as_str().unwrap(): null })
    );
    let read = jmap
        .get(
            id,
            &[
                "blobId",
                "threadId",
                "size",
                "receivedAt",
                "keywords",
                "subject",
                "from",
                "to",
                "messageId",
                "sentAt",
                "mailboxIds",
                "textBody",
                "bodyValues",
                "attachments",
                "preview",
            ],
        )
        .await;
    for property in ["blobId", "threadId", "size"] {
        assert_eq!(read[property], made[property], "{property}");
    }
    assert_eq!(read["receivedAt"], "2026-12-01T10:00:00Z");
    assert_eq!(
        read["keywords"],
        json!({ "$draft": true, "$seen": true, "$flagged": true, "projet": true })
    );
    assert_eq!(read["subject"], "Relevé d'été");
    assert_eq!(read["from"][0]["name"], "Jean Été");
    assert_eq!(read["preview"], "Bonjour à vous");
    // Message-ID tiré par le serveur, au domaine du compte
    let message_id = read["messageId"][0].as_str().unwrap();
    assert!(message_id.ends_with("@alpha.test"), "{message_id}");
    assert!(read["sentAt"].is_string());
    let part = read["textBody"][0]["partId"].as_str().unwrap();
    assert_eq!(read["bodyValues"][part]["value"], "Bonjour\nà vous");
    assert_eq!(read["attachments"][0]["name"], "été.png");
    assert_eq!(read["attachments"][0]["size"], 13);

    // Modifications : une seule admise, les autres dites
    let other = jmap.upload("message/rfc822", MESSAGE).await.unwrap();
    let import = jmap
        .call("Email/import", json!({ "emails": { "i": { "blobId": other["blobId"], "mailboxIds": { &inbox: true } } } }))
        .await;
    let second = import["created"]["i"]["id"].as_str().unwrap().to_owned();
    let first = id.as_str().unwrap().to_owned();
    let changed = jmap
        .call(
            "Email/set",
            json!({ "update": {
                &first: { "mailboxIds": { &archive: true }, "keywords": { "$seen": true }, "size": made["size"] },
                &second: { "subject": "Autre" },
                "inconnu": { "keywords/$seen": true },
                "#rien": { "keywords/$seen": true },
            } }),
        )
        .await;
    assert_eq!(changed["updated"], json!({ &first: null }), "{changed}");
    let refused = |id: &str| changed["notUpdated"][id]["type"].clone();
    assert_eq!(refused(&second), "invalidProperties");
    assert_eq!(
        (refused("inconnu"), refused("#rien")),
        (json!("notFound"), json!("notFound"))
    );
    let read = jmap.get(id, &["mailboxIds", "keywords"]).await;
    assert_eq!(read["mailboxIds"], json!({ &archive: true }));
    assert_eq!(read["keywords"], json!({ "$seen": true }));

    // Refusées une à une, sans rien écrire
    let state = jmap.state("Email").await;
    for (wrong, kind) in [
        (
            json!({ "mailboxIds": { "inconnu": true } }),
            "invalidProperties",
        ),
        (
            json!({ "mailboxIds": { &inbox: true, &archive: true } }),
            "tooManyMailboxes",
        ),
        (json!({ "mailboxIds": {} }), "invalidProperties"),
        (
            json!({ "mailboxIds": { &inbox: true }, "keywords": { "$deleted": true } }),
            "invalidProperties",
        ),
        (
            json!({ "mailboxIds": { &inbox: true }, "attachments": [{ "blobId": "Uinconnu", "type": "a/b" }] }),
            "blobNotFound",
        ),
    ] {
        let reply = jmap
            .call("Email/set", json!({ "create": { "k": wrong } }))
            .await;
        assert_eq!(reply["notCreated"]["k"]["type"], kind, "{wrong} : {reply}");
        assert_eq!((&reply["oldState"], &reply["newState"]), (&state, &state));
    }
    let reply = jmap
        .call(
            "Email/set",
            json!({ "ifInState": start, "destroy": [first] }),
        )
        .await;
    assert_eq!(reply["type"], "stateMismatch");

    // Modifié et détruit : la destruction l'emporte
    let reply = jmap
        .call(
            "Email/set",
            json!({ "ifInState": state, "update": { &first: { "keywords/$seen": null } }, "destroy": [first, second, "inconnu"] }),
        )
        .await;
    assert_eq!(
        reply["notUpdated"][&first]["type"], "willDestroy",
        "{reply}"
    );
    assert_eq!(reply["destroyed"].as_array().unwrap().len(), 2);
    assert_eq!(reply["notDestroyed"]["inconnu"]["type"], "notFound");
    let left: Vec<String> = bench
        .values("SELECT VALUE <string> id FROM mail_message")
        .await;
    assert!(left.is_empty());
    jmap.assert_no_memory();
}

#[tokio::test]
async fn folders_are_changed_in_any_order() {
    let bench = bench().await;
    let person = jean(&bench).await;
    let jmap = Jmap::open(&bench, &person).await;
    let inbox = key(&person.inbox);
    let start = jmap.state("Mailbox").await;
    // Un enfant avant son parent
    let made = jmap
        .call(
            "Mailbox/set",
            json!({ "ifInState": start, "create": {
                "a": { "name": "Enfant", "parentId": "#b", "sortOrder": 7 },
                "b": { "name": "  Parent ", "isSubscribed": false },
                "c": { "name": "a/b" },
                "d": { "name": "Seul", "parentId": "#z" },
                "e": { "name": "Seul", "parentId": "inconnu" },
            } }),
        )
        .await;
    assert_eq!(made["oldState"], start, "{made}");
    let (child, parent) = (&made["created"]["a"], &made["created"]["b"]);
    assert_eq!(child["parentId"], parent["id"]);
    assert_eq!(
        (&child["sortOrder"], &child["isSubscribed"]),
        (&json!(7), &json!(true))
    );
    // Nom nettoyé par le serveur : le client l'apprend
    assert_eq!(
        (&parent["name"], &parent["isSubscribed"]),
        (&json!("Parent"), &json!(false))
    );
    for (id, property) in [("c", "name"), ("d", "parentId"), ("e", "parentId")] {
        assert_eq!(
            made["notCreated"][id],
            json!({ "type": "invalidProperties", "properties": [property] }),
            "{id}"
        );
    }
    let (child, parent) = (
        child["id"].as_str().unwrap(),
        parent["id"].as_str().unwrap(),
    );

    // Échange de noms et de places ; nom d'un dossier supprimé par le même appel
    let more =
        json!({ "create": { "x": { "name": "X" }, "y": { "name": "Y" }, "z": { "name": "Z" } } });
    let more = jmap.call("Mailbox/set", more).await;
    let id = |name: &str| more["created"][name]["id"].as_str().unwrap().to_owned();
    let (x, y, z) = (id("x"), id("y"), id("z"));
    let swapped = jmap
        .call(
            "Mailbox/set",
            json!({
                "create": { "n": { "name": "Z" } },
                "update": { &x: { "name": "Y" }, &y: { "name": "X" }, child: { "name": " Fils " } },
                "destroy": [z],
            }),
        )
        .await;
    assert_eq!(
        swapped["updated"],
        json!({ &x: null, &y: null, child: { "name": "Fils" } }),
        "{swapped}"
    );
    assert_eq!(swapped["destroyed"], json!([z]));
    assert_eq!(swapped["created"]["n"]["name"], "Z");
    // Un parent et son enfant échangent leurs places
    let turned = jmap
        .call(
            "Mailbox/set",
            json!({ "update": { parent: { "parentId": child }, child: { "parentId": null } } }),
        )
        .await;
    assert_eq!(
        turned["updated"],
        json!({ parent: null, child: null }),
        "{turned}"
    );

    let blob = jmap.upload("message/rfc822", MESSAGE).await.unwrap();
    let import =
        json!({ "emails": { "i": { "blobId": blob["blobId"], "mailboxIds": { parent: true } } } });
    assert!(jmap.call("Email/import", import).await["created"]["i"].is_object());
    // Refus
    let refused = jmap
        .call(
            "Mailbox/set",
            json!({
                "update": { &inbox: { "name": "Autre" }, &x: { "name": "X" }, &y: { "totalEmails": 4 }, "inconnu": { "name": "I" } },
                "destroy": [inbox.replace(&inbox, child), parent, "absent"],
            }),
        )
        .await;
    let kind = |list: &str, id: &str| refused[list][id]["type"].clone();
    assert_eq!(kind("notUpdated", &inbox), "forbidden", "{refused}");
    assert_eq!(refused["notUpdated"][&x]["properties"], json!(["name"]));
    assert_eq!(
        refused["notUpdated"][&y]["properties"],
        json!(["totalEmails"])
    );
    assert_eq!(kind("notUpdated", "inconnu"), "notFound");
    assert_eq!(kind("notDestroyed", child), "mailboxHasChild");
    assert_eq!(kind("notDestroyed", parent), "mailboxHasEmail");
    assert_eq!(kind("notDestroyed", "absent"), "notFound");
    assert_eq!(refused["oldState"], refused["newState"]);
    // Parent et enfant ensemble, dans le mauvais ordre
    let gone = jmap
        .call(
            "Mailbox/set",
            json!({ "destroy": [child, parent], "onDestroyRemoveEmails": true }),
        )
        .await;
    assert_eq!(gone["destroyed"], json!([parent, child]), "{gone}");
    let state = jmap.state("Mailbox").await;
    assert_eq!(gone["newState"], state);
    let late = json!({ "ifInState": start, "create": { "k": { "name": "K" } } });
    assert_eq!(
        jmap.call("Mailbox/set", late).await["type"],
        "stateMismatch"
    );
    assert_eq!(jmap.state("Mailbox").await, state);
    jmap.assert_no_memory();
}

#[tokio::test]
async fn an_upload_serves_its_account_only() {
    let bench = bench().await;
    let domain = bench.domain("alpha").await;
    let person = bench.person("jean", "alpha", &domain).await;
    let marie = bench.person("marie", "alpha", &domain).await;
    let (jmap, other) = (
        Jmap::open(&bench, &person).await,
        Jmap::open(&bench, &marie).await,
    );
    let inbox = key(&person.inbox);
    let blob = jmap.upload("message/rfc822", MESSAGE).await.unwrap()["blobId"].take();
    let empty = jmap.upload("sans type", b"").await;
    assert!(empty.is_err() || empty.unwrap()["size"] == 0);

    // Lu comme un message, sans l'importer
    let parsed = jmap
        .call(
            "Email/parse",
            json!({ "blobIds": [blob], "properties": ["subject"] }),
        )
        .await;
    assert_eq!(
        parsed["parsed"][blob.as_str().unwrap()]["subject"],
        "Import",
        "{parsed}"
    );
    let parsed = other
        .call("Email/parse", json!({ "blobIds": [blob] }))
        .await;
    assert_eq!(parsed["notFound"], json!([blob]));
    let theirs = key(&marie.inbox);
    for id in [&blob, &json!("Uinconnu"), &json!("n'importe quoi")] {
        let emails = json!({ "i": { "blobId": id, "mailboxIds": { &theirs: true } } });
        let reply = other
            .call("Email/import", json!({ "emails": emails }))
            .await;
        // Le contenu d'autrui et l'inconnu : même réponse
        if *id != json!("n'importe quoi") {
            assert_eq!(
                reply["notCreated"]["i"],
                json!({ "type": "invalidProperties", "properties": ["blobId"] })
            );
        } else {
            assert!(reply["created"].is_null());
        }
    }
    assert_eq!(
        other
            .upload_to(&jmap.account, "a/b", b"x")
            .await
            .unwrap_err(),
        UploadError::NotFound
    );
    // Un dossier d'autrui
    let emails = json!({ "i": { "blobId": blob, "mailboxIds": { &theirs: true } } });
    let reply = jmap.call("Email/import", json!({ "emails": emails })).await;
    assert_eq!(
        reply["notCreated"]["i"]["properties"],
        json!(["mailboxIds"])
    );

    // Importé : date du dernier serveur, puis celle du client
    let emails = json!({
        "i": { "blobId": blob, "mailboxIds": { &inbox: true }, "keywords": { "$seen": true } },
        "j": { "blobId": blob, "mailboxIds": { &inbox: true }, "receivedAt": "2020-01-02T03:04:05Z" },
        "k": { "blobId": blob, "mailboxIds": { &inbox: true }, "couleur": 1 },
    });
    let start = jmap.state("Email").await;
    let reply = jmap
        .call(
            "Email/import",
            json!({ "ifInState": start, "emails": emails }),
        )
        .await;
    assert_eq!(
        (&reply["oldState"], &reply["accountId"]),
        (&start, &json!(jmap.account))
    );
    assert_eq!(reply["notCreated"]["k"]["type"], "invalidProperties");
    let read = jmap
        .get(
            &reply["created"]["i"]["id"],
            &["receivedAt", "keywords", "subject"],
        )
        .await;
    assert_eq!(read["receivedAt"], "2026-12-01T09:30:00Z");
    assert_eq!(read["keywords"], json!({ "$seen": true }));
    let read = jmap
        .get(&reply["created"]["j"]["id"], &["receivedAt"])
        .await;
    assert_eq!(read["receivedAt"], "2020-01-02T03:04:05Z");
    jmap.assert_no_memory();
    other.assert_no_memory();

    // Un flux coupé et un fichier trop grand ne laissent ni fiche ni fichier
    let count = "RETURN (SELECT VALUE id FROM mail_upload).len() + (SELECT VALUE id FROM storage_object WHERE state != 'deleted').len()";
    let kept: i64 = bench.value(count).await;
    let broken = [Ok(Bytes::from_static(b"debut")), Err("coupé")];
    let cut = jmap.mail.upload(
        jmap.user.clone(),
        &jmap.account,
        None,
        None,
        futures::stream::iter(broken),
    );
    assert!(matches!(cut.await, Err(UploadError::Method(_))));
    bench
        .run("fn::mail_settings_set({ max_message_bytes: 65536 })")
        .await;
    let long = std::iter::repeat_with(|| Ok::<_, String>(Bytes::from_static(&[7; 1024]))).take(65);
    let long = jmap.mail.upload(
        jmap.user.clone(),
        &jmap.account,
        None,
        None,
        futures::stream::iter(long),
    );
    assert_eq!(long.await.unwrap_err(), UploadError::TooLarge);
    let announced = jmap.mail.upload(
        jmap.user.clone(),
        &jmap.account,
        None,
        Some(65_537),
        futures::stream::empty::<Result<Bytes, String>>(),
    );
    assert_eq!(announced.await.unwrap_err(), UploadError::TooLarge);
    assert_eq!(bench.value::<i64>(count).await, kept);
    jmap.assert_no_memory();
}

/// Une personne membre de deux organisations y a deux comptes ; sa session n'en montre qu'un, celui
/// de l'organisation active, relue à chaque contrôle.
#[tokio::test]
async fn messages_and_files_are_copied_between_two_accounts_of_one_person() {
    let bench = bench().await;
    let person = jean(&bench).await;
    let beta = bench.domain("beta").await;
    bench
        .run("RELATE auth_identity:jean->auth_member_of->auth_organization:beta")
        .await;
    let second = bench
        .system
        .account_create(lyxal_mail::models::AccountCreateParams {
            identity: "auth_identity:jean".into(),
            domain: beta,
            local_part: "jean".into(),
            quota_bytes: None,
        })
        .await
        .expect("compte");
    let second = lyxal_surreal::ToSql::to_sql(&second.account.id);
    let target: String = bench
        .value(&format!("SELECT VALUE <string> id FROM ONLY mail_mailbox WHERE account = {second} AND role = 'inbox' LIMIT 1"))
        .await;
    let source = Jmap::open(&bench, &person).await;
    let inbox = key(&person.inbox);
    let blob = source.upload("Message/RFC822", MESSAGE).await.unwrap()["blobId"].take();
    let emails = json!({ "i": { "blobId": blob, "mailboxIds": { &inbox: true }, "keywords": { "$flagged": true } } });
    let made = source
        .call("Email/import", json!({ "emails": emails }))
        .await;
    let email = made["created"]["i"].clone();
    let from_state = source.state("Email").await;

    let active = |organization: &str| {
        format!("UPDATE auth_session:jean SET organization = auth_organization:{organization}")
    };
    bench.run(&active("beta")).await;
    let mut copier = Jmap::open(&bench, &person).await;
    copier.account = key(&second);
    // Compte d'origine invisible depuis cette organisation : comme s'il n'existait pas
    for from in [source.account.as_str(), "inconnu"] {
        let copy = json!({ "fromAccountId": from, "create": {} });
        assert_eq!(
            copier.call("Email/copy", copy).await["type"],
            "fromAccountNotFound"
        );
        let copy = json!({ "fromAccountId": from, "blobIds": [blob] });
        assert_eq!(
            copier.call("Blob/copy", copy).await["type"],
            "fromAccountNotFound"
        );
    }
    bench.run(&active("alpha")).await;
    let whole = email["blobId"].clone();
    let copied = copier
        .call(
            "Blob/copy",
            json!({ "fromAccountId": source.account, "blobIds": [blob, whole, "Uinconnu"] }),
        )
        .await;
    assert_eq!(copied["copied"].as_object().unwrap().len(), 2, "{copied}");
    assert_eq!(copied["notCopied"]["Uinconnu"]["type"], "notFound");

    let create = json!({
        "c": { "id": email["id"], "mailboxIds": { key(&target): true } },
        "d": { "id": "inconnu", "mailboxIds": { key(&target): true } },
        "e": { "id": email["id"], "mailboxIds": { &inbox: true } },
    });
    let copy = |create: &Value, from: &Value, destroy: &Value| {
        json!({
            "accountId": copier.account, "fromAccountId": source.account, "create": create,
            "ifFromInState": from, "onSuccessDestroyOriginal": true, "destroyFromIfInState": destroy
        })
    };
    let refused = copier.calls(json!([[
        "Email/copy",
        copy(&create, &json!("1.0"), &Value::Null),
        "0"
    ]]));
    assert_eq!(refused.await[0][1]["type"], "stateMismatch");
    // La copie réussit même si la destruction demandée est refusée : deux réponses
    let calls = json!([["Email/copy", copy(&create, &from_state, &json!("1.0")), "0"],]);
    let replies = copier.calls(calls).await;
    assert_eq!(replies.len(), 2, "{replies:?}");
    let made = &replies[0][1];
    assert_eq!(made["created"].as_object().unwrap().len(), 1, "{made}");
    assert_eq!(made["notCreated"]["d"]["type"], "notFound");
    assert_eq!(made["notCreated"]["e"]["properties"], json!(["mailboxIds"]));
    assert_eq!(replies[1], json!(["error", { "type": "stateMismatch" }]));
    let one = json!({ "c": create["c"] });
    let calls = json!([["Email/copy", copy(&one, &Value::Null, &from_state), "0"]]);
    let replies = copier.calls(calls).await;
    assert_eq!(replies[1][0], "Email/set", "{replies:?}");
    assert_eq!(replies[1][1]["accountId"], json!(source.account));
    assert_eq!(replies[1][1]["destroyed"], json!([email["id"]]));

    let rows: Vec<String> = bench
        .values("SELECT VALUE <string> account + ' ' + <string> flagged + ' ' + <string> received_at FROM mail_message")
        .await;
    assert_eq!(rows.len(), 2);
    for row in rows {
        // Drapeaux et date de réception de l'original
        assert_eq!(row, format!("{second} true 2026-12-01T09:30:00Z"));
    }
    copier.assert_no_memory();
}

#[tokio::test]
async fn the_quota_and_the_message_size_hold() {
    let bench = bench().await;
    let person = jean(&bench).await;
    let jmap = Jmap::open(&bench, &person).await;
    let inbox = key(&person.inbox);
    bench
        .run("fn::mail_settings_set({ max_message_bytes: 65536 })")
        .await;
    // La taille au plus est lue avec les droits, à l'ouverture
    let jmap = Jmap {
        account: jmap.account,
        ..Jmap::open(&bench, &person).await
    };
    let text = |size: usize| {
        json!({ "create": { "k": {
            "mailboxIds": { &inbox: true }, "subject": "Long",
            "bodyValues": { "t": { "value": "é".repeat(size) } },
            "textBody": [{ "partId": "t", "type": "text/plain" }],
        } } })
    };
    let reply = jmap.call("Email/set", text(60_000)).await;
    assert_eq!(
        reply["notCreated"]["k"],
        json!({ "type": "tooLarge", "maxSize": 65536 }),
        "{reply}"
    );
    assert!(jmap.call("Email/set", text(5_000)).await["created"]["k"].is_object());
    bench
        .run(&format!(
            "UPDATE {} SET quota_bytes = used_bytes + 100",
            person.account
        ))
        .await;
    let reply = jmap.call("Email/set", text(5_000)).await;
    assert_eq!(reply["notCreated"]["k"]["type"], "overQuota", "{reply}");
    assert_eq!(
        jmap.upload("a/b", &[0; 5_000]).await.unwrap_err(),
        UploadError::OverQuota
    );
    let left: i64 = bench.value("RETURN (SELECT VALUE id FROM mail_upload).len() + (SELECT VALUE id FROM mail_message).len()").await;
    assert_eq!(left, 1);
    jmap.assert_no_memory();
}

/// Compte désactivé : lu, jamais changé. Trop de mots-clés : refusé avant d'être rangé.
#[tokio::test]
async fn a_disabled_account_is_read_only() {
    let bench = bench().await;
    let person = jean(&bench).await;
    let jmap = Jmap::open(&bench, &person).await;
    let inbox = key(&person.inbox);
    let email = json!({ "mailboxIds": { &inbox: true }, "subject": "a" });
    let made = jmap
        .call("Email/set", json!({ "create": { "k": email } }))
        .await;
    let id = made["created"]["k"]["id"].as_str().unwrap();
    let keywords: serde_json::Map<String, Value> =
        (0..200).map(|n| (format!("k{n}"), json!(true))).collect();
    let patch = json!({ "update": { id: { "keywords": keywords } } });
    let refused = jmap.call("Email/set", patch).await;
    assert_eq!(
        refused["notUpdated"][id]["type"], "tooManyKeywords",
        "{refused}"
    );

    bench
        .run(&format!(
            "fn::mail_account_update({{ account: '{}', state: 'disabled' }})",
            person.account
        ))
        .await;
    let jmap = Jmap::open(&bench, &person).await;
    let read = jmap.call("Email/get", json!({ "ids": [id] })).await;
    assert_eq!(read["list"][0]["id"], id, "{read}");
    for (method, arguments) in [
        (
            "Email/set",
            json!({ "update": { id: { "keywords/$seen": true } } }),
        ),
        ("Email/set", json!({ "destroy": [id] })),
        (
            "Mailbox/set",
            json!({ "create": { "k": { "name": "Neuf" } } }),
        ),
    ] {
        let refused = jmap.call(method, arguments).await;
        assert_eq!(
            refused,
            json!({ "type": "accountReadOnly" }),
            "{method} : {refused}"
        );
    }
    let session = serde_json::to_value(jmap.session.session()).unwrap();
    let account = &session["accounts"][&jmap.account];
    assert_eq!(account["isReadOnly"], true, "{account}");
    jmap.assert_no_memory();
}

/// Un message qui tient dans la limite est accepté, quelle que soit cette limite : la mémoire de sa
/// préparation est bornée par elle, non par une estimation de l'encodage.
#[tokio::test]
async fn a_message_that_fits_is_never_too_large() {
    let bench = bench().await;
    let person = jean(&bench).await;
    let inbox = key(&person.inbox);
    let attachment = {
        let jmap = Jmap::open(&bench, &person).await;
        jmap.upload("image/png", &[0xff; 45_000]).await.unwrap()["blobId"].take()
    };
    let draft = |text: String, blob: Option<&Value>| {
        let attachments: Vec<Value> = blob
            .map(|blob| json!({ "blobId": blob, "type": "image/png" }))
            .into_iter()
            .collect();
        json!({ "create": { "k": {
            "mailboxIds": { &inbox: true },
            "bodyValues": { "t": { "value": text } },
            "textBody": [{ "partId": "t", "type": "text/plain" }],
            "attachments": attachments,
        } } })
    };
    // Lignes courtes : 6 octets donnés, 7 écrits
    let lines = |bytes: usize| "ligne\n".repeat(bytes / 6);
    let blob = Some(&attachment);
    for (max, fits, too_large) in [
        (1_024, draft(lines(300), None), draft(lines(1_000), None)),
        (
            65_536,
            draft(lines(50_000), None),
            draft(lines(60_000), None),
        ),
        (65_536, draft(lines(100), blob), draft(lines(4_000), blob)),
        (52_428_800, draft(lines(6_000_000), None), Value::Null),
    ] {
        bench
            .run(&format!(
                "fn::mail_settings_set({{ max_message_bytes: {max} }})"
            ))
            .await;
        let jmap = Jmap::open(&bench, &person).await;
        let reply = jmap.call("Email/set", fits).await;
        assert!(
            reply["created"]["k"].is_object(),
            "{max} : {}",
            reply["notCreated"]
        );
        assert!(reply["created"]["k"]["size"].as_u64() <= Some(max));
        if !too_large.is_null() {
            let reply = jmap.call("Email/set", too_large).await;
            let expected = json!({ "type": "tooLarge", "maxSize": max });
            assert_eq!(reply["notCreated"]["k"], expected, "{reply}");
        }
        jmap.assert_no_memory();
    }
}

/// Deux téléversements simultanés pour la dernière place : un seul passe. Autant qu'une personne
/// peut en lancer à la fois : tous passent s'il y a la place.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn simultaneous_uploads_keep_the_limits() {
    let bench = bench().await;
    let person = jean(&bench).await;
    let jmap = Arc::new(Jmap::open(&bench, &person).await);
    let together = |count: u64| {
        let uploads: Vec<_> = (0..count)
            .map(|_| {
                let jmap = jmap.clone();
                tokio::spawn(async move {
                    let content =
                        futures::stream::iter([Ok::<_, String>(Bytes::from_static(b"piece"))]);
                    let (user, account) = (jmap.user.clone(), &jmap.account);
                    jmap.mail
                        .upload(user, account, None, Some(5), content)
                        .await
                })
            })
            .collect();
        async move {
            let mut done = Vec::new();
            for upload in uploads {
                done.push(upload.await.expect("téléversement"));
            }
            done
        }
    };
    let several = CoreLimits::default().max_concurrent_upload;
    for result in together(several).await {
        assert!(result.is_ok(), "{result:?}");
    }
    for limit in ["999 fiches", "volume"] {
        let (count, size) = if limit == "volume" {
            (1, 1_073_741_824 - 9)
        } else {
            (999, 1)
        };
        bench
            .run(&format!(
                "{{ DELETE mail_upload; FOR $i IN 0..{count} {{ CREATE mail_upload CONTENT {{ tenant: auth_organization:alpha, account: {}, key: string::concat('plein/', <string> $i), size: {size}, media_type: 'a/b', kept_until: time::now() + 1h, expires_at: time::now() + 1h }}; }}; RETURN true; }}",
                person.account
            ))
            .await;
        let done = together(2).await;
        let made = done.iter().filter(|result| result.is_ok()).count();
        assert_eq!(made, 1, "{limit} : {done:?}");
        let rows: i64 = bench
            .value("RETURN (SELECT VALUE id FROM mail_upload).len()")
            .await;
        assert_eq!(rows, count + 1, "{limit}");
    }
    jmap.assert_no_memory();
}

/// Écritures du même compte en même temps : toutes faites, chacune avec ses propres états.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn simultaneous_writes_are_all_done() {
    let bench = bench().await;
    let person = jean(&bench).await;
    let jmap = Arc::new(Jmap::open(&bench, &person).await);
    let inbox = key(&person.inbox);
    let start = jmap.state("Email").await;
    let writes = (0..6).map(|number| {
        let (jmap, inbox) = (jmap.clone(), inbox.clone());
        tokio::spawn(async move {
            let one = |name: &str| {
                json!({ "mailboxIds": { &inbox: true }, "subject": format!("{name}{number}") })
            };
            let create = json!({ "a": one("a"), "b": one("b") });
            let reply = jmap.call("Email/set", json!({ "create": create })).await;
            let made = reply["created"].as_object().map_or(0, |made| made.len());
            let refused = reply["notCreated"].as_object().into_iter().flatten();
            for (_, error) in refused {
                assert_eq!(error["type"], "rateLimit", "{reply}");
            }
            made
        })
    });
    let mut made = 0;
    for write in writes.collect::<Vec<_>>() {
        made += write.await.expect("écriture");
    }
    let changes = jmap
        .call("Email/changes", json!({ "sinceState": start }))
        .await;
    assert_eq!(
        changes["created"].as_array().unwrap().len(),
        made,
        "{changes}"
    );
    assert!(made >= 6, "{made}");
    // Un même état exigé par deux appels : un seul passe
    let state = jmap.state("Email").await;
    let one = json!({ "ifInState": state, "create": { "k": { "mailboxIds": { &inbox: true } } } });
    let (first, second) = tokio::join!(
        jmap.call("Email/set", one.clone()),
        jmap.call("Email/set", one)
    );
    let done = |reply: &Value| reply["created"].is_object();
    assert!(done(&first) != done(&second), "{first} {second}");
    jmap.assert_no_memory();
}

/// Un dossier de plus de 100 messages est vidé par lots, puis supprimé, dans un seul appel.
#[tokio::test]
async fn a_large_folder_is_destroyed_in_batches() {
    let bench = bench().await;
    let person = jean(&bench).await;
    let jmap = Jmap::open(&bench, &person).await;
    let made = jmap
        .call(
            "Mailbox/set",
            json!({ "create": { "k": { "name": "Plein" } } }),
        )
        .await;
    let folder = made["created"]["k"]["id"].as_str().unwrap().to_owned();
    let blob = jmap.upload("message/rfc822", MESSAGE).await.unwrap();
    let emails = json!({ "i": { "blobId": blob["blobId"], "mailboxIds": { &folder: true } } });
    jmap.call("Email/import", json!({ "emails": emails })).await;
    let mut held = 1;
    while held <= 200 {
        let messages: Vec<String> = bench
            .values("SELECT VALUE <string> id FROM mail_message LIMIT 100")
            .await;
        held += messages.len();
        person
            .store
            .message_copy(lyxal_mail::models::TransferParams {
                selection: lyxal_mail::models::MessageTarget::Messages { messages },
                target: format!("mail_mailbox:{folder}"),
            })
            .await
            .expect("copie");
    }
    let refused = jmap
        .call("Mailbox/set", json!({ "destroy": [folder] }))
        .await;
    assert_eq!(refused["notDestroyed"][&folder]["type"], "mailboxHasEmail");
    let gone = jmap
        .call(
            "Mailbox/set",
            json!({ "destroy": [folder], "onDestroyRemoveEmails": true }),
        )
        .await;
    assert_eq!(gone["destroyed"], json!([folder]), "{gone}");
    assert_eq!(gone["oldState"], refused["newState"]);
    assert_eq!(gone["newState"], jmap.state("Mailbox").await);
    let left: i64 = bench
        .value("RETURN (SELECT VALUE id FROM mail_message).len()")
        .await;
    assert_eq!(left, 0);
}

/// Chaque lecture prend sa place avant de lire : sans elle, la méthode est refusée, même quand sa
/// réponse aurait tenu.
#[tokio::test]
async fn nothing_is_read_without_its_room() {
    let bench = bench().await;
    let jean = jean(&bench).await;
    let jmap = Jmap::open(&bench, &jean).await;
    let inbox = jmap.call("Mailbox/query", json!({ "filter": { "role": "inbox" } }));
    let inbox = inbox.await["ids"][0].take();
    let raw = b"From: jean@alpha.test\r\nSubject: Devis\r\n\r\nBonjour\r\n";
    let blob = jmap.upload("message/rfc822", raw).await.unwrap()["blobId"].take();
    let import = json!({ "emails": { "m": { "blobId": blob, "mailboxIds": { inbox.as_str().unwrap(): true } } } });
    let email = jmap.call("Email/import", import).await["created"]["m"].take();
    let (id, blob) = (&email["id"], &email["blobId"]);
    let keyword = json!({ id.as_str().unwrap(): { "keywords/$seen": true } });
    let calls = [
        (
            "Mailbox/get",
            json!({ "ids": [inbox], "properties": ["id"] }),
        ),
        ("Mailbox/query", json!({})),
        ("Mailbox/set", json!({ "destroy": ["inconnu"] })),
        (
            "Mailbox/changes",
            json!({ "sinceState": jmap.state("Mailbox").await }),
        ),
        (
            "Thread/changes",
            json!({ "sinceState": jmap.state("Thread").await }),
        ),
        (
            "Email/changes",
            json!({ "sinceState": jmap.state("Email").await }),
        ),
        ("Email/get", json!({ "ids": [id], "properties": ["id"] })),
        ("Email/get", json!({ "ids": null, "properties": ["id"] })),
        (
            "Email/parse",
            json!({ "blobIds": [blob], "properties": ["size"] }),
        ),
        ("Email/set", json!({ "update": keyword })),
        (
            "SearchSnippet/get",
            json!({ "emailIds": [id], "filter": null }),
        ),
        ("Identity/get", json!({ "ids": null, "properties": ["id"] })),
        (
            "Identity/changes",
            json!({ "sinceState": jmap.state("Identity").await }),
        ),
        (
            "EmailSubmission/changes",
            json!({ "sinceState": jmap.state("EmailSubmission").await }),
        ),
        (
            "VacationResponse/get",
            json!({ "ids": null, "properties": ["id"] }),
        ),
        ("SieveScript/get", json!({ "ids": null })),
        ("SieveScript/query", json!({})),
    ];
    let mut read = Vec::new();
    for (method, mut arguments) in calls {
        arguments["accountId"] = json!(jmap.account);
        let call = json!([[method, arguments, "0"]]);
        let reply = jmap.calls_within(call.clone(), 128 << 10).await.remove(0);
        if reply[1]["type"] != "requestTooLarge" {
            read.push(method);
        }
        let reply = jmap.calls(call).await.remove(0);
        assert_eq!(reply[0], method, "{reply}");
        jmap.assert_no_memory();
    }
    assert!(read.is_empty(), "lus sans leur place : {read:?}");
}
