// SPDX-License-Identifier: AGPL-3.0-only

//! Serveur POP3 de l'hôte pour les essais avec des clients indépendants (`poplib` de Python,
//! `fetchmail` ; plan du lot 9, §9.3 ; sous-lot 9f). Hors CI : essai `#[ignore]` lancé par
//! `scripts/conformance/pop3.sh`, qui lit la ligne `POP3TEST …` écrite ici, fait dialoguer les
//! clients avec les écoutes, puis arrête le processus.
//!
//! ```text
//! LYXAL_POP3TEST_DIR=/tmp/pop3test cargo test -p lyxal-groupware --test it -- --ignored --nocapture pop3test_server
//! ```
//!
//! L'hôte est démarré comme en production (configuration chargée, socle et modules installés,
//! stockage chiffré sur disque), sur une base embarquée neuve, avec une écoute `pop3` (`STLS`)
//! et une écoute `pop3s` (TLS implicite) ; certificat d'essai de `mail.example.test` (autorité
//! `ca.pem` des fixtures de `lyxal_crypto`), mot de passe d'application de jean. Les messages
//! remis dans la boîte de réception de jean par le service sont aussi écrits, dans l'ordre de
//! leurs numéros, dans `LYXAL_POP3TEST_DIR` (`1.eml`, `2.eml`…) pour que les clients comparent
//! ce qu'ils reçoivent, octet pour octet. Le serveur tourne `LYXAL_POP3TEST_SECONDS` secondes
//! au plus (900 par défaut).

use crate::pop3::config;
use crate::submission::{people, start, JEAN_LOGIN};
use crate::support::TestCertificates;
use bytes::Bytes;
use lyxal_mail::{Delivery, DeliveryFlags};
use std::fs;
use std::io::Write;
use std::path::PathBuf;
use std::time::Duration;

/// Messages remis : texte simple ; lignes qui commencent par un point (bourrage) ; texte UTF-8
/// en 8 bits ; pièce jointe MIME ; lignes de 998 octets ; message d'environ 1 Mio.
fn messages() -> Vec<Vec<u8>> {
    let mut list: Vec<Vec<u8>> = vec![
        b"From: Paul <paul@exemple.fr>\r\nTo: Jean <jean@exemple.fr>\r\nSubject: Simple\r\nMessage-ID: <simple@exemple.fr>\r\n\r\nBonjour Jean.\r\n".to_vec(),
        b"From: Paul <paul@exemple.fr>\r\nTo: Jean <jean@exemple.fr>\r\nSubject: Points\r\nMessage-ID: <points@exemple.fr>\r\n\r\n.Point en tete.\r\n..Deux points.\r\n.\r\n.. \r\nFin.\r\n".to_vec(),
        "From: =?UTF-8?Q?Ren=C3=A9?= <rene@exemple.fr>\r\nTo: Jean <jean@exemple.fr>\r\nSubject: =?UTF-8?Q?=C3=89t=C3=A9?=\r\nMessage-ID: <utf8@exemple.fr>\r\nMIME-Version: 1.0\r\nContent-Type: text/plain; charset=utf-8\r\nContent-Transfer-Encoding: 8bit\r\n\r\nÉté à la plage, déjà fini ; 日本語 ; ελληνικά.\r\n"
            .as_bytes()
            .to_vec(),
        b"From: Paul <paul@exemple.fr>\r\nTo: Jean <jean@exemple.fr>\r\nSubject: Piece jointe\r\nMessage-ID: <piece@exemple.fr>\r\nMIME-Version: 1.0\r\nContent-Type: multipart/mixed; boundary=\"limite\"\r\n\r\n--limite\r\nContent-Type: text/plain; charset=us-ascii\r\n\r\nVoir la piece jointe.\r\n--limite\r\nContent-Type: application/octet-stream; name=\"donnees.bin\"\r\nContent-Transfer-Encoding: base64\r\nContent-Disposition: attachment; filename=\"donnees.bin\"\r\n\r\nAAECAwQFBgcICQoLDA0ODxAREhMUFRYXGBkaGxwdHh8=\r\n--limite--\r\n".to_vec(),
    ];
    let mut long = b"From: Paul <paul@exemple.fr>\r\nTo: Jean <jean@exemple.fr>\r\nSubject: Lignes longues\r\nMessage-ID: <longues@exemple.fr>\r\n\r\n".to_vec();
    for index in 0..20 {
        let fill = b'a' + u8::try_from(index % 26).unwrap_or(0);
        long.extend_from_slice(&[fill; 998]);
        long.extend_from_slice(b"\r\n");
    }
    list.push(long);
    let mut large = b"From: Paul <paul@exemple.fr>\r\nTo: Jean <jean@exemple.fr>\r\nSubject: Grand\r\nMessage-ID: <grand@exemple.fr>\r\n\r\n".to_vec();
    let mut line = 0;
    while large.len() < 1 << 20 {
        if line % 5 == 0 {
            large.push(b'.');
        }
        large.extend_from_slice(
            format!("ligne {line:06} d'un grand message de mesure, texte de remplissage\r\n")
                .as_bytes(),
        );
        line += 1;
    }
    list.push(large);
    list
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "essais POP3 avec des clients indépendants, lancés par scripts/conformance/pop3.sh"]
async fn pop3test_server() {
    let directory: PathBuf = std::env::var("LYXAL_POP3TEST_DIR")
        .map(PathBuf::from)
        .expect("LYXAL_POP3TEST_DIR : dossier des messages attendus");
    let seconds: u64 = std::env::var("LYXAL_POP3TEST_SECONDS")
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(900);
    let _ = tracing_subscriber::fmt()
        .with_max_level(tracing::Level::WARN)
        .with_ansi(false)
        .try_init();
    let certificates = TestCertificates::new();
    let root = tempfile::tempdir().expect("support");
    let config = config(
        "pop3test",
        root.path(),
        &certificates,
        true,
        "max_connections_per_account = 20",
    )
    .expect("configuration");
    let client = crate::support::database("pop3test").await;
    let started = start(&config, &client).await;
    let passwords = people(&client, &started, &config).await;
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
    fs::create_dir_all(&directory).expect("dossier des messages attendus");
    for (index, raw) in messages().into_iter().enumerate() {
        started
            .services
            .ingest
            .deliver(
                &started.services.system,
                Delivery {
                    account: ids[0].clone(),
                    mailbox: ids[1].clone(),
                    raw: Bytes::from(raw.clone()),
                    received_at: None,
                    flags: DeliveryFlags::default(),
                },
            )
            .await
            .expect("remise");
        fs::write(directory.join(format!("{}.eml", index + 1)), raw).expect("message attendu");
    }
    let stls = started.mail.local_addrs("pop3")[0];
    let implicit = started.mail.local_addrs("pop3s")[0];
    println!(
        "POP3TEST host={} stls={} tls={} user={JEAN_LOGIN} pass={} ca={} name=mail.example.test",
        stls.ip(),
        stls.port(),
        implicit.port(),
        passwords.read_only,
        certificates.path("ca.pem").display(),
    );
    let _ = std::io::stdout().flush();
    tokio::time::sleep(Duration::from_secs(seconds)).await;
    let snapshot = started.mail.snapshot();
    println!("mesures de POP3 : {:?}", snapshot.pop3);
    started.runtime.stop_all().await.expect("arrêt");
    started.mail.close();
}
