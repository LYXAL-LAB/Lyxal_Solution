// SPDX-License-Identifier: AGPL-3.0-only

//! MTA-STS dans l'hôte (sous-lot 7b) : réglages `[mta_sts]`, `[outbound]` et `[reports]`
//! contrôlés ; publication DNS avec le nom public et les noms des certificats ; écoute HTTPS
//! servie par l'hôte démarré : politique d'un domaine en `enforce` rendue en `text/plain` quand
//! le nom demandé (`Host`) est celui de la poignée de main (SNI), `404` sinon, pour un autre
//! chemin et pour un domaine sans politique.

use lyxal_groupware::net::tls::HostTlsConnector;
use lyxal_mail::models::{DomainCreateParams, DomainMtaSts};
use lyxal_mail::outbound::TlsConnectorProvider;
use lyxal_surreal::ToSql;
use std::net::SocketAddr;
use std::time::Duration;
use surrealdb::engine::any::Any;
use surrealdb::Surreal;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

use crate::support::{database, toml, try_config, TestCertificates};

pub(crate) const MTA_STS: &str =
    "[mta_sts]\nenabled = true\nbind = [\"127.0.0.1:0\"]\nhost = \"mta-sts.lyxal.test\"\n";

#[test]
fn the_mta_sts_sections_are_validated() {
    let certificates = TestCertificates::new();
    let ok = try_config(&toml(
        "s_ok",
        &format!(
            "{}{MTA_STS}[outbound]\nsts_fetch_timeout_seconds = 10\n[reports]\nenabled = true\norganization = \"Lyxal Essai\"\ncontact = \"postmaster@lyxal.test\"\nfrom = \"rapports@lyxal.test\"\n",
            certificates.tls_section()
        ),
    ))
    .expect("valide");
    assert!(ok.mta_sts.enabled && ok.reports.enabled);
    let publish = ok
        .dns_publish(&[])
        .and_then(|dns| dns.mta_sts)
        .expect("écoute publiée");
    assert_eq!(publish.host, "mta-sts.lyxal.test");
    assert_eq!(publish.certificates, vec!["mail.example.test".to_string()]);
    assert_eq!(ok.mta_sts_mx(), vec!["mx.lyxal.test".to_string()]);
    let outbound = ok
        .outbound
        .outbound_config("mx.lyxal.test", "lyxal.test", "n", false)
        .unwrap();
    assert!(outbound.mta_sts);
    assert_eq!(outbound.sts_fetch_timeout, Duration::from_secs(10));

    // Écoute coupée : rien de publié
    let off = try_config(&toml("s_off", "")).expect("valide");
    assert!(off.dns_publish(&[]).expect("publication").mta_sts.is_none());

    for (name, extra) in [
        ("sans certificat", MTA_STS.to_string()),
        (
            "sans adresse",
            format!(
                "{}[mta_sts]\nenabled = true\nhost = \"mta-sts.lyxal.test\"\n",
                certificates.tls_section()
            ),
        ),
        (
            "sans nom public",
            format!(
                "{}[mta_sts]\nenabled = true\nbind = [\"127.0.0.1:0\"]\n",
                certificates.tls_section()
            ),
        ),
        (
            "nom public invalide",
            format!(
                "{}[mta_sts]\nenabled = true\nbind = [\"127.0.0.1:0\"]\nhost = \"pas un nom\"\n",
                certificates.tls_section()
            ),
        ),
        (
            "délai nul",
            "[outbound]\nsts_fetch_timeout_seconds = 0\n".to_string(),
        ),
        ("réglage inconnu", "[mta_sts]\ninconnu = 1\n".to_string()),
    ] {
        assert!(try_config(&toml("s_bad", &extra)).is_err(), "{name}");
    }
}

/// Requête HTTP/1.1 en TLS vers `address`, poignée de main pour `sni`, en-tête `Host: host` :
/// statut, type et corps de la réponse.
pub(crate) async fn get(
    address: SocketAddr,
    sni: &str,
    host: &str,
    path: &str,
) -> (u16, String, String) {
    let connector = HostTlsConnector::new().unwrap();
    let tcp = TcpStream::connect(address).await.unwrap();
    let (mut tls, _) = connector
        .connect(
            Box::new(tcp),
            sni,
            lyxal_crypto::TlsServerVerification::Opportunistic,
            Duration::from_secs(5),
        )
        .await
        .expect("poignée de main");
    tls.write_all(
        format!("GET {path} HTTP/1.1\r\nHost: {host}\r\nConnection: close\r\n\r\n").as_bytes(),
    )
    .await
    .unwrap();
    let mut response = Vec::new();
    let _ = tls.read_to_end(&mut response).await;
    let text = String::from_utf8_lossy(&response).to_string();
    let (head, body) = text.split_once("\r\n\r\n").unwrap_or((&text, ""));
    let status = head
        .split(' ')
        .nth(1)
        .and_then(|code| code.parse().ok())
        .unwrap_or(0);
    let content_type = head
        .lines()
        .find_map(|line| {
            let (name, value) = line.split_once(':')?;
            name.eq_ignore_ascii_case("content-type")
                .then(|| value.trim().to_string())
        })
        .unwrap_or_default();
    (status, content_type, body.to_string())
}

async fn alpha_domain(client: &Surreal<Any>, started: &lyxal_groupware::runtime::Started) {
    client
        .query(
            "CREATE auth_organization:alpha CONTENT { slug: 'alpha', name: 'Alpha BTP' };
             CREATE auth_organization_domain:alpha CONTENT { organization: auth_organization:alpha, domain: 'alpha.test', state: 'verified', challenge_hash: 'af1349b9f5f9a1a6a0404dea36dcc9499bcb25c9adc112b7cc9a93cae41f3262' };",
        )
        .await
        .unwrap()
        .check()
        .unwrap();
    started
        .services
        .system
        .domain_create(DomainCreateParams {
            auth_domain: "auth_organization_domain:alpha".to_string(),
            mta_sts: Some(DomainMtaSts {
                mode: "enforce".into(),
                max_age: 86_400,
            }),
            ..DomainCreateParams::default()
        })
        .await
        .expect("domaine")
        .id
        .to_sql();
}

#[tokio::test]
async fn the_host_serves_the_policy_of_a_domain_only_for_its_own_name() {
    let certificates = TestCertificates::new();
    let config = try_config(&toml(
        "mta_sts_serve",
        &format!("{}{MTA_STS}", certificates.tls_section()),
    ))
    .expect("valide");
    let sockets = lyxal_groupware::net::https::HttpsSockets::bind(&config).expect("liaison");
    let address = sockets.mta_sts_addrs()[0];
    let client = database("mta_sts_serve").await;
    let started = lyxal_groupware::runtime::start(
        &config,
        &client.clone().into(),
        lyxal_groupware::net::bind::bind_listeners(&config).expect("liaison"),
        sockets,
        lyxal_groupware::net::certificates::Certificates::load(&config.tls).expect("certificats"),
    )
    .await
    .expect("démarrage");
    alpha_domain(&client, &started).await;

    let path = "/.well-known/mta-sts.txt";
    let (status, content_type, body) =
        get(address, "mta-sts.alpha.test", "mta-sts.alpha.test", path).await;
    assert_eq!(status, 200, "{body}");
    assert!(content_type.starts_with("text/plain"), "{content_type}");
    assert!(body.starts_with("version: STSv1\r\n"), "{body}");
    assert!(body.contains("mode: enforce\r\n"), "{body}");
    assert!(body.contains("mx: mx.lyxal.test\r\n"), "{body}");
    assert!(body.contains("max_age: 86400\r\n"), "{body}");

    // Nom demandé différent de la poignée de main, autre chemin, domaine sans politique
    for (sni, host, path) in [
        ("mta-sts.alpha.test", "mta-sts.beta.test", path),
        ("mta-sts.beta.test", "mta-sts.alpha.test", path),
        ("mta-sts.alpha.test", "mta-sts.alpha.test", "/"),
        (
            "mta-sts.alpha.test",
            "mta-sts.alpha.test",
            "/.well-known/autre.txt",
        ),
        ("mta-sts.beta.test", "mta-sts.beta.test", path),
        ("alpha.test", "alpha.test", path),
    ] {
        let (status, _, _) = get(address, sni, host, path).await;
        assert_eq!(status, 404, "{sni} {host} {path}");
    }

    started.runtime.stop_all().await.expect("arrêt");
    started.mail.close();
}
