// SPDX-License-Identifier: AGPL-3.0-only

//! Session ManageSieve de bout en bout (sous-lot 10d), par dialogues scriptés sur une vraie
//! socket (base embarquée) : capacités avant et après TLS, `STARTTLS` (mise à niveau d'essai,
//! sans chiffrement : le vrai TLS est essayé par `lyxal-groupware`), `AUTHENTICATE PLAIN`
//! (réponse initiale et défi), échecs, révocation, limite par compte ; chaque commande et chaque
//! code (`NONEXISTENT`, `ALREADYEXISTS`, `ACTIVE`, `QUOTA/MAXSIZE`, `WARNINGS`, `TAG`) ; script
//! de 64 Kio en `{n+}`, script trop grand lu sans être gardé ; `CHECKSCRIPT` avec l'erreur à la
//! bonne ligne ; `UNAUTHENTICATE` ; littéral synchronisant refusé ; mesures du plan §12.
//! L'authentificateur est celui des essais (le vrai, celui de `lyxal_auth`, est branché par
//! l'hôte).

use async_trait::async_trait;
use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use lyxal_mail::login::{LoginAttempt, LoginRefusal, MailAuthenticator, MailUser};
use lyxal_mail::managesieve::{ManageSieveConfig, ManageSieveHandler, ManageSieveServices};
use lyxal_mail::models::SieveScriptListParams;
use lyxal_mail::net::{
    BoxedStream, ConnectionInfo, MailProtocol, MemoryBudget, MemoryClass, NetError, Session,
    SessionHandler, SessionLimits, TlsInfo, TlsState, TlsUpgrade,
};
use lyxal_mail::MailStore;
use lyxal_runtime::worker::CancellationToken;
use std::collections::HashMap;
use std::net::SocketAddr;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::net::tcp::{OwnedReadHalf, OwnedWriteHalf};
use tokio::net::{TcpListener, TcpStream};

use crate::imap::PASSWORD;
use crate::measures::percentile;
use crate::support::{bench, Bench, Person};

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

struct Known {
    store: MailStore,
    permitted: bool,
    revoked: Arc<AtomicBool>,
}

#[derive(Default)]
struct FakeAuthenticator {
    users: HashMap<String, Known>,
}

struct FakeUser {
    store: MailStore,
    revoked: Arc<AtomicBool>,
}

#[async_trait]
impl MailAuthenticator for FakeAuthenticator {
    async fn authenticate(&self, attempt: LoginAttempt) -> Result<Box<dyn MailUser>, LoginRefusal> {
        assert_eq!(attempt.protocol, MailProtocol::ManageSieve);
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

struct Server {
    address: SocketAddr,
    handler: ManageSieveHandler,
    shutdown: CancellationToken,
}

impl Drop for Server {
    fn drop(&mut self) {
        self.shutdown.cancel();
    }
}

/// Écoute d'essai en `starttls` (port 4190).
async fn serve(authenticator: FakeAuthenticator, config: ManageSieveConfig) -> Server {
    let handler = ManageSieveHandler::new(
        config,
        ManageSieveServices {
            authenticator: Arc::new(authenticator),
        },
    )
    .expect("réglages");
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("écoute");
    let address = listener.local_addr().expect("adresse");
    let shutdown = CancellationToken::new();
    let serving = handler.clone();
    let stop = shutdown.clone();
    let budget = MemoryBudget::new(256 << 20);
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
                    listener_id: "managesieve".into(),
                    protocol: MailProtocol::ManageSieve,
                    session_id: next,
                    local: address,
                    remote,
                    via_proxy: false,
                    tls: TlsState::Plain,
                },
                SessionLimits {
                    idle: Duration::from_secs(300),
                    write_stall: Duration::from_secs(60),
                },
                stop.child_token(),
                memory,
                Box::new(stream),
                Some(Arc::new(EchoUpgrade) as Arc<dyn TlsUpgrade>),
            );
            next += 1;
            let handler = serving.clone();
            tokio::spawn(async move { handler.handle(session).await });
        }
    });
    Server {
        address,
        handler,
        shutdown,
    }
}

/// Client ManageSieve scripté.
struct Client {
    reader: BufReader<OwnedReadHalf>,
    writer: OwnedWriteHalf,
}

impl Client {
    /// Connexion ; rend les lignes de l'accueil (capacités puis `OK`).
    async fn connect(server: &Server) -> (Self, Vec<String>) {
        let stream = TcpStream::connect(server.address).await.expect("connexion");
        stream.set_nodelay(true).expect("TCP_NODELAY");
        let (read, write) = stream.into_split();
        let mut client = Self {
            reader: BufReader::new(read),
            writer: write,
        };
        let (status, lines) = client.response().await;
        assert!(status.starts_with("OK"), "{status}");
        (client, lines)
    }

    /// Connexion passée en TLS (d'essai) ; rend les capacités renvoyées après `STARTTLS`.
    async fn connect_tls(server: &Server) -> (Self, Vec<String>) {
        let (mut client, _) = Self::connect(server).await;
        assert_eq!(
            client.command("STARTTLS").await,
            "OK \"Begin TLS negotiation now.\""
        );
        let (status, capabilities) = client.response().await;
        assert_eq!(status, "OK \"TLS negotiation successful.\"");
        (client, capabilities)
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

    /// Lignes jusqu'à la réponse `OK`, `NO` ou `BYE` ; un littéral `{n}` du serveur est lu en
    /// entier et rendu comme une ligne.
    async fn response(&mut self) -> (String, Vec<String>) {
        let mut lines = Vec::new();
        loop {
            let Some(line) = self.line().await else {
                return ("fermée".to_string(), lines);
            };
            if line.starts_with("OK") || line.starts_with("NO") || line.starts_with("BYE") {
                if let Some(size) = line
                    .strip_suffix('}')
                    .and_then(|rest| rest.rsplit_once('{'))
                    .and_then(|(_, size)| size.parse::<usize>().ok())
                {
                    let text = self.literal(size).await;
                    let _ = self.line().await;
                    return (
                        format!("{}{text}", &line[..line.rfind('{').unwrap()]),
                        lines,
                    );
                }
                return (line, lines);
            }
            if let Some(size) = line
                .strip_prefix('{')
                .and_then(|rest| rest.strip_suffix('}'))
                .and_then(|size| size.parse::<usize>().ok())
            {
                let text = self.literal(size).await;
                // CRLF qui suit le littéral
                assert_eq!(self.line().await.as_deref(), Some(""));
                lines.push(text);
                continue;
            }
            lines.push(line);
        }
    }

    async fn literal(&mut self, size: usize) -> String {
        let mut bytes = vec![0u8; size];
        self.reader.read_exact(&mut bytes).await.expect("littéral");
        String::from_utf8(bytes).expect("UTF-8")
    }

    async fn send(&mut self, bytes: &[u8]) {
        self.writer.write_all(bytes).await.expect("écriture");
    }

    /// Commande d'une ligne ; rend la réponse finale.
    async fn command(&mut self, command: &str) -> String {
        self.send(format!("{command}\r\n").as_bytes()).await;
        self.response().await.0
    }

    /// Commande ; rend la réponse finale et les lignes qui la précèdent.
    async fn lines(&mut self, command: &str) -> (String, Vec<String>) {
        self.send(format!("{command}\r\n").as_bytes()).await;
        self.response().await
    }

    async fn login(&mut self, user: &str) -> String {
        let initial = STANDARD.encode(format!("\0{user}\0{PASSWORD}"));
        self.command(&format!("AUTHENTICATE \"PLAIN\" \"{initial}\""))
            .await
    }

    async fn put(&mut self, name: &str, script: &str) -> String {
        self.command(&format!(
            "PUTSCRIPT \"{name}\" {{{}+}}\r\n{script}",
            script.len()
        ))
        .await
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

/// Banc : jean (permis), marie (mot de passe sans `mail.mailbox.access`).
async fn setup(config: ManageSieveConfig) -> (Bench, Person, Server, Arc<AtomicBool>) {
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
    let server = serve(authenticator, config).await;
    (bench, jean, server, revoked)
}

const RULES: &str = "require [\"fileinto\"];\r\nif header :contains \"subject\" \"facture\" {\r\n  fileinto \"Archive\";\r\n}\r\n";

#[tokio::test]
async fn tls_authentication_and_capabilities() {
    let (_bench, _jean, server, _) = setup(ManageSieveConfig::default()).await;

    // Avant TLS : STARTTLS offert, SASL vide ; AUTHENTICATE refusé
    let (mut client, capabilities) = Client::connect(&server).await;
    assert_eq!(capabilities[0], "\"IMPLEMENTATION\" \"Lyxal\"");
    assert!(
        capabilities.contains(&"\"SASL\" \"\"".to_string()),
        "{capabilities:?}"
    );
    assert!(
        capabilities.contains(&"\"STARTTLS\"".to_string()),
        "{capabilities:?}"
    );
    assert!(
        capabilities.contains(&"\"VERSION\" \"1.0\"".to_string()),
        "{capabilities:?}"
    );
    let sieve = capabilities
        .iter()
        .find(|line| line.starts_with("\"SIEVE\""))
        .expect("SIEVE");
    assert!(
        sieve.contains("fileinto") && sieve.contains("vacation"),
        "{sieve}"
    );
    assert!(!sieve.contains("enotify"), "{sieve}");
    assert!(
        !capabilities
            .iter()
            .any(|line| line.starts_with("\"OWNER\"")),
        "{capabilities:?}"
    );
    assert_eq!(
        client.login("jean@alpha.test").await,
        "NO (ENCRYPT-NEEDED) \"Authentication requires TLS.\""
    );
    assert_eq!(
        client.command("LISTSCRIPTS").await,
        "NO \"Authenticate first.\""
    );
    assert_eq!(client.command("logout").await, "OK \"Logout complete.\"");
    assert!(client.closed().await);

    // Après STARTTLS : capacités renvoyées d'office, SASL PLAIN, plus de STARTTLS
    let (mut client, capabilities) = Client::connect_tls(&server).await;
    assert!(
        capabilities.contains(&"\"SASL\" \"PLAIN\"".to_string()),
        "{capabilities:?}"
    );
    assert!(
        !capabilities.contains(&"\"STARTTLS\"".to_string()),
        "{capabilities:?}"
    );
    assert_eq!(
        client.command("STARTTLS").await,
        "NO \"STARTTLS not available.\""
    );
    // Mécanisme inconnu, mot de passe faux, mot de passe sans la permission, troisième : BYE
    assert_eq!(
        client.command("AUTHENTICATE \"XOAUTH2\" \"eA==\"").await,
        "NO \"Unsupported authentication mechanism.\""
    );
    let wrong = STANDARD.encode("\0jean@alpha.test\0faux");
    assert_eq!(
        client
            .command(&format!("AUTHENTICATE \"PLAIN\" \"{wrong}\""))
            .await,
        "NO \"Authentication failed.\""
    );
    assert_eq!(
        client.login("marie@alpha.test").await,
        "NO \"Authentication failed.\""
    );
    assert_eq!(
        client.login("inconnu@alpha.test").await,
        "BYE \"Too many authentication failures.\""
    );
    assert!(client.closed().await);

    // Défi vide puis réponse ; annulation par "*"
    let (mut client, _) = Client::connect_tls(&server).await;
    client.send(b"AUTHENTICATE \"PLAIN\"\r\n").await;
    assert_eq!(client.line().await.as_deref(), Some("\"\""));
    assert_eq!(
        client.command("\"*\"").await,
        "NO \"Authentication cancelled.\""
    );
    client.send(b"Authenticate \"plain\"\r\n").await;
    assert_eq!(client.line().await.as_deref(), Some("\"\""));
    assert_eq!(
        client.command("\"pas du base64 !\"").await,
        "NO \"Invalid SASL response.\""
    );
    let answer = STANDARD.encode(format!("\0jean@alpha.test\0{PASSWORD}"));
    client.send(b"AUTHENTICATE \"PLAIN\"\r\n").await;
    assert_eq!(client.line().await.as_deref(), Some("\"\""));
    assert_eq!(
        // Réponse SASL en littéral (RFC 5804 §2.1 : chaîne quelconque)
        client
            .command(&format!("{{{}+}}\r\n{answer}", answer.len()))
            .await,
        "OK \"Authenticated.\""
    );
    let (status, capabilities) = client.lines("CAPABILITY").await;
    assert_eq!(status, "OK");
    assert!(
        capabilities.contains(&"\"OWNER\" \"jean@alpha.test\"".to_string()),
        "{capabilities:?}"
    );
    assert!(
        capabilities.contains(&"\"MAXREDIRECTS\" \"3\"".to_string()),
        "{capabilities:?}"
    );
    assert_eq!(
        client.login("jean@alpha.test").await,
        "NO \"Already authenticated.\""
    );
    assert_eq!(server.handler.snapshot()["auth.ok"], 1);
    assert_eq!(server.handler.snapshot()["auth.encrypt_needed"], 1);
}

#[tokio::test]
async fn every_command_and_its_codes() {
    let (_bench, jean, server, _) = setup(ManageSieveConfig::default()).await;
    let (mut client, _) = Client::connect_tls(&server).await;
    assert_eq!(
        client.login("jean@alpha.test").await,
        "OK \"Authenticated.\""
    );

    // HAVESPACE : place, puis script trop grand pour l'organisation (64 Kio par défaut)
    assert_eq!(client.command("HAVESPACE \"regles\" 100").await, "OK");
    assert_eq!(
        client.command("HAVESPACE \"regles\" 10000000").await,
        "NO (QUOTA/MAXSIZE) \"Script exceeds the maximum size.\""
    );
    assert_eq!(
        client.command("HAVESPACE \"regles\" \"100\"").await,
        "NO \"Invalid arguments.\""
    );

    // PUTSCRIPT, LISTSCRIPTS, SETACTIVE, GETSCRIPT
    assert_eq!(client.put("regles", RULES).await, "OK");
    let (status, scripts) = client.lines("LISTSCRIPTS").await;
    assert_eq!(
        (status.as_str(), scripts),
        ("OK", vec!["\"regles\"".to_string()])
    );
    assert_eq!(client.command("SETACTIVE \"regles\"").await, "OK");
    let (_, scripts) = client.lines("LISTSCRIPTS").await;
    assert_eq!(scripts, vec!["\"regles\" ACTIVE".to_string()]);
    let (status, content) = client.lines("GETSCRIPT \"regles\"").await;
    assert_eq!((status.as_str(), content), ("OK", vec![RULES.to_string()]));
    // Nom sans la casse, mis en forme NFC (é décomposé)
    assert_eq!(client.put("e\u{301}te\u{301}", "keep;\r\n").await, "OK");
    let (_, content) = client.lines("GETSCRIPT \"\u{e9}t\u{e9}\"").await;
    assert_eq!(content, vec!["keep;\r\n".to_string()]);
    assert_eq!(client.command("DELETESCRIPT \"\u{c9}T\u{c9}\"").await, "OK");

    // Codes
    assert_eq!(
        client.command("GETSCRIPT \"absent\"").await,
        "NO (NONEXISTENT) \"There is no such script.\""
    );
    assert_eq!(
        client.command("DELETESCRIPT \"regles\"").await,
        "NO (ACTIVE) \"The active script cannot be deleted.\""
    );
    assert_eq!(client.put("autre", "keep;").await, "OK");
    assert_eq!(
        client.command("RENAMESCRIPT \"autre\" \"REGLES\"").await,
        "NO (ALREADYEXISTS) \"A script with that name already exists.\""
    );
    assert_eq!(
        client.command("RENAMESCRIPT \"regles\" \"filtres\"").await,
        "OK"
    );
    // Nom ordinaire : la réponse d'absence du compte n'est pas un script (sous-lot 12g)
    assert_eq!(client.put("vacation", "keep;").await, "OK");
    assert_eq!(client.command("DELETESCRIPT \"vacation\"").await, "OK");
    assert_eq!(
        client.put("a\u{2028}b", "keep;").await,
        "NO \"Invalid script name.\""
    );
    // Le script actif garde son état après renommage et réécriture
    assert_eq!(client.put("filtres", "discard;").await, "OK");
    let (_, scripts) = client.lines("LISTSCRIPTS").await;
    assert!(
        scripts.contains(&"\"filtres\" ACTIVE".to_string()),
        "{scripts:?}"
    );
    assert_eq!(client.command("SETACTIVE \"\"").await, "OK");
    assert_eq!(client.command("DELETESCRIPT \"filtres\"").await, "OK");
    assert_eq!(
        client.command("SETACTIVE \"filtres\"").await,
        "NO (NONEXISTENT) \"There is no such script.\""
    );

    // CHECKSCRIPT : erreur à la bonne ligne, rien n'est écrit ; redirection : WARNINGS
    assert_eq!(client.command("CHECKSCRIPT \"keep;\"").await, "OK");
    let broken = "require \"fileinto\";\r\nkeep;\r\nfileinto;\r\n";
    let checked = client
        .command(&format!("CHECKSCRIPT {{{}+}}\r\n{broken}", broken.len()))
        .await;
    assert!(checked.starts_with("NO \"line 3: "), "{checked}");
    let unknown = "require \"enotify\";\r\n";
    let refused = client.put("notif", unknown).await;
    assert!(refused.starts_with("NO \"line 1: "), "{refused}");
    let redirect = "redirect \"ailleurs@exterieur.test\";\r\n";
    assert_eq!(
        client.put("suivre", redirect).await,
        "OK (WARNINGS) \"Redirects to addresses outside this server are not allowed and will be skipped.\""
    );
    assert_eq!(
        client
            .command(&format!("CHECKSCRIPT {{{}+}}\r\n{redirect}", redirect.len()))
            .await,
        "OK (WARNINGS) \"Redirects to addresses outside this server are not allowed and will be skipped.\""
    );

    // NOOP avec étiquette, commandes inconnues et arguments refusés
    assert_eq!(
        client.command("NOOP \"t1\"").await,
        "OK (TAG \"t1\") \"Done\""
    );
    assert_eq!(client.command("NOOP").await, "OK \"Done\"");
    assert_eq!(
        client.command("GETSCRIPT").await,
        "NO \"Invalid arguments.\""
    );
    assert_eq!(client.command("FOO").await, "NO \"Unrecognized command.\"");

    // Ce qui a été écrit, lu au nom de la personne
    let page = jean
        .store
        .sieve_script_list(SieveScriptListParams {
            account: None,
            limit: Some(10),
        })
        .await
        .expect("scripts");
    let names: Vec<_> = page.items.iter().map(|item| item.name.as_str()).collect();
    assert_eq!(names, ["autre", "suivre"]);
    let snapshot = server.handler.snapshot();
    assert!(snapshot["scripts_put"] >= 4, "{snapshot:?}");
    assert_eq!(snapshot["scripts_invalid"], 2);
    assert_eq!(snapshot["unexpected_codes"], 0);

    // UNAUTHENTICATE : retour à l'état non authentifié
    assert_eq!(client.command("UNAUTHENTICATE").await, "OK");
    assert_eq!(
        client.command("LISTSCRIPTS").await,
        "NO \"Authenticate first.\""
    );
    assert_eq!(
        client.login("jean@alpha.test").await,
        "OK \"Authenticated.\""
    );
    assert_eq!(server.handler.snapshot()["sessions_authenticated"], 1);
}

#[tokio::test]
async fn literals_are_bounded_by_the_organization() {
    let (_bench, _jean, server, _) = setup(ManageSieveConfig::default()).await;
    let (mut client, _) = Client::connect_tls(&server).await;
    // Avant l'authentification : littéral au-delà de 4 Kio, fermeture
    client.send(b"PUTSCRIPT \"a\" {5000+}\r\n").await;
    let (status, _) = client.response().await;
    assert!(status.starts_with("BYE"), "{status}");
    assert!(client.closed().await);

    let (mut client, _) = Client::connect_tls(&server).await;
    assert_eq!(
        client.login("jean@alpha.test").await,
        "OK \"Authenticated.\""
    );
    // Script de 64 Kio tout juste : accepté
    let mut large = String::from("# ");
    while large.len() < 64 * 1024 - 7 {
        large.push_str("commentaire de remplissage\r\n# ");
    }
    large.truncate(64 * 1024 - 7);
    large.push_str("\r\nkeep;");
    assert_eq!(large.len(), 64 * 1024);
    assert_eq!(client.put("grand", &large).await, "OK");
    let (_, content) = client.lines("GETSCRIPT \"grand\"").await;
    assert_eq!(content[0].len(), large.len());
    // Un octet de trop : lu sans être gardé, refusé, la session continue
    let over = format!("{large} ");
    assert_eq!(
        client.put("trop", &over).await,
        "NO (QUOTA/MAXSIZE) \"Literal exceeds the maximum script size.\""
    );
    assert_eq!(client.command("NOOP").await, "OK \"Done\"");
    assert_eq!(server.handler.snapshot()["literals_refused"], 1);
    // Littéral synchronisant : fermeture
    client.send(b"PUTSCRIPT \"x\" {5}\r\n").await;
    let (status, _) = client.response().await;
    assert!(status.starts_with("BYE"), "{status}");
    assert!(client.closed().await);
}

/// `GETSCRIPT` enchaînés d'un script de 64 Kio, sans que le client lise : les réponses partent
/// au fil des commandes, le serveur s'arrête quand la connexion n'avance plus au lieu d'accumuler
/// toutes les réponses du tampon d'entrée (une lecture de 16 Kio, plus de 800 commandes, plus de
/// 50 Mio de réponses en attente) ; toutes arrivent ensuite, entières et dans l'ordre.
#[tokio::test]
async fn pipelined_getscript_is_written_as_it_goes() {
    const COMMANDS: usize = 1000;
    let (_bench, _jean, server, _) = setup(ManageSieveConfig {
        commands_per_minute_per_account: 100_000,
        ..ManageSieveConfig::default()
    })
    .await;
    let (mut client, _) = Client::connect_tls(&server).await;
    assert_eq!(
        client.login("jean@alpha.test").await,
        "OK \"Authenticated.\""
    );
    let mut large = String::from("# ");
    while large.len() < 64 * 1024 - 7 {
        large.push_str("commentaire de remplissage\r\n# ");
    }
    large.truncate(64 * 1024 - 7);
    large.push_str("\r\nkeep;");
    assert_eq!(client.put("grand", &large).await, "OK");

    client
        .send("GETSCRIPT \"grand\"\r\n".repeat(COMMANDS).as_bytes())
        .await;
    // Le client ne lit rien : le serveur s'arrête, tampons de la connexion pleins
    let served = || {
        server
            .handler
            .snapshot()
            .get("commands.getscript.ok")
            .copied()
            .unwrap_or(0)
    };
    let deadline = Instant::now() + Duration::from_secs(60);
    let mut last = u64::MAX;
    loop {
        tokio::time::sleep(Duration::from_millis(500)).await;
        let now = served();
        if now == last || Instant::now() > deadline {
            break;
        }
        last = now;
    }
    let stalled = served();
    // Tampons de la connexion (quelques Mio) : bien moins que les commandes du tampon d'entrée
    assert!(
        stalled < 400,
        "{stalled} GETSCRIPT servis sans que le client lise : réponses accumulées en mémoire"
    );

    for index in 0..COMMANDS {
        let (status, content) = client.response().await;
        assert_eq!(status, "OK", "réponse {index}");
        assert_eq!(content.len(), 1, "réponse {index}");
        assert!(content[0] == large, "texte de la réponse {index}");
    }
    assert_eq!(client.command("NOOP").await, "OK \"Done\"");
    assert_eq!(served(), COMMANDS as u64);
}

#[tokio::test]
async fn account_limits_and_revocation() {
    let (_bench, _jean, server, revoked) = setup(ManageSieveConfig {
        max_connections_per_account: 1,
        ..ManageSieveConfig::default()
    })
    .await;
    let (mut first, _) = Client::connect_tls(&server).await;
    assert_eq!(
        first.login("jean@alpha.test").await,
        "OK \"Authenticated.\""
    );
    let (mut second, _) = Client::connect_tls(&server).await;
    assert_eq!(
        second.login("jean@alpha.test").await,
        "BYE (TRYLATER) \"Too many connections for this account.\""
    );
    assert!(second.closed().await);
    assert_eq!(server.handler.snapshot()["auth.account_limit"], 1);

    // Session révoquée : la commande suivante ferme la connexion
    revoked.store(true, Ordering::SeqCst);
    assert_eq!(
        first.command("LISTSCRIPTS").await,
        "BYE \"Authentication no longer valid.\""
    );
    assert!(first.closed().await);
}

/// Mesures du plan du lot 10, §12 (ManageSieve) : `PUTSCRIPT` de 64 Kio, `LISTSCRIPTS` de 32
/// scripts, `SETACTIVE` ; base embarquée.
#[tokio::test]
#[ignore = "mesure, hors CI"]
async fn measures_managesieve() {
    const ROUNDS: usize = 50;
    let (_bench, _jean, server, _) = setup(ManageSieveConfig {
        commands_per_minute_per_account: 100_000,
        ..ManageSieveConfig::default()
    })
    .await;
    let (mut client, _) = Client::connect_tls(&server).await;
    assert_eq!(
        client.login("jean@alpha.test").await,
        "OK \"Authenticated.\""
    );
    let mut large = String::from("require [\"fileinto\"];\r\n");
    let mut rule = 0;
    while large.len() < 64 * 1024 - 200 {
        large.push_str(&format!(
            "if header :contains \"subject\" \"sujet {rule}\" {{ fileinto \"Archive\"; }}\r\n"
        ));
        rule += 1;
    }
    let mut put = Vec::new();
    for _ in 0..ROUNDS {
        let started = Instant::now();
        assert_eq!(client.put("grand", &large).await, "OK");
        put.push(started.elapsed());
    }
    for index in 1..32 {
        assert_eq!(client.put(&format!("script{index}"), "keep;").await, "OK");
    }
    let mut list = Vec::new();
    for _ in 0..ROUNDS {
        let started = Instant::now();
        let (status, scripts) = client.lines("LISTSCRIPTS").await;
        list.push(started.elapsed());
        assert_eq!((status.as_str(), scripts.len()), ("OK", 32));
    }
    let mut activate = Vec::new();
    for round in 0..ROUNDS {
        let name = if round % 2 == 0 { "grand" } else { "script1" };
        let started = Instant::now();
        assert_eq!(client.command(&format!("SETACTIVE \"{name}\"")).await, "OK");
        activate.push(started.elapsed());
    }
    for durations in [&mut put, &mut list, &mut activate] {
        durations.sort();
    }
    println!(
        "MESURE ManageSieve ({ROUNDS} appels, base embarquée) : PUTSCRIPT de {} octets ({rule} règles) p50 {:.1} ms, p95 {:.1} ms ; LISTSCRIPTS de 32 scripts p50 {:.2} ms, p95 {:.2} ms ; SETACTIVE p50 {:.2} ms, p95 {:.2} ms",
        large.len(),
        percentile(&put, 50),
        percentile(&put, 95),
        percentile(&list, 50),
        percentile(&list, 95),
        percentile(&activate, 50),
        percentile(&activate, 95),
    );
}

#[tokio::test]
async fn invalid_arguments_count_toward_the_error_limit() {
    let (_bench, _jean, server, _) = setup(ManageSieveConfig::default()).await;

    // Avant l'authentification : trois commandes reconnues aux arguments refusés ferment la
    // connexion (le compteur n'est pas remis à zéro par une commande refusée).
    let (mut client, _) = Client::connect_tls(&server).await;
    assert_eq!(
        client.command("CAPABILITY \"x\"").await,
        "NO \"Invalid arguments.\""
    );
    assert_eq!(
        client.command("CAPABILITY \"x\"").await,
        "NO \"Invalid arguments.\""
    );
    client.send(b"CAPABILITY \"x\"\r\n").await;
    let (status, _) = client.response().await;
    assert_eq!(status, "NO \"Invalid arguments.\"");
    let (status, _) = client.response().await;
    assert!(status.starts_with("BYE"), "{status}");
    assert!(client.closed().await);

    // Une commande acceptée remet le compteur à zéro.
    let (mut client, _) = Client::connect_tls(&server).await;
    assert_eq!(
        client.command("CAPABILITY \"x\"").await,
        "NO \"Invalid arguments.\""
    );
    assert_eq!(
        client.command("CAPABILITY \"x\"").await,
        "NO \"Invalid arguments.\""
    );
    assert_eq!(client.command("NOOP").await, "OK \"Done\"");
    assert_eq!(
        client.command("CAPABILITY \"x\"").await,
        "NO \"Invalid arguments.\""
    );
    assert_eq!(
        client.command("CAPABILITY \"x\"").await,
        "NO \"Invalid arguments.\""
    );
    assert_eq!(client.command("NOOP").await, "OK \"Done\"");
}
