// SPDX-FileCopyrightText: 2021 Mechiel Lukkien <mechiel@ueber.net>
// SPDX-License-Identifier: MIT

//! Conformité hors ligne du lot 7 (plan du lot 7, §15.3) : cas des essais de Mox transposés là
//! où `lyxal_mail` a l'équivalent (DNS et HTTPS ; les syntaxes sont essayées par
//! `lyxal_mail_proto/tests/mox_conformance.rs`, la vérification des certificats par
//! `lyxal_crypto/tests/it/tls_dane.rs`).
//!
//! Origine : Mox (<https://github.com/mjl-/mox>), commit figé
//! `b32f0def9763b2644ad7bd1e8b3894786e80858b`, licence MIT, « Copyright 2021 Mechiel Lukkien »
//! (avis complet : `crates/lyxal_mail_proto/LICENSES/MIT-Mox.txt`). Cas repris :
//!
//! * `mtasts/mtasts_test.go`, `TestFetch` : statuts et corps de la réponse du serveur de
//!   politique (le certificat échu et le nom inexistant relèvent de `lyxal_outbound`) ;
//! * `dane/dane_test.go`, `TestDial`, partie DNS : TLSA absents, TLSA ou `CNAME` non signés,
//!   suite de `CNAME` signée puis non signée, TLSA au nom final puis au nom d'origine,
//!   enregistrements mal formés ou inconnus écartés.
//!
//! Écarts voulus à Mox, notés à chaque cas : `404` du serveur de politique compté
//! `sts-policy-fetch-error` comme toute autre réponse que `200` (Mox : « pas de politique » ;
//! même effet sur l'envoi, RFC 8461 §3.3) ; TLSA non signés rendus `NoRecords` (Mox : erreur
//! « non sûr ») : dans les deux cas DANE ne s'applique pas.

use lyxal_mail::dns::{DnssecState, StaticResolver, TlsaData};
use lyxal_mail::outbound::IpFamily;
use lyxal_mail::tls_policy::{DaneHost, DaneNextHop, DaneResolver, TlsFailure};
use lyxal_mail_proto::tls_policy::StsMode;
use std::sync::Arc;

use crate::mta_sts::{fetcher, PolicyServer, Reply};

#[tokio::test]
async fn mox_mta_sts_fetch_statuses_and_bodies() {
    let server = PolicyServer::start(Reply::policy("enforce", "*.mox.example")).await;
    let reader = fetcher(server.port, &["mox.example"]);

    // 200 et texte illisible : politique invalide
    server.set(Reply::text(200, "bogus"));
    assert_eq!(
        reader.fetch("mox.example").await.unwrap_err(),
        TlsFailure::StsPolicyInvalid
    );
    // 404 (Mox : pas de politique), 301 et 500 : lecture en échec
    for status in [404, 301, 500] {
        server.set(Reply::text(status, "bogus"));
        assert_eq!(
            reader.fetch("mox.example").await.unwrap_err(),
            TlsFailure::StsPolicyFetchError,
            "statut {status}"
        );
    }
    // Plus de 64 Kio : refusée avant la lecture
    server.set(Reply::text(200, &"\0".repeat(64 * 1024 + 2)));
    assert!(reader.fetch("mox.example").await.is_err());
    // Politique `none` minimale, sans fin de ligne finale
    server.set(Reply::text(200, "version:STSv1\nmode:none\nmax_age:1"));
    let policy = reader.fetch("mox.example").await.expect("politique none");
    assert_eq!(policy.mode, StsMode::None);
    assert_eq!(policy.max_age, 1);
    assert!(policy.mx.is_empty());
}

fn record(usage: u8, byte: u8) -> TlsaData {
    TlsaData {
        usage,
        selector: 1,
        matching: 1,
        data: vec![byte; 32],
    }
}

const TLSA: &str = "_25._tcp.mx.mox.example";

/// Domaine `mox.example` signé, MX `mx.mox.example` (nommé `localhost.` chez Mox).
fn resolver() -> StaticResolver {
    let mut resolver = StaticResolver::new();
    resolver
        .set_dnssec(DnssecState::Validating, None)
        .set_mx("mox.example", &[(10, "mx.mox.example")])
        .set_ips("mx.mox.example", &["127.0.0.1".parse().unwrap()])
        .set_secure(&["mox.example", "mx.mox.example", TLSA]);
    resolver
}

fn hop() -> DaneNextHop {
    DaneNextHop {
        domain: "mox.example".to_string(),
        expanded: None,
    }
}

async fn host(resolver: StaticResolver) -> DaneHost {
    DaneResolver::new(Arc::new(resolver), &[IpFamily::Ipv4])
        .host(&hop(), "mx.mox.example")
        .await
}

/// Données du premier enregistrement retenu d'une politique utilisable.
fn first(host: &DaneHost) -> Vec<u8> {
    match host {
        DaneHost::Usable { tlsa, .. } => tlsa.records()[0].data().to_vec(),
        other => panic!("politique utilisable attendue : {other:?}"),
    }
}

#[tokio::test]
async fn mox_dane_lookups() {
    // DANE-EE SPKI SHA2-256 signé : utilisable
    let mut signed = resolver();
    signed.set_tlsa(TLSA, &[record(3, 1)]);
    assert_eq!(first(&host(signed).await), vec![1; 32]);

    // DANE-TA signé : utilisable
    let mut ta = resolver();
    ta.set_tlsa(TLSA, &[record(2, 2)]);
    assert_eq!(first(&host(ta).await), vec![2; 32]);

    // Aucun TLSA
    assert!(matches!(host(resolver()).await, DaneHost::NoRecords));

    // TLSA non signés : aucun DANE
    let mut unsigned = StaticResolver::new();
    unsigned
        .set_dnssec(DnssecState::Validating, None)
        .set_mx("mox.example", &[(10, "mx.mox.example")])
        .set_ips("mx.mox.example", &["127.0.0.1".parse().unwrap()])
        .set_tlsa(TLSA, &[record(3, 1)])
        .set_secure(&["mox.example", "mx.mox.example"]);
    let unsigned = host(unsigned).await;
    assert!(!unsigned.protected(), "{unsigned:?}");

    // `CNAME` non signé (premier maillon) : aucun DANE
    let mut cname = StaticResolver::new();
    cname
        .set_dnssec(DnssecState::Validating, None)
        .set_cname("mx.mox.example", "example")
        .set_ips("example", &["127.0.0.1".parse().unwrap()])
        .set_tlsa(TLSA, &[record(3, 1)])
        .set_secure(&["example", TLSA]);
    assert!(matches!(host(cname).await, DaneHost::Insecure));

    // Suite `mx → example1` signée puis `example1 → example2` non signée : TLSA cherchés au
    // seul nom d'origine, ceux du nom final ignorés
    let mut half = StaticResolver::new();
    half.set_dnssec(DnssecState::Validating, None)
        .set_cname("mx.mox.example", "example1")
        .set_cname("example1", "example2")
        .set_ips("example2", &["127.0.0.1".parse().unwrap()])
        .set_tlsa("_25._tcp.example2", &[record(2, 9)])
        .set_tlsa(TLSA, &[record(3, 1)])
        .set_secure(&["mx.mox.example", "example2", "_25._tcp.example2", TLSA]);
    assert_eq!(first(&host(half).await), vec![1; 32]);

    // Suite signée : TLSA au nom final
    let mut chained = StaticResolver::new();
    chained
        .set_dnssec(DnssecState::Validating, None)
        .set_cname("mx.mox.example", "example")
        .set_ips("example", &["127.0.0.1".parse().unwrap()])
        .set_tlsa("_25._tcp.example", &[record(2, 2)])
        .set_secure(&["mx.mox.example", "example", "_25._tcp.example"]);
    assert_eq!(first(&host(chained).await), vec![2; 32]);

    // Rien au nom final : nom d'origine
    let mut fallback = StaticResolver::new();
    fallback
        .set_dnssec(DnssecState::Validating, None)
        .set_cname("mx.mox.example", "example")
        .set_ips("example", &["127.0.0.1".parse().unwrap()])
        .set_tlsa(TLSA, &[record(2, 2)])
        .set_secure(&["mx.mox.example", "example", TLSA]);
    assert_eq!(first(&host(fallback).await), vec![2; 32]);

    // Empreinte trop courte seule : inutilisable (TLS exigé sans authentification)
    let mut short = resolver();
    short.set_tlsa(
        TLSA,
        &[TlsaData {
            data: vec![1; 16],
            ..record(3, 1)
        }],
    );
    assert!(matches!(host(short).await, DaneHost::Unusable { .. }));

    // Enregistrement mal formé à côté d'un bon : le bon est retenu
    let mut mixed = resolver();
    mixed.set_tlsa(
        TLSA,
        &[
            TlsaData {
                data: vec![1; 16],
                ..record(3, 1)
            },
            record(3, 3),
        ],
    );
    assert_eq!(first(&host(mixed).await), vec![3; 32]);

    // Usage inconnu (10) seul : inutilisable ; à côté d'un bon : le bon est retenu
    let mut unknown = resolver();
    unknown.set_tlsa(TLSA, &[record(10, 1)]);
    assert!(matches!(host(unknown).await, DaneHost::Unusable { .. }));
    let mut unknown_and_good = resolver();
    unknown_and_good.set_tlsa(TLSA, &[record(10, 1), record(3, 4)]);
    assert_eq!(first(&host(unknown_and_good).await), vec![4; 32]);

    // PKIX-EE et PKIX-TA (usages 1 et 0) : jamais utilisés pour SMTP (RFC 7672 §3.1.3) ; Mox
    // les essaie contre les autorités du système, Lyxal les écarte
    let mut pkix = resolver();
    pkix.set_tlsa(TLSA, &[record(0, 5), record(1, 6)]);
    assert!(matches!(host(pkix).await, DaneHost::Unusable { .. }));
}
