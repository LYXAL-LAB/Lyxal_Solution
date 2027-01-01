// SPDX-License-Identifier: AGPL-3.0-only

//! Serveur d'essai de JMAP pour des logiciels extérieurs, hors CI : lancé par
//! `scripts/conformance/jmap.sh`, qui lit la ligne `JMAPTEST …` puis arrête le processus. Port 443 :
//! les adresses de la session n'en portent pas.
//! Durée : `LYXAL_JMAPTEST_SECONDS` secondes au plus (3 600 par défaut).

use std::time::Duration;

use lyxal_auth::AppProtocol;
use lyxal_mail::models::AccountCreateParams;
use lyxal_surreal::ToSql;
use serde_json::{json, Value};
use tokio::io::AsyncWriteExt;

use crate::jmap::{key, Host};
use crate::submission::{issue_password, run, value};
use crate::support::database;

/// Nom que porte le certificat d'essai.
const NAMED: &str = "mail.example.test";

/// Chaque connexion au port `accounts` reçoit une ligne JSON : un compte neuf
/// (`username`, `password`, `accountId`), connu de ce seul processus.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "essai avec des logiciels extérieurs, lancé par scripts/conformance/jmap.sh"]
async fn jmaptest_server() {
    let seconds = std::env::var("LYXAL_JMAPTEST_SECONDS").ok();
    let seconds = seconds
        .and_then(|value| value.parse().ok())
        .unwrap_or(3_600);
    // Les suites envoient sans attendre, au-delà de la limite d'un compte
    let extra = "contacts = true\nrequests_per_minute_per_account = 100000\n\
                 push = true\npush_contact = \"mailto:essai@alpha.test\"\n";
    let base = database("jmaptest").await.into();
    let host = Host::start_named(base, "jmaptest", extra, None, (NAMED, "127.0.0.1:443")).await;
    let accounts = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    println!(
        "JMAPTEST name={NAMED} accounts={} ca={}",
        accounts.local_addr().unwrap().port(),
        host.certificates.path("ca.pem").display(),
    );
    let _ = std::io::Write::flush(&mut std::io::stdout());
    let serve = async {
        for number in 0..100_000 {
            let (mut stream, _) = accounts.accept().await.unwrap();
            let line = format!("{}\n", account(&host, number).await);
            let _ = stream.write_all(line.as_bytes()).await;
        }
    };
    let _ = tokio::time::timeout(Duration::from_secs(seconds), serve).await;
    host.stop().await;
}

/// Personne neuve, avec son compte et son mot de passe d'application.
async fn account(host: &Host, number: usize) -> Value {
    let name = format!("essai{number}");
    run(
        &host.client,
        &format!(
            "fn::auth_identity_create({{ traits: {{ email: '{name}@alpha.test' }}, organization: 'auth_organization:alpha' }});
             LET $person = (SELECT VALUE identity FROM ONLY auth_credential_identifier WHERE value = '{name}@alpha.test' LIMIT 1);
             CREATE auth_session:{name} CONTENT {{ identity: $person, organization: auth_organization:alpha, idle_expires_at: time::now() + 1h, expires_at: time::now() + 1d }};"
        ),
    )
    .await;
    let identity: String = value(
        &host.client,
        &format!("SELECT VALUE <string> identity FROM ONLY auth_session:{name}"),
    )
    .await;
    let domain: String = value(
        &host.client,
        "SELECT VALUE <string> id FROM ONLY mail_domain LIMIT 1",
    )
    .await;
    let params = AccountCreateParams {
        identity,
        domain,
        local_part: name.clone(),
        quota_bytes: None,
    };
    let created = host.started.services.system.account_create(params).await;
    let password = issue_password(
        &host.client,
        &host.config,
        (&name, "alpha"),
        "Logiciel",
        &["mail.mailbox.access", "mail.send", "contacts.access"],
        &[AppProtocol::Jmap],
    );
    json!({
        "username": format!("{name}@alpha.test"),
        "password": password.await,
        "accountId": key(&created.unwrap().account.id.to_sql()),
    })
}
