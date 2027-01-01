// SPDX-License-Identifier: AGPL-3.0-only

//! Écriture JMAP dans l'hôte (lot 12, sous-lot 12e), en HTTPS réel : téléversement, ses limites et
//! sa coupure, brouillon écrit puis détruit. Le détail des méthodes est essayé dans
//! `crates/lyxal_mail/tests/it/jmap_write.rs`, l'isolation dans `jmap::nothing_crosses_an_account`.

use std::time::Duration;

use serde_json::{json, Value};
use tokio::io::AsyncWriteExt;

use crate::dav::{measure, Connection, HOST};
use crate::jmap::{key, short, Client, Host};
use crate::submission::value;
use crate::support::{capture_logs_at, eventually};
use crate::two_hosts::remote;

/// Fiches de téléversement et fichiers encore rangés.
async fn stored(host: &Host) -> (i64, i64) {
    let count = |table: &str| format!("RETURN (SELECT VALUE id FROM {table}).len()");
    let uploads = value(&host.client, &count("mail_upload")).await;
    let files = "storage_object WHERE state != 'deleted'";
    (uploads, value(&host.client, &count(files)).await)
}

/// Attend que la base et le stockage soient dans cet état.
async fn settled(what: &str, host: &Host, expected: (i64, i64)) {
    let deadline = tokio::time::Instant::now() + Duration::from_secs(5);
    while stored(host).await != expected {
        assert!(
            tokio::time::Instant::now() < deadline,
            "{what} : {:?}",
            stored(host).await
        );
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
}

pub(crate) async fn upload(client: &Client<'_>, account: &str, media: &str, body: &str) -> Value {
    let headers = format!("Content-Type: {media}\r\n");
    let path = format!("/jmap/upload/{account}/");
    let reply = client.send("POST", &path, &headers, body).await;
    assert_eq!(reply.status, 200, "{}", reply.body);
    assert_eq!(reply.header("content-type"), Some("application/json"));
    serde_json::from_str(&reply.body).unwrap()
}

/// Un logiciel écrit un brouillon avec une pièce jointe, le range, puis le détruit.
#[tokio::test]
async fn a_draft_is_composed_over_https() {
    let host = Host::start("jmap_compose", "").await;
    let (logs, _guard) = capture_logs_at(tracing::Level::DEBUG);
    let account = key(&host.account);
    let drafts = key(&host.mailbox("drafts").await);
    let jean = host.jean();
    let session = jean.session().await;
    assert_eq!(
        session["uploadUrl"],
        format!("https://{HOST}/jmap/upload/{{accountId}}/")
    );
    let text = "a;b\r\n1;2\r\n".repeat(20_000);
    let blob = upload(&jean, &account, "Text/CSV; charset=utf-8", &text).await;
    assert_eq!(
        (&blob["accountId"], &blob["type"], &blob["size"]),
        (&json!(account), &json!("text/csv"), &json!(text.len()))
    );
    // Relu avant de servir
    let blob = blob["blobId"].as_str().unwrap();
    let path = format!("/jmap/download/{account}/{blob}/a.csv?type=text/csv");
    let reply = jean.send("GET", &path, "", "").await;
    assert_eq!(reply.status, 200);
    assert!(reply.body == text);

    let replies = jean
        .calls(json!([
            ["Email/set", { "accountId": account, "create": { "k": {
                "mailboxIds": { &drafts: true }, "keywords": { "$draft": true }, "subject": "Secret de jean",
                "bodyValues": { "t": { "value": "Ci-joint" } },
                "textBody": [{ "partId": "t", "type": "text/plain" }],
                "attachments": [{ "blobId": blob, "type": "text/csv", "name": "a.csv", "disposition": "attachment" }]
            } } }, "0"],
            ["Email/get", { "accountId": account, "#ids": { "resultOf": "0", "name": "Email/set", "path": "/created/k/id" }, "properties": ["subject"] }, "1"],
            ["Email/query", { "accountId": account, "filter": { "inMailbox": drafts, "text": "ci-joint" } }, "2"]
        ]))
        .await;
    let id = replies[0]["created"]["k"]["id"].clone();
    assert!(id.is_string(), "{replies:?}");
    // Indexé dès l'inscription
    assert_eq!(replies[2]["ids"], json!([id]), "{}", replies[2]);
    let get = json!({ "accountId": account, "ids": [id], "properties": ["attachments", "hasAttachment"] });
    let read = jean.call("Email/get", get).await["list"][0].take();
    assert_eq!(read["hasAttachment"], true);
    assert_eq!(read["attachments"][0]["size"], text.len());
    let part = read["attachments"][0]["blobId"].as_str().unwrap();
    let path = format!("/jmap/download/{account}/{part}/a.csv?type=text/csv");
    assert!(jean.send("GET", &path, "", "").await.body == text);

    let gone = json!({ "accountId": account, "destroy": [id] });
    assert_eq!(jean.call("Email/set", gone).await["destroyed"], json!([id]));
    eventually("mémoire rendue", || host.memory() == 0).await;
    let logs = logs.text();
    for private in ["Secret de jean", "Ci-joint", "jean@", "a.csv", blob] {
        assert!(!logs.contains(private), "{private} au journal");
    }
    host.stop().await;
}

/// Taille, nombre, coupure : un téléversement refusé ne laisse rien.
#[tokio::test]
async fn a_refused_upload_leaves_nothing() {
    let host = Host::start("jmap_upload", "").await;
    let account = key(&host.account);
    let jean = host.jean();
    let path = format!("/jmap/upload/{account}/");
    let start = stored(&host).await;
    let headers = |length: usize| {
        format!(
            "POST {path} HTTP/1.1\r\nHost: {HOST}\r\nContent-Length: {length}\r\n{}\r\n",
            jean.headers
        )
    };
    let begin = |length: usize| {
        let sent = headers(length);
        let host = &host;
        async move {
            let mut connection = Connection::open(host.https, HOST).await;
            connection.0.write_all(sent.as_bytes()).await.unwrap();
            connection.0.write_all(&[7; 1_000]).await.unwrap();
            connection.0.flush().await.unwrap();
            connection
        }
    };
    // Trop grand, d'après la longueur annoncée : le corps n'est pas lu
    let mut connection = begin(50_000_001).await;
    let reply = connection.reply().await;
    assert_eq!(reply.status, 413, "{}", reply.body);
    let problem: Value = serde_json::from_str(&reply.body).unwrap();
    assert_eq!(problem["type"], "urn:ietf:params:jmap:error:limit");
    assert_eq!(problem["limit"], "maxSizeUpload");
    assert_eq!(stored(&host).await, start);

    // Quatre à la fois ; un cinquième attend, une requête passe
    let mut open = Vec::new();
    for _ in 0..4 {
        open.push(begin(2_000).await);
    }
    settled("quatre envois en cours", &host, (start.0 + 4, start.1 + 4)).await;
    let reply = jean.send("POST", &path, "", "x").await;
    assert_eq!(reply.status, 429, "{}", reply.body);
    assert!(reply.body.contains("maxConcurrentUpload"));
    assert!(reply.header("retry-after").is_some());
    jean.session().await;
    assert!(host.memory() >= 4 * (16 << 20));
    let mut last = open.pop().unwrap();
    last.0.write_all(&[7; 1_000]).await.unwrap();
    last.0.flush().await.unwrap();
    let reply = last.reply().await;
    assert_eq!(reply.status, 200, "{}", reply.body);
    assert!(reply.body.contains("\"type\":\"application/octet-stream\""));

    // Clients partis au milieu de leur envoi
    drop((open, last, connection));
    settled("envois coupés", &host, (start.0 + 1, start.1 + 1)).await;
    eventually("mémoire rendue", || host.memory() == 0).await;
    upload(&jean, &account, "a/b", "encore").await;
    host.stop().await;
}

/// Mesures des écritures JMAP en HTTPS. Avec `LYXAL_SURREAL_WS_URL` (base distante vide), lancées
/// à la main : `cargo test -p lyxal-groupware --test it jmap_write_measures -- --ignored
/// --nocapture`. `LYXAL_JMAP_MESSAGES` : messages de la boîte (2 000 par défaut).
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "mesure, lancée à la main"]
async fn jmap_write_measures() {
    let messages: usize =
        std::env::var("LYXAL_JMAP_MESSAGES").map_or(2_000, |count| count.parse().expect("nombre"));
    let extra =
        "requests_per_minute_per_account = 100000\n[limits]\nexempt_networks = [\"127.0.0.0/8\"]\n";
    let name = format!("jmapw{}", std::process::id());
    let database = remote("lyxal_test", &name).await;
    let host = Host::start_on(database, &name, extra).await;
    let store = host.store().await;
    let (inbox, archive) = (host.mailbox("inbox").await, host.mailbox("archive").await);
    for number in 0..messages {
        host.deliver(&store, &inbox, short(number, number - number % 3))
            .await;
    }
    let account = key(&host.account);
    let (inbox, archive) = (key(&inbox), key(&archive));
    let jean = host.jean();
    let set = |arguments: Value| {
        let (jean, account) = (&jean, &account);
        async move {
            let mut arguments = arguments;
            arguments["accountId"] = json!(account);
            let reply = jean.call("Email/set", arguments).await;
            for refused in ["notCreated", "notUpdated", "notDestroyed"] {
                assert!(reply[refused].is_null(), "{reply}");
            }
            reply
        }
    };
    let text = "Une ligne de texte.\n".repeat(100);
    let draft = json!({ "create": { "k": {
        "mailboxIds": { &inbox: true }, "keywords": { "$draft": true }, "subject": "Brouillon",
        "bodyValues": { "t": { "value": text } }, "textBody": [{ "partId": "t", "type": "text/plain" }]
    } } });
    let times = measure(50, 200, |_| {
        let work = set(draft.clone());
        async move {
            work.await;
            200
        }
    })
    .await;
    println!("créer un brouillon : {times:?} ms");

    let ids = jean
        .call(
            "Email/query",
            json!({ "accountId": account, "filter": { "inMailbox": inbox }, "limit": 100 }),
        )
        .await["ids"]
        .take();
    let ids: Vec<String> = serde_json::from_value(ids).unwrap();
    let times = measure(10, 200, |index| {
        let target = if index % 2 == 0 { &archive } else { &inbox };
        let patch = json!({ "mailboxIds": { target: true } });
        let update: serde_json::Map<String, Value> =
            ids.iter().map(|id| (id.clone(), patch.clone())).collect();
        let work = set(json!({ "update": update }));
        async move {
            work.await;
            200
        }
    })
    .await;
    println!("ranger 100 messages : {times:?} ms");

    let blob = upload(&jean, &account, "message/rfc822", &short(1, 0)).await["blobId"].take();
    let times = measure(50, 200, |_| {
        let emails = json!({ "k": { "blobId": blob, "mailboxIds": { &inbox: true } } });
        let arguments = json!({ "accountId": account, "emails": emails });
        let jean = &jean;
        async move {
            let reply = jean.call("Email/import", arguments).await;
            assert!(reply["created"]["k"].is_object(), "{reply}");
            200
        }
    })
    .await;
    println!("importer un message : {times:?} ms");

    let large = "0123456789abcdef".repeat((25 << 20) / 16);
    let times = measure(3, 200, |_| {
        let work = upload(&jean, &account, "a/b", &large);
        async move {
            work.await;
            200
        }
    })
    .await;
    println!("téléverser 25 Mio : {times:?} ms");

    let started = std::time::Instant::now();
    set(json!({ "destroy": ids })).await;
    println!("détruire 100 messages : {:?}", started.elapsed());
    println!("mémoire tenue à la fin : {} octets", host.memory());
}
