// SPDX-License-Identifier: AGPL-3.0-only

//! Publication DNS des domaines de courrier de bout en bout (README de `lyxal_infra`, §3.1) :
//! `DkimProvisioner` déclare MX, SPF, DMARC et les clés DKIM par le contrat public SurrealQL de
//! `lyxal_infra` ; la passe de réconciliation de `lyxal_infra` (`Reconciler`, faux fournisseur
//! Scaleway de la boucle locale, réponses DNS fixées) les écrit et les vérifie ; le passage
//! suivant active les clés parce que `lyxal_infra` les dit publiées, sans question DNS. Un
//! domaine sans zone rattachée (comme sans `lyxal_infra`) garde la publication à la main : sa
//! clé est activée quand le résolveur du nœud la montre. Essai du paquet AGPL qui utilise le
//! paquet permissif, jamais l'inverse.

use lyxal_crypto::{EncryptionKey, KeyId, ResolvedKey, SecretBytes};
use lyxal_infra::models::{
    AccountCreateParams, RecordType, ScalewaySettings, SettingsUpdateParams, ZoneAttachParams,
    ZoneMode, ZoneUpdateParams,
};
use lyxal_infra::provider::fake::FakeScaleway;
use lyxal_infra::provider::{Endpoints, ProviderRegistry};
use lyxal_infra::verify::{StaticProbe, Verifier};
use lyxal_infra::{InfraMetrics, InfraStore, Reconciler, SECRETS_CONSUMER};
use lyxal_mail::dkim::DkimProvisioner;
use lyxal_mail::dns::{MailResolver, StaticResolver};
use lyxal_mail::models::{
    DkimKeyListParams, DkimPendingParams, DkimSignersParams, DnsMxHost, DnsPublishConfig,
    DnsRecordState, DomainDnsState,
};
use lyxal_outbound::HttpSettings;
use lyxal_runtime::worker::CancellationToken;
use lyxal_secrets::models::{SecretCreateParams, Stage};
use lyxal_secrets::{ClientWrite, MasterKeys, SecretsClient, SecretsStore};
use lyxal_surreal::{SurrealValue, ToSql};
use std::net::IpAddr;
use std::sync::Arc;

use crate::support::bench;

const SECRET: &str = "11111111-2222-3333-4444-555555555555";
const PROJECT: &str = "0b3a6f1e-3c1d-4f2a-9a55-6f3f0a7b2c11";
const ZONE: &str = "alpha.test";
const NS0: &str = "ns0.dom.scw.cloud";
const NS1: &str = "ns1.dom.scw.cloud";

fn ip(last: u8) -> IpAddr {
    IpAddr::from([192, 0, 2, last])
}

fn config() -> DnsPublishConfig {
    DnsPublishConfig {
        mx_hosts: vec![DnsMxHost {
            priority: 10,
            host: "mx.lyxal.test".into(),
        }],
        spf: "v=spf1 a:mx.lyxal.test -all".into(),
        dmarc: "v=DMARC1; p=none".into(),
        ttl: None,
        mta_sts: None,
        dav: None,
        jmap: None,
    }
}

/// Enregistrement voulu du courrier, tel que `lyxal_infra` le garde.
#[derive(Debug, SurrealValue)]
struct Wanted {
    fqdn: String,
    r#type: String,
    values: Vec<String>,
    state: String,
}

#[tokio::test]
async fn dkim_keys_are_published_by_lyxal_infra_then_activated_without_a_dns_question() {
    let bench = bench().await;
    let alpha = bench.domain("alpha").await;
    let beta = bench.domain("beta").await;
    // Coffre-fort : une clé maîtresse, deux consommateurs (courrier, pilotage de l'hébergeur)
    let master = MasterKeys::from_keys(
        ResolvedKey::new(
            KeyId::parse("vault-dns").expect("identifiant"),
            Arc::new(EncryptionKey::generate().expect("clé")),
        ),
        None,
    )
    .expect("trousseau");
    let secrets_store = SecretsStore::new(bench.client.clone());
    let mail_vault = SecretsClient::new(
        secrets_store.clone(),
        Some(master.clone()),
        lyxal_mail::MODULE_ID,
    );
    let infra_vault = SecretsClient::new(secrets_store.clone(), Some(master), SECRETS_CONSUMER);

    // lyxal_infra : faux fournisseur avec la zone alpha.test, compte essayé, zone gérée qui
    // accepte l'organisation alpha ; beta.test n'a pas de zone
    let fake = FakeScaleway::start(SECRET).await.expect("faux fournisseur");
    fake.add_zone(ZONE, "active", PROJECT);
    secrets_store
        .secret_create(SecretCreateParams::new(None, "infra/scaleway", "api_key"))
        .await
        .expect("fiche du secret");
    infra_vault
        .write(ClientWrite {
            tenant: None,
            path: "infra/scaleway".into(),
            value: SecretBytes::new(
                format!(r#"{{ "secret_key": "{SECRET}", "access_key": "SCWTESTTESTTESTTEST1" }}"#)
                    .into_bytes(),
            )
            .expect("valeur"),
            stage: Stage::Current,
        })
        .await
        .expect("clé d'hébergeur");
    let probe = Arc::new(StaticProbe::new());
    probe.set_addresses(NS0, &[ip(1)]);
    probe.set_addresses(NS1, &[ip(2)]);
    probe.set_delegation(ZONE, &[NS0, NS1]);
    let infra = InfraStore::new(bench.client.clone());
    let reconciler = Reconciler::new(
        infra.clone(),
        Some(infra_vault),
        ProviderRegistry::new(
            Endpoints::local(&fake.base_url()).expect("adresse locale"),
            HttpSettings::default(),
            InfraMetrics::new(),
        )
        .expect("fournisseurs"),
        Verifier::new(probe.clone()),
        InfraMetrics::new(),
    );
    infra
        .settings_update(SettingsUpdateParams {
            requests_per_second: Some(100),
            ..SettingsUpdateParams::default()
        })
        .await
        .expect("réglages");
    infra
        .account_create(AccountCreateParams {
            key: "scw".into(),
            name: "Scaleway".into(),
            provider: None,
            credentials_path: "infra/scaleway".into(),
            settings: ScalewaySettings {
                project_id: Some(PROJECT.parse().expect("UUID")),
                ..ScalewaySettings::default()
            },
            language: None,
        })
        .await
        .expect("compte");
    let cancel = CancellationToken::new();
    assert_eq!(
        reconciler
            .test_accounts(10, &cancel)
            .await
            .expect("essai")
            .ok,
        1
    );
    let zone = infra
        .zone_attach(ZoneAttachParams {
            account: "infra_account:scw".into(),
            name: ZONE.into(),
            mode: None,
            tenants: vec!["auth_organization:alpha".into()],
            language: None,
        })
        .await
        .expect("zone")
        .id
        .to_sql();
    infra
        .zone_update(ZoneUpdateParams {
            zone: zone.clone(),
            mode: Some(ZoneMode::Managed),
            ..ZoneUpdateParams::default()
        })
        .await
        .expect("zone gérée");

    // Premier passage : clés créées, enregistrements déclarés ; le résolveur du nœud ne voit rien
    let silent: Arc<dyn MailResolver> = Arc::new(StaticResolver::new());
    let provisioner = DkimProvisioner::new(
        bench.system.clone(),
        secrets_store.clone(),
        mail_vault.clone(),
        silent,
        100,
    )
    .with_dns(config());
    let first = provisioner.run().await.expect("premier passage");
    assert_eq!(
        (first.created, first.declared, first.activated, first.failed),
        (4, 2, 0, 0)
    );
    let wanted: Vec<Wanted> = bench
        .values(&format!(
            "SELECT fqdn, type, values, state FROM infra_record WHERE owner = 'lyxal_mail' AND subject = '{alpha}' ORDER BY fqdn, type"
        ))
        .await;
    assert_eq!(
        wanted
            .iter()
            .map(|w| (w.fqdn.as_str(), w.r#type.as_str()))
            .collect::<Vec<_>>(),
        vec![
            ("_dmarc.alpha.test", "TXT"),
            ("_smtp._tls.alpha.test", "TXT"),
            ("alpha.test", "MX"),
            ("alpha.test", "TXT"),
            (wanted[4].fqdn.as_str(), "TXT"),
            (wanted[5].fqdn.as_str(), "TXT"),
        ]
    );
    assert!(wanted[4..]
        .iter()
        .all(|w| w.fqdn.ends_with("._domainkey.alpha.test")));
    // Adresses de rapport du domaine (sous-lot 7a) : rua= du DMARC et TXT des rapports TLS
    assert_eq!(
        wanted[0].values,
        vec!["v=DMARC1; p=none; rua=mailto:dmarc-reports@alpha.test".to_string()]
    );
    assert_eq!(
        wanted[1].values,
        vec!["v=TLSRPTv1; rua=mailto:tls-reports@alpha.test".to_string()]
    );
    assert!(wanted.iter().all(|w| w.state == "pending"));

    // Passe de lyxal_infra : écriture en une requête, puis vérification sur les deux serveurs
    reconciler
        .reconcile_zone(&zone, &cancel)
        .await
        .expect("passe");
    let ours = fake.records(ZONE);
    assert_eq!(
        ours.iter()
            .filter(|r| r
                .comment
                .as_deref()
                .is_some_and(|c| c.starts_with("lyxal:")))
            .count(),
        6,
        "MX, SPF, DMARC, rapports TLS et deux DKIM écrits chez l'hébergeur"
    );
    for wanted in &wanted {
        let kind = if wanted.r#type == "MX" {
            RecordType::Mx
        } else {
            RecordType::Txt
        };
        let values: Vec<&str> = wanted.values.iter().map(String::as_str).collect();
        for server in [ip(1), ip(2)] {
            probe.serve(server, &wanted.fqdn, kind, &values);
        }
    }
    bench
        .run("UPDATE infra_record SET next_verify_at = time::now() - 1s WHERE state = 'written'")
        .await;
    let verified = reconciler
        .verify_due(10, &cancel)
        .await
        .expect("vérification");
    assert_eq!(verified.published, 6);

    // Passage suivant : clés d'alpha activées parce que lyxal_infra les dit publiées ; beta.test
    // (sans zone) attend une publication à la main
    let second = provisioner.run().await.expect("second passage");
    assert_eq!(
        (second.activated, second.activated_by_infra, second.pending),
        (2, 2, 2)
    );
    let signers = bench
        .system
        .dkim_signers(DkimSignersParams {
            domains: vec!["alpha.test".into()],
        })
        .await
        .expect("signataires");
    assert_eq!(signers.items.len(), 2);
    let listed = bench
        .system
        .dkim_key_list(DkimKeyListParams {
            domain: alpha.clone(),
        })
        .await
        .expect("clés d'alpha");
    assert_eq!(
        listed.dns.as_ref().map(|dns| dns.state),
        Some(DomainDnsState::Published)
    );
    assert!(listed
        .items
        .iter()
        .all(|k| k.dns_state == Some(DnsRecordState::Published)));
    let beta_keys = bench
        .system
        .dkim_key_list(DkimKeyListParams {
            domain: beta.clone(),
        })
        .await
        .expect("clés de beta");
    assert_eq!(
        beta_keys.dns.as_ref().map(|dns| dns.state),
        Some(DomainDnsState::Unmanaged)
    );
    assert!(beta_keys
        .items
        .iter()
        .all(|k| k.dns_state == Some(DnsRecordState::Unmanaged)));

    // Troisième passage : rien de neuf à déclarer, aucune écriture chez l'hébergeur
    let third = provisioner.run().await.expect("troisième passage");
    assert_eq!((third.declared, third.failed), (0, 0));

    // beta.test : enregistrement publié à la main, vu par le résolveur du nœud → activé
    let pending = bench
        .system
        .dkim_pending(DkimPendingParams { limit: None })
        .await
        .expect("clés en attente")
        .pending;
    let mut resolver = StaticResolver::new();
    for key in &pending {
        let k = if key.selector.ends_with('r') {
            "rsa"
        } else {
            "ed25519"
        };
        resolver.set_txt(
            &format!("{}._domainkey.{}", key.selector, key.name),
            &[&format!("v=DKIM1; k={k}; p={}", key.public_key)],
        );
    }
    let manual = DkimProvisioner::new(
        bench.system.clone(),
        secrets_store,
        mail_vault,
        Arc::new(resolver),
        100,
    )
    .with_dns(config())
    .run()
    .await
    .expect("publication à la main");
    assert_eq!((manual.activated, manual.activated_by_infra), (2, 0));
}
