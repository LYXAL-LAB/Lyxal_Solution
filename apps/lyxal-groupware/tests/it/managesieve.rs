// SPDX-License-Identifier: AGPL-3.0-only

//! ManageSieve dans l'hôte (sous-lot 10d) sur de vraies sockets : écoute `managesieve` du port
//! 4190 en `STARTTLS`, client TLS de `lyxal_crypto` (mode opportuniste : certificat d'essai) par
//! `tokio-rustls` ; mots de passe d'application de `lyxal_auth` émis comme par `lyxal-server`,
//! vérifiés par l'authentificateur commun de l'hôte (protocole `managesieve` permis au mot de
//! passe, permission `mail.mailbox.access`) ; script rangé, activé, relu et supprimé par les fonctions `fn::mail_sieve_*` ;
//! démarrage refusé sans clé applicative avec une écoute `managesieve` ; réglages de
//! `[managesieve]` bornés ; mesures.

use crate::mail_service::{test_master_key, MASTER_KEY_VAR};
use crate::submission::{people, start, tls, Stream, APPLICATION_KEY_VAR, JEAN_LOGIN};
use crate::support::{toml, TestCertificates};
use base64::Engine as _;
use lyxal_groupware::config::GroupwareConfig;
use std::fs;
use std::net::SocketAddr;
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::net::TcpStream;

const SCRIPT: &str = "require \"fileinto\";\r\nif header :contains \"subject\" \"facture\" {\r\n  fileinto \"Factures\";\r\n}\r\n";

/// Client ManageSieve d'essai, en clair puis chiffré.
pub(crate) struct Client {
    stream: BufReader<Box<dyn Stream>>,
}

impl Client {
    /// Connexion et accueil (capacités puis `OK`).
    pub(crate) async fn connect(address: SocketAddr) -> (Self, Vec<String>) {
        let stream = TcpStream::connect(address).await.expect("connexion");
        let mut client = Self {
            stream: BufReader::new(Box::new(stream)),
        };
        let greeting = client.response().await;
        (client, greeting)
    }

    /// `STARTTLS`, poignée de main, puis capacités renvoyées.
    pub(crate) async fn start_tls(mut self) -> (Self, Vec<String>) {
        let lines = self.command("STARTTLS").await;
        assert_eq!(lines, ["OK \"Begin TLS negotiation now.\""]);
        let inner = self.stream.into_inner();
        let mut client = Self {
            stream: BufReader::new(Box::new(tls(inner).await)),
        };
        let capabilities = client.response().await;
        (client, capabilities)
    }

    async fn line(&mut self) -> String {
        let mut line = String::new();
        let read = self.stream.read_line(&mut line).await.expect("lecture");
        assert!(read > 0, "connexion fermée");
        line.trim_end_matches("\r\n").to_string()
    }

    /// Lignes jusqu'à `OK`, `NO` ou `BYE` comprise ; littéral `{n}` du serveur lu en entier.
    async fn response(&mut self) -> Vec<String> {
        let mut lines = Vec::new();
        loop {
            let line = self.line().await;
            if let Some(size) = line
                .strip_prefix('{')
                .and_then(|rest| rest.strip_suffix('}'))
                .and_then(|size| size.parse::<usize>().ok())
            {
                let mut literal = vec![0u8; size];
                self.stream
                    .read_exact(&mut literal)
                    .await
                    .expect("littéral");
                lines.push(String::from_utf8(literal).expect("texte"));
                // CRLF qui suit le littéral
                assert_eq!(self.line().await, "");
                continue;
            }
            let done = ["OK", "NO", "BYE"]
                .iter()
                .any(|status| line == *status || line.starts_with(&format!("{status} ")));
            lines.push(line);
            if done {
                return lines;
            }
        }
    }

    async fn command(&mut self, command: &str) -> Vec<String> {
        let stream = self.stream.get_mut();
        stream
            .write_all(format!("{command}\r\n").as_bytes())
            .await
            .expect("écriture");
        stream.flush().await.expect("écriture");
        self.response().await
    }

    pub(crate) async fn authenticate(&mut self, password: &str) -> Vec<String> {
        let initial =
            base64::engine::general_purpose::STANDARD.encode(format!("\0{JEAN_LOGIN}\0{password}"));
        self.command(&format!("AUTHENTICATE \"PLAIN\" \"{initial}\""))
            .await
    }
}

fn last(lines: &[String]) -> &str {
    lines.last().map(String::as_str).unwrap_or_default()
}

/// Configuration : support disque, clé maîtresse, clé applicative si `with_application_key`,
/// écoute `managesieve` en `STARTTLS`.
pub(crate) fn config(
    database: &str,
    root: &std::path::Path,
    certificates: &TestCertificates,
    with_application_key: bool,
    managesieve: &str,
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
    extra.push_str(&format!("[managesieve]\n{managesieve}\n"));
    extra.push_str(&certificates.tls_section());
    extra.push_str(
        "\n[[listeners]]\nid = \"managesieve\"\nprotocol = \"managesieve\"\nbind = [\"127.0.0.1:0\"]\ntls = \"starttls\"\n",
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
async fn people_manage_their_filters_over_managesieve_on_port_4190() {
    let certificates = TestCertificates::new();
    let root = tempfile::tempdir().expect("support");
    let config = config(
        "managesieve",
        root.path(),
        &certificates,
        true,
        "max_connections_per_account = 3",
    )
    .expect("configuration");
    let client = crate::support::database("managesieve").await;
    let started = start(&config, &client).await;
    let passwords = people(&client, &started, &config).await;
    let address = started.mail.local_addrs("managesieve")[0];

    // En clair : STARTTLS annoncé, aucun mécanisme SASL ; authentification refusée
    let (mut session, greeting) = Client::connect(address).await;
    assert_eq!(last(&greeting), "OK \"Lyxal ManageSieve ready.\"");
    assert!(
        greeting.contains(&"\"STARTTLS\"".to_string()),
        "{greeting:?}"
    );
    assert!(
        greeting.contains(&"\"SASL\" \"\"".to_string()),
        "{greeting:?}"
    );
    assert_eq!(
        last(&session.authenticate(&passwords.sieve).await),
        "NO (ENCRYPT-NEEDED) \"Authentication requires TLS.\""
    );

    // Après STARTTLS : PLAIN offert ; mots de passe qui ne permettent pas managesieve (envoi
    // seul, liseuse IMAP et POP3) refusés comme un mauvais mot de passe
    let (mut session, capabilities) = session.start_tls().await;
    assert!(
        capabilities.contains(&"\"SASL\" \"PLAIN\"".to_string()),
        "{capabilities:?}"
    );
    assert!(
        !capabilities.contains(&"\"STARTTLS\"".to_string()),
        "{capabilities:?}"
    );
    assert_eq!(
        last(&session.authenticate(&passwords.send_only).await),
        "NO \"Authentication failed.\""
    );
    assert_eq!(
        last(&session.authenticate(&passwords.read_only).await),
        "NO \"Authentication failed.\""
    );
    assert_eq!(
        last(&session.authenticate(&passwords.sieve).await),
        "OK \"Authenticated.\""
    );
    let capabilities = session.command("CAPABILITY").await;
    assert!(
        capabilities.contains(&format!("\"OWNER\" \"{JEAN_LOGIN}\"")),
        "{capabilities:?}"
    );

    // Script rangé, activé, listé, relu, puis remplacé par un script invalide (refusé)
    let put = session
        .command(&format!(
            "PUTSCRIPT \"Tri\" {{{}+}}\r\n{SCRIPT}",
            SCRIPT.len()
        ))
        .await;
    assert_eq!(last(&put), "OK", "{put:?}");
    assert_eq!(last(&session.command("SETACTIVE \"tri\"").await), "OK");
    let list = session.command("LISTSCRIPTS").await;
    assert_eq!(list, ["\"Tri\" ACTIVE", "OK"]);
    let get = session.command("GETSCRIPT \"Tri\"").await;
    assert_eq!(get, [SCRIPT.to_string(), "OK".to_string()]);
    let invalid = "if true { stop;";
    let refused = session
        .command(&format!(
            "PUTSCRIPT \"Tri\" {{{}+}}\r\n{invalid}",
            invalid.len()
        ))
        .await;
    assert!(last(&refused).starts_with("NO \"line "), "{refused:?}");

    // Le script actif est rangé en base pour le compte de jean, désactivé puis supprimé
    let stored: Option<String> = client
        .query("SELECT VALUE content FROM ONLY mail_sieve_script WHERE active = true LIMIT 1")
        .await
        .expect("requête")
        .take(0)
        .expect("script");
    assert_eq!(stored.as_deref(), Some(SCRIPT));
    assert_eq!(
        last(&session.command("DELETESCRIPT \"Tri\"").await),
        "NO (ACTIVE) \"The active script cannot be deleted.\""
    );
    assert_eq!(last(&session.command("SETACTIVE \"\"").await), "OK");
    assert_eq!(last(&session.command("DELETESCRIPT \"Tri\"").await), "OK");
    assert_eq!(session.command("LISTSCRIPTS").await, ["OK"]);
    assert_eq!(
        last(&session.command("LOGOUT").await),
        "OK \"Logout complete.\""
    );

    let snapshot = started.mail.snapshot();
    let managesieve = snapshot.managesieve.expect("mesures de ManageSieve");
    assert_eq!(managesieve["auth.ok"], 1, "{managesieve:?}");
    assert_eq!(managesieve["auth.forbidden"], 2, "{managesieve:?}");
    assert_eq!(managesieve["auth.encrypt_needed"], 1, "{managesieve:?}");
    assert_eq!(managesieve["scripts_put"], 1, "{managesieve:?}");
    assert_eq!(managesieve["scripts_invalid"], 1, "{managesieve:?}");
    assert_eq!(managesieve["scripts_deleted"], 1, "{managesieve:?}");
    assert_eq!(managesieve["unexpected_codes"], 0, "{managesieve:?}");
    started.runtime.stop_all().await.expect("arrêt");
    started.mail.close();
}

#[tokio::test]
async fn a_managesieve_listener_requires_the_application_key() {
    let certificates = TestCertificates::new();
    let root = tempfile::tempdir().expect("support");
    let config = config(
        "managesieve_sans_cle",
        root.path(),
        &certificates,
        false,
        "",
    )
    .expect("configuration");
    let client = crate::support::database("managesieve_sans_cle").await;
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
fn managesieve_settings_are_bounded() {
    let certificates = TestCertificates::new();
    let root = tempfile::tempdir().expect("support");
    for (setting, value) in [
        ("max_connections_per_account", "0"),
        ("commands_per_minute_per_account", "9"),
    ] {
        let error = config(
            "bornes",
            root.path(),
            &certificates,
            false,
            &format!("{setting} = {value}"),
        )
        .expect_err("réglage hors bornes");
        assert!(error.contains(&format!("managesieve.{setting}")), "{error}");
    }
    let error = config("bornes", root.path(), &certificates, false, "inconnu = 1")
        .expect_err("réglage inconnu");
    assert!(error.contains("inconnu"), "{error}");
}

/// Serveur ManageSieve de l'hôte pour un client indépendant (`sievelib` de Python ; sous-lot
/// 10e). Hors CI : lancé par `scripts/conformance/managesieve.sh`, qui lit la ligne
/// `MANAGESIEVETEST …`, fait dialoguer le client avec l'écoute (`STARTTLS`, certificat d'essai de
/// `mail.example.test` vérifié par l'autorité `ca.pem` des fixtures de `lyxal_crypto`, mot de
/// passe d'application de jean), puis arrête le processus. Durée : `LYXAL_MANAGESIEVETEST_SECONDS`
/// secondes au plus (600 par défaut).
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "essai ManageSieve avec un client indépendant, lancé par scripts/conformance/managesieve.sh"]
async fn managesievetest_server() {
    let seconds: u64 = std::env::var("LYXAL_MANAGESIEVETEST_SECONDS")
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(600);
    let certificates = TestCertificates::new();
    let root = tempfile::tempdir().expect("support");
    let config = config(
        "managesievetest",
        root.path(),
        &certificates,
        true,
        "max_connections_per_account = 5",
    )
    .expect("configuration");
    let client = crate::support::database("managesievetest").await;
    let started = start(&config, &client).await;
    let passwords = people(&client, &started, &config).await;
    let address = started.mail.local_addrs("managesieve")[0];
    println!(
        "MANAGESIEVETEST host={} port={} user={JEAN_LOGIN} pass={} ca={} name=mail.example.test",
        address.ip(),
        address.port(),
        passwords.sieve,
        certificates.path("ca.pem").display(),
    );
    let _ = std::io::Write::flush(&mut std::io::stdout());
    tokio::time::sleep(std::time::Duration::from_secs(seconds)).await;
    let snapshot = started.mail.snapshot();
    println!("mesures de ManageSieve : {:?}", snapshot.managesieve);
    started.runtime.stop_all().await.expect("arrêt");
    started.mail.close();
}
