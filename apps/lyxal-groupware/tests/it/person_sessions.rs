// SPDX-License-Identifier: AGPL-3.0-only

//! Sessions des personnes de l'hôte sur un vrai serveur SurrealDB (`LYXAL_SURREAL_BIN` ou
//! `surreal` du PATH), à sa limite par défaut de 256 sessions par connexion : 600 sessions IMAP à
//! la fois, perte d'une de leurs connexions à la base, refus nommé dans chaque protocole.

use crate::dav::{basic, Connection, DAV, HOST};
use crate::imap::Client;
use crate::jmap::{Host, JSON};
use crate::submission::{issue_password, value, JEAN_LOGIN};
use crate::support::eventually;
use base64::Engine;
use lyxal_auth::AppProtocol;
use lyxal_host::config::{default_person_connections, DatabaseConfig, SecretPassword};
use lyxal_host::database::{connect_database, Database};
use std::num::NonZeroUsize;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::io::copy_bidirectional;
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::watch;
use tokio::task::JoinSet;

/// Écoutes et sites servis, sans limite par réseau ; 700 sessions IMAP par compte.
const LISTENERS: &str = "[limits]\nexempt_networks = [\"127.0.0.0/8\"]\n\
    [imap]\nmax_connections_per_account = 700\n\
    \n[[listeners]]\nid = \"imaps\"\nprotocol = \"imap\"\nbind = [\"127.0.0.1:0\"]\ntls = \"implicit\"\n\
    \n[[listeners]]\nid = \"pop3s\"\nprotocol = \"pop3\"\nbind = [\"127.0.0.1:0\"]\ntls = \"implicit\"\n\
    \n[[listeners]]\nid = \"submissions\"\nprotocol = \"submission\"\nbind = [\"127.0.0.1:0\"]\ntls = \"implicit\"\n\
    \n[[listeners]]\nid = \"managesieve\"\nprotocol = \"managesieve\"\nbind = [\"127.0.0.1:0\"]\ntls = \"starttls\"\n";
const FULL: &str = "Too many open sessions on this server, try again later";
const ECHO: &str =
    r#"{"using":["urn:ietf:params:jmap:core"],"methodCalls":[["Core/echo",{},"0"]]}"#;

/// Attend que `order` vaille `mine`.
async fn told(order: &mut watch::Receiver<usize>, mine: usize) {
    if order.wait_for(|number| *number == mine).await.is_err() {
        std::future::pending::<()>().await;
    }
}

/// Base d'essai, et relais entre elle et l'hôte.
struct Base {
    server: Child,
    port: u16,
    /// Connexions reçues.
    accepted: Arc<AtomicUsize>,
    /// Numéro (à partir de 1) de la connexion à couper, ou à rendre muette.
    cut: watch::Sender<usize>,
    mute: watch::Sender<usize>,
}

impl Drop for Base {
    fn drop(&mut self) {
        let _ = self.server.kill();
        let _ = self.server.wait();
    }
}

impl Base {
    /// `limit` : sessions acceptées par connexion, si ce n'est pas la valeur de SurrealDB.
    async fn start(limit: Option<&str>) -> Self {
        let free = std::net::TcpListener::bind("127.0.0.1:0").expect("port libre");
        let bind = free.local_addr().expect("adresse").to_string();
        drop(free);
        let binary = std::env::var("LYXAL_SURREAL_BIN").unwrap_or_else(|_| "surreal".into());
        let setting = "SURREAL_WEBSOCKET_MAX_ATTACHED_SESSIONS";
        let mut server = Command::new(binary);
        server.env_remove(setting);
        server.envs(limit.map(|limit| (setting, limit)));
        let server = server
            .args(["start", "--bind", &bind, "--user", "root"])
            .args(["--pass", "racine", "memory"])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .expect("lancer `surreal`");
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("relais");
        let port = listener.local_addr().expect("adresse").port();
        let accepted = Arc::new(AtomicUsize::new(0));
        let ((cut, cutting), (mute, muting)) = (watch::channel(0), watch::channel(0));
        let base = Self {
            server,
            port,
            accepted: accepted.clone(),
            cut,
            mute,
        };
        eventually("base prête", || {
            std::net::TcpStream::connect(&bind).is_ok()
        })
        .await;
        tokio::spawn(async move {
            while let Ok((mut host, _)) = listener.accept().await {
                let mine = accepted.fetch_add(1, Ordering::SeqCst) + 1;
                let (mut cut, mut mute, bind) = (cutting.clone(), muting.clone(), bind.clone());
                tokio::spawn(async move {
                    let Ok(mut base) = TcpStream::connect(&bind).await else {
                        return;
                    };
                    tokio::select! {
                        _ = copy_bidirectional(&mut host, &mut base) => {}
                        () = told(&mut cut, mine) => {}
                        () = told(&mut mute, mine) => std::future::pending().await,
                    }
                });
            }
        });
        base
    }

    async fn connect(&self, name: &str, sessions: usize, connections: usize) -> Database {
        let count = |count| NonZeroUsize::new(count).expect("nombre");
        connect_database(&DatabaseConfig {
            endpoint: format!("ws://127.0.0.1:{}", self.port),
            namespace: "lyxal_test".into(),
            database: name.into(),
            username: Some("root".into()),
            password: Some(SecretPassword::new("racine".into()).expect("mot de passe")),
            connect_timeout_seconds: 15,
            connections: count(3),
            person_connections: count(connections),
            person_sessions: count(sessions),
        })
        .await
        .expect("base")
    }
}

/// Requêtes DAV et JMAP de jean : statuts, et réponses.
async fn web(host: &Host) -> [crate::dav::Reply; 2] {
    // Une même adresse sert les deux sites
    let address = host.https;
    let headers = basic(JEAN_LOGIN, &host.passwords.dav);
    let mut connection = Connection::open(address, HOST).await;
    let headers = format!("{headers}Depth: 1\r\n");
    let jean = "SELECT VALUE record::id(identity) FROM ONLY auth_session:jean";
    let identity: String = value(&host.client, jean).await;
    let agendas = format!("/dav/alpha/calendars/{identity}/");
    connection.send("PROPFIND", &agendas, &headers, "").await;
    let dav = connection.reply().await;
    let mut connection = Connection::open(address, HOST).await;
    let headers = format!("{}{JSON}", host.jean().headers);
    connection.send("POST", "/jmap/api", &headers, ECHO).await;
    [dav, connection.reply().await]
}

async fn login(host: &Host, password: &str) -> (Client, String) {
    let (mut client, _) = Client::implicit(host.started.mail.local_addrs("imaps")[0]).await;
    let login = format!("LOGIN {JEAN_LOGIN} {password}");
    let answer = client.command("a", &login).await;
    (client, answer)
}

/// `SELECT INBOX` par chaque client, tous à la fois ; rend la durée de l'ensemble.
async fn select_all(clients: &mut Vec<Client>) -> Duration {
    let started = Instant::now();
    let mut tasks = JoinSet::new();
    for mut client in clients.drain(..) {
        tasks.spawn(async move {
            let answer = client.command("s", "SELECT INBOX").await;
            assert!(answer.contains("s OK"), "{answer}");
            client
        });
    }
    clients.extend(tasks.join_all().await);
    started.elapsed()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn six_hundred_people_on_a_default_database() {
    let _ = tracing_subscriber::fmt()
        .with_max_level(tracing::Level::WARN)
        .try_init();
    let base = Base::start(None).await;
    let connections = default_person_connections().get();
    let database = base.connect("sessions", 200, connections).await;
    // La première connexion des personnes est ouverte la dernière
    let first = base.accepted.load(Ordering::SeqCst);
    let persons = database.persons().clone();
    let host = Host::start_on(database, "sessions", &format!("{DAV}{LISTENERS}")).await;
    let held = persons.snapshot().sessions;

    // Un mot de passe par logiciel : dix connexions à la fois avec un seul se heurtent dans la base
    let mut passwords = Vec::new();
    for number in 0..10 {
        let name = format!("Poste {number}");
        let password = issue_password(
            &host.client,
            &host.config,
            ("jean", "alpha"),
            &name,
            &["mail.mailbox.access"],
            &[AppProtocol::Imap],
        );
        passwords.push(password.await);
    }
    let started = Instant::now();
    let mut clients = Vec::new();
    while clients.len() < 600 {
        let opening = passwords.iter().map(|password| login(&host, password));
        for (client, answer) in futures::future::join_all(opening).await {
            assert!(answer.contains("a OK"), "{answer}");
            clients.push(client);
        }
    }
    println!("600 connexions IMAP en {:?}", started.elapsed());
    let now = persons.snapshot();
    assert_eq!(now.sessions, held + 600, "{now:?}");
    assert!((3..=4).contains(&now.connections), "{now:?}");
    let [dav, jmap] = web(&host).await;
    assert_eq!((dav.status, jmap.status), (207, 200), "{}", jmap.body);
    println!("600 SELECT en {:?}", select_all(&mut clients).await);

    // Une des connexions à la base est coupée : le SDK la rouvre avec ses sessions
    base.cut.send(first).expect("coupure");
    let [dav, jmap] = web(&host).await;
    assert_eq!((dav.status, jmap.status), (207, 200), "{}", jmap.body);
    tokio::time::sleep(Duration::from_secs(5)).await;
    println!(
        "après coupure, 600 SELECT en {:?}",
        select_all(&mut clients).await
    );
    let now = persons.snapshot();
    assert_eq!((now.sessions, now.connections_replaced), (held + 600, 0));

    // La suivante devient muette, sans être fermée : elle est remplacée, et seules ses sessions
    // sont rouvertes, à la commande suivante de chaque client
    let (before, muted) = (persons.snapshot().opened, first + 1);
    base.mute.send(muted).expect("silence");
    let started = Instant::now();
    let mut requests = 0;
    while persons.snapshot().connections_replaced == 0 {
        assert!(started.elapsed() < Duration::from_secs(90), "remplacée");
        let [dav, jmap] = web(&host).await;
        assert_eq!((dav.status, jmap.status), (207, 200), "{}", jmap.body);
        requests += 2;
        tokio::time::sleep(Duration::from_secs(1)).await;
    }
    println!("connexion muette remplacée en {:?}", started.elapsed());
    println!(
        "après silence, 600 SELECT en {:?}",
        select_all(&mut clients).await
    );
    let now = persons.snapshot();
    assert_eq!(now.sessions, held + 600, "{now:?}");
    assert_eq!(now.opened - before, requests + 200, "{now:?}");

    drop(clients);
    eventually("places rendues", || persons.snapshot().sessions <= held).await;
    host.stop().await;
}

/// Nœud plein : chaque protocole le dit et garde la connexion du client, qui passe dès qu'une
/// place se libère.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_full_node_says_so_in_each_protocol() {
    // Loin de la limite, les connexions du système tiennent dans 64 sessions
    let base = Base::start(Some("64")).await;
    let database = base.connect("plein", 1, 1).await;
    let persons = database.persons().clone();
    let host = Host::start_on(database, "plein", &format!("{DAV}{LISTENERS}")).await;
    let address = |id| host.started.mail.local_addrs(id)[0];
    let (holder, answer) = login(&host, &host.passwords.read_only).await;
    assert!(answer.contains("a OK"), "{answer}");
    assert_eq!(persons.snapshot().sessions, 1);

    let (mut imap, answer) = login(&host, &host.passwords.read_only).await;
    assert_eq!(answer, format!("a NO [LIMIT] {FULL}."));

    let (mut pop3, _) = Client::implicit(address("pop3s")).await;
    pop3.send(&format!("USER {JEAN_LOGIN}\r\n")).await;
    pop3.line().await;
    let pass = format!("PASS {}\r\n", host.passwords.read_only);
    pop3.send(&pass).await;
    assert_eq!(pop3.line().await, format!("-ERR [SYS/TEMP] {FULL}."));

    let (sieve, _) = crate::managesieve::Client::connect(address("managesieve")).await;
    let (mut sieve, _) = sieve.start_tls().await;
    let answer = sieve.authenticate(&host.passwords.sieve).await;
    assert_eq!(answer, [format!("NO (TRYLATER) \"{FULL}.\"")]);

    let (mut smtp, _) = Client::implicit(address("submissions")).await;
    smtp.send("EHLO essai\r\n").await;
    while smtp.line().await.as_bytes().get(3) == Some(&b'-') {}
    let secret = format!("\0{JEAN_LOGIN}\0{}", host.passwords.send);
    let secret = base64::engine::general_purpose::STANDARD.encode(secret);
    smtp.send(&format!("AUTH PLAIN {secret}\r\n")).await;
    assert_eq!(smtp.line().await, format!("454 4.7.0 {FULL}."));

    for reply in web(&host).await {
        assert_eq!(reply.status, 503, "{}", reply.body);
        assert!(reply.body.contains(FULL), "{}", reply.body);
        assert_eq!(reply.header("retry-after"), Some("30"));
    }

    let net = host.started.mail.snapshot();
    assert_eq!(net.imap.expect("IMAP")["auth.full"], 1);
    assert_eq!(net.pop3.expect("POP3")["auth.full"], 1);
    assert_eq!(net.managesieve.expect("ManageSieve")["auth.full"], 1);
    assert_eq!(net.submission.expect("dépôt")["auth_refused.full"], 1);
    assert_eq!(host.metric("logins.full"), 1);
    let https = net.https.expect("HTTPS");
    assert_eq!(https.dav.expect("DAV")["logins.full"], 1);
    assert!(persons.crowded().is_some());

    drop(holder);
    eventually("place rendue", || persons.snapshot().sessions == 0).await;
    let login = format!("LOGIN {JEAN_LOGIN} {}", host.passwords.read_only);
    let answer = imap.command("b", &login).await;
    assert!(answer.contains("b OK"), "{answer}");
    host.stop().await;
}
