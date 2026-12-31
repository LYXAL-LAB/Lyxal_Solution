// SPDX-License-Identifier: AGPL-3.0-only

//! DAV dans l'hôte (lot 15 de `lyxal_dav`, sous-lot 15b) : réglages, HTTP clair, connexion par
//! mot de passe d'application et refus identiques, adresses fixes, limites par compte, budget
//! mémoire, client lent, arrêt, journal sans donnée personnelle, écoute partagée avec les
//! politiques MTA-STS (HTTP/1.1 et HTTP/2).

use std::net::SocketAddr;
use std::sync::Arc;
use std::time::{Duration, Instant};

use axum::body::Body;
use axum::http::{Request, StatusCode};
use base64::Engine;
use hyper_util::rt::{TokioExecutor, TokioIo};
use lyxal_dav::webdav::METHODS;
use lyxal_dav::xml::{XmlName, XmlNamespace};
use lyxal_groupware::config::GroupwareConfig;
use lyxal_groupware::dav::DavService;
use lyxal_groupware::net::certificates::Certificates;
use lyxal_groupware::net::https::HttpsSockets;
use lyxal_groupware::runtime::Started;
use lyxal_host::database::Database;
use surrealdb::engine::any::Any;
use surrealdb::types::RecordId;
use surrealdb::Surreal;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

use crate::dav_store::{path, MemoryStore, Node, NodeKind};
use crate::mail_service::{test_master_key, MASTER_KEY_VAR};
use crate::mta_sts::MTA_STS;
use crate::submission::{people, run, value, Passwords, Stream, APPLICATION_KEY_VAR, JEAN_LOGIN};
use crate::support::{capture_logs_at, database, eventually, toml, try_config, TestCertificates};
use crate::two_hosts::remote;

pub(crate) const HOST: &str = "dav.example.test";
pub(crate) const DAV: &str = "[dav]\nenabled = true\nbind = [\"127.0.0.1:0\"]\nredirect_bind = [\"127.0.0.2:0\"]\nhost = \"dav.example.test\"\n";
const PROPFIND: &str = "<propfind xmlns=\"DAV:\"><prop><current-user-principal/><resourcetype/><inconnue/></prop></propfind>";

pub(crate) fn configured(name: &str, extra: &str) -> GroupwareConfig {
    let key = test_master_key();
    std::env::set_var(APPLICATION_KEY_VAR, &key);
    std::env::set_var(MASTER_KEY_VAR, &key);
    let directory = tempfile::tempdir().expect("tempdir");
    std::fs::write(
        directory.path().join("default.toml"),
        toml(
            name,
            &format!("[crypto]\napplication_key_id = \"app-1\"\n[secrets]\nmaster_key_id = \"vault-1\"\n{extra}"),
        ),
    )
    .expect("default.toml");
    let mut variables = config::Map::new();
    variables.insert(MASTER_KEY_VAR.to_string(), key.clone());
    variables.insert(APPLICATION_KEY_VAR.to_string(), key);
    GroupwareConfig::load_with_environment(directory.path(), Some(variables)).expect("valide")
}

/// Service d'essai : agendas en mémoire sous la permission de la boîte aux lettres.
fn calendars(store: &Arc<MemoryStore>) -> DavService {
    let store = store.clone();
    DavService {
        import: None,
        feeds: None,
        store: Arc::new(move |_, _| store.clone()),
        segment: "calendars",
        permission: "mail.mailbox.access",
        capabilities: &["calendar-access"],
        home: XmlName::new(XmlNamespace::CalDav, "calendar-home-set"),
    }
}

/// Hôte démarré, ses adresses et ses mots de passe d'essai.
struct Host {
    started: Started,
    client: Surreal<Any>,
    passwords: Passwords,
    https: SocketAddr,
    clear: SocketAddr,
    identity: String,
    store: Arc<MemoryStore>,
    /// Dossier personnel d'agendas.
    home: String,
}

impl Host {
    async fn start(name: &str, extra: &str) -> Self {
        Self::start_on(database(name).await.into(), name, extra).await
    }

    async fn start_on(database: Database, name: &str, extra: &str) -> Self {
        let client = database.fixed().clone();
        let certificates = TestCertificates::new();
        let config = configured(name, &format!("{}{extra}", certificates.tls_section()));
        let sockets = HttpsSockets::bind(&config).expect("liaison");
        let https = sockets.dav_addrs()[0];
        let clear = sockets.redirect_addrs()[0];
        let store = Arc::new(MemoryStore::new());
        let started = lyxal_groupware::runtime::start_with_dav(
            &config,
            &database,
            Vec::new(),
            sockets,
            Certificates::load(&config.tls).expect("certificats"),
            vec![calendars(&store)],
        )
        .await
        .expect("démarrage");
        let passwords = people(&client, &started, &config).await;
        let identity: String = value(
            &client,
            "SELECT VALUE record::id(identity) FROM ONLY auth_session:jean",
        )
        .await;
        let home = format!("/dav/alpha/calendars/{identity}/");
        store.add(&home, Node::new(NodeKind::Folder));
        let agenda = Node::new(NodeKind::Calendar { id: 1 }).named("Travail");
        store.add(&format!("{home}pro/"), agenda);
        Self {
            store,
            home,
            started,
            client,
            passwords,
            https,
            clear,
            identity,
        }
    }

    async fn stop(self) {
        self.started.runtime.stop_all().await.expect("arrêt");
        self.started.mail.close();
    }

    fn memory(&self) -> u64 {
        self.started.mail.snapshot().memory.used_bytes
    }

    fn metric(&self, name: &str) -> u64 {
        let https = self.started.mail.snapshot().https.expect("écoute HTTPS");
        let dav = https.dav.expect("DAV");
        dav.get(name).copied().unwrap_or_default()
    }

    /// Requête sur une connexion neuve, avec le mot de passe `password` de jean.
    async fn request(&self, method: &str, path: &str, headers: &str, body: &str) -> Reply {
        let headers = format!("{}{headers}", basic(JEAN_LOGIN, &self.passwords.dav));
        let mut connection = Connection::open(self.https, HOST).await;
        connection.send(method, path, &headers, body).await;
        connection.reply().await
    }

    fn principal(&self) -> String {
        format!("/dav/alpha/principals/{}/", self.identity)
    }
}

pub(crate) fn basic(username: &str, password: &str) -> String {
    let encoded =
        base64::engine::general_purpose::STANDARD.encode(format!("{username}:{password}"));
    format!("Authorization: Basic {encoded}\r\n")
}

/// Connexion TLS à `address` pour le nom `sni`, en proposant `alpn`.
pub(crate) async fn tls(address: SocketAddr, sni: &str, alpn: &[&[u8]]) -> impl Stream + 'static {
    let config = lyxal_crypto::tls_client_config(&lyxal_crypto::TlsClientOptions {
        verification: lyxal_crypto::TlsServerVerification::Opportunistic,
        ..lyxal_crypto::TlsClientOptions::default()
    })
    .expect("configuration TLS du client");
    let mut config = (*config).clone();
    config.alpn_protocols = alpn.iter().map(|name| name.to_vec()).collect();
    let name = lyxal_crypto::rustls::pki_types::ServerName::try_from(sni.to_string()).expect("nom");
    let tcp = TcpStream::connect(address).await.expect("connexion");
    let stream = tokio_rustls::TlsConnector::from(Arc::new(config))
        .connect(name, tcp)
        .await
        .expect("poignée de main");
    if let Some(first) = alpn.first() {
        assert_eq!(stream.get_ref().1.alpn_protocol(), Some(*first));
    }
    stream
}

pub(crate) struct Reply {
    pub(crate) status: u16,
    /// En-têtes en minuscules, sans `date`.
    pub(crate) head: String,
    pub(crate) body: String,
}

impl Reply {
    pub(crate) fn header(&self, name: &str) -> Option<&str> {
        self.head
            .lines()
            .find_map(|line| line.strip_prefix(name)?.strip_prefix(": "))
    }
}

/// Connexion HTTP/1.1.
pub(crate) struct Connection(pub(crate) Box<dyn Stream>);

impl Connection {
    pub(crate) async fn open(address: SocketAddr, sni: &str) -> Self {
        Self(Box::new(tls(address, sni, &[]).await))
    }

    pub(crate) async fn send(&mut self, method: &str, path: &str, headers: &str, body: &str) {
        let request = format!(
            "{method} {path} HTTP/1.1\r\nHost: {HOST}\r\nContent-Length: {}\r\n{headers}\r\n{body}",
            body.len()
        );
        self.0.write_all(request.as_bytes()).await.expect("envoi");
        self.0.flush().await.expect("envoi");
    }

    /// Annonce un corps de `length` octets sans l'envoyer.
    pub(crate) async fn announce(
        &mut self,
        method: &str,
        path: &str,
        headers: &str,
        length: usize,
    ) {
        let head = format!(
            "{method} {path} HTTP/1.1\r\nHost: {HOST}\r\nContent-Length: {length}\r\n{headers}\r\n"
        );
        self.0.write_all(head.as_bytes()).await.expect("envoi");
        self.0.flush().await.expect("envoi");
    }

    /// Réponse entière ; un corps par morceaux est réuni.
    pub(crate) async fn reply(&mut self) -> Reply {
        let mut reply = self.head().await;
        let mut body = Vec::new();
        if let Some(length) = reply.header("content-length") {
            body.resize(length.parse().unwrap(), 0);
            self.0.read_exact(&mut body).await.expect("corps");
        } else if reply.header("transfer-encoding") == Some("chunked") {
            while let Some(chunk) = self.chunk().await {
                body.extend_from_slice(&chunk);
            }
        }
        reply.body = String::from_utf8(body).expect("corps");
        reply
    }

    /// Statut et en-têtes d'une réponse, son corps laissé à lire.
    pub(crate) async fn head(&mut self) -> Reply {
        let mut head = Vec::new();
        while !head.ends_with(b"\r\n\r\n") {
            head.push(self.0.read_u8().await.expect("réponse"));
        }
        let text = String::from_utf8(head).expect("en-têtes");
        let status = text.split(' ').nth(1).expect("statut").parse().unwrap();
        let head: String = text
            .lines()
            .skip(1)
            .filter(|line| !line.is_empty() && !line.starts_with("date:"))
            .map(|line| format!("{line}\n"))
            .collect();
        Reply {
            status,
            head,
            body: String::new(),
        }
    }

    /// Morceau suivant ; `None` au dernier.
    pub(crate) async fn chunk(&mut self) -> Option<Vec<u8>> {
        let mut line = Vec::new();
        while !line.ends_with(b"\r\n") {
            line.push(self.0.read_u8().await.expect("taille"));
        }
        let size = std::str::from_utf8(&line).unwrap().trim();
        let mut chunk = vec![0; usize::from_str_radix(size, 16).unwrap() + 2];
        self.0.read_exact(&mut chunk).await.expect("morceau");
        chunk.truncate(chunk.len() - 2);
        (!chunk.is_empty()).then_some(chunk)
    }

    /// Vrai si le serveur a fermé la connexion.
    pub(crate) async fn closed(&mut self) -> bool {
        let read = tokio::time::timeout(Duration::from_secs(5), self.0.read_u8()).await;
        read.is_ok_and(|read| read.is_err())
    }
}

#[test]
fn the_dav_section_is_validated() {
    let certificates = TestCertificates::new();
    let tls = certificates.tls_section();
    let ok = try_config(&toml("dav_ok", &format!("{tls}{DAV}"))).expect("valide");
    assert_eq!(ok.dav.requests_per_minute_per_account, 600);
    assert_eq!(ok.dav.concurrent_requests_per_account, 8);
    assert!(!try_config(&toml("dav_off", "")).unwrap().dav.enabled);

    // Adresse commune avec [mta_sts] : permise, avec les mêmes répartiteurs
    let shared = |extra: &str| {
        let text = format!(
            "{tls}{}{DAV}{extra}",
            MTA_STS.replace("127.0.0.1:0", "127.0.0.1:8443")
        );
        try_config(&toml(
            "dav_shared",
            &text.replace("bind = [\"127.0.0.1:0\"]", "bind = [\"127.0.0.1:8443\"]"),
        ))
    };
    shared("").expect("adresse commune");

    for (field, extra) in [
        ("dav.enabled", DAV.to_string()),
        (
            "dav.bind",
            format!("{tls}[dav]\nenabled = true\nhost = \"a.test\"\n"),
        ),
        ("dav.host", format!("{tls}{}", DAV.replace(HOST, "seul"))),
        (
            "dav.host",
            format!("{tls}{}", DAV.replace(HOST, "mta-sts.a.test")),
        ),
        (
            "dav.requests_per_minute_per_account",
            format!("{tls}{DAV}requests_per_minute_per_account = 0\n"),
        ),
        (
            "dav.concurrent_requests_per_account",
            format!("{tls}{DAV}concurrent_requests_per_account = 0\n"),
        ),
        (
            "dav.redirect_bind",
            format!(
                "{tls}{}",
                DAV.replace("127.0.0.1:0", "127.0.0.1:8443")
                    .replace("127.0.0.2:0", "127.0.0.1:8443")
            ),
        ),
    ] {
        let error = try_config(&toml("dav_bad", &extra)).expect_err(field);
        assert!(error.to_string().contains(field), "{field} : {error}");
        assert_eq!(error.code(), "GROUPWARE_CONFIGURATION_INVALID");
    }
    let error = shared("proxy_networks = [\"10.0.0.0/8\"]\n").expect_err("répartiteurs");
    assert!(error.to_string().contains("dav.proxy_networks"), "{error}");
}

#[tokio::test]
async fn dav_requires_the_application_key() {
    let certificates = TestCertificates::new();
    let config = try_config(&toml(
        "dav_key",
        &format!("{}{DAV}", certificates.tls_section()),
    ))
    .unwrap();
    let client = database("dav_key").await;
    let error = lyxal_groupware::runtime::start(
        &config,
        &client.into(),
        Vec::new(),
        HttpsSockets::bind(&config).unwrap(),
        Certificates::load(&config.tls).unwrap(),
    )
    .await
    .err()
    .expect("démarrage refusé");
    assert_eq!(error.code(), "GROUPWARE_APPLICATION_KEY_MISSING");
}

#[tokio::test]
async fn a_person_signs_in_and_finds_their_addresses() {
    let host = Host::start("dav_person", DAV).await;
    let (logs, _guard) = capture_logs_at(tracing::Level::DEBUG);

    // HTTP clair : découverte renvoyée en HTTPS, rien d'autre, aucun mot de passe demandé
    for (path, status) in [
        ("/.well-known/caldav", 301),
        ("/.well-known/carddav", 301),
        ("/dav/", 403),
        ("/", 403),
    ] {
        let tcp = TcpStream::connect(host.clear).await.unwrap();
        let mut connection = Connection(Box::new(tcp));
        let password = basic(JEAN_LOGIN, &host.passwords.dav);
        connection.send("PROPFIND", path, &password, "").await;
        let reply = connection.reply().await;
        assert_eq!(reply.status, status, "{path}");
        assert_eq!(reply.header("www-authenticate"), None);
        let moved = (status == 301).then_some("https://dav.example.test/dav/");
        assert_eq!(reply.header("location"), moved);
    }

    // Sans mot de passe : découverte et OPTIONS, puis 401 sans fermer la connexion
    let mut connection = Connection::open(host.https, HOST).await;
    connection
        .send("PROPFIND", "/.well-known/caldav", "", "")
        .await;
    let reply = connection.reply().await;
    assert_eq!(
        (reply.status, reply.header("location")),
        (301, Some("/dav/"))
    );
    connection.send("OPTIONS", "/dav/", "", "").await;
    let reply = connection.reply().await;
    assert_eq!((reply.status, reply.body.as_str()), (200, ""));
    assert_eq!(
        reply.header("dav"),
        Some("1, 3, access-control, calendar-access")
    );
    assert_eq!(reply.header("allow"), Some(METHODS));
    connection
        .send("PROPFIND", "/dav/", "Depth: 0\r\n", "")
        .await;
    let reply = connection.reply().await;
    assert_eq!(reply.status, 401);
    assert_eq!(
        reply.header("www-authenticate"),
        Some("Basic realm=\"Lyxal\", charset=\"UTF-8\"")
    );

    // Même connexion, avec le mot de passe
    let password = basic(JEAN_LOGIN, &host.passwords.dav);
    connection
        .send(
            "PROPFIND",
            "/dav/",
            &format!("{password}Depth: 0\r\n"),
            PROPFIND,
        )
        .await;
    let reply = connection.reply().await;
    assert_eq!(reply.status, 207, "{}", reply.body);
    assert_eq!(
        reply.header("dav"),
        Some("1, 3, access-control, calendar-access")
    );
    assert_eq!(
        reply.header("content-type"),
        Some("application/xml; charset=utf-8")
    );
    assert!(
        reply.body.contains(&format!(
            "<d:current-user-principal><d:href>{}</d:href></d:current-user-principal>",
            host.principal()
        )),
        "{}",
        reply.body
    );
    assert!(reply.body.contains("HTTP/1.1 404 Not Found"));

    // Personne : dossier personnel du service ; `return=minimal` tait les propriétés absentes
    let body = "<propfind xmlns=\"DAV:\"><prop><resourcetype/><principal-URL/><current-user-privilege-set/><supported-report-set/><C:calendar-home-set xmlns:C=\"urn:ietf:params:xml:ns:caldav\"/><displayname/></prop></propfind>";
    let minimal = "Depth: 1\r\nPrefer: return=minimal\r\n";
    let reply = host
        .request("PROPFIND", &host.principal(), minimal, body)
        .await;
    assert_eq!(reply.status, 207);
    assert_eq!(reply.header("preference-applied"), Some("return=minimal"));
    let home = host.home.clone();
    for text in [
        "<d:resourcetype><d:principal/></d:resourcetype>".to_string(),
        format!("<cal:calendar-home-set><d:href>{home}</d:href></cal:calendar-home-set>"),
        "<d:privilege><d:read/></d:privilege>".to_string(),
        "<d:supported-report-set><d:supported-report><d:report><d:expand-property/>".to_string(),
    ] {
        assert!(reply.body.contains(&text), "{text}\n{}", reply.body);
    }
    assert!(!reply.body.contains("404"), "{}", reply.body);
    // `allprop` et `propname`
    let reply = host.request("PROPFIND", &home, "Depth: 0\r\n", "").await;
    assert!(reply
        .body
        .contains("<d:resourcetype><d:collection/></d:resourcetype>"));
    let names = "<propfind xmlns=\"DAV:\"><propname/></propfind>";
    let reply = host.request("PROPFIND", &home, "Depth: 0\r\n", names).await;
    assert!(
        reply.body.contains("<d:supported-report-set/>"),
        "{}",
        reply.body
    );

    // Autre personne, autre organisation, service non inscrit, adresse inconnue ou illisible :
    // une seule réponse
    let paul: String = value(
        &host.client,
        "SELECT VALUE record::id(identity) FROM ONLY auth_credential_identifier WHERE value = 'paul@exemple.fr' LIMIT 1",
    )
    .await;
    let mut absent = Vec::new();
    for path in [
        format!("/dav/alpha/principals/{paul}/"),
        format!("/dav/beta/principals/{}/", host.identity),
        format!("/dav/alpha/contacts/{}/", host.identity),
        "/dav/alpha/principals/personne/".to_string(),
        "/dav/alpha/".to_string(),
        "/".to_string(),
        "/dav/?a=1".to_string(),
        "/dav/%2e%2e/".to_string(),
    ] {
        let reply = host
            .request("PROPFIND", &path, "Depth: 0\r\n", PROPFIND)
            .await;
        absent.push((reply.status, reply.head, reply.body));
    }
    assert_eq!(absent[0].0, 404);
    assert!(absent.iter().all(|reply| *reply == absent[0]), "{absent:?}");

    // Refus de la norme
    let report = "<sync-collection xmlns=\"DAV:\"><sync-token/><sync-level>1</sync-level><prop/></sync-collection>";
    for (method, headers, body, status, text) in [
        ("PROPFIND", "", PROPFIND, 403, "propfind-finite-depth"),
        (
            "PROPFIND",
            "Depth: infinity\r\n",
            PROPFIND,
            403,
            "propfind-finite-depth",
        ),
        ("PROPFIND", "Depth: 2\r\n", PROPFIND, 400, ""),
        ("PROPFIND", "Depth: 0\r\n", "<propfind", 400, ""),
        ("PROPFIND", "Depth: 0\r\n", "<a/>", 400, ""),
        ("REPORT", "", report, 403, "supported-report"),
        ("REPORT", "", "<", 400, ""),
        ("LOCK", "", "", 405, ""),
        ("GET", "", "", 405, ""),
        ("ACL", "", "<illisible", 403, ""),
    ] {
        let reply = host.request(method, &home, headers, body).await;
        assert_eq!(reply.status, status, "{method} {headers}");
        assert!(reply.body.contains(text), "{method} : {}", reply.body);
        assert_eq!(
            reply.header("allow").is_some(),
            status == 405,
            "{method} {}",
            reply.head
        );
    }

    // Mot de passe révoqué : refusé à la requête suivante, sur une connexion restée ouverte
    drop(connection);
    let mut connection = Connection::open(host.https, HOST).await;
    let headers = format!("{password}Depth: 0\r\n");
    connection.send("PROPFIND", "/dav/", &headers, "").await;
    assert_eq!(connection.reply().await.status, 207);
    run(
        &host.client,
        "LET $app = (SELECT VALUE id FROM ONLY auth_app_password WHERE name = 'Agendas' LIMIT 1);
         LET $revoked = fn::auth_app_password_revoke({ session: 'auth_session:jean', app_password: <string> $app });
         IF !$revoked.ok { THROW $revoked.error.code; };",
    )
    .await;
    connection.send("PROPFIND", "/dav/", &headers, "").await;
    assert_eq!(connection.reply().await.status, 401);
    assert!(connection.closed().await);

    // Mémoire rendue après chaque issue
    drop(connection);
    eventually("budget rendu", || host.memory() == 0).await;
    let identity = host.identity.clone();
    let passwords = [host.passwords.dav.clone()];
    host.stop().await;

    // Journal relu au niveau le plus bavard : ni adresse, ni compte, ni organisation, ni mot de
    // passe, ni adresse IP entière du client
    let logs = logs.text();
    assert!(logs.contains("requête DAV"), "{logs}");
    let dav: Vec<_> = logs
        .lines()
        .filter(|line| line.contains("requête DAV") || line.contains("lyxal_groupware"))
        .collect();
    let encoded = password.trim().rsplit(' ').next().unwrap();
    for secret in [
        &identity,
        &paul,
        &passwords[0],
        JEAN_LOGIN,
        encoded,
        "/dav/alpha",
    ] {
        assert!(!dav.iter().any(|line| line.contains(secret)), "{secret}");
    }
    let clients: Vec<_> = logs
        .lines()
        .filter(|line| line.contains("connexion") && line.contains("127.0.0.1"))
        .collect();
    assert!(clients.is_empty(), "{clients:?}");
}

#[tokio::test]
async fn every_refused_sign_in_has_the_same_answer() {
    let host = Host::start("dav_refused", DAV).await;
    let passwords = &host.passwords;
    let wrong = "abcde-fghjk-mnpqr-stvwx";
    let mut replies = Vec::new();
    for (name, username, password) in [
        ("mauvais mot de passe", JEAN_LOGIN, wrong),
        ("compte inconnu", "personne@exemple.fr", wrong),
        (
            "mot de passe d'un autre compte",
            "paul@exemple.fr",
            &passwords.dav,
        ),
        ("mauvais protocole", JEAN_LOGIN, &passwords.read_only),
        ("aucun droit", JEAN_LOGIN, &passwords.dav_send),
        ("mal formé", JEAN_LOGIN, "court"),
        ("vide", JEAN_LOGIN, ""),
    ] {
        let mut connection = Connection::open(host.https, HOST).await;
        let headers = format!("{}Depth: 0\r\n", basic(username, password));
        connection.send("PROPFIND", "/dav/", &headers, "").await;
        let reply = connection.reply().await;
        // Chaque essai coûte une connexion
        assert!(connection.closed().await, "{name}");
        replies.push((name, reply.status, reply.head, reply.body));
    }
    // Adresse verrouillée après trop d'échecs, mot de passe juste compris
    for _ in 0..40 {
        if host.metric("logins.locked") > 0 {
            break;
        }
        let mut connection = Connection::open(host.https, HOST).await;
        let headers = basic(JEAN_LOGIN, wrong);
        connection.send("PROPFIND", "/dav/", &headers, "").await;
        connection.reply().await;
    }
    let mut connection = Connection::open(host.https, HOST).await;
    let headers = basic(JEAN_LOGIN, &passwords.dav);
    connection.send("PROPFIND", "/dav/", &headers, "").await;
    let reply = connection.reply().await;
    replies.push(("adresse verrouillée", reply.status, reply.head, reply.body));
    assert!(host.metric("logins.locked") > 0);

    let first = &replies[0];
    assert_eq!(first.1, 401);
    for reply in &replies {
        assert_eq!(
            (&reply.1, &reply.2, &reply.3),
            (&first.1, &first.2, &first.3),
            "{}",
            reply.0
        );
    }
    assert_eq!(host.metric("logins.forbidden"), 2);
    eventually("budget rendu", || host.memory() == 0).await;
    host.stop().await;
}

#[tokio::test]
async fn requests_are_bounded_per_account_and_by_memory() {
    let limits = "requests_per_minute_per_account = 20\nconcurrent_requests_per_account = 2\n";
    let host = Host::start("dav_bounds", &format!("{DAV}{limits}")).await;
    let password = basic(JEAN_LOGIN, &host.passwords.dav);

    // Corps annoncé trop grand : refusé sans être lu
    let mut connection = Connection::open(host.https, HOST).await;
    let head = format!(
        "PROPFIND /dav/ HTTP/1.1\r\nHost: {HOST}\r\n{password}Depth: 0\r\nContent-Length: 1048577\r\n\r\n"
    );
    connection.0.write_all(head.as_bytes()).await.unwrap();
    assert_eq!(connection.reply().await.status, 413);
    // Sans longueur annoncée : refusé en cours de lecture
    let mut connection = Connection::open(host.https, HOST).await;
    let head = head.replace("Content-Length: 1048577", "Transfer-Encoding: chunked");
    connection.0.write_all(head.as_bytes()).await.unwrap();
    let chunk = format!("10000\r\n{}\r\n", " ".repeat(0x10000));
    for _ in 0..17 {
        if connection.0.write_all(chunk.as_bytes()).await.is_err() {
            break;
        }
    }
    assert_eq!(connection.reply().await.status, 413);
    drop(connection);
    eventually("budget rendu", || host.memory() == 0).await;

    // Deux requêtes dont le corps traîne : la mémoire est réservée avant leur lecture, et la
    // troisième du compte est refusée
    let mut slow = Vec::new();
    for _ in 0..2 {
        let mut connection = Connection::open(host.https, HOST).await;
        let head = format!(
            "PROPFIND /dav/ HTTP/1.1\r\nHost: {HOST}\r\n{password}Depth: 0\r\nContent-Length: 1000000\r\n\r\n"
        );
        connection.0.write_all(head.as_bytes()).await.unwrap();
        slow.push(connection);
    }
    eventually("mémoire réservée", || host.memory() > 2 * 20_000_000).await;
    let reply = host.request("PROPFIND", "/dav/", "Depth: 0\r\n", "").await;
    assert_eq!(
        (reply.status, reply.header("retry-after")),
        (429, Some("1"))
    );
    assert_eq!(host.metric("limited.concurrent"), 1);
    drop(slow);
    eventually("requêtes abandonnées", || host.memory() == 0).await;

    // Cadence : le compte est tenu d'une requête et d'une connexion à l'autre
    let mut limited = None;
    for _ in 0..20 {
        let reply = host.request("PROPFIND", "/dav/", "Depth: 0\r\n", "").await;
        if reply.status == 429 {
            limited = reply.header("retry-after").map(str::to_string);
            break;
        }
        assert_eq!(reply.status, 207);
    }
    let seconds: u64 = limited.expect("cadence").parse().unwrap();
    assert!((1..=60).contains(&seconds), "{seconds}");
    host.stop().await;
}

/// Remplit l'agenda de jean.
fn fill(host: &Host, count: usize) {
    for index in 0..count {
        let address = format!("{}pro/{index}.ics", host.home);
        host.store.add_object(&address, "BEGIN:VCALENDAR\r\n");
    }
}

/// Client HTTP/2 dont la fenêtre de réception est de 64 Kio : la réponse s'arrête dès qu'il ne
/// lit plus, sans dépendre des tampons du système.
pub(crate) async fn h2_client(
    address: SocketAddr,
    sni: &str,
) -> (
    hyper::client::conn::http2::SendRequest<Body>,
    tokio::task::JoinHandle<Result<(), hyper::Error>>,
) {
    let stream = tls(address, sni, &[b"h2"]).await;
    let (sender, connection) = hyper::client::conn::http2::Builder::new(TokioExecutor::new())
        .initial_stream_window_size(65_535)
        .initial_connection_window_size(65_535)
        .handshake(TokioIo::new(stream))
        .await
        .expect("HTTP/2");
    (sender, tokio::spawn(connection))
}

#[tokio::test]
async fn a_large_answer_follows_a_slow_client_and_ends_with_the_node() {
    let host = Host::start("dav_slow", DAV).await;
    fill(&host, 3_000);
    let agenda = format!("{}pro/", host.home);
    let answered = "requests.PROPFIND.collection.207";

    // Entière pour un client qui lit
    let reply = host.request("PROPFIND", &agenda, "Depth: 1\r\n", "").await;
    assert_eq!(reply.status, 207);
    assert_eq!(reply.header("transfer-encoding"), Some("chunked"));
    assert!(reply.body.len() > 800_000);
    assert!(reply.body.ends_with("</d:multistatus>"));
    eventually("budget rendu", || host.memory() == 0).await;
    assert_eq!((host.metric(answered), host.metric("interrupted")), (1, 0));

    // Client qui ne lit pas : la réponse attend, sa mémoire reste comptée
    let password = basic(JEAN_LOGIN, &host.passwords.dav);
    let password = password.trim().split_once(": ").unwrap().1.to_string();
    let request = || {
        Request::builder()
            .method("PROPFIND")
            .uri(format!("https://{HOST}{agenda}"))
            .header("authorization", &password)
            .header("depth", "1")
            .body(Body::empty())
            .unwrap()
    };
    let (mut sender, connection) = h2_client(host.https, HOST).await;
    let stalled = sender.send_request(request()).await.expect("réponse");
    assert_eq!(stalled.status(), StatusCode::MULTI_STATUS);
    tokio::time::sleep(Duration::from_millis(500)).await;
    assert_eq!(host.metric(answered), 1);
    assert!(host.memory() > 200_000);
    // Il part : tout est rendu, la réponse est comptée comme coupée
    connection.abort();
    drop((sender, stalled));
    eventually("budget rendu", || host.memory() == 0).await;
    assert_eq!((host.metric(answered), host.metric("interrupted")), (2, 1));

    // Arrêt pendant une réponse : le client qui reprend sa lecture la reçoit entière
    let (mut sender, _connection) = h2_client(host.https, HOST).await;
    let slow = sender.send_request(request()).await.expect("réponse");
    let runtime = host.started.runtime.clone();
    let (stopped, text) = tokio::join!(runtime.stop_all(), async {
        tokio::time::sleep(Duration::from_millis(500)).await;
        axum::body::to_bytes(Body::new(slow.into_body()), 2 << 20)
            .await
            .expect("fin de la réponse")
    });
    stopped.expect("arrêt");
    assert!(text.ends_with(b"</d:multistatus>"));
    host.started.mail.close();
}

/// Écritures, lectures, synchronisation et refus à travers l'hôte, en-têtes compris.
#[tokio::test]
async fn an_agenda_is_written_read_and_hidden() {
    let host = Host::start("dav_agenda", DAV).await;
    let home = &host.home;
    let event = "BEGIN:VCALENDAR\r\nEND:VCALENDAR\r\n";
    let address = format!("{home}pro/a.ics");
    let new = "If-None-Match: *\r\n";
    let reply = host.request("PUT", &address, new, event).await;
    assert_eq!(
        (reply.status, reply.header("content-length")),
        (201, Some("0"))
    );
    let tag = reply.header("etag").expect("ETag").to_string();
    assert_eq!(host.request("PUT", &address, new, event).await.status, 412);
    let reply = host.request("GET", &address, "", "").await;
    assert_eq!((reply.status, reply.body.as_str()), (200, event));
    let (length, kind) = ("32", "text/calendar; charset=utf-8");
    for (name, value) in [
        ("etag", tag.as_str()),
        ("content-length", length),
        ("content-type", kind),
        ("x-content-type-options", "nosniff"),
        ("cache-control", "private, no-cache"),
    ] {
        assert_eq!(reply.header(name), Some(value), "{name}");
    }
    // `HEAD` : les mêmes en-têtes, sans corps
    let mut connection = Connection::open(host.https, HOST).await;
    let password = basic(JEAN_LOGIN, &host.passwords.dav);
    connection.send("HEAD", &address, &password, "").await;
    let mut head = vec![0; 600];
    let read = connection.0.read(&mut head).await.unwrap();
    drop(connection);
    let head = String::from_utf8(head[..read].to_vec()).unwrap();
    assert!(
        head.starts_with("HTTP/1.1 200 ") && head.ends_with("\r\n\r\n"),
        "{head}"
    );
    assert!(head.contains("content-length: 32\r\n"), "{head}");
    let unchanged = format!("If-None-Match: {tag}\r\n");
    assert_eq!(
        host.request("GET", &address, &unchanged, "").await.status,
        304
    );

    let sync = "<sync-collection xmlns=\"DAV:\"><sync-token/><sync-level>1</sync-level><prop><getetag/></prop></sync-collection>";
    let reply = host
        .request("REPORT", &format!("{home}pro/"), "", sync)
        .await;
    assert_eq!(reply.status, 207);
    let token = format!("<d:sync-token>https://{HOST}/ns/sync/1-");
    assert!(
        reply.body.contains(&token) && reply.body.contains(&address),
        "{}",
        reply.body
    );
    assert_eq!(
        host.request("MKCOL", &format!("{home}n/"), "", "")
            .await
            .status,
        201
    );
    let xml = "Content-Type: text/plain\r\n";
    assert_eq!(
        host.request("MKCOL", &format!("{home}m/"), xml, "a")
            .await
            .status,
        415
    );
    let to = format!("Destination: https://{HOST}{home}n/b.ics\r\n");
    assert_eq!(host.request("MOVE", &address, &to, "").await.status, 201);
    let elsewhere = "Destination: https://autre.test/a\r\n";
    assert_eq!(
        host.request("COPY", &address, elsewhere, "").await.status,
        502
    );

    // Adresses fixes : rien ne s'y écrit, et la personne n'y voit qu'elle-même
    let principal = host.principal();
    let reply = host
        .request("PROPFIND", "/dav/alpha/principals/", "Depth: 1\r\n", "")
        .await;
    assert_eq!(reply.body.matches("<d:response>").count(), 2);
    assert!(reply.body.contains(&principal));
    let update = "<propertyupdate xmlns=\"DAV:\"><set><prop><displayname>x</displayname></prop></set></propertyupdate>";
    let out = format!("Destination: {principal}\r\n");
    for (method, path, headers, body, status) in [
        ("PUT", principal.as_str(), "", event, 403),
        ("DELETE", &principal, "", "", 403),
        ("DELETE", "/dav/", "", "", 403),
        ("PROPPATCH", &principal, "", update, 403),
        ("MKCOL", "/dav/alpha/", "", "", 403),
        ("MKCOL", "/dav/beta/x/", "", "", 409),
        ("MKCOL", &principal, "", "", 405),
        ("MOVE", &principal, &to, "", 403),
        ("COPY", &format!("{home}n/b.ics"), &out, "", 403),
        ("COPY", &address, &out, "", 404),
    ] {
        let reply = host.request(method, path, headers, body).await;
        assert_eq!(reply.status, status, "{method} {path}");
    }

    // Agenda qu'elle ne voit pas, autre organisation et adresse inventée : réponses entières égales
    let mut hidden = Node::new(NodeKind::Calendar { id: 2 });
    hidden.hidden = true;
    host.store.add("/dav/alpha/calendars/paul/prive/", hidden);
    host.store
        .add_object("/dav/alpha/calendars/paul/prive/s.ics", event);
    host.store
        .add("/dav/alpha/calendars/autre/", Node::new(NodeKind::Folder));
    let targets = [
        "/dav/alpha/calendars/paul/prive/s.ics",
        "/dav/alpha/calendars/paul/prive/n.ics",
        "/dav/alpha/calendars/paul/nulle/s.ics",
        "/dav/bravo/calendars/paul/prive/s.ics",
    ];
    for (method, headers, body) in [
        ("PROPFIND", "Depth: 0\r\n", ""),
        ("PROPPATCH", "", update),
        ("REPORT", "", sync),
        ("GET", "", ""),
        ("GET", "If-Match: *\r\n", ""),
        ("PUT", "", event),
        ("PUT", "If-Match: *\r\n", event),
        ("DELETE", "", ""),
        ("MKCOL", "", ""),
        ("MOVE", to.as_str(), ""),
        ("COPY", to.as_str(), ""),
        ("LOCK", "", ""),
        ("ACL", "", ""),
    ] {
        let mut replies = Vec::new();
        for target in targets {
            let reply = host.request(method, target, headers, body).await;
            replies.push((reply.status, reply.head, reply.body));
        }
        assert!(
            replies.iter().all(|reply| *reply == replies[0]),
            "{method} {replies:?}"
        );
    }
    assert_eq!(path(home).segments().count(), 4);
    eventually("budget rendu", || host.memory() == 0).await;
    host.stop().await;
}

async fn h2(
    address: SocketAddr,
    sni: &str,
    requests: &[(&str, &str, Option<&str>)],
) -> Vec<(u16, String)> {
    let (mut sender, connection) = h2_client(address, sni).await;
    let mut replies = Vec::new();
    for (method, uri, host) in requests {
        let mut request = Request::builder().method(*method).uri(*uri);
        if let Some(host) = host {
            request = request.header("host", *host);
        }
        let response = sender
            .send_request(request.body(Body::empty()).unwrap())
            .await
            .expect("réponse");
        let status = response.status().as_u16();
        let body = axum::body::to_bytes(Body::new(response.into_body()), 1 << 20)
            .await
            .unwrap();
        replies.push((status, String::from_utf8(body.to_vec()).unwrap()));
    }
    drop(sender);
    let _ = connection.await;
    replies
}

pub(crate) const EVENT: &str = "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:-//Essai//FR\r\nBEGIN:VEVENT\r\nUID:rdv\r\nDTSTAMP:20270101T000000Z\r\nDTSTART:20270110T090000Z\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n";

/// Hôte et ses agendas, tels que livrés, sur une base neuve.
pub(crate) async fn delivered(
    certificates: &TestCertificates,
    name: &str,
    dav: &str,
) -> (Started, Database, Passwords, SocketAddr) {
    delivered_on(database(name).await.into(), certificates, name, dav).await
}

pub(crate) async fn delivered_on(
    database: Database,
    certificates: &TestCertificates,
    name: &str,
    dav: &str,
) -> (Started, Database, Passwords, SocketAddr) {
    let config = configured(name, &format!("{}{dav}", certificates.tls_section()));
    let sockets = HttpsSockets::bind(&config).unwrap();
    let https = sockets.dav_addrs()[0];
    let listeners = lyxal_groupware::net::bind::bind_listeners(&config).unwrap();
    let loaded = Certificates::load(&config.tls).unwrap();
    let started = lyxal_groupware::runtime::start(&config, &database, listeners, sockets, loaded);
    let started = started.await.unwrap();
    let passwords = people(database.fixed(), &started, &config).await;
    (started, database, passwords, https)
}

/// Agendas de l'hôte pour un logiciel extérieur, hors CI : lancé par
/// `scripts/conformance/caldav.sh`, qui lit la ligne `CALDAVTEST …` puis arrête le processus.
/// Durée : `LYXAL_CALDAVTEST_SECONDS` secondes au plus (900 par défaut).
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "essai avec un logiciel extérieur, lancé par scripts/conformance/caldav.sh"]
async fn caldavtest_server() {
    let seconds = std::env::var("LYXAL_CALDAVTEST_SECONDS").ok();
    let seconds = seconds.and_then(|value| value.parse().ok()).unwrap_or(900);
    /// Nom que porte le certificat d'essai
    const NAMED: &str = "mail.example.test";
    let certificates = TestCertificates::new();
    // L'outil envoie sans attendre, au-delà de la limite d'un compte
    let dav = DAV.replace(HOST, NAMED) + "requests_per_minute_per_account = 100000\n";
    let (started, _database, passwords, https) = delivered(&certificates, "caldavtest", &dav).await;
    println!(
        "CALDAVTEST host={} port={} user={JEAN_LOGIN} pass={} ca={} name={NAMED}",
        https.ip(),
        https.port(),
        passwords.dav,
        certificates.path("ca.pem").display(),
    );
    let _ = std::io::Write::flush(&mut std::io::stdout());
    tokio::time::sleep(Duration::from_secs(seconds)).await;
    started.runtime.stop_all().await.unwrap();
    started.mail.close();
}

/// Services livrés avec l'hôte : la personne se connecte, trouve agenda et carnet, et y écrit.
#[tokio::test]
async fn the_hosted_calendars_and_contacts_are_served() {
    let (started, database, passwords, https) =
        delivered(&TestCertificates::new(), "dav_calendars", DAV).await;
    let client = database.fixed();
    let identity: String = value(
        client,
        "SELECT VALUE record::id(identity) FROM ONLY auth_session:jean",
    )
    .await;
    let home = format!("/dav/alpha/calendars/{identity}/");
    let ask = async |method: &str, path: &str, headers: &str, body: &str| {
        let headers = format!("{}{headers}", basic(JEAN_LOGIN, &passwords.dav));
        let mut connection = Connection::open(https, HOST).await;
        connection.send(method, path, &headers, body).await;
        connection.reply().await
    };

    let own = format!("/dav/alpha/principals/{identity}/");
    let find = r#"<D:propfind xmlns:D="DAV:" xmlns:C="urn:ietf:params:xml:ns:caldav"><D:prop><C:calendar-home-set/></D:prop></D:propfind>"#;
    let xml = "Content-Type: application/xml\r\nDepth: 0\r\n";
    let found = ask("PROPFIND", &own, xml, find).await;
    assert!(found.body.contains(&home), "{}", found.body);
    let listed = ask("PROPFIND", &home, "Depth: 1\r\n", "").await;
    assert_eq!(listed.status, 207);
    let agenda = format!("{home}agenda/");
    assert!(listed.body.contains(&agenda), "{}", listed.body);
    // Ce qu'un logiciel lit pour inviter
    let offered = listed.header("dav").unwrap();
    assert!(offered.contains("calendar-auto-schedule, calendar-availability"));
    let find = r#"<D:propfind xmlns:D="DAV:" xmlns:C="urn:ietf:params:xml:ns:caldav"><D:prop><C:calendar-user-address-set/><C:schedule-inbox-URL/><C:schedule-outbox-URL/></D:prop></D:propfind>"#;
    let found = ask("PROPFIND", &own, xml, find).await;
    let boxes = [format!("{home}inbox/"), format!("{home}outbox/")];
    for expected in [&own, &boxes[0], &boxes[1]] {
        let address = format!("<d:href>{expected}</d:href></cal:");
        assert!(found.body.contains(&address), "{expected} : {}", found.body);
    }

    let object = format!("{agenda}rdv.ics");
    let kind = "Content-Type: text/calendar\r\n";
    let made = ask("PUT", &object, kind, EVENT).await;
    assert_eq!((made.status, made.header("etag").is_some()), (201, true));
    let read = ask("GET", &object, "", "").await;
    assert_eq!((read.status, read.body.as_str()), (200, EVENT));

    // Réunion : son `Schedule-Tag` revient en condition
    let address = JEAN_LOGIN;
    let verified = client
        .query("DELETE auth_address WHERE identity = $jean; CREATE auth_address CONTENT { identity: $jean, channel: 'email', value: $address, usage: 'verification', verified_at: time::now() };")
        .bind(("jean", RecordId::new("auth_identity", identity.as_str())))
        .bind(("address", address))
        .await;
    verified.unwrap().check().unwrap();
    let meeting = EVENT.replace("UID:rdv", "UID:reunion").replace(
        "END:VEVENT",
        &format!(
            "ORGANIZER:mailto:{address}\r\nATTENDEE:mailto:{address}\r\n\
             ATTENDEE:mailto:client@ailleurs.test\r\nEND:VEVENT"
        ),
    );
    let gathered = format!("{agenda}reunion.ics");
    let made = ask("PUT", &gathered, kind, &meeting).await;
    assert_eq!(made.status, 201, "{}", made.body);
    let tag = made
        .header("schedule-tag")
        .expect("Schedule-Tag")
        .to_string();
    for (tag, status) in [("\"x\"", 412), (tag.as_str(), 204)] {
        let condition = format!("If-Schedule-Tag-Match: {tag}\r\n");
        let gone = ask("DELETE", &gathered, &condition, "").await;
        assert_eq!(gone.status, status, "{}", gone.body);
    }

    // Heures de travail, puis temps occupé demandé à la boîte de départ
    let hours = "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:-//Essai//FR\r\nBEGIN:VAVAILABILITY\r\n\
                 UID:v\r\nDTSTAMP:20260101T000000Z\r\nEND:VAVAILABILITY\r\nEND:VCALENDAR\r\n";
    let set = format!("<D:propertyupdate xmlns:D=\"DAV:\" xmlns:C=\"urn:ietf:params:xml:ns:caldav\"><D:set><D:prop><C:calendar-availability>{hours}</C:calendar-availability></D:prop></D:set></D:propertyupdate>");
    let set = ask("PROPPATCH", &boxes[0], xml, &set).await;
    assert!(set.body.contains("200 OK"), "{}", set.body);
    let question = format!(
        "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:-//Essai//FR\r\nMETHOD:REQUEST\r\n\
         BEGIN:VFREEBUSY\r\nUID:q\r\nDTSTAMP:20270101T000000Z\r\nDTSTART:20270110T000000Z\r\n\
         DTEND:20270111T000000Z\r\nORGANIZER:mailto:{address}\r\nATTENDEE:mailto:{address}\r\n\
         END:VFREEBUSY\r\nEND:VCALENDAR\r\n"
    );
    let busy = ask("POST", &boxes[1], kind, &question).await;
    assert_eq!(busy.status, 200, "{}", busy.body);
    assert!(busy.body.contains("BUSY-UNAVAILABLE"), "{}", busy.body);

    // Agenda entier : un fichier à enregistrer, jamais interprété ni gardé
    let file = ask("GET", &agenda, "", "").await;
    assert_eq!(
        (file.status, file.body.contains("UID:rdv\r\n")),
        (200, true)
    );
    for (name, value) in [
        ("content-type", "text/calendar; charset=utf-8"),
        ("x-content-type-options", "nosniff"),
        ("cache-control", "private, no-cache"),
    ] {
        assert_eq!(file.header(name), Some(value), "{name}");
    }

    // Contacts : même compte, même mot de passe
    let home = format!("/dav/alpha/contacts/{identity}/");
    let find = r#"<D:propfind xmlns:D="DAV:" xmlns:C="urn:ietf:params:xml:ns:carddav"><D:prop><C:addressbook-home-set/></D:prop></D:propfind>"#;
    let found = ask("PROPFIND", &own, xml, find).await;
    assert!(found.body.contains(&home), "{}", found.body);
    let listed = ask("PROPFIND", &home, "Depth: 1\r\n", "").await;
    let book = format!("{home}contacts/");
    assert!(listed.body.contains(&book), "{}", listed.body);
    let card = "BEGIN:VCARD\r\nVERSION:3.0\r\nUID:z\r\nFN:Zoé\r\nN:Zoé;;;;\r\nEND:VCARD\r\n";
    let one = format!("{book}z.vcf");
    let made = ask("PUT", &one, "Content-Type: text/vcard\r\n", card).await;
    assert_eq!((made.status, made.header("etag").is_some()), (201, true));
    let read = ask("GET", &one, "", "").await;
    assert_eq!((read.status, read.body.as_str()), (200, card));

    // Leurs maintenances sont planifiées
    let planned: i64 = value(
        client,
        "RETURN array::len(SELECT * FROM scheduler_schedule WHERE task IN [scheduler_task:⟨calendar.maintenance⟩, scheduler_task:⟨contacts.maintenance⟩])",
    )
    .await;
    assert_eq!(planned, 2);
    started.runtime.stop_all().await.unwrap();
    started.mail.close();
}

#[tokio::test]
async fn one_listener_serves_each_site_only_under_its_own_name() {
    let host = Host::start("dav_shared_sites", &format!("{MTA_STS}{DAV}")).await;
    alpha_mta_sts(&host).await;
    let https = host.started.mail.snapshot().https.expect("écoute");
    assert_eq!(https.listener.protocol, "https");

    let policy = "/.well-known/mta-sts.txt";
    let sts = "mta-sts.alpha.test";
    let get = crate::mta_sts::get;
    let (status, content_type, body) = get(host.https, sts, sts, policy).await;
    assert_eq!(status, 200, "{body}");
    assert!(content_type.starts_with("text/plain") && body.starts_with("version: STSv1\r\n"));
    // Nom de la poignée de main différent du nom demandé, dans les deux sens ; nom inconnu ;
    // chaque site sous le nom de l'autre
    for (sni, name, path) in [
        (sts, HOST, policy),
        (sts, HOST, "/.well-known/caldav"),
        (HOST, sts, policy),
        (HOST, sts, "/.well-known/caldav"),
        ("autre.test", "autre.test", policy),
        ("autre.test", "autre.test", "/.well-known/caldav"),
        (sts, sts, "/.well-known/caldav"),
    ] {
        assert_eq!(
            get(host.https, sni, name, path).await.0,
            404,
            "{sni} {name}"
        );
    }

    // HTTP/2 : le nom est contrôlé à chaque requête, pas une fois par connexion
    let own = format!("https://{sts}{policy}");
    let dav = format!("https://{HOST}/dav/");
    let statuses = |replies: Vec<(u16, String)>| -> Vec<u16> {
        replies.into_iter().map(|(status, _)| status).collect()
    };
    let replies = h2(
        host.https,
        sts,
        &[
            ("GET", &own, None),
            ("OPTIONS", &dav, None),
            ("PROPFIND", &dav, None),
            ("GET", &own, Some(HOST)),
            ("OPTIONS", &dav, Some(sts)),
            ("GET", &own, Some(sts)),
        ],
    )
    .await;
    assert!(replies[0].1.starts_with("version: STSv1"));
    assert_eq!(statuses(replies), [200, 404, 404, 404, 404, 200]);
    let replies = h2(
        host.https,
        HOST,
        &[
            ("OPTIONS", &dav, None),
            ("GET", &own, None),
            ("PROPFIND", &dav, None),
            ("GET", &own, Some(HOST)),
        ],
    )
    .await;
    assert_eq!(statuses(replies), [200, 404, 401, 404]);
    host.stop().await;
}

/// Politique MTA-STS du domaine `alpha.test`, déjà créé par `people`.
async fn alpha_mta_sts(host: &Host) {
    run(
        &host.client,
        "LET $domain = (SELECT VALUE id FROM ONLY mail_domain WHERE name = 'alpha.test' LIMIT 1);
         LET $set = fn::mail_domain_update({ domain: <string> $domain, mta_sts: { mode: 'enforce', max_age: 86400 } });
         IF !$set.ok { THROW $set.error.code; };",
    )
    .await;
}

/// Centiles 50 et 95 de `n` requêtes de `send`, en millisecondes.
pub(crate) async fn measure<F: std::future::Future<Output = u16>>(
    n: usize,
    status: u16,
    mut send: impl FnMut(usize) -> F,
) -> (f64, f64) {
    let mut times = Vec::new();
    for index in 0..n {
        let started = Instant::now();
        assert_eq!(send(index).await, status);
        times.push(started.elapsed().as_secs_f64() * 1_000.0);
    }
    times.sort_by(f64::total_cmp);
    (times[n / 2], times[n * 95 / 100])
}

/// Mesures du trajet complet (client TLS, hôte, serveur SurrealDB réel de `LYXAL_SURREAL_WS_URL`,
/// comme l'essai à deux hôtes), lancées à la main :
/// `cargo test -p lyxal-groupware --test it dav_measures -- --ignored --nocapture`.
/// `LYXAL_OLD_SESSION_CHECK` : fichier d'une autre version de `fn::auth_session_check`, mesurée
/// à la suite.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "mesure, lancée à la main"]
async fn dav_measures() {
    let limits = "requests_per_minute_per_account = 100000\n";
    let open = "[limits]\nexempt_networks = [\"127.0.0.0/8\"]\n";
    let name = format!("dav{}", std::process::id());
    let database = remote("lyxal_groupware_dav", &name).await;
    let host = Host::start_on(database, &name, &format!("{open}{DAV}{limits}")).await;
    let connection = tokio::sync::Mutex::new(Connection::open(host.https, HOST).await);
    let headers = format!("{}Depth: 0\r\n", basic(JEAN_LOGIN, &host.passwords.dav));
    let requests = |n| {
        measure(n, 207, |_| async {
            let mut connection = connection.lock().await;
            connection
                .send("PROPFIND", "/dav/", &headers, PROPFIND)
                .await;
            connection.reply().await.status
        })
    };
    requests(50).await;
    println!("PROPFIND connecté : {:?} ms", requests(400).await);
    if let Ok(path) = std::env::var("LYXAL_OLD_SESSION_CHECK") {
        let old = std::fs::read_to_string(path).unwrap();
        let current: String =
            include_str!("../../../../crates/lyxal_auth/functions/session/auth_session.surql")
                .to_string();
        for (name, text) in [("ancienne", old), ("actuelle", current)] {
            run(&host.client, &text).await;
            requests(50).await;
            println!("fonction {name} : {:?} ms", requests(400).await);
        }
    }
    // Compte inconnu et mauvais mot de passe, alternés ; compteur d'échecs vidé pour ne pas
    // verrouiller l'adresse
    let mut times = [Vec::new(), Vec::new()];
    for index in 0..600 {
        if index % 5 == 0 {
            run(&host.client, "DELETE auth_login_failure;").await;
        }
        let which = index % 2;
        let username = [JEAN_LOGIN, "personne@exemple.fr"][which];
        let mut connection = Connection::open(host.https, HOST).await;
        let headers = basic(username, "abcde-fghjk-mnpqr-stvwx");
        let started = Instant::now();
        connection.send("PROPFIND", "/dav/", &headers, "").await;
        assert_eq!(
            connection.reply().await.status,
            StatusCode::UNAUTHORIZED.as_u16()
        );
        times[which].push(started.elapsed().as_secs_f64() * 1_000.0);
    }
    for (name, mut times) in ["mauvais mot de passe", "compte inconnu"]
        .into_iter()
        .zip(times)
    {
        times.sort_by(f64::total_cmp);
        println!(
            "{name} : p50 {:.2} p95 {:.2} ms",
            times[times.len() / 2],
            times[times.len() * 95 / 100]
        );
    }
    assert_eq!(host.metric("logins.locked"), 0);
    host.stop().await;
}

/// Découverte publiée : seulement les services inscrits, et seulement avec `[dav]` actif.
#[test]
fn discovery_is_published_for_the_services_served() {
    let store = Arc::new(MemoryStore::new());
    let tls = TestCertificates::new().tls_section();
    let on = try_config(&toml("dav_dns", &format!("{tls}{DAV}"))).expect("valide");
    let dav = |config: &GroupwareConfig, services: &[DavService]| {
        config.dns_publish(services).expect("publication").dav
    };
    assert_eq!(dav(&on, &[]), None);
    let contacts = DavService {
        import: None,
        feeds: None,
        segment: "contacts",
        capabilities: &["addressbook"],
        ..calendars(&store)
    };
    let found = dav(&on, &[contacts, calendars(&store)]).expect("découverte");
    assert_eq!(found.host, HOST);
    assert_eq!(found.services, ["caldavs", "carddavs"]);
    let off = try_config(&toml("dav_dns", "")).expect("valide");
    assert_eq!(dav(&off, &[calendars(&store)]), None);
}

/// Serveur d'essai de la conformité `litmus` (outil extérieur, README §4 duodecies). Sert le
/// magasin d'essai jusqu'à ce que `DAV_LITMUS_STOP` existe ; écrit adresse et accès dans
/// `DAV_LITMUS_READY`.
#[tokio::test(flavor = "multi_thread")]
#[ignore = "serveur de la conformité litmus, lancé à la main"]
async fn litmus_server() {
    let path = |name: &str| std::path::PathBuf::from(std::env::var(name).expect(name));
    let (ready, stop) = (path("DAV_LITMUS_READY"), path("DAV_LITMUS_STOP"));
    let limits = "requests_per_minute_per_account = 100000\n";
    let host = Host::start("dav_litmus", &format!("{DAV}{limits}")).await;
    let address = format!("https://{HOST}:{}{}", host.https.port(), host.home);
    let text = format!("{address}\n{JEAN_LOGIN}\n{}\n", host.passwords.dav);
    std::fs::write(ready, text).expect("accès");
    while !stop.exists() {
        tokio::time::sleep(Duration::from_millis(200)).await;
    }
    host.stop().await;
}
