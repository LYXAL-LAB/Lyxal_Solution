// SPDX-License-Identifier: AGPL-3.0-only

//! Serveur IMAP de l'hôte pour le banc de conformité `imaptest` (Dovecot ; plan du lot 8, §19,
//! décision I27 ; sous-lot 8e). Hors CI : essai `#[ignore]` lancé par
//! `scripts/conformance/imaptest.sh`, qui lit la ligne `IMAPTEST host=… port=… user=… pass=…`
//! écrite ici, lance `imaptest` contre l'écoute, puis arrête le processus.
//!
//! ```text
//! LYXAL_IMAPTEST_PORT=10993 cargo test -p lyxal-groupware --test it -- --ignored --nocapture imaptest_server
//! ```
//!
//! L'hôte est démarré comme en production (configuration chargée, socle et modules installés,
//! stockage chiffré sur disque, worker des notifications), sur une base embarquée neuve, avec
//! une écoute `imaps` en TLS implicite (certificat d'essai : `imaptest ssl=any-cert`) et un mot
//! de passe d'application de jean (`mail.send`, `mail.mailbox.access`). Cadence par compte levée
//! (les clients d'`imaptest` partagent un compte). Le serveur tourne `LYXAL_IMAPTEST_SECONDS`
//! secondes au plus (1 800 par défaut).

use crate::mail_service::{test_master_key, MASTER_KEY_VAR};
use crate::submission::{people, start, APPLICATION_KEY_VAR, JEAN_LOGIN};
use crate::support::{toml, TestCertificates};
use lyxal_groupware::config::GroupwareConfig;
use std::fs;
use std::io::Write;
use std::time::Duration;

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "banc de conformité imaptest, lancé par scripts/conformance/imaptest.sh"]
async fn imaptest_server() {
    let port: u16 = std::env::var("LYXAL_IMAPTEST_PORT")
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(10_993);
    let seconds: u64 = std::env::var("LYXAL_IMAPTEST_SECONDS")
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(1_800);
    // Avertissements et erreurs de l'hôte au journal de l'essai (aucun critère ni adresse)
    let _ = tracing_subscriber::fmt()
        .with_max_level(tracing::Level::WARN)
        .with_ansi(false)
        .try_init();
    let certificates = TestCertificates::new();
    let root = tempfile::tempdir().expect("support");
    let directory = tempfile::tempdir().expect("tempdir");
    let key = test_master_key();
    std::env::set_var(MASTER_KEY_VAR, &key);
    std::env::set_var(APPLICATION_KEY_VAR, &key);
    let mut variables = config::Map::new();
    variables.insert(MASTER_KEY_VAR.to_string(), key.clone());
    variables.insert(APPLICATION_KEY_VAR.to_string(), key);
    let extra = format!(
        "[storage.disk]\nroot = \"{}\"\n[secrets]\nmaster_key_id = \"vault-1\"\n\
         [crypto]\napplication_key_id = \"app-1\"\n\
         [imap]\nmax_connections_per_account = 200\ncommands_per_minute_per_account = 100000\n\
         {}\n[[listeners]]\nid = \"imaps\"\nprotocol = \"imap\"\nbind = [\"127.0.0.1:{port}\"]\ntls = \"implicit\"\n",
        root.path().display().to_string().replace('\\', "/"),
        certificates.tls_section(),
    );
    fs::write(
        directory.path().join("default.toml"),
        toml("imaptest", &extra),
    )
    .expect("default.toml");
    let config = GroupwareConfig::load_with_environment(directory.path(), Some(variables))
        .expect("configuration");
    let client = crate::support::database("imaptest").await;
    let started = start(&config, &client).await;
    let passwords = people(&client, &started, &config).await;
    let address = started.mail.local_addrs("imaps")[0];
    println!(
        "IMAPTEST host={} port={} user={JEAN_LOGIN} pass={}",
        address.ip(),
        address.port(),
        passwords.send
    );
    let _ = std::io::stdout().flush();
    tokio::time::sleep(Duration::from_secs(seconds)).await;
    let snapshot = started.mail.snapshot();
    println!("mesures d'IMAP : {:?}", snapshot.imap);
    started.runtime.stop_all().await.expect("arrêt");
    started.mail.close();
}
