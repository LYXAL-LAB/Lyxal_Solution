// SPDX-License-Identifier: AGPL-3.0-only

//! IMAP dans l'hôte (sous-lot 8c) sur de vraies sockets : écoute `imap` du port 143 (STARTTLS)
//! et `imaps` du port 993 (TLS implicite), client TLS de `lyxal_crypto` (mode opportuniste :
//! certificat d'essai) par `tokio-rustls` ; mots de passe d'application de `lyxal_auth` émis
//! comme par `lyxal-server`, vérifiés par l'authentificateur commun de l'hôte (protocole `imap`
//! permis au mot de passe, permission `mail.mailbox.access`) ; session de l'utilisateur ouverte sous son jeton ; message déposé par
//! `APPEND`, chiffré par le stockage de l'hôte, relu par `FETCH` ; démarrage refusé sans clé
//! applicative avec une écoute `imap` ; veille (`IDLE`, sous-lot 8d) réveillée par la requête
//! `LIVE` du worker `lyxal_mail:mail.imap_changes` de l'hôte ; mesures `/metrics`.

use crate::mail_service::{test_master_key, MASTER_KEY_VAR};
use crate::submission::{people, start, tls, Stream, APPLICATION_KEY_VAR, JEAN_LOGIN};
use crate::support::{toml, TestCertificates};
use lyxal_groupware::config::GroupwareConfig;
use std::fs;
use std::net::SocketAddr;
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::net::TcpStream;

/// Client IMAP d'essai, en clair puis chiffré.
struct Client {
    stream: BufReader<Box<dyn Stream>>,
}

impl Client {
    async fn plain(address: SocketAddr) -> (Self, String) {
        let stream = TcpStream::connect(address).await.expect("connexion");
        let mut client = Self {
            stream: BufReader::new(Box::new(stream)),
        };
        let greeting = client.line().await;
        (client, greeting)
    }

    async fn implicit(address: SocketAddr) -> (Self, String) {
        let stream = TcpStream::connect(address).await.expect("connexion");
        let mut client = Self {
            stream: BufReader::new(Box::new(tls(stream).await)),
        };
        let greeting = client.line().await;
        (client, greeting)
    }

    async fn start_tls(mut self) -> Self {
        let response = self.command("s", "STARTTLS").await;
        assert!(response.starts_with("s OK"), "{response}");
        let inner = self.stream.into_inner();
        Self {
            stream: BufReader::new(Box::new(tls(inner).await)),
        }
    }

    /// Une ligne, littéraux compris.
    async fn line(&mut self) -> String {
        let mut text = String::new();
        loop {
            let mut line = String::new();
            let read = self.stream.read_line(&mut line).await.expect("lecture");
            assert!(read > 0, "connexion fermée après {text:?}");
            let trimmed = line.trim_end_matches("\r\n").to_string();
            let literal = trimmed
                .strip_suffix('}')
                .and_then(|head| head.rsplit_once('{'))
                .and_then(|(_, digits)| digits.parse::<usize>().ok());
            match literal {
                Some(size) => {
                    text.push_str(&line);
                    let mut content = vec![0; size];
                    self.stream
                        .read_exact(&mut content)
                        .await
                        .expect("littéral");
                    text.push_str(&String::from_utf8_lossy(&content));
                }
                None => {
                    text.push_str(&trimmed);
                    return text;
                }
            }
        }
    }

    async fn send(&mut self, text: &str) {
        let stream = self.stream.get_mut();
        stream.write_all(text.as_bytes()).await.expect("écriture");
        stream.flush().await.expect("écriture");
    }

    async fn command(&mut self, tag: &str, command: &str) -> String {
        self.send(&format!("{tag} {command}\r\n")).await;
        let mut lines = Vec::new();
        loop {
            let line = self.line().await;
            let done = line.starts_with(&format!("{tag} "));
            lines.push(line);
            if done {
                return lines.join("\n");
            }
        }
    }
}

fn last(response: &str) -> &str {
    response.lines().last().unwrap_or_default()
}

/// Configuration : support disque, clé maîtresse, clé applicative si `with_application_key`,
/// écoutes `imap` (143 en STARTTLS) et `imaps` (993 en TLS implicite).
fn config(
    database: &str,
    root: &std::path::Path,
    certificates: &TestCertificates,
    with_application_key: bool,
) -> Result<GroupwareConfig, String> {
    let directory = tempfile::tempdir().expect("tempdir");
    let key = test_master_key();
    std::env::set_var(MASTER_KEY_VAR, &key);
    let mut variables = config::Map::new();
    variables.insert(MASTER_KEY_VAR.to_string(), key.clone());
    let mut extra = format!(
        "[storage.disk]\nroot = \"{}\"\n[secrets]\nmaster_key_id = \"vault-1\"\n",
        root.display().to_string().replace('\\', "/")
    );
    if with_application_key {
        std::env::set_var(APPLICATION_KEY_VAR, &key);
        variables.insert(APPLICATION_KEY_VAR.to_string(), key);
        extra.push_str("[crypto]\napplication_key_id = \"app-1\"\n");
    }
    extra.push_str("[imap]\nmax_connections_per_account = 5\n");
    extra.push_str(&certificates.tls_section());
    extra.push_str(
        "\n[[listeners]]\nid = \"imap\"\nprotocol = \"imap\"\nbind = [\"127.0.0.1:0\"]\ntls = \"starttls\"\n\
         \n[[listeners]]\nid = \"imaps\"\nprotocol = \"imap\"\nbind = [\"127.0.0.1:0\"]\ntls = \"implicit\"\n",
    );
    fs::write(
        directory.path().join("default.toml"),
        toml(database, &extra),
    )
    .expect("default.toml");
    GroupwareConfig::load_with_environment(directory.path(), Some(variables))
        .map_err(|error| error.to_string())
}

#[tokio::test]
async fn people_read_and_file_mail_over_imap_on_ports_143_and_993() {
    let certificates = TestCertificates::new();
    let root = tempfile::tempdir().expect("support");
    let config = config("imap", root.path(), &certificates, true).expect("configuration");
    let client = crate::support::database("imap").await;
    let started = start(&config, &client).await;
    let passwords = people(&client, &started, &config).await;
    let starttls = started.mail.local_addrs("imap")[0];
    let implicit = started.mail.local_addrs("imaps")[0];

    // Port 143 en clair : STARTTLS et LOGINDISABLED, LOGIN refusé
    let (mut session, greeting) = Client::plain(starttls).await;
    assert!(greeting.contains("STARTTLS LOGINDISABLED"), "{greeting}");
    let refused = session
        .command("a", &format!("LOGIN {JEAN_LOGIN} {}", passwords.read_only))
        .await;
    assert!(
        last(&refused).starts_with("a NO [PRIVACYREQUIRED]"),
        "{refused}"
    );

    // Après STARTTLS : mots de passe qui ne permettent pas imap (envoi seul, filtres seuls)
    // refusés comme un mauvais mot de passe, puis LOGIN accepté
    let mut session = session.start_tls().await;
    let forbidden = session
        .command("b", &format!("LOGIN {JEAN_LOGIN} {}", passwords.send_only))
        .await;
    assert!(
        last(&forbidden).starts_with("b NO [AUTHENTICATIONFAILED]"),
        "{forbidden}"
    );
    let forbidden = session
        .command("b2", &format!("LOGIN {JEAN_LOGIN} {}", passwords.sieve))
        .await;
    assert!(
        last(&forbidden).starts_with("b2 NO [AUTHENTICATIONFAILED]"),
        "{forbidden}"
    );
    let ok = session
        .command("c", &format!("LOGIN {JEAN_LOGIN} {}", passwords.read_only))
        .await;
    assert!(last(&ok).starts_with("c OK [CAPABILITY IMAP4rev2"), "{ok}");
    let list = session.command("d", "LIST \"\" \"*\"").await;
    assert!(
        list.contains("\"INBOX\"") && list.contains("\\Sent"),
        "{list}"
    );

    // APPEND dans « Sent » : écrit chiffré par le stockage de l'hôte, relu par FETCH
    let message = "From: Jean <jean@alpha.test>\r\nTo: x@ailleurs.test\r\nSubject: Copie\r\n\r\nTexte envoye.\r\n";
    session
        .send(&format!("e APPEND Sent (\\Seen) {{{}}}\r\n", message.len()))
        .await;
    let plus = session.line().await;
    assert!(plus.starts_with('+'), "{plus}");
    session.send(&format!("{message}\r\n")).await;
    let mut appended = session.line().await;
    while !appended.starts_with("e ") {
        appended = session.line().await;
    }
    assert!(appended.starts_with("e OK [APPENDUID "), "{appended}");
    let selected = session.command("f", "SELECT Sent").await;
    assert!(selected.contains("* 1 EXISTS"), "{selected}");
    let fetched = session
        .command("g", "FETCH 1 (FLAGS BODY.PEEK[TEXT])")
        .await;
    assert!(fetched.contains("FLAGS (\\Seen)"), "{fetched}");
    assert!(fetched.contains("Texte envoye."), "{fetched}");
    // Recherche (sous-lot 8e) : métadonnées en base, texte lu dans le fichier chiffré
    let found = session
        .command("s1", "UID SEARCH SUBJECT copie BODY ENVOYE")
        .await;
    assert!(found.contains("* SEARCH 1"), "{found}");
    let extended = session
        .command("s2", "SEARCH RETURN (COUNT) NOT TEXT envoye")
        .await;
    assert!(
        extended.contains("* ESEARCH (TAG \"s2\") COUNT 0"),
        "{extended}"
    );
    let logout = session.command("h", "LOGOUT").await;
    assert!(logout.contains("* BYE"), "{logout}");

    // Port 993 : TLS implicite, AUTHENTICATE PLAIN avec réponse initiale (SASL-IR)
    let (mut session, greeting) = Client::implicit(implicit).await;
    assert!(greeting.contains("AUTH=PLAIN SASL-IR"), "{greeting}");
    use base64::Engine as _;
    let initial = base64::engine::general_purpose::STANDARD
        .encode(format!("\0{JEAN_LOGIN}\0{}", passwords.send));
    let ok = session
        .command("a", &format!("AUTHENTICATE PLAIN {initial}"))
        .await;
    assert!(last(&ok).starts_with("a OK"), "{ok}");
    let status = session.command("b", "STATUS Sent (MESSAGES UNSEEN)").await;
    assert!(status.contains("(MESSAGES 1 UNSEEN 0)"), "{status}");

    // Veille sur une seconde connexion : un dépôt par la première apparaît dans la seconde
    let (mut idle, _) = Client::implicit(implicit).await;
    let ok = idle
        .command("a", &format!("LOGIN {JEAN_LOGIN} {}", passwords.read_only))
        .await;
    assert!(ok.contains("IDLE") && ok.contains("QRESYNC"), "{ok}");
    idle.command("b", "ENABLE QRESYNC").await;
    let selected = idle.command("c", "SELECT Sent").await;
    assert!(selected.contains("HIGHESTMODSEQ"), "{selected}");
    idle.send("d IDLE\r\n").await;
    assert_eq!(idle.line().await, "+ idling");
    let started_at = std::time::Instant::now();
    session
        .send(&format!("c APPEND Sent {{{}}}\r\n", message.len()))
        .await;
    let plus = session.line().await;
    assert!(plus.starts_with('+'), "{plus}");
    session.send(&format!("{message}\r\n")).await;
    let mut appended = session.line().await;
    while !appended.starts_with("c ") {
        appended = session.line().await;
    }
    assert!(appended.starts_with("c OK [APPENDUID "), "{appended}");
    let exists = idle.line().await;
    assert_eq!(exists, "* 2 EXISTS");
    assert!(
        started_at.elapsed() < std::time::Duration::from_secs(2),
        "{:?}",
        started_at.elapsed()
    );
    idle.send("DONE\r\n").await;
    assert!(idle.line().await.starts_with("d OK"));

    let snapshot = started.mail.snapshot();
    let imap = snapshot.imap.expect("mesures d'IMAP");
    assert!(imap["auth.ok"] >= 2, "{imap:?}");
    assert_eq!(imap["auth.forbidden"], 2, "{imap:?}");
    assert_eq!(imap["changes.live"], 1, "{imap:?}");
    assert_eq!(imap["search.done"], 2, "{imap:?}");
    // Index plein texte (lot 9b) : messages indexés au dépôt, aucun message relu pour chercher
    assert_eq!(imap["search.content_read"], 0, "{imap:?}");
    assert!(imap["changes.wakeups"] >= 1, "{imap:?}");
    started.runtime.stop_all().await.expect("arrêt");
    started.mail.close();
}

#[tokio::test]
async fn an_imap_listener_requires_the_application_key() {
    let certificates = TestCertificates::new();
    let root = tempfile::tempdir().expect("support");
    let config = config("imap_sans_cle", root.path(), &certificates, false).expect("configuration");
    let client = crate::support::database("imap_sans_cle").await;
    let certificates_loaded =
        lyxal_groupware::net::certificates::Certificates::load(&config.tls).expect("certificats");
    let refused = lyxal_groupware::runtime::start(
        &config,
        &client.clone().into(),
        lyxal_groupware::net::bind::bind_listeners(&config).expect("liaison"),
        Default::default(),
        certificates_loaded,
    )
    .await;
    match refused {
        Err(error) => assert_eq!(error.code(), "GROUPWARE_APPLICATION_KEY_MISSING"),
        Ok(_) => panic!("démarrage accepté sans clé applicative"),
    }
}

#[test]
fn imap_settings_are_bounded() {
    let certificates = TestCertificates::new();
    let root = tempfile::tempdir().expect("support");
    let directory = tempfile::tempdir().expect("tempdir");
    let extra = format!("[imap]\nfetch_batch = 10\n{}", certificates.tls_section());
    let _ = root;
    fs::write(
        directory.path().join("default.toml"),
        toml("bornes", &extra),
    )
    .expect("toml");
    let error = GroupwareConfig::load_with_environment(directory.path(), Some(config::Map::new()))
        .expect_err("réglage hors bornes");
    assert!(error.to_string().contains("imap.fetch_batch"), "{error}");
    // Réglages de la veille (sous-lot 8d)
    let extra = format!(
        "[imap]\nidle_timeout_seconds = 10\n{}",
        certificates.tls_section()
    );
    fs::write(
        directory.path().join("default.toml"),
        toml("bornes", &extra),
    )
    .expect("toml");
    let error = GroupwareConfig::load_with_environment(directory.path(), Some(config::Map::new()))
        .expect_err("réglage hors bornes");
    assert!(
        error.to_string().contains("imap.idle_timeout_seconds"),
        "{error}"
    );
    // Réglages de la recherche (sous-lot 8e)
    let extra = format!(
        "[imap]\nsearch_content_max_bytes = 2147483648\n{}",
        certificates.tls_section()
    );
    fs::write(
        directory.path().join("default.toml"),
        toml("bornes", &extra),
    )
    .expect("toml");
    let error = GroupwareConfig::load_with_environment(directory.path(), Some(config::Map::new()))
        .expect_err("réglage hors bornes");
    assert!(
        error.to_string().contains("imap.search_content_max_bytes"),
        "{error}"
    );
    // Réglages du tri et des fils (sous-lot 9d)
    for (setting, value) in [
        ("sort_max_messages", 99),
        ("thread_max_messages", 1_000_001),
    ] {
        let extra = format!(
            "[imap]\n{setting} = {value}\n{}",
            certificates.tls_section()
        );
        fs::write(
            directory.path().join("default.toml"),
            toml("bornes", &extra),
        )
        .expect("toml");
        let error =
            GroupwareConfig::load_with_environment(directory.path(), Some(config::Map::new()))
                .expect_err("réglage hors bornes");
        assert!(
            error.to_string().contains(&format!("imap.{setting}")),
            "{error}"
        );
    }
}
