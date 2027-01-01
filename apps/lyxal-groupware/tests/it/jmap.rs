// SPDX-License-Identifier: AGPL-3.0-only

//! JMAP dans l'hôte (lot 12, sous-lot 12c), en HTTPS réel : réglages et découverte publiée,
//! session, lecture et synchronisation entières d'une boîte, téléchargement, isolation entre
//! personnes et organisations, refus de connexion identiques, limites, mémoire, fichier altéré,
//! arrêt pendant une réponse, journal sans donnée personnelle.

use std::collections::{BTreeMap, BTreeSet};
use std::net::SocketAddr;
use std::path::Path;
use std::time::Duration;

use axum::body::Body;
use axum::http::Request;
use base64::Engine;
use bytes::Bytes;
use lyxal_auth::AppProtocol;
use lyxal_groupware::net::bind::bind_listeners;
use lyxal_groupware::net::certificates::Certificates;
use lyxal_groupware::net::https::HttpsSockets;
use lyxal_groupware::runtime::{self, Started};
use lyxal_host::database::Database;
use lyxal_mail::models::{
    AccountCreateParams, DomainCreateParams, ExpungeParams, FlagsSetParams, MailboxListParams,
    MessageTarget, TransferParams,
};
use lyxal_mail::{Delivery, DeliveryFlags, MailStore};
use lyxal_surreal::ToSql;
use serde_json::{json, Value};
use surrealdb::engine::any::Any;
use surrealdb::Surreal;

use crate::dav::{basic, configured, h2_client, measure, Connection, Reply, DAV, HOST};
use crate::submission::{issue_password, people, run, value, values, Passwords, JEAN_LOGIN};
use crate::support::{capture_logs_at, database, eventually, toml, try_config, TestCertificates};
use crate::two_hosts::remote;

const JMAP: &str =
    "[jmap]\nenabled = true\nbind = [\"127.0.0.1:0\"]\nhost = \"dav.example.test\"\n";
pub(crate) const CORE: &str = "urn:ietf:params:jmap:core";
pub(crate) const MAIL: &str = "urn:ietf:params:jmap:mail";
const QUOTA: &str = "urn:ietf:params:jmap:quota";
const SUBMISSION: &str = "urn:ietf:params:jmap:submission";
pub(crate) const VACATION: &str = "urn:ietf:params:jmap:vacationresponse";
pub(crate) const SIEVE: &str = "urn:ietf:params:jmap:sieve";

/// Hôte démarré avec un support de fichiers, et jean, paul et claire (autre organisation).
pub(crate) struct Host {
    pub(crate) started: Started,
    pub(crate) client: Surreal<Any>,
    pub(crate) passwords: Passwords,
    pub(crate) config: lyxal_groupware::config::GroupwareConfig,
    pub(crate) https: SocketAddr,
    root: tempfile::TempDir,
    pub(crate) certificates: TestCertificates,
    /// Compte de jean : `mail_account:<clé>`.
    pub(crate) account: String,
}

impl Host {
    pub(crate) async fn start(name: &str, extra: &str) -> Self {
        Self::start_on(database(name).await.into(), name, extra).await
    }

    pub(crate) async fn start_on(database: Database, name: &str, extra: &str) -> Self {
        Self::start_sending(database, name, extra, None).await
    }

    /// Comme [`Self::start_on`], notifications application fermée envoyées par `push`.
    pub(crate) async fn start_sending(
        database: Database,
        name: &str,
        extra: &str,
        push: Option<lyxal_mail::PushTransport>,
    ) -> Self {
        Self::start_named(database, name, extra, push, (HOST, "127.0.0.1:0")).await
    }

    /// Comme [`Self::start_sending`], servi à `bind` sous le nom `host`.
    pub(crate) async fn start_named(
        database: Database,
        name: &str,
        extra: &str,
        push: Option<lyxal_mail::PushTransport>,
        (host, bind): (&str, &str),
    ) -> Self {
        let client = database.fixed().clone();
        let root = tempfile::tempdir().expect("support");
        let certificates = TestCertificates::new();
        let storage = root.path().display().to_string().replace('\\', "/");
        let config = configured(
            name,
            &format!(
                "[storage.disk]\nroot = \"{storage}\"\n{}{}{extra}",
                certificates.tls_section(),
                JMAP.replace(HOST, host).replace("127.0.0.1:0", bind)
            ),
        );
        let sockets = HttpsSockets::bind(&config).expect("liaison");
        let https = sockets.jmap_addrs()[0];
        let listeners = bind_listeners(&config).expect("écoutes");
        let loaded = Certificates::load(&config.tls).expect("certificats");
        let started = match push {
            None => runtime::start(&config, &database, listeners, sockets, loaded).await,
            Some(push) => {
                let started =
                    runtime::start_with_push(&config, &database, listeners, sockets, loaded, push);
                started.await
            }
        };
        let started = started.expect("démarrage");
        let passwords = people(&client, &started, &config).await;
        let account: String = value(
            &client,
            "SELECT VALUE <string> id FROM ONLY mail_account WHERE identity = auth_session:jean.identity LIMIT 1",
        )
        .await;
        Self {
            started,
            client,
            passwords,
            config,
            https,
            root,
            certificates,
            account,
        }
    }

    pub(crate) async fn stop(self) {
        self.started.runtime.stop_all().await.expect("arrêt");
        self.started.mail.close();
    }

    pub(crate) fn memory(&self) -> u64 {
        self.started.mail.snapshot().memory.used_bytes
    }

    /// Adresse de l'écoute SMTP `smtp`.
    pub(crate) fn smtp(&self) -> SocketAddr {
        self.started.mail.local_addrs("smtp")[0]
    }

    pub(crate) fn metric(&self, name: &str) -> u64 {
        let https = self.started.mail.snapshot().https.expect("écoute HTTPS");
        let jmap = https.jmap.expect("JMAP");
        jmap.get(name).copied().unwrap_or_default()
    }

    /// Courrier au nom de jean, comme un autre de ses logiciels.
    pub(crate) async fn store(&self) -> MailStore {
        MailStore::new(self.person().await)
    }

    pub(crate) async fn person(&self) -> lyxal_surreal::SurrealPool {
        use lyxal_auth::models::ClientInfo;
        let attempt = lyxal_auth::AppPasswordAttempt {
            username: JEAN_LOGIN.to_string(),
            password: lyxal_crypto::SecretString::new(self.passwords.jmap.clone()).unwrap(),
            protocol: AppProtocol::Jmap,
            client: ClientInfo {
                ip: Some("127.0.0.1".to_string()),
                user_agent: None,
            },
            client_name: None,
            secure: true,
        };
        let logins = self.started.services.logins.as_ref().unwrap();
        let mut session = logins
            .open(attempt, &["mail.mailbox.access"])
            .await
            .unwrap();
        session.client().await.unwrap()
    }

    /// Dossier de jean par son rôle : `mail_mailbox:<clé>`.
    pub(crate) async fn mailbox(&self, role: &str) -> String {
        let boxes = self
            .started
            .services
            .system
            .mailbox_list(MailboxListParams {
                account: Some(self.account.clone()),
            })
            .await
            .unwrap();
        let found = boxes
            .into_iter()
            .find(|mailbox| mailbox.role.as_deref() == Some(role));
        found.unwrap().id.to_sql()
    }

    pub(crate) async fn deliver(
        &self,
        store: &MailStore,
        mailbox: &str,
        raw: impl Into<Bytes>,
    ) -> Delivered {
        let delivery = Delivery {
            account: self.account.clone(),
            mailbox: mailbox.to_string(),
            raw: raw.into(),
            received_at: None,
            flags: DeliveryFlags::default(),
        };
        let ingest = &self.started.services.ingest;
        let message = ingest.deliver(store, delivery).await.expect("dépôt");
        let record = message.id.to_sql();
        let email = value(
            &self.client,
            &format!("SELECT VALUE email_id FROM ONLY {record}"),
        )
        .await;
        Delivered { record, email }
    }

    pub(crate) fn jean(&self) -> Client<'_> {
        Client {
            host: self,
            headers: basic(JEAN_LOGIN, &self.passwords.jmap),
        }
    }

    /// Logiciel connecté avec ces en-têtes.
    pub(crate) fn client_of(&self, headers: &str) -> Client<'_> {
        Client {
            host: self,
            headers: headers.to_owned(),
        }
    }

    /// Logiciel de paul, qui a son propre compte.
    pub(crate) async fn paul(&self) -> Client<'_> {
        run(
            &self.client,
            "LET $paul = (SELECT VALUE identity FROM ONLY auth_credential_identifier WHERE value = 'paul@exemple.fr' LIMIT 1);
             CREATE auth_session:paul CONTENT { identity: $paul, organization: auth_organization:alpha, idle_expires_at: time::now() + 1h, expires_at: time::now() + 1d };",
        )
        .await;
        let password = issue_password(
            &self.client,
            &self.config,
            ("paul", "alpha"),
            "Courrier",
            &["mail.mailbox.access", "mail.send"],
            &[AppProtocol::Jmap],
        );
        Client {
            host: self,
            headers: basic("paul@exemple.fr", &password.await),
        }
    }
}

pub(crate) struct Delivered {
    /// `mail_message:<clé>`.
    pub(crate) record: String,
    /// Identifiant JMAP.
    pub(crate) email: String,
}

/// Logiciel d'une personne ; une connexion par requête.
pub(crate) struct Client<'a> {
    pub(crate) host: &'a Host,
    pub(crate) headers: String,
}

impl Client<'_> {
    pub(crate) async fn send(&self, method: &str, path: &str, headers: &str, body: &str) -> Reply {
        let mut connection = Connection::open(self.host.https, HOST).await;
        let headers = format!("{}{headers}", self.headers);
        connection.send(method, path, &headers, body).await;
        connection.reply().await
    }

    pub(crate) async fn session(&self) -> Value {
        let reply = self.send("GET", "/.well-known/jmap", "", "").await;
        assert_eq!(reply.status, 200, "{}", reply.body);
        serde_json::from_str(&reply.body).unwrap()
    }

    /// Réponses d'une suite d'appels, sans leur identifiant.
    pub(crate) async fn calls(&self, calls: Value) -> Vec<Value> {
        let reply = self.send("POST", "/jmap/api", JSON, &request(calls)).await;
        assert_eq!(reply.status, 200, "{}", reply.body);
        let mut reply: Value = serde_json::from_str(&reply.body).unwrap();
        reply["methodResponses"]
            .as_array_mut()
            .unwrap()
            .drain(..)
            .map(|response| response[1].clone())
            .collect()
    }

    pub(crate) async fn call(&self, name: &str, arguments: Value) -> Value {
        self.calls(json!([[name, arguments, "0"]])).await.remove(0)
    }
}

pub(crate) const JSON: &str = "Content-Type: application/json\r\n";

pub(crate) fn request(calls: Value) -> String {
    json!({ "using": [CORE, MAIL, QUOTA, SUBMISSION, VACATION, SIEVE], "methodCalls": calls })
        .to_string()
}

/// Remplit le dossier `to` de `count` messages, écrits directement sous la session système : copies
/// de ceux de `from`, leurs fichiers et mots de l'index compris, en fils neufs de trois. Une remise
/// réelle prendrait des heures pour 100 000 messages.
pub(crate) async fn fill(client: &Surreal<Any>, from: &str, to: &str, count: usize) {
    for done in (0..count).step_by(100) {
        let batch = 100.min(count - done);
        run(
            client,
            &format!(
                "LET $sources = (SELECT * OMIT id, mailbox_order, account_order, visible_modseq FROM mail_message WHERE mailbox = {from} ORDER BY uid LIMIT 600);
                LET $box = (SELECT id, account, tenant FROM ONLY {to});
                LET $owner = (SELECT VALUE identity FROM ONLY $box.account);
                LET $threads = (<array> (0..{batch})).map(|$i| <string> rand::uuid::v7());
                FOR $i IN 0..{batch} {{
                    LET $source = $sources[({done} + $i) % array::len($sources)];
                    LET $file = (SELECT object, size FROM ONLY $source.content);
                    LET $content = (CREATE ONLY mail_content CONTENT {{ tenant: $box.tenant, account: $box.account, key: string::concat(<string> record::id($box.account), '/', <string> rand::uuid::v7(), '.eml'), size: $file.size, expires_at: time::now() + 1d }}).id;
                    UPDATE $content SET state = 'stored', object = $file.object RETURN NONE;
                    LET $uid = (SELECT VALUE uid_next FROM ONLY $box.id);
                    LET $modseq = (SELECT VALUE modseq FROM ONLY $box.account) + 1;
                    CREATE fn::mail_message_key($box.id, $uid) CONTENT object::extend($source, {{
                        account: $box.account, owner: $owner, mailbox: $box.id, content: $content, uid: $uid,
                        modseq: $modseq, create_modseq: $modseq, email_id: <string> rand::uuid::v7(),
                        thread: $threads[math::floor($i / 3)], received_at: d'2026-06-01T00:00:00Z' + <duration> string::concat(<string> $uid, 'm'),
                        message_id: string::concat(<string> rand::uuid::v7(), '@charge.test')
                    }}) RETURN NONE;
                    LET $words = (SELECT terms, version FROM ONLY type::record('mail_search_doc', record::id($source.content)));
                    IF $words IS NOT NONE {{ UPDATE type::record('mail_search_doc', record::id($content)) SET state = 'indexed', terms = $words.terms, version = $words.version RETURN NONE; }};
                }};"
            ),
        )
        .await;
    }
}

pub(crate) fn key(record: &str) -> String {
    record.split_once(':').unwrap().1.to_string()
}

fn encoded(text: &[u8]) -> String {
    let text = base64::engine::general_purpose::STANDARD.encode(text);
    let lines: Vec<&str> = text
        .as_bytes()
        .chunks(76)
        .map(|line| std::str::from_utf8(line).unwrap())
        .collect();
    lines.join("\r\n")
}

/// Message à deux corps, une pièce jointe et un message joint encodé.
pub(crate) fn report(attachment: &[u8]) -> String {
    let joined = "From: x@ailleurs.test\r\nSubject: Joint\r\nMIME-Version: 1.0\r\nContent-Type: multipart/mixed; boundary=j\r\n\r\n--j\r\n\r\nTexte joint\r\n--j\r\nContent-Type: text/csv\r\n\r\na;b\r\n--j--\r\n";
    format!(
        "From: =?utf-8?Q?Ana=C3=AFs?= <anais@ailleurs.test>\r\nTo: jean@alpha.test\r\nSubject: =?utf-8?Q?Relev=C3=A9?=\r\nMessage-ID: <1@essai.test>\r\nDate: Tue, 01 Dec 2026 10:00:00 +0100\r\nX-Essai: un\r\nMIME-Version: 1.0\r\nContent-Type: multipart/mixed; boundary=m\r\n\r\n--m\r\nContent-Type: multipart/alternative; boundary=a\r\n\r\n--a\r\nContent-Type: text/plain; charset=utf-8\r\nContent-Transfer-Encoding: quoted-printable\r\n\r\nLe relev=C3=A9 est joint.\r\n--a\r\nContent-Type: text/html\r\n\r\n<p>Le relev&eacute; est <b>joint</b>.</p>\r\n--a--\r\n--m\r\nContent-Type: text/html; name=page.html\r\nContent-Disposition: attachment; filename=page.html\r\nContent-Transfer-Encoding: base64\r\n\r\n{}\r\n--m\r\nContent-Type: message/rfc822\r\nContent-Transfer-Encoding: base64\r\n\r\n{}\r\n--m--\r\n",
        encoded(attachment),
        encoded(joined.as_bytes())
    )
}

pub(crate) fn short(number: usize, parent: usize) -> String {
    format!("From: a@ailleurs.test\r\nSubject: Re: =?utf-8?Q?Relev=C3=A9?=\r\nMessage-ID: <{number}@essai.test>\r\nIn-Reply-To: <{parent}@essai.test>\r\n\r\nTexte {number}\r\n")
}

#[test]
fn the_jmap_section_is_validated_and_published() {
    let tls = TestCertificates::new().tls_section();
    let on = try_config(&toml("jmap_ok", &format!("{tls}{JMAP}"))).expect("valide");
    assert_eq!(on.jmap.max_response_bytes, 32 << 20);
    assert_eq!(on.jmap.concurrent_requests_per_account, 4);
    let streams = &on.jmap;
    assert_eq!(
        (
            streams.streams_per_account,
            streams.streams_per_person,
            streams.streams_per_node
        ),
        (10, 20, 2_000)
    );
    let published = on.dns_publish(&[]).expect("publication").jmap;
    assert_eq!(published.expect("découverte").host, HOST);
    assert!(!on.jmap.contacts);
    let off = try_config(&toml("jmap_off", "")).expect("valide");
    assert!(!off.jmap.enabled);
    assert!(off.dns_publish(&[]).expect("publication").jmap.is_none());

    // Adresse et nom communs avec [dav] : permis, avec les mêmes répartiteurs
    let shared = |extra: &str| {
        let text = format!("{tls}{DAV}{JMAP}{extra}").replace("127.0.0.1:0", "127.0.0.1:8443");
        try_config(&toml("jmap_shared", &text))
    };
    let both = shared("").expect("adresse commune");
    let mut bound = both.clone();
    bound.dav.bind = vec!["127.0.0.1:0".parse().unwrap()];
    bound.jmap.bind = bound.dav.bind.clone();
    let runtime = tokio::runtime::Runtime::new().unwrap();
    let _context = runtime.enter();
    let sockets = HttpsSockets::bind(&bound).expect("liaison");
    assert_eq!(sockets.dav_addrs(), sockets.jmap_addrs());
    let error = shared("proxy_networks = [\"10.0.0.0/8\"]\n").expect_err("répartiteurs");
    assert!(error.to_string().contains("jmap.proxy_networks"), "{error}");

    let with = |from: &str, to: &str| format!("{tls}{}", JMAP.replace(from, to));
    for (field, extra) in [
        ("jmap.enabled", JMAP.to_string()),
        ("jmap.bind", with("\"127.0.0.1:0\"", "")),
        (
            "jmap.bind",
            with("\"127.0.0.1:0\"", "\"127.0.0.1:8443\", \"127.0.0.1:8443\""),
        ),
        ("jmap.host", with(HOST, "seul")),
        ("jmap.host", with(HOST, "mta-sts.a.test")),
        (
            "jmap.requests_per_minute_per_account",
            format!("{tls}{JMAP}requests_per_minute_per_account = 0\n"),
        ),
        (
            "jmap.concurrent_requests_per_account",
            format!("{tls}{JMAP}concurrent_requests_per_account = 0\n"),
        ),
        (
            "jmap.streams_per_account",
            format!("{tls}{JMAP}streams_per_account = 0\n"),
        ),
        (
            "jmap.streams_per_person",
            format!("{tls}{JMAP}streams_per_person = 201\n"),
        ),
        (
            "jmap.streams_per_node",
            format!("{tls}{JMAP}streams_per_node = 0\n"),
        ),
        (
            "jmap.max_response_bytes",
            format!("{tls}{JMAP}max_response_bytes = 1000\n"),
        ),
        ("jmap.push_contact", format!("{tls}{JMAP}push = true\n")),
        (
            "jmap.push_contact",
            format!("{tls}{JMAP}push = true\npush_contact = \"http://exemple.fr\"\n"),
        ),
        (
            "jmap.push_hosts",
            format!("{tls}{JMAP}push = true\npush_contact = \"mailto:a@exemple.fr\"\npush_hosts = [\"127.0.0.1\"]\n"),
        ),
    ] {
        let error = try_config(&toml("jmap_bad", &extra)).expect_err(field);
        assert!(error.to_string().contains(field), "{field} : {error}");
    }
}

/// Un logiciel ne tient sa boîte que par les réponses du serveur, et la retrouve entière.
#[tokio::test]
async fn a_mailbox_is_read_and_kept_in_sync() {
    let host = Host::start("jmap_read", "").await;
    let (logs, _guard) = capture_logs_at(tracing::Level::DEBUG);
    let store = host.store().await;
    let (inbox, trash) = (host.mailbox("inbox").await, host.mailbox("trash").await);
    let page = "<script>alert(1)</script>".repeat(8_000);
    let first = host.deliver(&store, &inbox, report(page.as_bytes())).await;
    let second = host.deliver(&store, &inbox, short(2, 1)).await;
    let other = host.deliver(&store, &trash, short(9, 8)).await;
    let jean = host.jean();

    // Session
    let session = jean.session().await;
    let account = key(&host.account);
    assert_eq!(session["primaryAccounts"][MAIL], json!(account));
    assert_eq!(session["primaryAccounts"][QUOTA], json!(account));
    assert_eq!(session["username"], "jean@alpha.test");
    assert_eq!(session["apiUrl"], format!("https://{HOST}/jmap/api"));
    let shown = &session["accounts"][&account];
    assert_eq!(shown["name"], "jean@alpha.test");
    assert_eq!(shown["isReadOnly"], false);
    assert_eq!(session["accounts"].as_object().unwrap().len(), 1);
    let core = &session["capabilities"][CORE];
    assert_eq!(core["maxConcurrentRequests"], 4);
    assert_eq!(core["maxSizeRequest"], 10_000_000);
    let of = |arguments: Value| {
        let mut arguments = arguments;
        arguments["accountId"] = json!(account);
        arguments
    };

    // Tout lire en une requête, chaque appel nourri par le précédent
    let read = jean
        .calls(json!([
            ["Core/echo", { "a": 1 }, "e"],
            ["Mailbox/get", of(json!({ "ids": null })), "m"],
            ["Email/get", of(json!({ "ids": null, "properties": ["id", "threadId", "mailboxIds", "keywords", "size", "receivedAt", "subject", "from", "sentAt", "messageId", "inReplyTo", "preview", "hasAttachment", "blobId"] })), "l"],
            ["Thread/get", of(json!({ "#ids": { "resultOf": "l", "name": "Email/get", "path": "/list/*/threadId" } })), "t"],
            ["Quota/get", of(json!({ "ids": null })), "q"]
        ]))
        .await;
    assert_eq!(read[0], json!({ "a": 1 }));
    let boxes = read[1]["list"].as_array().unwrap();
    let inbox_row = boxes.iter().find(|row| row["role"] == "inbox").unwrap();
    assert_eq!(inbox_row["id"], key(&inbox));
    assert_eq!(
        [
            &inbox_row["totalEmails"],
            &inbox_row["unreadEmails"],
            &inbox_row["totalThreads"],
            &inbox_row["myRights"]["mayReadItems"],
            &inbox_row["myRights"]["mayDelete"]
        ],
        [&json!(2), &json!(2), &json!(1), &json!(true), &json!(false)]
    );
    let emails = read[2]["list"].as_array().unwrap();
    assert_eq!(emails.len(), 3);
    let mail = emails.iter().find(|row| row["id"] == first.email).unwrap();
    assert_eq!(mail["subject"], "Relevé");
    assert_eq!(
        mail["from"],
        json!([{ "name": "Anaïs", "email": "anais@ailleurs.test" }])
    );
    assert_eq!(mail["sentAt"], "2026-12-01T10:00:00+01:00");
    assert_eq!(mail["messageId"], json!(["1@essai.test"]));
    assert_eq!(mail["preview"], "Le relevé est joint.");
    assert_eq!(mail["hasAttachment"], true);
    assert_eq!(mail["mailboxIds"], json!({ key(&inbox): true }));
    assert_eq!(mail["size"], report(page.as_bytes()).len());
    let thread = read[3]["list"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["id"] == mail["threadId"])
        .unwrap();
    assert_eq!(thread["emailIds"], json!([first.email, second.email]));
    assert!(read[4]["list"].as_array().is_some());

    // Corps, en-têtes et parties
    let body = jean
        .call(
            "Email/get",
            of(json!({
                "ids": [first.email, "inconnu"],
                "properties": ["bodyValues", "textBody", "htmlBody", "attachments", "bodyStructure", "header:X-Essai:asText", "headers"],
                "fetchTextBodyValues": true,
                "fetchHTMLBodyValues": true,
            })),
        )
        .await;
    assert_eq!(body["notFound"], json!(["inconnu"]));
    let mail = &body["list"][0];
    assert_eq!(mail["header:X-Essai:asText"], "un");
    assert_eq!(mail["headers"].as_array().unwrap().len(), 8);
    let text = mail["textBody"][0]["partId"].as_str().unwrap();
    let html = mail["htmlBody"][0]["partId"].as_str().unwrap();
    assert_eq!(mail["bodyValues"][text]["value"], "Le relevé est joint.");
    assert_eq!(
        mail["bodyValues"][html]["value"],
        "<p>Le relev&eacute; est <b>joint</b>.</p>"
    );
    let attachments = mail["attachments"].as_array().unwrap();
    assert_eq!(attachments.len(), 2);
    assert_eq!(attachments[0]["name"], "page.html");
    assert_eq!(attachments[0]["size"], page.len());

    // Message joint encodé : analysé, puis une de ses parties téléchargée
    let joined = attachments[1]["blobId"].as_str().unwrap();
    let whole = jean
        .call(
            "Email/get",
            of(json!({ "ids": [first.email], "properties": ["blobId"] })),
        )
        .await["list"][0]["blobId"]
        .clone();
    let parsed = jean
        .call(
            "Email/parse",
            of(json!({
                "blobIds": [joined, attachments[0]["blobId"], "Einconnu", whole],
                "properties": ["id", "subject", "blobId", "textBody", "attachments", "preview"],
            })),
        )
        .await;
    let inner = &parsed["parsed"][joined];
    assert_eq!(inner["subject"], "Joint", "{parsed}");
    assert_eq!(inner["id"], Value::Null);
    assert_eq!(inner["preview"], "Texte joint");
    assert_eq!(
        parsed["parsed"][whole.as_str().unwrap()]["subject"],
        "Relevé"
    );
    assert_eq!(parsed["notFound"], json!(["Einconnu"]));
    let csv = inner["attachments"][0]["blobId"].as_str().unwrap();
    let download = |blob: &str, rest: &str| format!("/jmap/download/{account}/{blob}/{rest}");
    let reply = jean.send("GET", &download(csv, "a.csv"), "", "").await;
    assert_eq!((reply.status, reply.body.as_str()), (200, "a;b"));

    // Pièce jointe décodée en flux : jamais affichée ni exécutée par un navigateur
    let blob = attachments[0]["blobId"].as_str().unwrap();
    let path = download(blob, "l%27%C3%A9t%C3%A9.html?type=text%2Fhtml");
    let reply = jean.send("GET", &path, "", "").await;
    assert_eq!(reply.status, 200);
    assert!(reply.body == page);
    for (name, value) in [
        ("content-type", "text/html"),
        (
            "content-disposition",
            "attachment; filename*=UTF-8''l%27%C3%A9t%C3%A9.html",
        ),
        ("x-content-type-options", "nosniff"),
        ("content-security-policy", "default-src 'none'; sandbox"),
        ("content-length", "200000"),
        ("cache-control", "private, immutable, max-age=31536000"),
    ] {
        assert_eq!(reply.header(name), Some(value), "{name}");
    }
    // Message entier : les octets reçus
    let reply = jean
        .send("GET", &download(whole.as_str().unwrap(), "m.eml"), "", "")
        .await;
    assert!(reply.body == report(page.as_bytes()));

    // Synchronisation : un logiciel n'applique que les réponses `/changes`
    let mut mirror = Mirror::read(&jean, &account).await;
    assert_eq!(mirror.emails.len(), 3);
    store
        .message_flags_set(FlagsSetParams {
            selection: MessageTarget::Messages {
                messages: vec![first.record.clone()],
            },
            add: Some(vec!["$seen".into(), "projet".into()]),
            remove: None,
            replace: None,
            unchanged_since: None,
        })
        .await
        .unwrap();
    let third = host.deliver(&store, &inbox, short(3, 2)).await;
    store
        .message_move(TransferParams {
            selection: MessageTarget::Messages {
                messages: vec![second.record.clone()],
            },
            target: trash.clone(),
        })
        .await
        .unwrap();
    store
        .message_expunge(ExpungeParams {
            mailbox: trash.clone(),
            messages: Some(vec![other.record.clone()]),
            ..ExpungeParams::default()
        })
        .await
        .unwrap();
    // Par pages d'un seul objet, puis d'un coup
    for max in [Some(1), None] {
        let mut mirror = mirror.clone();
        mirror.sync(&jean, &account, max).await;
        let truth = Mirror::read(&jean, &account).await;
        assert_eq!(mirror, truth, "maxChanges {max:?}");
        let mail = &mirror.emails[&first.email];
        assert_eq!(mail["keywords"], json!({ "$seen": true, "projet": true }));
        assert!(mirror.emails.contains_key(&third.email));
        assert!(!mirror.emails.contains_key(&other.email));
    }
    mirror.sync(&jean, &account, None).await;
    // Plus rien à rendre, et un état inventé est refusé
    for kind in ["Email", "Thread", "Mailbox", "Quota"] {
        let state = jean
            .call(&format!("{kind}/get"), of(json!({ "ids": [] })))
            .await["state"]
            .clone();
        let name = format!("{kind}/changes");
        let none = jean.call(&name, of(json!({ "sinceState": state }))).await;
        assert_eq!(
            [&none["created"], &none["updated"], &none["destroyed"]],
            [&json!([]), &json!([]), &json!([])],
            "{kind}"
        );
        assert_eq!(none["newState"], state);
        for wrong in ["", "x", "2.1", "1.999999999"] {
            let error = jean.call(&name, of(json!({ "sinceState": wrong }))).await;
            // Tout volume est un état de quota lisible
            if (kind, wrong) != ("Quota", "1.999999999") {
                assert_eq!(error["type"], "cannotCalculateChanges", "{name} {wrong}");
            }
        }
    }

    // Quota posé : créé, puis lu et cherché
    let state = jean.call("Quota/get", of(json!({}))).await["state"].clone();
    run(
        &host.client,
        &format!("UPDATE {} SET quota_bytes = 1000000000;", host.account),
    )
    .await;
    let quota = jean
        .calls(json!([
            ["Quota/changes", of(json!({ "sinceState": state })), "c"],
            [
                "Quota/query",
                of(json!({ "filter": { "scope": "account" }, "calculateTotal": true })),
                "q"
            ],
            [
                "Quota/get",
                of(json!({ "#ids": { "resultOf": "q", "name": "Quota/query", "path": "/ids" } })),
                "g"
            ],
            [
                "Quota/queryChanges",
                of(json!({ "sinceQueryState": "1.0" })),
                "x"
            ]
        ]))
        .await;
    assert_eq!(quota[1]["ids"], json!(["storage"]), "{quota:?}");
    let shown = &quota[2]["list"][0];
    assert_eq!(shown["hardLimit"], 1_000_000_000);
    assert!(shown["used"].as_u64().unwrap() > page.len() as u64);
    assert_eq!(quota[3]["type"], "cannotCalculateChanges");
    assert!(quota[0]["newState"]
        .as_str()
        .unwrap()
        .ends_with(".1000000000"));

    eventually("mémoire rendue : boîte lue", || host.memory() == 0).await;
    assert!(host.metric("requests.POST.api.200") > 10);
    assert_eq!(host.metric("requests.GET.download.200"), 3);
    assert_eq!(host.metric("interrupted"), 0);
    let password = host.passwords.jmap.clone();
    host.stop().await;
    // Journal le plus bavard : ni compte, ni adresse, ni sujet, ni contenu, ni identifiant
    let logs = logs.text();
    let ours: Vec<&str> = logs
        .lines()
        .filter(|line| line.contains("JMAP") || line.contains("lyxal_groupware"))
        .collect();
    assert!(ours.iter().any(|line| line.contains("requête JMAP")));
    for secret in [
        password.as_str(),
        account.as_str(),
        JEAN_LOGIN,
        "jean@alpha.test",
        "ailleurs.test",
        "Relevé",
        blob,
        first.email.as_str(),
        "/jmap/download",
    ] {
        assert!(!ours.iter().any(|line| line.contains(secret)), "{secret}");
    }
}

/// Copie d'une boîte, tenue par les seules réponses du serveur.
#[derive(Clone, Debug, PartialEq, Default)]
struct Mirror {
    emails: BTreeMap<String, Value>,
    threads: BTreeMap<String, Value>,
    mailboxes: BTreeMap<String, Value>,
    states: BTreeMap<&'static str, String>,
}

impl Mirror {
    fn objects(&mut self, kind: &str) -> &mut BTreeMap<String, Value> {
        match kind {
            "Email" => &mut self.emails,
            "Thread" => &mut self.threads,
            _ => &mut self.mailboxes,
        }
    }

    async fn get(client: &Client<'_>, account: &str, kind: &str, ids: Value) -> Value {
        client
            .call(
                &format!("{kind}/get"),
                json!({ "accountId": account, "ids": ids }),
            )
            .await
    }

    async fn read(client: &Client<'_>, account: &str) -> Self {
        let mut mirror = Self::default();
        for kind in ["Email", "Thread", "Mailbox"] {
            let read = Self::get(client, account, kind, Value::Null).await;
            mirror.keep(kind, &read);
            let state = read["state"].as_str().unwrap().to_string();
            mirror.states.insert(kind, state);
        }
        mirror
    }

    fn keep(&mut self, kind: &str, read: &Value) {
        for object in read["list"].as_array().expect("liste") {
            let id = object["id"].as_str().unwrap().to_string();
            self.objects(kind).insert(id, object.clone());
        }
    }

    async fn sync(&mut self, client: &Client<'_>, account: &str, max: Option<u64>) {
        for kind in ["Email", "Thread", "Mailbox"] {
            loop {
                let since = self.states[kind].clone();
                let mut arguments = json!({ "accountId": account, "sinceState": since });
                if let Some(max) = max {
                    arguments["maxChanges"] = json!(max);
                }
                let changes = client.call(&format!("{kind}/changes"), arguments).await;
                let ids = |name: &str| -> BTreeSet<String> {
                    let ids = changes[name].as_array().unwrap_or_else(|| {
                        panic!("{kind}/changes depuis {since} : {changes}");
                    });
                    ids.iter().map(|id| id.as_str().unwrap().into()).collect()
                };
                for id in ids("destroyed") {
                    self.objects(kind).remove(&id);
                }
                let read: Vec<String> = ids("created").union(&ids("updated")).cloned().collect();
                let read = Self::get(client, account, kind, json!(read)).await;
                self.keep(kind, &read);
                let state = changes["newState"].as_str().unwrap().to_string();
                self.states.insert(kind, state);
                if changes["hasMoreChanges"] == false {
                    break;
                }
            }
        }
    }
}

/// Chaque méthode et chaque contenu, sous une autre identité : rien ne passe, rien ne se devine.
#[tokio::test]
async fn nothing_crosses_an_account() {
    let host = Host::start("jmap_isolation", "").await;
    let store = host.store().await;
    let inbox = host.mailbox("inbox").await;
    let mail = host.deliver(&store, &inbox, report(b"<p>")).await;
    // paul : même organisation, son propre compte ; chef : administrateur sans compte ;
    // claire : autre organisation, son propre compte
    run(
        &host.client,
        "LET $paul = (SELECT VALUE identity FROM ONLY auth_credential_identifier WHERE value = 'paul@exemple.fr' LIMIT 1);
         CREATE auth_session:paul CONTENT { identity: $paul, organization: auth_organization:alpha, idle_expires_at: time::now() + 1h, expires_at: time::now() + 1d };
         CREATE auth_organization:beta CONTENT { slug: 'beta', name: 'Beta' };
         CREATE auth_organization_domain:beta CONTENT { organization: auth_organization:beta, domain: 'beta.test', state: 'verified', challenge_hash: 'bf1349b9f5f9a1a6a0404dea36dcc9499bcb25c9adc112b7cc9a93cae41f3262' };
         fn::auth_identity_create({ traits: { email: 'chef@exemple.fr' }, organization: 'auth_organization:alpha' });
         fn::auth_identity_create({ traits: { email: 'claire@exemple.fr' }, organization: 'auth_organization:beta' });
         LET $chef = (SELECT VALUE identity FROM ONLY auth_credential_identifier WHERE value = 'chef@exemple.fr' LIMIT 1);
         LET $claire = (SELECT VALUE identity FROM ONLY auth_credential_identifier WHERE value = 'claire@exemple.fr' LIMIT 1);
         LET $member = (SELECT VALUE id FROM ONLY auth_member_of WHERE in = $chef LIMIT 1);
         RELATE $member->auth_has_role->auth_role:organization_admin SET granted_at = time::now();
         CREATE auth_session:chef CONTENT { identity: $chef, organization: auth_organization:alpha, idle_expires_at: time::now() + 1h, expires_at: time::now() + 1d };
         CREATE auth_session:claire CONTENT { identity: $claire, organization: auth_organization:beta, idle_expires_at: time::now() + 1h, expires_at: time::now() + 1d };",
    )
    .await;
    let system = &host.started.services.system;
    let domain = system
        .domain_create(DomainCreateParams {
            auth_domain: "auth_organization_domain:beta".to_string(),
            subaddress_separator: None,
            dmarc_report_local: None,
            tls_report_local: None,
            mta_sts: None,
        })
        .await
        .expect("domaine");
    let identity: surrealdb::types::RecordId = value(
        &host.client,
        "SELECT VALUE identity FROM ONLY auth_session:claire",
    )
    .await;
    system
        .account_create(AccountCreateParams {
            identity: identity.to_sql(),
            domain: domain.id.to_sql(),
            local_part: "claire".to_string(),
            quota_bytes: None,
        })
        .await
        .expect("compte");

    let account = key(&host.account);
    let jean = host.jean();
    let arguments = json!({ "accountId": account, "ids": [mail.email], "properties": ["blobId", "threadId", "attachments"] });
    let known = jean.call("Email/get", arguments).await["list"][0].clone();
    let (blob, part) = (
        known["blobId"].as_str().unwrap(),
        known["attachments"][0]["blobId"].as_str().unwrap(),
    );
    let reply = jean
        .send("POST", &format!("/jmap/upload/{account}/"), "", "contenu")
        .await;
    let uploaded: Value = serde_json::from_str(&reply.body).unwrap();
    let uploaded = uploaded["blobId"].as_str().unwrap();
    let states = || async {
        let mut states = BTreeMap::new();
        for kind in ["Email", "Thread", "Mailbox", "Quota"] {
            let arguments = json!({ "accountId": account, "ids": [] });
            let read = jean.call(&format!("{kind}/get"), arguments).await;
            states.insert(kind, read["state"].clone());
        }
        states
    };
    let jean_states = states().await;
    let path = |account: &str, blob: &str| format!("/jmap/download/{account}/{blob}/a?type=a/b");
    let absent = jean.send("GET", &path(&account, "Einconnu"), "", "").await;
    assert_eq!(absent.status, 404);

    for (name, organization, own) in [
        ("paul", "alpha", true),
        ("chef", "alpha", false),
        ("claire", "beta", true),
    ] {
        let password = issue_password(
            &host.client,
            &host.config,
            (name, organization),
            "Essai",
            &["mail.mailbox.access"],
            &[AppProtocol::Jmap],
        )
        .await;
        let other = Client {
            host: &host,
            headers: basic(&format!("{name}@exemple.fr"), &password),
        };
        let session = other.session().await;
        let accounts: Vec<String> = session["accounts"]
            .as_object()
            .unwrap()
            .keys()
            .cloned()
            .collect();
        assert_eq!(accounts.len(), usize::from(own), "{name} : {session}");
        assert!(!session.to_string().contains(&account));

        // Le compte de jean : même réponse qu'un compte qui n'existe pas, pour chaque méthode
        for (method, arguments) in [
            ("Mailbox/get", json!({ "ids": null })),
            (
                "Mailbox/changes",
                json!({ "sinceState": jean_states["Mailbox"] }),
            ),
            ("Thread/get", json!({ "ids": [known["threadId"]] })),
            (
                "Thread/changes",
                json!({ "sinceState": jean_states["Thread"] }),
            ),
            ("Email/get", json!({ "ids": [mail.email] })),
            (
                "Email/changes",
                json!({ "sinceState": jean_states["Email"] }),
            ),
            ("Email/parse", json!({ "blobIds": [blob] })),
            ("Mailbox/query", json!({})),
            ("Mailbox/queryChanges", json!({ "sinceQueryState": "1" })),
            ("Email/query", json!({ "filter": { "text": "releve" } })),
            (
                "Email/queryChanges",
                json!({ "sinceQueryState": jean_states["Email"] }),
            ),
            (
                "SearchSnippet/get",
                json!({ "emailIds": [mail.email], "filter": { "text": "releve" } }),
            ),
            ("Quota/get", json!({ "ids": null })),
            (
                "Quota/changes",
                json!({ "sinceState": jean_states["Quota"] }),
            ),
            ("Quota/query", json!({})),
            ("Quota/queryChanges", json!({ "sinceQueryState": "1.0" })),
            (
                "Mailbox/set",
                json!({ "destroy": [key(&inbox)], "onDestroyRemoveEmails": true }),
            ),
            ("Email/set", json!({ "destroy": [mail.email] })),
            (
                "Email/import",
                json!({ "emails": { "k": { "blobId": blob, "mailboxIds": { key(&inbox): true } } } }),
            ),
            (
                "Email/copy",
                json!({ "fromAccountId": "autre", "create": { "k": { "id": mail.email, "mailboxIds": { key(&inbox): true } } } }),
            ),
            (
                "Blob/copy",
                json!({ "fromAccountId": "autre", "blobIds": [blob] }),
            ),
        ] {
            for id in [account.as_str(), "inconnu"] {
                let mut arguments = arguments.clone();
                arguments["accountId"] = json!(id);
                let reply = other.call(method, arguments).await;
                assert_eq!(
                    reply,
                    json!({ "type": "accountNotFound" }),
                    "{name} {method}"
                );
            }
        }
        // Le sien : les identifiants de jean y sont inconnus, comme un identifiant inventé
        if let Some(mine) = accounts.first() {
            for (method, ids, id) in [
                ("Email/get", "ids", mail.email.as_str()),
                ("Thread/get", "ids", known["threadId"].as_str().unwrap()),
                ("Mailbox/get", "ids", &key(&inbox)),
                ("Email/parse", "blobIds", blob),
            ] {
                let reply = other
                    .call(method, json!({ "accountId": mine, ids: [id, "Einconnu"] }))
                    .await;
                assert_eq!(
                    reply["notFound"],
                    json!([id, "Einconnu"]),
                    "{name} {method}"
                );
            }
        }
        // Écriture : le message, le dossier et le contenu de jean sont inconnus depuis le sien
        if let Some(mine) = accounts.first() {
            let unknown = json!({ "type": "notFound" });
            let boxes = other
                .call("Mailbox/get", json!({ "accountId": mine, "ids": null }))
                .await;
            let own = boxes["list"][0]["id"].as_str().unwrap();
            let (theirs, id) = (key(&inbox), mail.email.as_str());
            for (method, arguments, member, refused) in [
                (
                    "Email/set",
                    json!({ "update": { id: { "keywords/$seen": true } } }),
                    ["notUpdated", id],
                    unknown.clone(),
                ),
                (
                    "Email/set",
                    json!({ "destroy": [id] }),
                    ["notDestroyed", id],
                    unknown.clone(),
                ),
                (
                    "Mailbox/set",
                    json!({ "update": { &theirs: { "name": "Pris" } } }),
                    ["notUpdated", &theirs],
                    unknown.clone(),
                ),
                (
                    "Mailbox/set",
                    json!({ "destroy": [theirs], "onDestroyRemoveEmails": true }),
                    ["notDestroyed", &theirs],
                    unknown.clone(),
                ),
                (
                    "Mailbox/set",
                    json!({ "create": { "k": { "name": "K", "parentId": theirs } } }),
                    ["notCreated", "k"],
                    json!({ "type": "invalidProperties", "properties": ["parentId"] }),
                ),
                (
                    "Email/set",
                    json!({ "create": { "k": { "mailboxIds": { &theirs: true } } } }),
                    ["notCreated", "k"],
                    json!({ "type": "invalidProperties", "properties": ["mailboxIds"] }),
                ),
                (
                    "Email/set",
                    json!({ "create": { "k": { "mailboxIds": { own: true }, "attachments": [{ "blobId": part, "type": "a/b" }] } } }),
                    ["notCreated", "k"],
                    json!({ "type": "blobNotFound", "notFound": [part] }),
                ),
                (
                    "Email/import",
                    json!({ "emails": { "k": { "blobId": blob, "mailboxIds": { own: true } } } }),
                    ["notCreated", "k"],
                    json!({ "type": "invalidProperties", "properties": ["blobId"] }),
                ),
                (
                    "Email/import",
                    json!({ "emails": { "k": { "blobId": uploaded, "mailboxIds": { own: true } } } }),
                    ["notCreated", "k"],
                    json!({ "type": "invalidProperties", "properties": ["blobId"] }),
                ),
            ] {
                let mut arguments = arguments;
                arguments["accountId"] = json!(mine);
                let reply = other.call(method, arguments).await;
                let [list, id] = member;
                assert_eq!(reply[list][id], refused, "{name} {method} : {reply}");
                assert_eq!(reply["oldState"], reply["newState"], "{name} {method}");
            }
            for from in [account.as_str(), "inconnu"] {
                for (method, list) in [("Email/copy", json!({})), ("Blob/copy", json!([]))] {
                    let arguments = json!({ "accountId": mine, "fromAccountId": from });
                    let mut arguments = arguments;
                    let member = if list.is_array() { "blobIds" } else { "create" };
                    arguments[member] = list;
                    let reply = other.call(method, arguments).await;
                    assert_eq!(
                        reply,
                        json!({ "type": "fromAccountNotFound" }),
                        "{name} {method}"
                    );
                }
            }
        }
        // Téléversement dans le compte de jean, comme dans un compte qui n'existe pas
        let refused = other.send("POST", "/jmap/upload/inconnu/", "", "x").await;
        let reply = other
            .send("POST", &format!("/jmap/upload/{account}/"), "", "x")
            .await;
        assert_eq!((reply.status, &reply.body), (404, &refused.body), "{name}");
        // Recherche dans le sien : ni message, ni dossier, ni mot de jean
        if let Some(mine) = accounts.first() {
            for filter in [
                json!({}),
                json!({ "text": "releve" }),
                json!({ "from": "an" }),
                json!({ "inMailbox": key(&inbox) }),
                json!({ "operator": "NOT", "conditions": [{ "inMailbox": key(&inbox) }] }),
            ] {
                let arguments =
                    json!({ "accountId": mine, "filter": filter, "calculateTotal": true });
                let reply = other.call("Email/query", arguments).await;
                assert_eq!(
                    (&reply["ids"], &reply["total"]),
                    (&json!([]), &json!(0)),
                    "{name}"
                );
            }
            let arguments = json!({ "accountId": mine, "emailIds": [mail.email, "Einconnu"], "filter": { "text": "releve" } });
            let reply = other.call("SearchSnippet/get", arguments).await;
            assert_eq!(reply["notFound"], json!([mail.email, "Einconnu"]), "{name}");
            assert_eq!(reply["list"], json!([]));
            let state = json!(
                other
                    .call("Email/get", json!({ "accountId": mine, "ids": [] }))
                    .await["state"]
            );
            let arguments = json!({ "accountId": mine, "sinceQueryState": state, "filter": { "inMailbox": key(&inbox) } });
            let reply = other.call("Email/queryChanges", arguments).await;
            assert_eq!(reply["type"], "cannotCalculateChanges", "{name}");
            let reply = other
                .call("Mailbox/query", json!({ "accountId": mine }))
                .await;
            assert!(!reply.to_string().contains(&key(&inbox)), "{name}");
        }
        // Contenus : une seule réponse, celle de l'absence
        let mine = accounts.first().unwrap_or(&account);
        for path in [
            path(&account, blob),
            path(&account, part),
            path(mine, blob),
            path(mine, part),
            path(&account, uploaded),
            path(mine, uploaded),
            path("inconnu", blob),
        ] {
            let reply = other.send("GET", &path, "", "").await;
            assert_eq!(
                (reply.status, reply.head, reply.body),
                (absent.status, absent.head.clone(), absent.body.clone()),
                "{name} {path}"
            );
        }
    }

    // Rien n'a bougé chez jean
    assert_eq!(states().await, jean_states);

    // Mot de passe révoqué : refusé à la requête suivante, sur une connexion restée ouverte
    let mut connection = Connection::open(host.https, HOST).await;
    connection
        .send("GET", "/.well-known/jmap", &jean.headers, "")
        .await;
    assert_eq!(connection.reply().await.status, 200);
    run(
        &host.client,
        "LET $app = (SELECT VALUE id FROM ONLY auth_app_password WHERE name = 'Courrier JMAP' LIMIT 1);
         LET $revoked = fn::auth_app_password_revoke({ session: 'auth_session:jean', app_password: <string> $app });
         IF !$revoked.ok { THROW $revoked.error.code; };",
    )
    .await;
    let calls = request(json!([["Core/echo", {}, "0"]]));
    let headers = format!("{}{JSON}", jean.headers);
    connection.send("POST", "/jmap/api", &headers, &calls).await;
    assert_eq!(connection.reply().await.status, 401);
    assert!(connection.closed().await);
    host.stop().await;
}

/// Refus de connexion et refus d'une requête entière.
#[tokio::test]
async fn a_refused_request_says_only_what_the_standard_asks() {
    let host = Host::start("jmap_refused", "").await;
    let passwords = &host.passwords;
    let wrong = "abcde-fghjk-mnpqr-stvwx";
    let download = format!("/jmap/download/{}/Ex/a", key(&host.account));
    let mut replies = Vec::new();
    for (name, username, password) in [
        ("mauvais mot de passe", JEAN_LOGIN, wrong),
        ("compte inconnu", "personne@exemple.fr", wrong),
        ("mauvais protocole", JEAN_LOGIN, &passwords.read_only),
        ("agendas", JEAN_LOGIN, &passwords.dav),
        ("aucun droit", JEAN_LOGIN, &passwords.jmap_send),
    ] {
        for (method, path) in [
            ("GET", "/.well-known/jmap"),
            ("POST", "/jmap/api"),
            ("GET", &download),
        ] {
            run(&host.client, "DELETE auth_login_failure;").await;
            let mut connection = Connection::open(host.https, HOST).await;
            let headers = format!("{}{JSON}", basic(username, password));
            connection.send(method, path, &headers, "").await;
            let reply = connection.reply().await;
            assert!(connection.closed().await, "{name}");
            replies.push((name, reply.status, reply.head, reply.body));
        }
    }
    let first = &replies[0];
    assert_eq!(first.1, 401);
    assert!(first.2.contains("www-authenticate: Basic realm=\"Lyxal\""));
    for reply in &replies {
        assert_eq!(
            (&reply.1, &reply.2, &reply.3),
            (&first.1, &first.2, &first.3),
            "{}",
            reply.0
        );
    }
    assert_eq!(host.metric("logins.forbidden"), 9);
    // Un mot de passe jmap ne sert pas ailleurs qu'en JMAP ; sans mot de passe : même refus
    let nobody = Client {
        host: &host,
        headers: String::new(),
    };
    let reply = nobody.send("GET", "/.well-known/jmap", "", "").await;
    assert_eq!(reply.status, 401);

    let jean = host.jean();
    let many: Vec<Value> = (0..17)
        .map(|n| json!(["Core/echo", {}, n.to_string()]))
        .collect();
    let unknown = json!({ "using": ["urn:x"], "methodCalls": [] }).to_string();
    let echo = request(json!([["Core/echo", {}, "0"]]));
    let dense = format!("[{}0]", "{},".repeat(100_000));
    for (headers, body, kind, limit) in [
        ("", echo.as_str(), "notJSON", None),
        ("Content-Type: text/plain\r\n", &echo, "notJSON", None),
        (JSON, "{", "notJSON", None),
        (JSON, "[]", "notRequest", None),
        (JSON, &unknown, "unknownCapability", None),
        (
            JSON,
            &request(json!(many)),
            "limit",
            Some("maxCallsInRequest"),
        ),
        // Court à envoyer, énorme en mémoire
        (JSON, &dense, "limit", Some("maxSizeRequest")),
    ] {
        let reply = jean.send("POST", "/jmap/api", headers, body).await;
        assert_eq!(reply.status, 400, "{kind}");
        assert_eq!(
            reply.header("content-type"),
            Some("application/problem+json")
        );
        let problem: Value = serde_json::from_str(&reply.body).unwrap();
        assert_eq!(
            problem["type"],
            format!("urn:ietf:params:jmap:error:{kind}")
        );
        assert_eq!(problem["limit"].as_str(), limit);
    }
    // Corps annoncé trop grand : refusé sans être lu
    let mut connection = Connection::open(host.https, HOST).await;
    let head = format!("{}{JSON}Content-Length: 10000001\r\n", jean.headers);
    let sent = format!("POST /jmap/api HTTP/1.1\r\nHost: {HOST}\r\n{head}\r\n");
    tokio::io::AsyncWriteExt::write_all(&mut connection.0, sent.as_bytes())
        .await
        .unwrap();
    tokio::io::AsyncWriteExt::flush(&mut connection.0)
        .await
        .unwrap();
    let reply = connection.reply().await;
    assert_eq!(reply.status, 400);
    assert!(reply.body.contains("maxSizeRequest"), "{}", reply.body);

    for (method, path, status, allow) in [
        ("GET", "/jmap/api", 405, Some("POST")),
        ("POST", "/.well-known/jmap", 405, Some("GET")),
        ("GET", "/jmap/upload/a/", 405, Some("POST")),
        ("POST", "/jmap/upload/a", 404, None),
        ("GET", "/jmap/eventsource/", 400, None),
        ("POST", "/jmap/eventsource/", 405, Some("GET")),
        ("POST", "/jmap/ws/", 405, Some("GET")),
        ("GET", "/", 404, None),
    ] {
        let reply = jean.send(method, path, "", "").await;
        assert_eq!((reply.status, reply.header("allow")), (status, allow));
    }
    // Méthode sans existence, d'un sous-lot suivant, et capacité non citée
    let account = key(&host.account);
    let own = json!({ "accountId": account });
    for method in ["VacationResponse/changes", "PushSubscription/get", "x"] {
        let reply = jean.call(method, own.clone()).await;
        assert_eq!(reply["type"], "unknownMethod", "{method}");
    }
    let body = json!({ "using": [CORE], "methodCalls": [["Mailbox/get", own, "0"], ["Identity/get", own, "1"]] }).to_string();
    let reply = jean.send("POST", "/jmap/api", JSON, &body).await;
    assert_eq!(
        reply.body.matches("unknownMethod").count(),
        2,
        "{}",
        reply.body
    );
    eventually("mémoire rendue : requêtes refusées", || {
        host.memory() == 0
    })
    .await;
    host.stop().await;
}

/// Fichiers rangés sous `root`, du plus grand au plus petit.
fn files(root: &Path) -> Vec<std::path::PathBuf> {
    let mut found = Vec::new();
    let mut pending = vec![root.to_path_buf()];
    while let Some(directory) = pending.pop() {
        for entry in std::fs::read_dir(directory).unwrap() {
            let entry = entry.unwrap();
            if entry.file_type().unwrap().is_dir() {
                pending.push(entry.path());
            } else {
                found.push((entry.metadata().unwrap().len(), entry.path()));
            }
        }
    }
    found.sort();
    found.into_iter().rev().map(|(_, path)| path).collect()
}

/// Limites du compte, réponse trop grande, budget épuisé, client lent, segment altéré, arrêt.
#[tokio::test]
async fn limits_hold_and_a_damaged_file_is_never_served_whole() {
    let extra = "concurrent_requests_per_account = 1\nmax_response_bytes = 16777216\n";
    let host = Host::start("jmap_limits", extra).await;
    let store = host.store().await;
    let inbox = host.mailbox("inbox").await;
    let account = key(&host.account);
    let text = "abcdefghi\r\n".repeat(500_000);
    let raw = format!("From: a@ailleurs.test\r\nSubject: Long\r\n\r\n{text}");
    let mail = host.deliver(&store, &inbox, raw.clone()).await;
    let jean = host.jean();
    let get = |properties: Value| json!({ "accountId": account, "ids": [mail.email], "properties": properties, "fetchAllBodyValues": true });
    let blob = jean.call("Email/get", get(json!(["blobId"]))).await["list"][0]["blobId"]
        .as_str()
        .unwrap()
        .to_string();
    // Fil plus long que la première lecture (compte annoncé grossi) : relu, ou refusé sans être lu
    let long = |total: u32| {
        let host = &host;
        async move {
            host.client
                .query("UPDATE mail_thread SET boxes = [{ mailbox: boxes[0].mailbox, unread: 0, total: $total }]")
                .bind(("total", total))
                .await
                .unwrap()
                .check()
                .unwrap();
        }
    };
    let all = json!([["Thread/get", { "accountId": account, "ids": null }, "0"]]);
    long(5_000).await;
    let replies = jean.calls(all.clone()).await;
    assert_eq!(replies[0]["list"][0]["emailIds"], json!([mail.email]));
    long(900_000).await;
    let replies = jean.calls(all).await;
    assert_eq!(replies[0]["type"], "requestTooLarge");
    long(1).await;
    // Le corps est lu, mais trois fois sa taille dépasse la borne : l'appel échoue seul
    let calls = json!([
        ["Email/get", get(json!(["bodyValues"])), "0"],
        ["Email/get", get(json!(["subject"])), "1"]
    ]);
    let replies = jean.calls(calls).await;
    assert_eq!(replies[1]["list"][0]["subject"], "Long");
    let first = &replies[0];
    let whole = first["list"][0]["bodyValues"]["1"]["value"].as_str();
    assert!(
        first["type"] == "requestTooLarge" || whole.is_some_and(|value| value.len() >= 5_000_000),
        "{}",
        &first.to_string()[..200]
    );
    let bounded = json!({ "accountId": account, "ids": [mail.email], "properties": ["bodyValues"], "fetchAllBodyValues": true, "maxBodyValueBytes": 100 });
    let bounded = jean.call("Email/get", bounded).await;
    let value = &bounded["list"][0]["bodyValues"]["1"];
    assert_eq!(value["isTruncated"], true);
    assert_eq!(value["value"].as_str().unwrap().len(), 100);
    eventually("mémoire rendue : corps long rendu", || host.memory() == 0).await;

    // Un client qui lit lentement garde sa place ; la suivante est refusée, puis tout est rendu
    let path = format!("/jmap/download/{account}/{blob}/a.eml");
    let authorization = jean.headers.trim().split_once(": ").unwrap().1.to_string();
    let request = || {
        Request::builder()
            .uri(format!("https://{HOST}{path}"))
            .header("authorization", &authorization)
            .body(Body::empty())
            .unwrap()
    };
    let (mut sender, connection) = h2_client(host.https, HOST).await;
    let stalled = sender.send_request(request()).await.expect("réponse");
    assert_eq!(stalled.status(), 200);
    assert!(host.memory() > 256 * 1024);
    let reply = jean.send("GET", "/.well-known/jmap", "", "").await;
    assert_eq!(reply.status, 429);
    assert_eq!(reply.header("retry-after"), Some("1"));
    assert!(reply.body.contains("maxConcurrentRequests"));
    connection.abort();
    drop((sender, stalled));
    eventually("mémoire rendue : client lent parti", || host.memory() == 0).await;
    assert_eq!(host.metric("interrupted"), 1);

    // Un octet changé au milieu du fichier : la réponse est coupée, jamais finie
    let file = files(host.root.path()).remove(0);
    let good = std::fs::read(&file).unwrap();
    assert!(good.len() > raw.len());
    let mut bad = good.clone();
    let middle = bad.len() / 2;
    bad[middle] ^= 0xff;
    std::fs::write(&file, &bad).unwrap();
    let (mut sender, _connection) = h2_client(host.https, HOST).await;
    let cut = sender.send_request(request()).await.expect("réponse");
    assert_eq!(cut.status(), 200);
    let cut = axum::body::to_bytes(Body::new(cut.into_body()), 16 << 20).await;
    assert!(cut.is_err());
    // Une méthode qui a besoin de ces octets échoue ; les autres répondent
    let replies = jean
        .calls(json!([
            ["Email/get", get(json!(["bodyValues"])), "0"],
            ["Email/parse", { "accountId": account, "blobIds": [blob] }, "1"],
            ["Email/get", get(json!(["subject", "preview"])), "2"]
        ]))
        .await;
    for reply in &replies[..2] {
        assert!(reply["type"].is_string(), "{reply}");
    }
    assert_eq!(replies[2]["list"][0]["subject"], "Long");
    // Premier segment altéré : aucun octet envoyé, donc un statut
    let mut bad = good.clone();
    bad[200] ^= 0xff;
    std::fs::write(&file, &bad).unwrap();
    let reply = jean.send("GET", &path, "", "").await;
    assert_eq!(reply.status, 503);
    std::fs::write(&file, &good).unwrap();
    // Reste la place de la connexion HTTP/2 ouverte
    eventually("mémoire rendue : fichier altéré", || {
        host.memory() <= 65_536
    })
    .await;

    // Arrêt pendant un téléchargement : le client qui reprend sa lecture le reçoit entier
    let slow = sender.send_request(request()).await.expect("réponse");
    let runtime = host.started.runtime.clone();
    let (stopped, bytes) = tokio::join!(runtime.stop_all(), async {
        tokio::time::sleep(Duration::from_millis(300)).await;
        axum::body::to_bytes(Body::new(slow.into_body()), 16 << 20)
            .await
            .expect("fin du téléchargement")
    });
    stopped.expect("arrêt");
    assert!(bytes[..] == *raw.as_bytes());
    host.started.mail.close();
}

/// Nom et adresse partagés avec DAV : chacun ses adresses, aucun mot de passe de l'autre.
#[tokio::test]
async fn jmap_and_dav_share_a_name() {
    let name = "jmap_shared";
    let port = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let address = port.local_addr().unwrap().to_string();
    drop(port);
    let extra = DAV.replace("127.0.0.1:0", &address);
    let database: Database = database(name).await.into();
    let client = database.fixed().clone();
    let certificates = TestCertificates::new();
    let jmap = JMAP.replace("127.0.0.1:0", &address);
    let config = configured(
        name,
        &format!("{}{jmap}{extra}", certificates.tls_section()),
    );
    let sockets = HttpsSockets::bind(&config).expect("liaison");
    assert_eq!(sockets.jmap_addrs(), sockets.dav_addrs());
    let https = sockets.jmap_addrs()[0];
    let started = lyxal_groupware::runtime::start(
        &config,
        &database,
        Vec::new(),
        sockets,
        Certificates::load(&config.tls).expect("certificats"),
    )
    .await
    .expect("démarrage");
    let passwords = people(&client, &started, &config).await;
    for (method, path, password, status) in [
        ("GET", "/.well-known/jmap", &passwords.jmap, 200),
        ("PROPFIND", "/dav/", &passwords.dav, 207),
        ("GET", "/.well-known/jmap", &passwords.dav, 401),
        ("PROPFIND", "/dav/", &passwords.jmap, 401),
        ("PROPFIND", "/.well-known/caldav", &passwords.dav, 301),
    ] {
        let mut connection = Connection::open(https, HOST).await;
        let headers = format!("{}Depth: 0\r\n", basic(JEAN_LOGIN, password));
        connection.send(method, path, &headers, "").await;
        assert_eq!(connection.reply().await.status, status, "{method} {path}");
    }
    started.runtime.stop_all().await.expect("arrêt");
    started.mail.close();
}

/// Un lot de 500 messages, le plus grand qu'IMAP écrive en une transaction, ne fait pas fermer par
/// la base la connexion qui porte la requête `LIVE` des changements (serveur réglé comme en
/// production : `SURREAL_WEBSOCKET_RESPONSE_CHANNEL_SIZE`).
#[tokio::test(flavor = "multi_thread")]
#[ignore = "nécessite un serveur SurrealDB distant (LYXAL_SURREAL_WS_URL)"]
async fn the_largest_batch_keeps_the_live_query() {
    let name = format!("lot{}", std::process::id());
    let host = Host::start_on(remote("lyxal_test", &name).await, &name, "").await;
    let store = host.store().await;
    let inbox = host.mailbox("inbox").await;
    for number in 0..3 {
        host.deliver(&store, &inbox, short(number, number)).await;
    }
    fill(&host.client, &inbox, &inbox, 497).await;
    let opened = || host.started.services.changes.generation();
    let before = opened();
    for round in 0..6 {
        let flag = Some(vec!["$seen".to_string()]);
        let params = FlagsSetParams {
            selection: MessageTarget::Uids {
                mailbox: inbox.clone(),
                uids: (1..=500).collect(),
            },
            add: flag.clone().filter(|_| round % 2 == 0),
            remove: flag.filter(|_| round % 2 == 1),
            ..FlagsSetParams::default()
        };
        store.message_flags_set(params).await.expect("drapeaux");
    }
    tokio::time::sleep(Duration::from_secs(3)).await;
    assert_eq!(opened(), before, "requête LIVE perdue");
    host.stop().await;
}

/// Mesures du trajet complet (client TLS, hôte, serveur SurrealDB réel de `LYXAL_SURREAL_WS_URL`),
/// lancées à la main :
/// `cargo test -p lyxal-groupware --test it jmap_measures -- --ignored --nocapture`.
/// `LYXAL_JMAP_MESSAGES` : messages de la boîte (5 000 par défaut).
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "mesure, lancée à la main"]
async fn jmap_measures() {
    let messages: usize =
        std::env::var("LYXAL_JMAP_MESSAGES").map_or(5_000, |count| count.parse().expect("nombre"));
    let extra =
        "requests_per_minute_per_account = 100000\n[limits]\nexempt_networks = [\"127.0.0.0/8\"]\n";
    let name = format!("jmap{}", std::process::id());
    // Espace de noms de la configuration : il est dans le jeton des sessions
    let database = remote("lyxal_test", &name).await;
    let host = Host::start_on(database, &name, extra).await;
    let store = host.store().await;
    let inbox = host.mailbox("inbox").await;
    let started = std::time::Instant::now();
    // Messages réels, en fils de trois, puis leurs copies
    let real = messages.min(600);
    for number in 0..real {
        let raw = format!(
            "{}{}",
            short(number, number - number % 3),
            "Une ligne de texte.\r\n".repeat(100)
        );
        host.deliver(&store, &inbox, raw).await;
    }
    fill(&host.client, &inbox, &inbox, messages - real).await;
    // Session neuve : la première expire pendant un long chargement
    let store = host.store().await;
    let emails: Vec<Delivered> = values::<(String, String)>(
        &host.client,
        &format!("RETURN (SELECT VALUE [<string> id, email_id] FROM mail_message WHERE mailbox = {inbox} ORDER BY uid);"),
    )
    .await
    .into_iter()
    .map(|(record, email)| Delivered { record, email })
    .collect();
    for number in 0..90 {
        let params = lyxal_mail::models::MailboxCreateParams {
            account: Some(host.account.clone()),
            name: Some(format!("Dossier {number}")),
            ..Default::default()
        };
        store.mailbox_create(params).await.unwrap();
    }
    println!(
        "boîte de {messages} messages écrite en {:?}",
        started.elapsed()
    );
    let account = key(&host.account);
    let jean = host.jean();
    let since = jean
        .call("Email/get", json!({ "accountId": account, "ids": [] }))
        .await["state"]
        .clone();
    for batch in emails[..100].chunks(1) {
        store
            .message_flags_set(FlagsSetParams {
                selection: MessageTarget::Messages {
                    messages: batch.iter().map(|mail| mail.record.clone()).collect(),
                },
                add: Some(vec!["$seen".into()]),
                remove: None,
                replace: None,
                unchanged_since: None,
            })
            .await
            .unwrap();
    }
    let connection = tokio::sync::Mutex::new(Connection::open(host.https, HOST).await);
    let headers = format!("{}{JSON}", jean.headers);
    let exchange = |method: &'static str, path: &'static str, body: String| {
        let (connection, headers) = (&connection, &headers);
        async move {
            let mut connection = connection.lock().await;
            connection.send(method, path, headers, &body).await;
            let reply = connection.reply().await;
            assert!(!reply.body.contains("\"error\""), "{}", reply.body);
            reply.status
        }
    };
    let session = |_| exchange("GET", "/.well-known/jmap", String::new());
    measure(30, 200, session).await;
    println!("session : {:?} ms", measure(200, 200, session).await);
    let page = |index: usize| -> Vec<&str> {
        let start = index * 50 % (messages - 50);
        emails[start..start + 50]
            .iter()
            .map(|mail| mail.email.as_str())
            .collect()
    };
    let light = [
        "id",
        "threadId",
        "mailboxIds",
        "keywords",
        "size",
        "receivedAt",
        "subject",
        "from",
        "to",
        "hasAttachment",
    ];
    let api = |calls: Value| exchange("POST", "/jmap/api", request(calls));
    let mut listed = light.to_vec();
    listed.push("preview");
    let cold = (messages / 50).clamp(1, 100) - 1;
    for (name, count, properties) in [
        ("Email/get de 50, métadonnées", 100, light.to_vec()),
        ("Email/get de 50, aperçu à froid", cold, listed.clone()),
        ("Email/get de 50, aperçu en cache", cold, listed),
    ] {
        let times = measure(count, 200, |index| {
            api(json!([["Email/get", { "accountId": account, "ids": page(index), "properties": properties }, "0"]]))
        })
        .await;
        println!("{name} : {times:?} ms");
    }
    // Vue d'aerc : un dossier, messages avec ou sans pièce jointe
    let recent = json!({ "inMailbox": key(&inbox), "hasAttachment": false });
    for (name, calls) in [
        (
            "Email/changes de 100 changements",
            json!([["Email/changes", { "accountId": account, "sinceState": since }, "0"]]),
        ),
        (
            "Mailbox/get de 96 dossiers",
            json!([["Mailbox/get", { "accountId": account, "ids": null }, "0"]]),
        ),
        (
            "Email/query de 50 puis Email/get métadonnées, un dossier",
            json!([
                ["Email/query", { "accountId": account, "filter": { "inMailbox": key(&inbox) }, "limit": 50 }, "0"],
                ["Email/get", { "accountId": account, "#ids": { "resultOf": "0", "name": "Email/query", "path": "/ids" }, "properties": light }, "1"]
            ]),
        ),
        (
            "Email/query de 50 fils puis Email/get métadonnées, un dossier",
            json!([
                ["Email/query", { "accountId": account, "filter": { "inMailbox": key(&inbox) }, "limit": 50, "collapseThreads": true, "calculateTotal": true }, "0"],
                ["Email/get", { "accountId": account, "#ids": { "resultOf": "0", "name": "Email/query", "path": "/ids" }, "properties": light }, "1"]
            ]),
        ),
        (
            "Email/query de 50 puis Email/get métadonnées, tout le compte",
            json!([
                ["Email/query", { "accountId": account, "limit": 50 }, "0"],
                ["Email/get", { "accountId": account, "#ids": { "resultOf": "0", "name": "Email/query", "path": "/ids" }, "properties": light }, "1"]
            ]),
        ),
        (
            "Email/query de 50, non lus d'un dossier",
            json!([["Email/query", { "accountId": account, "filter": { "inMailbox": key(&inbox), "notKeyword": "$seen" }, "limit": 50 }, "0"]]),
        ),
        (
            "Email/query de 50, un mot-clé dans le fil",
            json!([["Email/query", { "accountId": account, "filter": { "someInThreadHaveKeyword": "$seen" }, "limit": 50 }, "0"]]),
        ),
        (
            "Email/query de 50, texte rare (un message)",
            json!([["Email/query", { "accountId": account, "filter": { "text": "4321" }, "limit": 50 }, "0"]]),
        ),
        (
            "Email/queryChanges de 100 drapeaux",
            json!([["Email/queryChanges", { "accountId": account, "sinceQueryState": since }, "0"]]),
        ),
        // La même liste tenue à jour, puis relancée
        (
            "Email/queryChanges de 100 drapeaux, liste filtrée",
            json!([["Email/queryChanges", { "accountId": account, "filter": recent, "sinceQueryState": since }, "0"]]),
        ),
        (
            "Email/query de la même liste",
            json!([["Email/query", { "accountId": account, "filter": recent, "limit": 50 }, "0"]]),
        ),
        (
            "Email/query de 50 autour d'une ancre, au milieu du dossier",
            json!([["Email/query", { "accountId": account, "filter": { "inMailbox": key(&inbox) },
                "anchor": emails[messages / 2].email, "anchorOffset": -25, "limit": 50 }, "0"]]),
        ),
        (
            "Mailbox/query de 96 dossiers en arbre",
            json!([["Mailbox/query", { "accountId": account, "sortAsTree": true }, "0"]]),
        ),
        (
            "SearchSnippet/get de 50",
            json!([["SearchSnippet/get", { "accountId": account, "emailIds": page(1), "filter": { "body": "ligne" } }, "0"]]),
        ),
        (
            "Thread/get de 50",
            json!([
                ["Email/get", { "accountId": account, "ids": page(1), "properties": ["threadId"] }, "0"],
                ["Thread/get", { "accountId": account, "#ids": { "resultOf": "0", "name": "Email/get", "path": "/list/*/threadId" } }, "1"]
            ]),
        ),
    ] {
        let times = measure(100, 200, |_| api(calls.clone())).await;
        println!("{name} : {times:?} ms");
    }
    for (name, query) in [
        (
            "Email/query, compte entier trié par sujet",
            json!({ "sort": [{ "property": "subject" }], "limit": 50 }),
        ),
        (
            "Email/query, texte présent partout",
            json!({ "filter": { "text": "ligne" }, "limit": 50 }),
        ),
        (
            "Email/query, tous les fils du compte",
            json!({ "collapseThreads": true, "calculateTotal": true, "limit": 50 }),
        ),
    ] {
        let mut query = query;
        query["accountId"] = json!(account);
        let times = measure(10, 200, |_| api(json!([["Email/query", query, "0"]]))).await;
        println!("{name} : {times:?} ms");
    }
    host.stop().await;
}
