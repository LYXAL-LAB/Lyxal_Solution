// SPDX-License-Identifier: AGPL-3.0-only

//! Session IMAP de bout en bout (sous-lot 8c), par dialogues scriptés sur une vraie socket
//! (base embarquée, support disque chiffré) : capacités avant et après TLS, `LOGINDISABLED`,
//! `STARTTLS` (mise à niveau d'essai, sans chiffrement : le vrai TLS est essayé par
//! `lyxal-groupware`), `LOGIN` et `AUTHENTICATE PLAIN`, échecs, révocation, limite par compte ;
//! dossiers ; `SELECT`/`EXAMINE`, `FETCH` de chaque élément ; `STORE`, `COPY`, `MOVE`,
//! `EXPUNGE`, `APPEND` ; vue tenue pendant des remises et des effacements concurrents ; bornes
//! des littéraux. L'authentificateur est celui des essais (le vrai, celui de `lyxal_auth`, est
//! branché par l'hôte).

use async_trait::async_trait;
use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use bytes::Bytes;
use lyxal_mail::changes::ChangeHub;
use lyxal_mail::imap::{ImapConfig, ImapHandler, ImapServices};
use lyxal_mail::login::{LoginAttempt, LoginRefusal, MailAuthenticator, MailUser};
use lyxal_mail::models::{ExpungeParams, FlagsSetParams, Message, MessageTarget};
use lyxal_mail::net::{
    BoxedStream, ConnectionInfo, MailProtocol, MemoryBudget, MemoryClass, NetError, Session,
    SessionHandler, SessionLimits, TlsInfo, TlsState, TlsUpgrade,
};
use lyxal_mail::{Delivery, DeliveryFlags, MailError, MailIngest, MailResult, MailStore};
use lyxal_runtime::worker::CancellationToken;
use lyxal_surreal::ConflictReplay;
use std::collections::HashMap;
use std::net::SocketAddr;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::net::tcp::{OwnedReadHalf, OwnedWriteHalf};
use tokio::net::{TcpListener, TcpStream};

use crate::support::{bench, Bench, Person};

pub(crate) const PASSWORD: &str = "mot-de-passe-application";

pub(crate) const MESSAGE: &str = "From: Paul <paul@ailleurs.test>\r\n\
To: Jean <jean@alpha.test>\r\n\
Subject: Devis\r\n\
Date: Tue, 3 Nov 2026 10:00:00 +0100\r\n\
Message-ID: <devis@ailleurs.test>\r\n\
MIME-Version: 1.0\r\n\
Content-Type: multipart/mixed; boundary=b\r\n\
\r\n\
--b\r\n\
Content-Type: text/plain; charset=utf-8\r\n\
Content-Transfer-Encoding: quoted-printable\r\n\
\r\n\
Caf=C3=A9 noir\r\n\
--b\r\n\
Content-Type: application/pdf; name=devis.pdf\r\n\
Content-Transfer-Encoding: base64\r\n\
Content-Disposition: attachment; filename=devis.pdf\r\n\
\r\n\
JVBERi0x\r\n\
--b\r\n\
Content-Type: application/x-test\r\n\
Content-Transfer-Encoding: x-inconnu\r\n\
\r\n\
abc\r\n\
--b--\r\n";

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
    /// Faux : le mot de passe n'a pas `mail.mailbox.access`.
    pub(crate) permitted: bool,
    /// Session révoquée : le store est refusé à la commande suivante.
    pub(crate) revoked: Arc<AtomicBool>,
    /// Base indisponible : le store est refusé (`Unavailable`) tant que l'indicateur est levé.
    pub(crate) unavailable: Arc<AtomicBool>,
}

/// Authentificateur d'essai : identifiant → compte ; mot de passe unique.
#[derive(Default)]
pub(crate) struct FakeAuthenticator {
    pub(crate) users: HashMap<String, Known>,
}

struct FakeUser {
    store: MailStore,
    revoked: Arc<AtomicBool>,
    unavailable: Arc<AtomicBool>,
}

#[async_trait]
impl MailAuthenticator for FakeAuthenticator {
    async fn authenticate(&self, attempt: LoginAttempt) -> Result<Box<dyn MailUser>, LoginRefusal> {
        assert_eq!(attempt.protocol, MailProtocol::Imap);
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
            unavailable: known.unavailable.clone(),
        }))
    }
}

#[async_trait]
impl MailUser for FakeUser {
    async fn store(&mut self) -> Result<MailStore, LoginRefusal> {
        if self.revoked.load(Ordering::SeqCst) {
            return Err(LoginRefusal::Invalid);
        }
        if self.unavailable.load(Ordering::SeqCst) {
            return Err(LoginRefusal::Unavailable);
        }
        Ok(self.store.clone())
    }
}

/// Mode TLS de l'écoute d'essai.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Tls {
    /// Port 143 : clair, STARTTLS offert.
    StartTls,
    /// Port 993 : chiffré dès la connexion.
    Implicit,
}

pub(crate) struct Server {
    pub(crate) address: SocketAddr,
    pub(crate) handler: ImapHandler,
    budget: MemoryBudget,
    shutdown: CancellationToken,
}

impl Drop for Server {
    fn drop(&mut self) {
        self.shutdown.cancel();
    }
}

pub(crate) async fn serve(
    bench: &Bench,
    authenticator: impl MailAuthenticator + 'static,
    config: ImapConfig,
    tls: Tls,
    budget: MemoryBudget,
    changes: ChangeHub,
) -> Server {
    serve_with_search(bench, authenticator, config, tls, budget, changes, None).await
}

/// Comme [`serve`], avec l'index plein texte du nœud (`search`).
pub(crate) async fn serve_with_search(
    bench: &Bench,
    authenticator: impl MailAuthenticator + 'static,
    config: ImapConfig,
    tls: Tls,
    budget: MemoryBudget,
    changes: ChangeHub,
    search: Option<lyxal_mail::SearchIndex>,
) -> Server {
    let handler = ImapHandler::new(
        config,
        ImapServices {
            content: bench.content.clone(),
            ingest: bench.ingest.clone(),
            budget: budget.clone(),
            authenticator: Arc::new(authenticator),
            changes,
            search,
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
                    listener_id: "imap".into(),
                    protocol: MailProtocol::Imap,
                    session_id: next,
                    local: address,
                    remote,
                    via_proxy: false,
                    tls: match tls {
                        Tls::StartTls => TlsState::Plain,
                        Tls::Implicit => TlsState::Implicit(tls_info()),
                    },
                },
                SessionLimits {
                    idle: Duration::from_secs(1800),
                    write_stall: Duration::from_secs(60),
                },
                stop.child_token(),
                memory,
                Box::new(stream),
                (tls == Tls::StartTls).then(|| Arc::new(EchoUpgrade) as Arc<dyn TlsUpgrade>),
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

/// Client IMAP scripté.
pub(crate) struct Client {
    pub(crate) reader: BufReader<OwnedReadHalf>,
    pub(crate) writer: OwnedWriteHalf,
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

    /// Une ligne de réponse, littéraux compris (leur contenu est recopié dans la ligne).
    pub(crate) async fn line(&mut self) -> Option<String> {
        let mut text = String::new();
        loop {
            let mut raw = Vec::new();
            // Délai large : la suite entière tourne en parallèle sur une machine partagée
            let read = tokio::time::timeout(
                Duration::from_secs(120),
                self.reader.read_until(b'\n', &mut raw),
            )
            .await
            .expect("réponse dans le délai")
            .expect("lecture");
            if read == 0 {
                return (!text.is_empty()).then_some(text);
            }
            let chunk = String::from_utf8_lossy(&raw).into_owned();
            let trimmed = chunk.trim_end_matches("\r\n");
            let literal = trimmed
                .strip_suffix('}')
                .and_then(|head| head.rsplit_once('{'))
                .and_then(|(_, digits)| digits.parse::<usize>().ok());
            match literal {
                Some(size) => {
                    text.push_str(&chunk);
                    let mut content = vec![0; size];
                    self.reader
                        .read_exact(&mut content)
                        .await
                        .expect("littéral");
                    text.push_str(&String::from_utf8_lossy(&content));
                }
                None => {
                    text.push_str(trimmed);
                    return Some(text);
                }
            }
        }
    }

    pub(crate) async fn send(&mut self, text: &str) {
        self.writer
            .write_all(text.as_bytes())
            .await
            .expect("écriture");
    }

    /// Lignes jusqu'à la réponse étiquetée `tag` (ou la fermeture : « fermée »).
    pub(crate) async fn until(&mut self, tag: &str) -> String {
        let mut lines = Vec::new();
        loop {
            match self.line().await {
                Some(line) => {
                    let done = line.starts_with(&format!("{tag} "));
                    lines.push(line);
                    if done {
                        return lines.join("\n");
                    }
                }
                None => {
                    lines.push("fermée".to_string());
                    return lines.join("\n");
                }
            }
        }
    }

    pub(crate) async fn command(&mut self, tag: &str, command: &str) -> String {
        self.send(&format!("{tag} {command}\r\n")).await;
        self.until(tag).await
    }

    pub(crate) async fn login(&mut self, user: &str) -> String {
        self.command("l", &format!("LOGIN {user} {PASSWORD}")).await
    }

    /// Vrai si le serveur ferme la connexion (les lignes qui restent, `* BYE`, sont lues).
    pub(crate) async fn closed(&mut self) -> bool {
        for _ in 0..4 {
            if self.line().await.is_none() {
                return true;
            }
        }
        false
    }
}

/// Dernière ligne (réponse étiquetée).
pub(crate) fn last(response: &str) -> &str {
    response.lines().last().unwrap_or_default()
}

/// Remise d'essai rejouée, comme les remises du service, tant que la base la refuse pour
/// conflit de transaction passager (annulée par la base, sans effet) : 7 rejeux au plus ; toute
/// autre erreur est rendue telle quelle.
pub(crate) async fn deliver_retrying(
    ingest: &MailIngest,
    store: &MailStore,
    delivery: Delivery,
) -> MailResult<Message> {
    ConflictReplay::new(7)
        .run_with(
            MailError::surreal,
            || {},
            || ingest.deliver(store, delivery.clone()),
        )
        .await
}

pub(crate) async fn deliver(bench: &Bench, person: &Person, mailbox: &str, raw: &str) -> i64 {
    deliver_retrying(
        &bench.ingest,
        &person.store,
        Delivery {
            account: person.account.clone(),
            mailbox: mailbox.to_string(),
            raw: Bytes::from(raw.to_string()),
            received_at: None,
            flags: DeliveryFlags::default(),
        },
    )
    .await
    .expect("dépôt")
    .uid
}

/// Banc : jean (permis), marie (mot de passe sans `mail.mailbox.access`).
pub(crate) async fn setup(
    config: ImapConfig,
    tls: Tls,
) -> (Bench, Person, Server, Arc<AtomicBool>) {
    setup_with_budget(config, tls, MemoryBudget::new(256 << 20)).await
}

/// Banc dont le budget mémoire du nœud est `budget`.
async fn setup_with_budget(
    config: ImapConfig,
    tls: Tls,
    budget: MemoryBudget,
) -> (Bench, Person, Server, Arc<AtomicBool>) {
    let bench = bench().await;
    let domain = bench.domain("alpha").await;
    let jean = bench.person("jean", "alpha", &domain).await;
    let marie = bench.person("marie", "alpha", &domain).await;
    let revoked = Arc::new(AtomicBool::new(false));
    let mut authenticator = FakeAuthenticator::default();
    authenticator.users.insert(
        "jean@alpha.test".into(),
        Known {
            store: jean.store.clone(),
            permitted: true,
            revoked: revoked.clone(),
            unavailable: Arc::new(AtomicBool::new(false)),
        },
    );
    authenticator.users.insert(
        "marie@alpha.test".into(),
        Known {
            store: marie.store.clone(),
            permitted: false,
            revoked: Arc::new(AtomicBool::new(false)),
            unavailable: Arc::new(AtomicBool::new(false)),
        },
    );
    let server = serve(
        &bench,
        authenticator,
        config,
        tls,
        budget,
        ChangeHub::default(),
    )
    .await;
    (bench, jean, server, revoked)
}

#[tokio::test]
async fn connection_tls_and_authentication() {
    let (_bench, _jean, server, revoked) = setup(ImapConfig::default(), Tls::StartTls).await;

    // Port 143 avant TLS : STARTTLS, LOGINDISABLED, aucun AUTH=
    let (mut client, greeting) = Client::connect(&server).await;
    assert!(
        greeting.starts_with("* OK [CAPABILITY IMAP4rev2 IMAP4rev1 STARTTLS LOGINDISABLED"),
        "{greeting}"
    );
    assert!(!greeting.contains("AUTH="), "{greeting}");
    let refused = client.command("a", "LOGIN jean@alpha.test x").await;
    assert!(
        last(&refused).starts_with("a NO [PRIVACYREQUIRED]"),
        "{refused}"
    );
    let refused = client.command("b", "AUTHENTICATE PLAIN").await;
    assert!(
        last(&refused).starts_with("b NO [PRIVACYREQUIRED]"),
        "{refused}"
    );
    let refused = client.command("c", "SELECT INBOX").await;
    assert!(last(&refused).starts_with("c BAD"), "{refused}");
    let id = client.command("d", "ID (\"name\" \"Essai\")").await;
    assert!(id.contains("* ID NIL"), "{id}");
    let tls = client.command("e", "STARTTLS").await;
    assert!(last(&tls).starts_with("e OK"), "{tls}");
    let capabilities = client.command("f", "CAPABILITY").await;
    assert!(
        capabilities.contains("AUTH=PLAIN SASL-IR"),
        "{capabilities}"
    );
    assert!(!capabilities.contains("LOGINDISABLED"), "{capabilities}");
    // AUTHENTICATE PLAIN avec continuation
    client.send("g AUTHENTICATE PLAIN\r\n").await;
    let plus = client.line().await.expect("continuation");
    assert!(plus.starts_with('+'), "{plus}");
    let plain = STANDARD.encode(format!("\0jean@alpha.test\0{PASSWORD}"));
    client.send(&format!("{plain}\r\n")).await;
    let ok = client.until("g").await;
    assert!(last(&ok).starts_with("g OK [CAPABILITY IMAP4rev2"), "{ok}");
    assert!(
        ok.contains("APPENDLIMIT=") && ok.contains("MOVE") && ok.contains("IDLE"),
        "{ok}"
    );
    assert!(
        ok.contains("CONDSTORE QRESYNC") && ok.contains("ESEARCH") && ok.contains("WITHIN"),
        "{ok}"
    );
    let again = client.login("jean@alpha.test").await;
    assert!(last(&again).starts_with("l BAD"), "{again}");
    // Session révoquée : BYE à la commande suivante
    revoked.store(true, Ordering::SeqCst);
    let bye = client.command("h", "LIST \"\" \"*\"").await;
    assert!(bye.contains("* BYE"), "{bye}");
    revoked.store(false, Ordering::SeqCst);

    // STARTTLS avec une commande lue d'avance : connexion fermée
    let (mut client, _) = Client::connect(&server).await;
    client.send("a STARTTLS\r\nb NOOP\r\n").await;
    let response = client.until("a").await;
    assert!(last(&response).starts_with("a OK"), "{response}");
    assert!(client.closed().await);

    // Échecs : mot de passe faux, sans permission, SASL-IR ; le troisième ferme
    let (mut client, _) = Client::connect(&server).await;
    client.command("s", "STARTTLS").await;
    let wrong = client.command("a", "LOGIN jean@alpha.test faux").await;
    assert!(
        last(&wrong).starts_with("a NO [AUTHENTICATIONFAILED]"),
        "{wrong}"
    );
    let forbidden = client.login("marie@alpha.test").await;
    assert!(
        last(&forbidden).starts_with("l NO [AUTHENTICATIONFAILED]"),
        "{forbidden}"
    );
    let initial = STANDARD.encode("\0jean@alpha.test\0faux");
    let third = client
        .command("c", &format!("AUTHENTICATE PLAIN {initial}"))
        .await;
    assert!(third.contains("c NO [AUTHENTICATIONFAILED]"), "{third}");
    assert!(third.contains("* BYE"), "{third}");
    assert!(client.closed().await);

    let snapshot = server.handler.snapshot();
    assert_eq!(snapshot["auth.forbidden"], 1);
    assert!(snapshot["auth.invalid"] >= 2);
}

#[tokio::test]
async fn implicit_tls_sasl_ir_account_limit_and_protocol_errors() {
    let config = ImapConfig {
        max_connections_per_account: 1,
        ..ImapConfig::default()
    };
    let (_bench, _jean, server, _) = setup(config, Tls::Implicit).await;
    let (mut first, greeting) = Client::connect(&server).await;
    assert!(
        greeting.contains("AUTH=PLAIN") && !greeting.contains("STARTTLS"),
        "{greeting}"
    );
    let initial = STANDARD.encode(format!("\0jean@alpha.test\0{PASSWORD}"));
    let ok = first
        .command("a", &format!("AUTHENTICATE PLAIN {initial}"))
        .await;
    assert!(last(&ok).starts_with("a OK"), "{ok}");
    // Plafond du compte sur ce nœud : NO [LIMIT] puis BYE
    let (mut second, _) = Client::connect(&server).await;
    let refused = second.login("jean@alpha.test").await;
    assert!(
        refused.contains("l NO [LIMIT]") && refused.contains("* BYE"),
        "{refused}"
    );
    drop(first);
    tokio::time::sleep(Duration::from_millis(200)).await;
    let (mut third, _) = Client::connect(&server).await;
    let ok = third.login("jean@alpha.test").await;
    assert!(last(&ok).starts_with("l OK"), "{ok}");
    // Littéral non synchronisé de plus de 4 096 octets : refusé avant lecture, fermeture
    third.send("b APPEND INBOX {5000+}\r\n").await;
    let refused = third.until("b").await;
    assert!(refused.contains("b BAD [TOOBIG]"), "{refused}");
    assert!(third.closed().await);

    // Trois BAD avant authentification : fermeture
    let (mut client, _) = Client::connect(&server).await;
    for tag in ["a", "b"] {
        let bad = client.command(tag, "FROB").await;
        assert!(last(&bad).starts_with(&format!("{tag} BAD")), "{bad}");
    }
    let bad = client.command("c", "FROB").await;
    assert!(last(&bad).starts_with("c BAD"), "{bad}");
    let bye = client.line().await.expect("BYE");
    assert!(bye.starts_with("* BYE"), "{bye}");
    assert!(client.closed().await);
}

#[tokio::test]
async fn mailboxes_list_create_delete_rename_subscribe_status_quota() {
    let (_bench, _jean, server, _) = setup(ImapConfig::default(), Tls::Implicit).await;
    let (mut client, _) = Client::connect(&server).await;
    client.login("jean@alpha.test").await;

    let list = client.command("a", "LIST \"\" \"*\"").await;
    assert!(
        list.contains("* LIST (\\HasNoChildren) \"/\" \"INBOX\""),
        "{list}"
    );
    assert!(
        list.contains("(\\HasNoChildren \\Sent) \"/\" \"Sent\""),
        "{list}"
    );
    assert!(
        list.contains("\\Archive") && list.contains("\\Trash"),
        "{list}"
    );
    let separator = client.command("b", "LIST \"\" \"\"").await;
    assert!(
        separator.contains("* LIST (\\NoSelect) \"/\" \"\""),
        "{separator}"
    );

    let created = client.command("c", "CREATE Projets/2026/Chantier").await;
    assert!(last(&created).starts_with("c OK"), "{created}");
    let list = client.command("d", "LIST \"\" \"Projets/%\"").await;
    assert!(
        list.contains("(\\HasChildren) \"/\" \"Projets/2026\""),
        "{list}"
    );
    assert!(!list.contains("Chantier"), "{list}");
    let exists = client.command("e", "CREATE Projets").await;
    assert!(
        last(&exists).starts_with("e NO [ALREADYEXISTS]"),
        "{exists}"
    );
    let inbox = client.command("f", "CREATE inbox").await;
    assert!(last(&inbox).starts_with("f NO [ALREADYEXISTS]"), "{inbox}");
    let wildcard = client.command("g", "CREATE \"a*b\"").await;
    assert!(last(&wildcard).starts_with("g NO [CANNOT]"), "{wildcard}");
    let role = client.command("h", "CREATE Envoyes (USE (\\Sent))").await;
    assert!(last(&role).starts_with("h NO [USEATTR]"), "{role}");
    // \\Flagged (dossier virtuel) : non offert, refusé dès la lecture des arguments
    let flagged = client
        .command("i", "CREATE Marques (USE (\\Flagged))")
        .await;
    assert!(last(&flagged).starts_with("i BAD"), "{flagged}");

    // Hiérarchie : parent refusé, INBOX refusée
    let parent = client.command("j", "DELETE Projets/2026").await;
    assert!(last(&parent).starts_with("j NO [HASCHILDREN]"), "{parent}");
    let inbox = client.command("k", "DELETE INBOX").await;
    assert!(last(&inbox).starts_with("k NO [CANNOT]"), "{inbox}");
    let rename = client.command("l", "RENAME INBOX Ancienne").await;
    assert!(last(&rename).starts_with("l NO [CANNOT]"), "{rename}");
    let renamed = client.command("m", "RENAME Projets Dossiers/Projets").await;
    assert!(last(&renamed).starts_with("m OK"), "{renamed}");
    let list = client.command("n", "LIST \"\" \"Dossiers/*\"").await;
    assert!(
        list.contains("\"Dossiers/Projets/2026/Chantier\""),
        "{list}"
    );
    let missing = client.command("o", "DELETE Inconnu").await;
    assert!(
        last(&missing).starts_with("o NO [NONEXISTENT]"),
        "{missing}"
    );

    // Abonnements : un nom inexistant, LIST (SUBSCRIBED), LSUB et ses parents
    let subscribed = client.command("p", "SUBSCRIBE Futur/Idees").await;
    assert!(last(&subscribed).starts_with("p OK"), "{subscribed}");
    let list = client
        .command("q", "LIST (SUBSCRIBED) \"\" \"Futur*\"")
        .await;
    assert!(
        list.contains("(\\Subscribed \\NonExistent) \"/\" \"Futur/Idees\""),
        "{list}"
    );
    let lsub = client.command("r", "LSUB \"\" \"%\"").await;
    assert!(
        lsub.contains("* LSUB (\\NoSelect) \"/\" \"Futur\""),
        "{lsub}"
    );
    let unsubscribed = client.command("s", "UNSUBSCRIBE Futur/Idees").await;
    assert!(last(&unsubscribed).starts_with("s OK"), "{unsubscribed}");

    // Noms UTF-7 modifié (rev1) et UTF-8 (rev2), forme NFC
    let created = client.command("t", "CREATE \"R&AOk-sum&AOk-\"").await;
    assert!(last(&created).starts_with("t OK"), "{created}");
    client.command("u", "ENABLE IMAP4rev2").await;
    // « Résumé » décomposé : même dossier une fois mis en forme NFC
    let decomposed = client.command("v", "CREATE \"Re\u{301}sume\u{301}\"").await;
    assert!(
        last(&decomposed).starts_with("v NO [ALREADYEXISTS]"),
        "{decomposed}"
    );
    let list = client
        .command(
            "w",
            "LIST \"\" \"R*\" RETURN (STATUS (MESSAGES UNSEEN SIZE))",
        )
        .await;
    assert!(list.contains("\"Résumé\""), "{list}");
    assert!(
        list.contains("* STATUS \"Résumé\" (MESSAGES 0 UNSEEN 0 SIZE 0)"),
        "{list}"
    );

    let status = client
        .command(
            "x",
            "STATUS INBOX (MESSAGES UIDNEXT UIDVALIDITY DELETED RECENT MAILBOXID)",
        )
        .await;
    assert!(
        status.contains("* STATUS \"INBOX\" (MESSAGES 0 UIDNEXT 1 UIDVALIDITY"),
        "{status}"
    );
    assert!(status.contains("MAILBOXID ("), "{status}");
    let namespace = client.command("y", "NAMESPACE").await;
    assert!(
        namespace.contains("* NAMESPACE ((\"\" \"/\")) NIL NIL"),
        "{namespace}"
    );
    let quota = client.command("z", "GETQUOTAROOT INBOX").await;
    assert!(quota.contains("* QUOTAROOT \"INBOX\" \"\""), "{quota}");
    let set = client.command("za", "SETQUOTA \"\" (STORAGE 10)").await;
    assert!(last(&set).starts_with("za NO [NOPERM]"), "{set}");
    let other = client.command("zb", "GETQUOTA \"autre\"").await;
    assert!(last(&other).starts_with("zb NO [NONEXISTENT]"), "{other}");
}

#[tokio::test]
async fn select_and_fetch_every_item() {
    let (bench, jean, server, _) = setup(ImapConfig::default(), Tls::Implicit).await;
    deliver(&bench, &jean, &jean.inbox, MESSAGE).await;
    deliver(
        &bench,
        &jean,
        &jean.inbox,
        "From: a@b.test\r\nSubject: Deux\r\n\r\nCorps\r\n",
    )
    .await;
    let (mut client, _) = Client::connect(&server).await;
    client.login("jean@alpha.test").await;

    // EXAMINE (rev1) : lecture seule, aucun \Seen posé
    let examined = client.command("a", "EXAMINE INBOX").await;
    assert!(
        examined.contains("* 2 EXISTS") && examined.contains("* 0 RECENT"),
        "{examined}"
    );
    assert!(examined.contains("[PERMANENTFLAGS ()]"), "{examined}");
    assert!(
        last(&examined).starts_with("a OK [READ-ONLY]"),
        "{examined}"
    );
    let body = client.command("b", "FETCH 1 BODY[1]").await;
    assert!(body.contains("BODY[1] {14}\r\nCaf=C3=A9 noir"), "{body}");
    let flags = client.command("c", "FETCH 1 FLAGS").await;
    assert!(flags.contains("* 1 FETCH (FLAGS ())"), "{flags}");

    // SELECT (rev2) : LIST dans la réponse, PERMANENTFLAGS avec \*
    client.command("d", "ENABLE IMAP4rev2").await;
    let selected = client.command("e", "SELECT INBOX").await;
    assert!(selected.contains("* OK [CLOSED]"), "{selected}");
    assert!(selected.contains("* LIST () \"/\" \"INBOX\""), "{selected}");
    assert!(
        selected.contains("\\*)]") && selected.contains("[UIDNEXT 3]"),
        "{selected}"
    );
    assert!(!selected.contains("RECENT"), "{selected}");
    assert!(
        last(&selected).starts_with("e OK [READ-WRITE]"),
        "{selected}"
    );

    let meta = client
        .command("f", "UID FETCH 1 (UID FLAGS INTERNALDATE RFC822.SIZE ENVELOPE BODYSTRUCTURE EMAILID THREADID)")
        .await;
    assert!(
        meta.contains(&format!("RFC822.SIZE {}", MESSAGE.len())),
        "{meta}"
    );
    assert!(
        meta.contains("ENVELOPE (\"Tue, 3 Nov 2026 10:00:00 +0100\" \"Devis\""),
        "{meta}"
    );
    assert!(
        meta.contains("((\"Paul\" NIL \"paul\" \"ailleurs.test\"))"),
        "{meta}"
    );
    assert!(
        meta.contains("BODYSTRUCTURE ((\"text\" \"plain\""),
        "{meta}"
    );
    assert!(meta.contains("\"mixed\""), "{meta}");
    assert!(
        meta.contains("EMAILID (") && meta.contains("THREADID ("),
        "{meta}"
    );
    let header = client
        .command("g", "UID FETCH 1 (BODY.PEEK[HEADER.FIELDS (subject from)])")
        .await;
    assert!(
        header.contains("From: Paul <paul@ailleurs.test>\r\nSubject: Devis\r\n\r\n"),
        "{header}"
    );
    assert!(!header.contains("Message-ID"), "{header}");
    let partial = client.command("h", "UID FETCH 1 BODY.PEEK[]<0.4>").await;
    assert!(partial.contains("BODY[]<0> {4}\r\nFrom"), "{partial}");
    let mime = client.command("i", "UID FETCH 1 BODY.PEEK[2.MIME]").await;
    assert!(mime.contains("Content-Type: application/pdf"), "{mime}");
    let binary = client
        .command("j", "UID FETCH 1 (BINARY.SIZE[2] BINARY.PEEK[1])")
        .await;
    assert!(binary.contains("BINARY.SIZE[2] 6"), "{binary}");
    assert!(binary.contains("BINARY[1] ~{"), "{binary}");
    assert!(binary.contains("Café noir"), "{binary}");
    let unknown = client.command("k", "UID FETCH 1 BINARY.PEEK[3]").await;
    assert!(
        last(&unknown).starts_with("k NO [UNKNOWN-CTE]"),
        "{unknown}"
    );
    let missing = client.command("l", "UID FETCH 1 BODY.PEEK[9]").await;
    assert!(missing.contains("BODY[9] NIL"), "{missing}");
    // RFC822.TEXT et BODY[] sans PEEK : \Seen posé et annoncé
    let rfc822 = client
        .command("m", "FETCH 2 (RFC822.HEADER RFC822.TEXT)")
        .await;
    assert!(rfc822.contains("RFC822.TEXT {7}\r\nCorps\r\n"), "{rfc822}");
    assert!(rfc822.contains("FLAGS (\\Seen)"), "{rfc822}");
    let full = client.command("n", "FETCH 1 BODY[1]").await;
    assert!(full.contains("FLAGS (\\Seen)"), "{full}");
    let flags = client.command("o", "FETCH 1:* (FLAGS)").await;
    assert!(flags.contains("* 1 FETCH (FLAGS (\\Seen))"), "{flags}");
    assert!(flags.contains("* 2 FETCH (FLAGS (\\Seen))"), "{flags}");
    // MODSEQ active CONDSTORE : HIGHESTMODSEQ annoncé d'abord (sous-lot 8d)
    let modseq = client.command("p", "FETCH 1 (MODSEQ)").await;
    assert!(modseq.starts_with("* OK [HIGHESTMODSEQ "), "{modseq}");
    assert!(modseq.contains("* 1 FETCH (MODSEQ ("), "{modseq}");
    let search = client.command("q", "SEARCH ALL").await;
    assert!(search.contains("* ESEARCH (TAG \"q\") ALL 1:2"), "{search}");
}

/// Message de trois pièces jointes Base64 de `decoded` octets chacune.
fn three_attachments(decoded: usize) -> String {
    let data: Vec<u8> = (0..decoded).map(|i| (i % 251) as u8).collect();
    let encoded = STANDARD.encode(&data);
    let mut body = String::with_capacity(encoded.len() * 79 / 76);
    for line in encoded.as_bytes().chunks(76) {
        body.push_str(std::str::from_utf8(line).expect("Base64"));
        body.push_str("\r\n");
    }
    let mut message = String::from(
        "From: a@b.test\r\nSubject: Gros\r\nMIME-Version: 1.0\r\n\
         Content-Type: multipart/mixed; boundary=g\r\n\r\n",
    );
    for _ in 0..3 {
        message.push_str(
            "--g\r\nContent-Type: application/octet-stream\r\n\
             Content-Transfer-Encoding: base64\r\n\r\n",
        );
        message.push_str(&body);
    }
    message.push_str("--g--\r\n");
    message
}

#[tokio::test]
async fn fetch_buffers_stay_within_the_memory_budget() {
    // Budget de 4 Mio : 3 Mio pour la classe « lecture ». Chaque partie : ~985 Kio lus,
    // 720 Kio décodés puis écrits ; deux réponses tiennent ensemble, pas trois
    const DECODED: usize = 720 * 1024;
    let (bench, jean, server, _) = setup_with_budget(
        ImapConfig::default(),
        Tls::Implicit,
        MemoryBudget::new(4 << 20),
    )
    .await;
    deliver(&bench, &jean, &jean.inbox, &three_attachments(DECODED)).await;
    let (mut client, _) = Client::connect(&server).await;
    client.login("jean@alpha.test").await;
    client.command("a", "SELECT INBOX").await;
    let base = server.budget.used();

    // Servies tour à tour : chaque partie seule, puis deux ensemble
    for part in 1..=3 {
        let one = client
            .command("b", &format!("UID FETCH 1 BINARY.PEEK[{part}]"))
            .await;
        assert!(last(&one).starts_with("b OK"), "partie {part}");
        assert!(one.contains(&format!("BINARY[{part}] ~{{{DECODED}}}")));
        assert_eq!(server.budget.used(), base, "partie {part}");
    }
    let two = client
        .command("c", "UID FETCH 1 (BINARY.PEEK[1] BINARY.PEEK[3])")
        .await;
    assert!(last(&two).starts_with("c OK"), "{}", last(&two));
    assert!(two.contains(&format!("BINARY[3] ~{{{DECODED}}}")));
    assert_eq!(server.budget.used(), base);

    // Trois réponses gardées ensemble dépasseraient le budget : refus net, rien d'écrit
    let three = client
        .command(
            "d",
            "UID FETCH 1 (BINARY.PEEK[1] BINARY.PEEK[2] BINARY.PEEK[3])",
        )
        .await;
    assert!(last(&three).starts_with("d NO [LIMIT]"), "{}", last(&three));
    assert!(!three.contains("BINARY["), "réponse partielle écrite");
    assert_eq!(server.budget.used(), base);
    assert!(server.budget.used() <= server.budget.limit());

    // Mémoire de la connexion rendue à la fermeture
    client.command("e", "LOGOUT").await;
    drop(client);
    let deadline = tokio::time::Instant::now() + Duration::from_secs(10);
    while server.budget.used() != 0 && tokio::time::Instant::now() < deadline {
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    assert_eq!(server.budget.used(), 0);
}

#[tokio::test]
async fn writes_store_copy_move_expunge_append() {
    let (bench, jean, server, _) = setup(ImapConfig::default(), Tls::Implicit).await;
    for _ in 0..3 {
        deliver(&bench, &jean, &jean.inbox, MESSAGE).await;
    }
    let (mut client, _) = Client::connect(&server).await;
    client.login("jean@alpha.test").await;
    client.command("a", "SELECT INBOX").await;

    let stored = client
        .command("b", "STORE 1:2 +FLAGS (\\Flagged $Label1)")
        .await;
    assert!(
        stored.contains("* 1 FETCH (FLAGS (\\Flagged $label1) UID 1)"),
        "{stored}"
    );
    let silent = client
        .command("c", "UID STORE 2 -FLAGS.SILENT (\\Flagged)")
        .await;
    assert_eq!(silent.lines().count(), 1, "{silent}");
    let replaced = client.command("d", "STORE 3 FLAGS (\\Deleted)").await;
    assert!(
        replaced.contains("* 3 FETCH (FLAGS (\\Deleted) UID 3)"),
        "{replaced}"
    );
    // NOOP : aucun changement de drapeau annoncé deux fois
    let noop = client.command("e", "NOOP").await;
    assert_eq!(noop.lines().count(), 1, "{noop}");

    let copied = client.command("f", "COPY 1:2 Archive").await;
    assert!(last(&copied).starts_with("f OK [COPYUID "), "{copied}");
    assert!(last(&copied).contains(" 1:2 1:2]"), "{copied}");
    let trycreate = client.command("g", "COPY 1 Inexistant").await;
    assert!(
        last(&trycreate).starts_with("g NO [TRYCREATE]"),
        "{trycreate}"
    );
    let same = client.command("h", "MOVE 1 INBOX").await;
    assert!(last(&same).starts_with("h NO [CANNOT]"), "{same}");
    let moved = client.command("i", "UID MOVE 1 Trash").await;
    assert!(moved.contains("* OK [COPYUID "), "{moved}");
    assert!(moved.contains("* 1 EXPUNGE"), "{moved}");
    assert!(last(&moved).starts_with("i OK"), "{moved}");
    // Message 3 (UID 3, \Deleted) est désormais le numéro 2
    let expunged = client.command("j", "EXPUNGE").await;
    assert!(expunged.contains("* 2 EXPUNGE"), "{expunged}");
    let uid_expunge = client.command("k", "UID EXPUNGE 2").await;
    assert!(last(&uid_expunge).starts_with("k OK"), "{uid_expunge}");
    let left = client.command("l", "FETCH 1:* (UID)").await;
    assert!(left.contains("* 1 FETCH (UID 2)"), "{left}");

    // APPEND : APPENDUID ; dans le dossier sélectionné, EXISTS annoncé
    let message = "From: moi@alpha.test\r\nSubject: Brouillon\r\n\r\nTexte\r\n";
    client
        .send(&format!(
            "m APPEND INBOX (\\Draft) {{{}}}\r\n",
            message.len()
        ))
        .await;
    let plus = client.line().await.expect("continuation");
    assert!(plus.starts_with('+'), "{plus}");
    client.send(&format!("{message}\r\n")).await;
    let appended = client.until("m").await;
    assert!(appended.contains("* 2 EXISTS"), "{appended}");
    assert!(
        last(&appended).starts_with("m OK [APPENDUID "),
        "{appended}"
    );
    // Trop gros : refusé avant la continuation, sans recevoir un octet
    let too_big = client.command("n", "APPEND INBOX {999999999}").await;
    assert!(last(&too_big).contains(" [TOOBIG]"), "{too_big}");
    assert!(!too_big.contains("+ "), "{too_big}");
    client.send("o APPEND Inconnu {3}\r\n").await;
    let plus = client.line().await.expect("continuation");
    assert!(plus.starts_with('+'), "{plus}");
    client.send("abc\r\n").await;
    let refused = client.until("o").await;
    assert!(last(&refused).starts_with("o NO [TRYCREATE]"), "{refused}");
    // Message illisible
    client.send("p APPEND INBOX {3}\r\n").await;
    client.line().await;
    client.send("abc\r\n").await;
    let malformed = client.until("p").await;
    assert!(last(&malformed).starts_with("p NO"), "{malformed}");
    // Message sans aucun champ d'en-tête (ligne vide de tête) : accepté au dépôt du titulaire
    // (question Q1 du lot 9), enveloppe vide, une partie text/plain
    client.send("p2 APPEND INBOX {5}\r\n").await;
    client.line().await;
    client.send("\r\n1\r\n\r\n").await;
    let headerless = client.until("p2").await;
    assert!(headerless.contains("* 3 EXISTS"), "{headerless}");
    assert!(
        last(&headerless).starts_with("p2 OK [APPENDUID "),
        "{headerless}"
    );
    let fetched = client
        .command("p3", "FETCH 3 (ENVELOPE BODYSTRUCTURE BODY.PEEK[TEXT])")
        .await;
    assert!(
        fetched.contains("ENVELOPE (NIL NIL NIL NIL NIL NIL NIL NIL NIL NIL)"),
        "{fetched}"
    );
    assert!(fetched.contains("(\"text\" \"plain\""), "{fetched}");
    assert!(fetched.contains("BODY[TEXT] {3}\r\n1\r\n"), "{fetched}");
    // EXAMINE : écritures refusées
    client.command("q", "EXAMINE INBOX").await;
    let read_only = client.command("r", "STORE 1 +FLAGS (\\Seen)").await;
    assert!(last(&read_only).starts_with("r NO"), "{read_only}");
    let close = client.command("s", "CLOSE").await;
    assert!(last(&close).starts_with("s OK"), "{close}");
    let none = client.command("t", "FETCH 1 FLAGS").await;
    assert!(last(&none).starts_with("t BAD"), "{none}");
    let snapshot = server.handler.snapshot();
    assert!(snapshot["messages_moved"] >= 1 && snapshot["messages_appended"] >= 1);
}

#[tokio::test]
async fn fetch_sets_seen_by_write_batches() {
    // Lots de lecture de 600 messages : le \Seen d'un lot dépasse les 500 UID d'une écriture
    let config = ImapConfig {
        fetch_batch: 600,
        ..ImapConfig::default()
    };
    let (bench, jean, server, _) = setup(config, Tls::Implicit).await;
    deliver(
        &bench,
        &jean,
        &jean.inbox,
        "From: a@b.test\r\nSubject: x\r\n\r\ny\r\n",
    )
    .await;
    let (mut client, _) = Client::connect(&server).await;
    client.login("jean@alpha.test").await;
    client.command("a", "CREATE Lus").await;
    client.command("b", "SELECT INBOX").await;
    client.command("c", "COPY 1 Lus").await;
    client.command("d", "SELECT Lus").await;
    // Doublements : 512 messages non lus, servis en un seul lot de lecture
    for _ in 0..9 {
        let copied = client.command("e", "COPY 1:* Lus").await;
        assert!(last(&copied).starts_with("e OK"), "{copied}");
    }
    let fetched = client.command("f", "FETCH 1:* BODY[]").await;
    assert!(last(&fetched).starts_with("f OK"), "{}", last(&fetched));
    assert_eq!(fetched.matches("FLAGS (\\Seen)").count(), 512);
    let flags = client.command("g", "FETCH 1:* (FLAGS)").await;
    assert_eq!(flags.matches("FLAGS (\\Seen)").count(), 512);
    let status = client.command("h", "STATUS INBOX (UNSEEN)").await;
    assert!(status.contains("UNSEEN 1"), "{status}");
}

#[tokio::test]
async fn copy_and_delete_by_batches() {
    let (bench, jean, server, _) = setup(ImapConfig::default(), Tls::Implicit).await;
    deliver(
        &bench,
        &jean,
        &jean.inbox,
        "From: a@b.test\r\nSubject: x\r\n\r\ny\r\n",
    )
    .await;
    let (mut client, _) = Client::connect(&server).await;
    client.login("jean@alpha.test").await;
    client.command("a", "CREATE Gros").await;
    client.command("b", "SELECT INBOX").await;
    client.command("c", "COPY 1 Gros").await;
    // Doublements dans « Gros » : 1, 2, 4… 1 024 messages ; la dernière copie (512) passe
    // par deux lots de 500
    client.command("d", "SELECT Gros").await;
    for round in 0..10 {
        let copied = client.command("e", "COPY 1:* Gros").await;
        assert!(
            last(&copied).starts_with("e OK [COPYUID"),
            "{round} : {copied}"
        );
    }
    let noop = client.command("f", "NOOP").await;
    assert!(noop.contains("* 1024 EXISTS"), "{noop}");
    let delete = client.command("g", "DELETE Gros").await;
    assert!(last(&delete).starts_with("g OK"), "{delete}");
    let after = client.command("h", "FETCH 1 FLAGS").await;
    assert!(last(&after).starts_with("h BAD"), "{after}");
    let status = client.command("i", "STATUS Gros (MESSAGES)").await;
    assert!(last(&status).starts_with("i NO [NONEXISTENT]"), "{status}");
}

#[tokio::test]
async fn the_view_follows_concurrent_deliveries_and_expunges() {
    let (bench, jean, server, _) = setup(ImapConfig::default(), Tls::Implicit).await;
    for _ in 0..3 {
        deliver(&bench, &jean, &jean.inbox, MESSAGE).await;
    }
    let (mut client, _) = Client::connect(&server).await;
    client.login("jean@alpha.test").await;
    client.command("a", "SELECT INBOX").await;

    // Un autre logiciel efface le message 2 : un FETCH non UID n'annonce aucun EXPUNGE et
    // rend ce qui reste avec EXPUNGEISSUED ; NOOP annonce l'effacement
    jean.store
        .message_expunge(ExpungeParams {
            mailbox: jean.inbox.clone(),
            uids: None,
            messages: None,
            all: None,
        })
        .await
        .expect("rien à effacer");
    jean.store
        .message_flags_set(FlagsSetParams {
            selection: MessageTarget::Uids {
                mailbox: jean.inbox.clone(),
                uids: vec![2],
            },
            add: Some(vec!["$deleted".into()]),
            ..FlagsSetParams::default()
        })
        .await
        .expect("drapeau");
    jean.store
        .message_expunge(ExpungeParams {
            mailbox: jean.inbox.clone(),
            uids: Some(vec![2]),
            messages: None,
            all: None,
        })
        .await
        .expect("effacement");
    let fetched = client.command("b", "FETCH 1:3 (UID)").await;
    assert!(
        !fetched.lines().any(|line| line.ends_with(" EXPUNGE")),
        "{fetched}"
    );
    assert!(fetched.contains("* 3 FETCH (UID 3)"), "{fetched}");
    assert!(
        last(&fetched).starts_with("b OK [EXPUNGEISSUED]"),
        "{fetched}"
    );

    // Remises pendant des changements de drapeaux de la session : aucune écriture refusée
    let deliveries = {
        let ingest = bench.ingest.clone();
        let store = jean.store.clone();
        let account = jean.account.clone();
        let inbox = jean.inbox.clone();
        tokio::spawn(async move {
            for _ in 0..10 {
                deliver_retrying(
                    &ingest,
                    &store,
                    Delivery {
                        account: account.clone(),
                        mailbox: inbox.clone(),
                        raw: Bytes::from_static(b"From: a@b.test\r\nSubject: r\r\n\r\nx\r\n"),
                        received_at: None,
                        flags: DeliveryFlags::default(),
                    },
                )
                .await
                .expect("remise concurrente");
            }
        })
    };
    let mut announced = String::new();
    for round in 0..10 {
        let operation = if round % 2 == 0 { "+" } else { "-" };
        let stored = client
            .command(
                "c",
                &format!("UID STORE 1 {operation}FLAGS.SILENT (\\Seen)"),
            )
            .await;
        assert!(last(&stored).starts_with("c OK"), "{round} : {stored}");
        announced.push_str(&stored);
    }
    deliveries.await.expect("remises");
    // L'effacement est annoncé à la fin d'une commande UID (RFC 9051 §7.5.1), une seule fois
    assert_eq!(announced.matches("* 2 EXPUNGE").count(), 1, "{announced}");
    let noop = client.command("d", "NOOP").await;
    assert!(!noop.contains("EXPUNGE"), "{noop}");
    assert!(
        noop.contains("* 12 EXISTS") || announced.contains("* 12 EXISTS"),
        "{noop}"
    );
    let uids = client.command("e", "UID FETCH 1:* (UID)").await;
    assert_eq!(
        uids.lines().filter(|line| line.starts_with("* ")).count(),
        12,
        "{uids}"
    );
    // Le dossier sélectionné supprimé ailleurs : BYE à la relecture suivante
    client.command("f", "CREATE Temporaire").await;
    client.command("g", "SELECT Temporaire").await;
    let mut other = Client::connect(&server).await.0;
    other.login("jean@alpha.test").await;
    let deleted = other.command("a", "DELETE Temporaire").await;
    assert!(last(&deleted).starts_with("a OK"), "{deleted}");
    let bye = client.command("h", "NOOP").await;
    assert!(bye.contains("* BYE"), "{bye}");
}
