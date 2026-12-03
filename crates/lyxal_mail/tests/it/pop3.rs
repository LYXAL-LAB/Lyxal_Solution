// SPDX-License-Identifier: AGPL-3.0-only

//! Session POP3 de bout en bout (sous-lot 9e), par dialogues scriptés sur une vraie socket
//! (base embarquée, support disque chiffré) : capacités avant et après TLS, `STLS` (mise à
//! niveau d'essai, sans chiffrement : le vrai TLS est essayé par `lyxal-groupware`), `USER` /
//! `PASS` et `AUTH PLAIN`, échecs, révocation, limite par compte ; `STAT`, `LIST`, `UIDL`
//! (stable d'une session à l'autre), `RETR` (bourrage des points, `\Seen`), `TOP`, `DELE`,
//! `RSET`, `QUIT` avec effacement ; cohabitation avec un effacement par IMAP (même boîte, au
//! nom de l'utilisateur) ; grand message lu en flux dans un budget borné ; bornes de la syntaxe.
//! L'authentificateur est celui des essais (le vrai, celui de `lyxal_auth`, est branché par
//! l'hôte).

use async_trait::async_trait;
use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use lyxal_mail::login::{LoginAttempt, LoginRefusal, MailAuthenticator, MailUser};
use lyxal_mail::models::{ExpungeParams, FlagsSetParams, MessageListParams, MessageTarget};
use lyxal_mail::net::{
    BoxedStream, ConnectionInfo, MailProtocol, MemoryBudget, MemoryClass, NetError, Session,
    SessionHandler, SessionLimits, TlsInfo, TlsState, TlsUpgrade,
};
use lyxal_mail::pop3::{Pop3Config, Pop3Handler, Pop3Services};
use lyxal_mail::MailStore;
use lyxal_runtime::worker::CancellationToken;
use std::collections::HashMap;
use std::net::SocketAddr;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::tcp::{OwnedReadHalf, OwnedWriteHalf};
use tokio::net::{TcpListener, TcpStream};

use crate::imap::{deliver, PASSWORD};
use crate::support::{bench, Bench, Person};

const FIRST: &str = "From: Paul <paul@ailleurs.test>\r\n\
To: Jean <jean@alpha.test>\r\n\
Subject: Premier\r\n\
Message-ID: <premier@ailleurs.test>\r\n\
\r\n\
Ligne un\r\n\
.ligne qui commence par un point\r\n\
.\r\n\
fin\r\n";

const SECOND: &str = "From: Anne <anne@ailleurs.test>\r\n\
To: Jean <jean@alpha.test>\r\n\
Subject: Second\r\n\
\r\n\
corps 1\r\n\
corps 2\r\n\
corps 3\r\n";

const THIRD: &str = "From: Luc <luc@ailleurs.test>\r\n\
To: Jean <jean@alpha.test>\r\n\
Subject: Troisieme\r\n\
\r\n\
court\r\n";

/// Mise à niveau d'essai : garde le flux tel quel (aucun chiffrement).
struct EchoUpgrade;

fn tls_info() -> TlsInfo {
    TlsInfo {
        version: "TLSv1_3",
        cipher: "TLS13_AES_128_GCM_SHA256",
        server_name: None,
        alpn: None,
    }
}

#[async_trait]
impl TlsUpgrade for EchoUpgrade {
    async fn upgrade(&self, stream: BoxedStream) -> Result<(BoxedStream, TlsInfo), NetError> {
        Ok((stream, tls_info()))
    }
}

/// Compte connu de l'authentificateur d'essai.
pub(crate) struct Known {
    pub(crate) store: MailStore,
    pub(crate) permitted: bool,
    pub(crate) revoked: Arc<AtomicBool>,
}

#[derive(Default)]
pub(crate) struct FakeAuthenticator {
    pub(crate) users: HashMap<String, Known>,
}

struct FakeUser {
    store: MailStore,
    revoked: Arc<AtomicBool>,
}

#[async_trait]
impl MailAuthenticator for FakeAuthenticator {
    async fn authenticate(&self, attempt: LoginAttempt) -> Result<Box<dyn MailUser>, LoginRefusal> {
        assert_eq!(attempt.protocol, MailProtocol::Pop3);
        let known = self
            .users
            .get(attempt.credentials.authcid())
            .ok_or(LoginRefusal::Invalid)?;
        if attempt.credentials.password() != PASSWORD.as_bytes() {
            return Err(LoginRefusal::Invalid);
        }
        if !known.permitted {
            return Err(LoginRefusal::Forbidden);
        }
        Ok(Box::new(FakeUser {
            store: known.store.clone(),
            revoked: known.revoked.clone(),
        }))
    }
}

#[async_trait]
impl MailUser for FakeUser {
    async fn store(&mut self) -> Result<MailStore, LoginRefusal> {
        if self.revoked.load(Ordering::SeqCst) {
            return Err(LoginRefusal::Invalid);
        }
        Ok(self.store.clone())
    }
}

pub(crate) struct Server {
    address: SocketAddr,
    handler: Pop3Handler,
    budget: MemoryBudget,
    shutdown: CancellationToken,
}

impl Drop for Server {
    fn drop(&mut self) {
        self.shutdown.cancel();
    }
}

/// Écoute d'essai : `starttls` (port 110) ou TLS implicite (port 995).
pub(crate) async fn serve(
    bench: &Bench,
    authenticator: FakeAuthenticator,
    config: Pop3Config,
    starttls: bool,
    budget: MemoryBudget,
) -> Server {
    let handler = Pop3Handler::new(
        config,
        Pop3Services {
            content: bench.content.clone(),
            authenticator: Arc::new(authenticator),
            system: bench.system.clone(),
        },
    )
    .expect("réglages");
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("écoute");
    let address = listener.local_addr().expect("adresse");
    let shutdown = CancellationToken::new();
    let serving = handler.clone();
    let stop = shutdown.clone();
    let kept = budget.clone();
    tokio::spawn(async move {
        let mut next = 1;
        loop {
            let accepted = tokio::select! {
                () = stop.cancelled() => return,
                accepted = listener.accept() => accepted,
            };
            let Ok((stream, remote)) = accepted else {
                continue;
            };
            let _ = stream.set_nodelay(true);
            let mut memory = budget.reservation(MemoryClass::Read, budget.limit());
            assert!(memory.reserve_to(64 * 1024));
            let session = Session::new(
                ConnectionInfo {
                    listener_id: "pop3".into(),
                    protocol: MailProtocol::Pop3,
                    session_id: next,
                    local: address,
                    remote,
                    via_proxy: false,
                    tls: if starttls {
                        TlsState::Plain
                    } else {
                        TlsState::Implicit(tls_info())
                    },
                },
                SessionLimits {
                    idle: Duration::from_secs(600),
                    write_stall: Duration::from_secs(60),
                },
                stop.child_token(),
                memory,
                Box::new(stream),
                starttls.then(|| Arc::new(EchoUpgrade) as Arc<dyn TlsUpgrade>),
            );
            next += 1;
            let handler = serving.clone();
            tokio::spawn(async move { handler.handle(session).await });
        }
    });
    Server {
        address,
        handler,
        budget: kept,
        shutdown,
    }
}

/// Client POP3 scripté.
pub(crate) struct Client {
    reader: BufReader<OwnedReadHalf>,
    writer: OwnedWriteHalf,
}

impl Client {
    pub(crate) async fn connect(server: &Server) -> (Self, String) {
        let stream = TcpStream::connect(server.address).await.expect("connexion");
        stream.set_nodelay(true).expect("TCP_NODELAY");
        let (read, write) = stream.into_split();
        let mut client = Self {
            reader: BufReader::new(read),
            writer: write,
        };
        let greeting = client.line().await.expect("bannière");
        (client, greeting)
    }

    /// Une ligne sans CRLF ; `None` à la fermeture.
    async fn line(&mut self) -> Option<String> {
        let mut raw = Vec::new();
        let read = tokio::time::timeout(
            Duration::from_secs(120),
            self.reader.read_until(b'\n', &mut raw),
        )
        .await
        .expect("réponse dans le délai")
        .expect("lecture");
        if read == 0 {
            return None;
        }
        assert!(raw.ends_with(b"\r\n"), "ligne sans CRLF : {raw:?}");
        raw.truncate(raw.len() - 2);
        Some(String::from_utf8_lossy(&raw).into_owned())
    }

    async fn send(&mut self, text: &str) {
        self.writer
            .write_all(text.as_bytes())
            .await
            .expect("écriture");
    }

    /// Réponse d'une ligne.
    pub(crate) async fn command(&mut self, command: &str) -> String {
        self.send(&format!("{command}\r\n")).await;
        self.line().await.unwrap_or_else(|| "fermée".to_string())
    }

    /// Réponse sur plusieurs lignes : première ligne, puis lignes jusqu'au `.` (points de
    /// bourrage retirés) ; `-ERR` : la ligne seule.
    pub(crate) async fn multi(&mut self, command: &str) -> (String, Vec<String>) {
        let status = self.command(command).await;
        let mut lines = Vec::new();
        if !status.starts_with("+OK") {
            return (status, lines);
        }
        loop {
            let line = self.line().await.expect("fin de la réponse");
            if line == "." {
                return (status, lines);
            }
            lines.push(line.strip_prefix('.').map(str::to_string).unwrap_or(line));
        }
    }

    async fn login(&mut self, user: &str) -> String {
        let ok = self.command(&format!("USER {user}")).await;
        assert!(ok.starts_with("+OK"), "{ok}");
        self.command(&format!("PASS {PASSWORD}")).await
    }

    /// Vrai si le serveur ferme la connexion.
    async fn closed(&mut self) -> bool {
        for _ in 0..4 {
            if self.line().await.is_none() {
                return true;
            }
        }
        false
    }
}

/// Banc : jean (permis, trois messages dans INBOX, un dans Archive), marie (mot de passe sans
/// `mail.mailbox.access`).
async fn setup(
    config: Pop3Config,
    starttls: bool,
    budget: MemoryBudget,
) -> (Bench, Person, Server, Arc<AtomicBool>) {
    let bench = bench().await;
    let domain = bench.domain("alpha").await;
    let jean = bench.person("jean", "alpha", &domain).await;
    let marie = bench.person("marie", "alpha", &domain).await;
    for raw in [FIRST, SECOND, THIRD] {
        deliver(&bench, &jean, &jean.inbox, raw).await;
    }
    deliver(&bench, &jean, &jean.archive, THIRD).await;
    let revoked = Arc::new(AtomicBool::new(false));
    let mut authenticator = FakeAuthenticator::default();
    authenticator.users.insert(
        "jean@alpha.test".into(),
        Known {
            store: jean.store.clone(),
            permitted: true,
            revoked: revoked.clone(),
        },
    );
    authenticator.users.insert(
        "marie@alpha.test".into(),
        Known {
            store: marie.store.clone(),
            permitted: false,
            revoked: Arc::new(AtomicBool::new(false)),
        },
    );
    let server = serve(&bench, authenticator, config, starttls, budget).await;
    (bench, jean, server, revoked)
}

fn budget() -> MemoryBudget {
    MemoryBudget::new(256 << 20)
}

/// UID et `\Seen` des messages d'un dossier, au nom de la personne.
async fn seen_flags(person: &Person, mailbox: &str) -> Vec<(i64, bool)> {
    person
        .store
        .message_list_flags(MessageListParams {
            mailbox: mailbox.to_string(),
            limit: Some(100),
            fields: Some("flags".to_string()),
            ..MessageListParams::default()
        })
        .await
        .expect("drapeaux")
        .items
        .iter()
        .map(|row| (row.uid, row.seen))
        .collect()
}

#[tokio::test]
async fn authorization_tls_and_capabilities() {
    let (_bench, _jean, server, _) = setup(Pop3Config::default(), true, budget()).await;

    // Port 110 avant TLS : STLS offert, ni USER ni SASL ; authentification refusée
    let (mut client, greeting) = Client::connect(&server).await;
    assert_eq!(greeting, "+OK POP3 server ready.");
    let (status, capabilities) = client.multi("CAPA").await;
    assert!(status.starts_with("+OK"), "{status}");
    assert!(
        capabilities.contains(&"STLS".to_string()),
        "{capabilities:?}"
    );
    assert!(
        capabilities.contains(&"UIDL".to_string()),
        "{capabilities:?}"
    );
    assert!(
        !capabilities
            .iter()
            .any(|line| line == "USER" || line.starts_with("SASL")),
        "{capabilities:?}"
    );
    let refused = client.command("USER jean@alpha.test").await;
    assert_eq!(refused, "-ERR [SYS/PERM] Authentication requires TLS.");
    let refused = client.command("PASS secret").await;
    assert_eq!(refused, "-ERR [SYS/PERM] Authentication requires TLS.");
    let refused = client.command("AUTH PLAIN").await;
    assert_eq!(refused, "-ERR [SYS/PERM] Authentication requires TLS.");
    let refused = client.command("STAT").await;
    assert_eq!(refused, "-ERR Not authenticated.");
    // APOP n'est pas offert
    let refused = client.command("APOP jean 0123456789abcdef").await;
    assert_eq!(refused, "-ERR Unknown command.");

    // STLS : capacités d'après TLS
    let ok = client.command("STLS").await;
    assert_eq!(ok, "+OK Begin TLS negotiation now.");
    let (_, capabilities) = client.multi("CAPA").await;
    assert!(
        capabilities.contains(&"USER".to_string())
            && capabilities.contains(&"SASL PLAIN".to_string()),
        "{capabilities:?}"
    );
    assert!(
        !capabilities.contains(&"STLS".to_string()),
        "{capabilities:?}"
    );
    assert_eq!(client.command("STLS").await, "-ERR STLS not available.");
    // PASS sans USER, puis mot de passe faux, puis mot de passe sans la permission
    assert_eq!(client.command("PASS x").await, "-ERR Send USER first.");
    assert!(client
        .command("USER jean@alpha.test")
        .await
        .starts_with("+OK"));
    assert_eq!(
        client.command("PASS faux").await,
        "-ERR [AUTH] Authentication failed."
    );
    let forbidden = client.login("marie@alpha.test").await;
    assert_eq!(forbidden, "-ERR [AUTH] Authentication failed.");
    // Troisième échec (AUTH PLAIN avec réponse initiale) : fermeture
    let initial = STANDARD.encode("\0jean@alpha.test\0faux");
    let third = client.command(&format!("AUTH PLAIN {initial}")).await;
    assert_eq!(third, "-ERR [AUTH] Authentication failed.");
    assert!(client.closed().await);

    // STLS avec une commande lue d'avance : connexion fermée
    let (mut client, _) = Client::connect(&server).await;
    client.send("STLS\r\nUSER jean@alpha.test\r\n").await;
    assert_eq!(
        client.line().await.as_deref(),
        Some("+OK Begin TLS negotiation now.")
    );
    assert!(client.closed().await);

    // AUTH PLAIN avec continuation ; mécanisme inconnu ; annulation
    let (mut client, _) = Client::connect(&server).await;
    client.command("STLS").await;
    assert_eq!(
        client.command("AUTH CRAM-MD5").await,
        "-ERR Unsupported authentication mechanism."
    );
    assert_eq!(client.command("AUTH PLAIN").await, "+ ");
    assert_eq!(client.command("*").await, "-ERR Authentication cancelled.");
    assert_eq!(client.command("AUTH PLAIN").await, "+ ");
    let plain = STANDARD.encode(format!("\0jean@alpha.test\0{PASSWORD}"));
    let ok = client.command(&plain).await;
    assert!(ok.starts_with("+OK Mailbox ready, 3 messages"), "{ok}");
    assert_eq!(
        client.command("USER jean@alpha.test").await,
        "-ERR Already authenticated."
    );
    let (_, capabilities) = client.multi("CAPA").await;
    assert!(
        !capabilities.contains(&"USER".to_string()) && !capabilities.contains(&"STLS".to_string()),
        "{capabilities:?}"
    );
    assert_eq!(client.command("QUIT").await, "+OK Goodbye.");
    assert!(client.closed().await);

    let snapshot = server.handler.snapshot();
    assert_eq!(snapshot["auth.forbidden"], 1, "{snapshot:?}");
    assert!(snapshot["auth.invalid"] >= 2, "{snapshot:?}");
    assert_eq!(snapshot["auth.ok"], 1, "{snapshot:?}");
}

#[tokio::test]
async fn stat_list_uidl_retr_top_dele_rset_and_quit() {
    let (_bench, jean, server, _) = setup(Pop3Config::default(), false, budget()).await;
    let (mut client, greeting) = Client::connect(&server).await;
    assert!(greeting.starts_with("+OK"), "{greeting}");
    let (_, capabilities) = client.multi("CAPA").await;
    assert!(
        capabilities.contains(&"USER".to_string()) && !capabilities.contains(&"STLS".to_string()),
        "{capabilities:?}"
    );
    let ok = client.login("jean@alpha.test").await;
    let total = FIRST.len() + SECOND.len() + THIRD.len();
    assert_eq!(
        ok,
        format!("+OK Mailbox ready, 3 messages ({total} octets).")
    );
    assert_eq!(client.command("STAT").await, format!("+OK 3 {total}"));
    let (status, lines) = client.multi("LIST").await;
    assert_eq!(status, "+OK 3 messages");
    assert_eq!(
        lines,
        vec![
            format!("1 {}", FIRST.len()),
            format!("2 {}", SECOND.len()),
            format!("3 {}", THIRD.len())
        ]
    );
    assert_eq!(
        client.command("LIST 2").await,
        format!("+OK 2 {}", SECOND.len())
    );
    assert_eq!(client.command("LIST 4").await, "-ERR No such message.");
    assert_eq!(
        client.command("LIST 0").await,
        "-ERR Invalid message number."
    );
    let (_, uidl) = client.multi("UIDL").await;
    assert_eq!(uidl.len(), 3);
    let validity = uidl[0]
        .split_once(' ')
        .and_then(|(_, id)| id.split_once('.'))
        .map(|(validity, _)| validity.to_string())
        .expect("UIDVALIDITY");
    assert_eq!(
        uidl,
        vec![
            format!("1 {validity}.1"),
            format!("2 {validity}.2"),
            format!("3 {validity}.3")
        ]
    );
    assert_eq!(
        client.command("UIDL 3").await,
        format!("+OK 3 {validity}.3")
    );

    // RETR : message entier, points bourrés, \Seen posé
    assert_eq!(
        seen_flags(&jean, &jean.inbox).await,
        vec![(1, false), (2, false), (3, false)]
    );
    let (status, lines) = client.multi("RETR 1").await;
    assert_eq!(status, format!("+OK {} octets", FIRST.len()));
    assert_eq!(format!("{}\r\n", lines.join("\r\n")), FIRST);
    // TOP : en-têtes seuls, puis une ligne ; jamais \Seen
    let (status, lines) = client.multi("TOP 2 0").await;
    assert!(status.starts_with("+OK"), "{status}");
    assert_eq!(lines.last().map(String::as_str), Some(""));
    assert_eq!(lines.len(), 4, "{lines:?}");
    let (_, lines) = client.multi("TOP 2 1").await;
    assert_eq!(lines.last().map(String::as_str), Some("corps 1"));
    assert_eq!(
        seen_flags(&jean, &jean.inbox).await,
        vec![(1, true), (2, false), (3, false)]
    );

    // DELE, RSET, DELE, QUIT
    assert_eq!(
        client.command("DELE 1").await,
        "+OK Message marked as deleted."
    );
    assert_eq!(
        client.command("DELE 1").await,
        "-ERR Message is marked as deleted."
    );
    assert_eq!(
        client.command("RETR 1").await,
        "-ERR Message is marked as deleted."
    );
    let rest = SECOND.len() + THIRD.len();
    assert_eq!(client.command("STAT").await, format!("+OK 2 {rest}"));
    let (status, lines) = client.multi("LIST").await;
    assert_eq!(status, "+OK 2 messages");
    assert_eq!(lines[0], format!("2 {}", SECOND.len()));
    assert_eq!(
        client.command("RSET").await,
        format!("+OK 3 messages ({total} octets).")
    );
    client.command("DELE 1").await;
    client.command("DELE 3").await;
    assert_eq!(client.command("NOOP").await, "+OK");
    assert_eq!(
        client.command("QUIT").await,
        "+OK Goodbye, 2 messages deleted."
    );
    assert!(client.closed().await);
    assert_eq!(seen_flags(&jean, &jean.inbox).await, vec![(2, false)]);
    // Archive n'est jamais touchée par POP3
    assert_eq!(seen_flags(&jean, &jean.archive).await, vec![(1, false)]);

    // Nouvelle session : UIDL stable pour le message restant, renuméroté 1
    let (mut client, _) = Client::connect(&server).await;
    client.login("jean@alpha.test").await;
    let (_, uidl) = client.multi("UIDL").await;
    assert_eq!(uidl, vec![format!("1 {validity}.2")]);
    // Fermeture sans QUIT : rien n'est effacé
    client.command("DELE 1").await;
    drop(client);
    tokio::time::sleep(Duration::from_millis(200)).await;
    assert_eq!(seen_flags(&jean, &jean.inbox).await, vec![(2, false)]);

    let snapshot = server.handler.snapshot();
    assert_eq!(snapshot["messages_read"], 1, "{snapshot:?}");
    assert_eq!(snapshot["messages_top"], 2, "{snapshot:?}");
    assert_eq!(snapshot["messages_deleted"], 2, "{snapshot:?}");
    assert_eq!(snapshot["commands.retr.ok"], 1, "{snapshot:?}");
    assert_eq!(snapshot["commands.retr.err"], 1, "{snapshot:?}");
}

#[tokio::test]
async fn cohabitation_with_imap_and_mark_seen_off() {
    let config = Pop3Config {
        mark_seen: false,
        ..Pop3Config::default()
    };
    let (_bench, jean, server, _) = setup(config, false, budget()).await;
    let (mut client, _) = Client::connect(&server).await;
    client.login("jean@alpha.test").await;

    // pop3.mark_seen = false : RETR ne pose pas \Seen
    let (status, _) = client.multi("RETR 3").await;
    assert!(status.starts_with("+OK"), "{status}");
    assert_eq!(
        seen_flags(&jean, &jean.inbox).await,
        vec![(1, false), (2, false), (3, false)]
    );

    // Effacement par un autre logiciel (IMAP, même utilisateur) après la photographie
    jean.store
        .message_flags_set(FlagsSetParams {
            selection: MessageTarget::Uids {
                mailbox: jean.inbox.clone(),
                uids: vec![2],
            },
            add: Some(vec!["$deleted".to_string()]),
            ..FlagsSetParams::default()
        })
        .await
        .expect("\\Deleted");
    jean.store
        .message_expunge(ExpungeParams {
            mailbox: jean.inbox.clone(),
            uids: Some(vec![2]),
            ..ExpungeParams::default()
        })
        .await
        .expect("effacement");
    // La photographie ne change pas ; le message effacé n'est plus lisible
    assert!(client.command("STAT").await.starts_with("+OK 3 "));
    assert_eq!(
        client.command("RETR 2").await,
        "-ERR Message no longer exists."
    );
    // DELE du message effacé ailleurs et d'un autre : l'effacé est ignoré à QUIT
    client.command("DELE 2").await;
    client.command("DELE 1").await;
    assert_eq!(
        client.command("QUIT").await,
        "+OK Goodbye, 1 messages deleted."
    );
    assert_eq!(seen_flags(&jean, &jean.inbox).await, vec![(3, false)]);
}

#[tokio::test]
async fn account_limit_revocation_and_protocol_errors() {
    let config = Pop3Config {
        max_connections_per_account: 1,
        ..Pop3Config::default()
    };
    let (_bench, jean, server, revoked) = setup(config, false, budget()).await;
    let (mut first, _) = Client::connect(&server).await;
    assert!(first.login("jean@alpha.test").await.starts_with("+OK"));
    // Plafond du compte sur ce nœud : -ERR [IN-USE] et fermeture
    let (mut second, _) = Client::connect(&server).await;
    assert_eq!(
        second.login("jean@alpha.test").await,
        "-ERR [IN-USE] Too many connections for this account."
    );
    assert!(second.closed().await);

    // Session révoquée : -ERR [AUTH] et fermeture, rien n'est effacé
    first.command("DELE 1").await;
    revoked.store(true, Ordering::SeqCst);
    assert_eq!(
        first.command("QUIT").await,
        "-ERR [AUTH] Authentication no longer valid."
    );
    assert!(first.closed().await);
    revoked.store(false, Ordering::SeqCst);
    assert_eq!(seen_flags(&jean, &jean.inbox).await.len(), 3);

    // Lignes refusées : trop longue, sans CR ; la troisième ferme avant l'authentification
    tokio::time::sleep(Duration::from_millis(200)).await;
    let (mut client, _) = Client::connect(&server).await;
    let long = client.command(&format!("USER {}", "a".repeat(600))).await;
    assert_eq!(long, "-ERR Line too long.");
    client.send("NOOP\n").await;
    assert_eq!(
        client.line().await.as_deref(),
        Some("-ERR Lines must end with CRLF.")
    );
    assert_eq!(client.command("FROB").await, "-ERR Unknown command.");
    assert_eq!(
        client.line().await.as_deref(),
        Some("-ERR Too many protocol errors.")
    );
    assert!(client.closed().await);

    // Commandes enchaînées (PIPELINING) : réponses dans l'ordre
    let (mut client, _) = Client::connect(&server).await;
    client
        .send(&format!(
            "USER jean@alpha.test\r\nPASS {PASSWORD}\r\nSTAT\r\nLIST 1\r\nQUIT\r\n"
        ))
        .await;
    let mut lines = Vec::new();
    while let Some(line) = client.line().await {
        lines.push(line);
    }
    assert_eq!(lines.len(), 5, "{lines:?}");
    assert!(lines[2].starts_with("+OK 3 "), "{lines:?}");
    assert_eq!(lines[4], "+OK Goodbye.");
}

#[tokio::test]
async fn a_large_message_is_streamed_in_bounded_memory() {
    // Budget de 2 Mio : la photographie et le tampon d'envoi tiennent, pas un message de 4 Mio
    let budget = MemoryBudget::new(2 << 20);
    let (bench, jean, server, _) = setup(Pop3Config::default(), false, budget).await;
    let mut raw = String::from("From: Paul <paul@ailleurs.test>\r\nSubject: Gros\r\n\r\n");
    let mut line = 0;
    while raw.len() < 4 << 20 {
        // Une ligne sur trois commence par un point
        if line % 3 == 0 {
            raw.push('.');
        }
        raw.push_str(&format!(
            "ligne {line:08} du grand message, texte de remplissage\r\n"
        ));
        line += 1;
    }
    deliver(&bench, &jean, &jean.inbox, &raw).await;
    let (mut client, _) = Client::connect(&server).await;
    client.login("jean@alpha.test").await;
    let (status, lines) = client.multi("RETR 4").await;
    assert_eq!(status, format!("+OK {} octets", raw.len()));
    assert_eq!(format!("{}\r\n", lines.join("\r\n")), raw);
    // La mémoire de l'envoi est rendue : seule la base de la connexion reste réservée
    assert_eq!(client.command("NOOP").await, "+OK");
    assert!(
        server.budget.used() <= 128 * 1024,
        "{}",
        server.budget.used()
    );

    // Budget trop petit pour la photographie : refus net, rien de servi
    let tiny = MemoryBudget::new(128 * 1024);
    let mut authenticator = FakeAuthenticator::default();
    authenticator.users.insert(
        "jean@alpha.test".into(),
        Known {
            store: jean.store.clone(),
            permitted: true,
            revoked: Arc::new(AtomicBool::new(false)),
        },
    );
    let small = serve(&bench, authenticator, Pop3Config::default(), false, tiny).await;
    let (mut client, _) = Client::connect(&small).await;
    assert_eq!(
        client.login("jean@alpha.test").await,
        "-ERR [SYS/TEMP] Server memory exhausted, try again later."
    );
    assert_eq!(client.command("STAT").await, "-ERR Not authenticated.");
}
