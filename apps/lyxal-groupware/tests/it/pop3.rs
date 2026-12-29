// SPDX-License-Identifier: AGPL-3.0-only

//! POP3 dans l'hôte (sous-lot 9e) sur de vraies sockets : écoute `pop3` du port 110 (`STLS`) et
//! `pop3s` du port 995 (TLS implicite), client TLS de `lyxal_crypto` (mode opportuniste :
//! certificat d'essai) par `tokio-rustls` ; mots de passe d'application de `lyxal_auth` émis
//! comme par `lyxal-server`, vérifiés par l'authentificateur commun de l'hôte (protocole `pop3`
//! permis au mot de passe, permission `mail.mailbox.access`) ; message remis par le service, chiffré par le
//! stockage de l'hôte, relu par `RETR` puis effacé par `QUIT` ; démarrage refusé sans clé
//! applicative avec une écoute `pop3` ; réglages de `[pop3]` bornés ; mesures `/metrics`.

use crate::mail_service::{test_master_key, MASTER_KEY_VAR};
use crate::submission::{people, start, tls, Stream, APPLICATION_KEY_VAR, JEAN_LOGIN};
use crate::support::{toml, TestCertificates};
use base64::Engine as _;
use bytes::Bytes;
use lyxal_groupware::config::GroupwareConfig;
use lyxal_mail::{Delivery, DeliveryFlags};
use std::fs;
use std::net::SocketAddr;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::TcpStream;

const MESSAGE: &str = "From: Paul <paul@exemple.fr>\r\nTo: Jean <jean@exemple.fr>\r\nSubject: Releve\r\n\r\nPremiere ligne.\r\n.Point en tete.\r\n";

/// Client POP3 d'essai, en clair puis chiffré.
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
        assert_eq!(self.command("STLS").await, "+OK Begin TLS negotiation now.");
        let inner = self.stream.into_inner();
        Self {
            stream: BufReader::new(Box::new(tls(inner).await)),
        }
    }

    async fn line(&mut self) -> String {
        let mut line = String::new();
        let read = self.stream.read_line(&mut line).await.expect("lecture");
        assert!(read > 0, "connexion fermée");
        line.trim_end_matches("\r\n").to_string()
    }

    async fn command(&mut self, command: &str) -> String {
        let stream = self.stream.get_mut();
        stream
            .write_all(format!("{command}\r\n").as_bytes())
            .await
            .expect("écriture");
        stream.flush().await.expect("écriture");
        self.line().await
    }

    /// Réponse sur plusieurs lignes (bourrage retiré).
    async fn multi(&mut self, command: &str) -> (String, Vec<String>) {
        let status = self.command(command).await;
        let mut lines = Vec::new();
        if status.starts_with("+OK") {
            loop {
                let line = self.line().await;
                if line == "." {
                    break;
                }
                lines.push(line.strip_prefix('.').map(str::to_string).unwrap_or(line));
            }
        }
        (status, lines)
    }
}

/// Configuration : support disque, clé maîtresse, clé applicative si `with_application_key`,
/// écoutes `pop3` (110 en STLS) et `pop3s` (995 en TLS implicite).
pub(crate) fn config(
    database: &str,
    root: &std::path::Path,
    certificates: &TestCertificates,
    with_application_key: bool,
    pop3: &str,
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
    extra.push_str(&format!("[pop3]\n{pop3}\n"));
    extra.push_str(&certificates.tls_section());
    extra.push_str(
        "\n[[listeners]]\nid = \"pop3\"\nprotocol = \"pop3\"\nbind = [\"127.0.0.1:0\"]\ntls = \"starttls\"\n\
         \n[[listeners]]\nid = \"pop3s\"\nprotocol = \"pop3\"\nbind = [\"127.0.0.1:0\"]\ntls = \"implicit\"\n",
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
async fn people_retrieve_mail_over_pop3_on_ports_110_and_995() {
    let certificates = TestCertificates::new();
    let root = tempfile::tempdir().expect("support");
    let config = config(
        "pop3",
        root.path(),
        &certificates,
        true,
        "max_connections_per_account = 5",
    )
    .expect("configuration");
    let client = crate::support::database("pop3").await;
    let started = start(&config, &client).await;
    let passwords = people(&client, &started, &config).await;
    let starttls = started.mail.local_addrs("pop3")[0];
    let implicit = started.mail.local_addrs("pop3s")[0];

    // Message remis dans la boîte de réception de jean par le service de l'hôte
    let mut response = client
        .query(
            "LET $jean = (SELECT VALUE identity FROM ONLY auth_credential_identifier WHERE value = 'jean@exemple.fr' LIMIT 1);
             SELECT VALUE string::concat(<string> account, ' ', <string> id) FROM ONLY mail_mailbox WHERE account.identity = $jean AND role = 'inbox' LIMIT 1;",
        )
        .await
        .expect("requête");
    let ids: Option<String> = response.take(1).expect("boîte");
    let ids: Vec<String> = ids
        .expect("boîte de réception")
        .split(' ')
        .map(str::to_string)
        .collect();
    started
        .services
        .ingest
        .deliver(
            &started.services.system,
            Delivery {
                account: ids[0].clone(),
                mailbox: ids[1].clone(),
                raw: Bytes::from_static(MESSAGE.as_bytes()),
                received_at: None,
                flags: DeliveryFlags::default(),
            },
        )
        .await
        .expect("remise");

    // Port 110 en clair : STLS, ni USER ni SASL ; USER refusé
    let (mut session, greeting) = Client::plain(starttls).await;
    assert_eq!(greeting, "+OK POP3 server ready.");
    let (_, capabilities) = session.multi("CAPA").await;
    assert!(
        capabilities.contains(&"STLS".to_string()),
        "{capabilities:?}"
    );
    assert!(
        !capabilities.contains(&"USER".to_string()),
        "{capabilities:?}"
    );
    assert_eq!(
        session.command(&format!("USER {JEAN_LOGIN}")).await,
        "-ERR [SYS/PERM] Authentication requires TLS."
    );

    // Après STLS : mot de passe sans mail.mailbox.access refusé, puis accepté
    let mut session = session.start_tls().await;
    let (_, capabilities) = session.multi("CAPA").await;
    assert!(
        capabilities.contains(&"SASL PLAIN".to_string()),
        "{capabilities:?}"
    );
    session.command(&format!("USER {JEAN_LOGIN}")).await;
    assert_eq!(
        session
            .command(&format!("PASS {}", passwords.send_only))
            .await,
        "-ERR [AUTH] Authentication failed."
    );
    // Mot de passe des filtres Sieve seuls : pop3 non permis, même réponse
    session.command(&format!("USER {JEAN_LOGIN}")).await;
    assert_eq!(
        session.command(&format!("PASS {}", passwords.sieve)).await,
        "-ERR [AUTH] Authentication failed."
    );
    session.command(&format!("USER {JEAN_LOGIN}")).await;
    let ok = session
        .command(&format!("PASS {}", passwords.read_only))
        .await;
    assert_eq!(
        ok,
        format!("+OK Mailbox ready, 1 messages ({} octets).", MESSAGE.len())
    );
    let (_, uidl) = session.multi("UIDL").await;
    assert_eq!(uidl.len(), 1);
    let (status, lines) = session.multi("RETR 1").await;
    assert_eq!(status, format!("+OK {} octets", MESSAGE.len()));
    assert_eq!(format!("{}\r\n", lines.join("\r\n")), MESSAGE);
    assert_eq!(session.command("QUIT").await, "+OK Goodbye.");

    // Port 995 : TLS implicite, AUTH PLAIN avec réponse initiale ; même UIDL ; effacement
    let (mut session, greeting) = Client::implicit(implicit).await;
    assert!(greeting.starts_with("+OK"), "{greeting}");
    let initial = base64::engine::general_purpose::STANDARD
        .encode(format!("\0{JEAN_LOGIN}\0{}", passwords.read_only));
    let ok = session.command(&format!("AUTH PLAIN {initial}")).await;
    assert!(ok.starts_with("+OK Mailbox ready, 1 messages"), "{ok}");
    let (_, again) = session.multi("UIDL").await;
    assert_eq!(again, uidl);
    assert_eq!(
        session.command("DELE 1").await,
        "+OK Message marked as deleted."
    );
    assert_eq!(
        session.command("QUIT").await,
        "+OK Goodbye, 1 messages deleted."
    );
    let remaining: Option<i64> = client
        .query(format!(
            "SELECT VALUE total FROM ONLY type::record('{}')",
            ids[1]
        ))
        .await
        .expect("requête")
        .take(0)
        .expect("total");
    assert_eq!(remaining, Some(0));

    let snapshot = started.mail.snapshot();
    let pop3 = snapshot.pop3.expect("mesures de POP3");
    assert_eq!(pop3["auth.ok"], 2, "{pop3:?}");
    assert_eq!(pop3["auth.forbidden"], 2, "{pop3:?}");
    assert_eq!(pop3["messages_read"], 1, "{pop3:?}");
    assert_eq!(pop3["messages_deleted"], 1, "{pop3:?}");
    started.runtime.stop_all().await.expect("arrêt");
    started.mail.close();
}

#[tokio::test]
async fn a_pop3_listener_requires_the_application_key() {
    let certificates = TestCertificates::new();
    let root = tempfile::tempdir().expect("support");
    let config =
        config("pop3_sans_cle", root.path(), &certificates, false, "").expect("configuration");
    let client = crate::support::database("pop3_sans_cle").await;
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
fn pop3_settings_are_bounded() {
    let certificates = TestCertificates::new();
    let root = tempfile::tempdir().expect("support");
    for (setting, value) in [
        ("max_messages", "999"),
        ("max_connections_per_account", "0"),
    ] {
        let error = config(
            "bornes",
            root.path(),
            &certificates,
            false,
            &format!("{setting} = {value}"),
        )
        .expect_err("réglage hors bornes");
        assert!(error.contains(&format!("pop3.{setting}")), "{error}");
    }
    let error = config("bornes", root.path(), &certificates, false, "inconnu = 1")
        .expect_err("réglage inconnu");
    assert!(error.contains("inconnu"), "{error}");
}
