//! Passe d'inventaire contre le faux fournisseur Scaleway (API Instance et IPAM) et des réponses
//! DNS fixées : adresses, serveurs et blocage SMTP lus ; nom inverse en attente tant que le nom
//! ne résout pas vers l'adresse, puis écrit, puis vérifié sur le DNS inverse ; seconde passe sans
//! écriture ; nom humain jamais touché, puis `take_over` ; retrait qui remet le nom par défaut
//! seulement s'il est encore celui de Lyxal ; préfixe IPv6 (noms des autres adresses gardés) ;
//! nom refusé par l'hébergeur ; clé refusée sans toucher l'état du compte ; arrêt demandé ; sonde.
//! Aucun chemin hors du contrat n'est appelé.

use lyxal_infra::models::{
    AccountRefParams, AccountState, ConflictAction, HealthParams, InventoryOutcome,
    IpConflictResolveParams, IpListParams, IpReverseDeclareParams, IpState, IpUpdateParams,
    IpVersion, ServerListParams,
};
use lyxal_infra::provider::fake::{FakeInstanceIp, FakeIpamIp, FakeServer};
use lyxal_infra::tasks::{InventoryHandler, INVENTORY_TASK};
use lyxal_infra::{InfraHealthCheck, InventoryReport, SkipReason};
use lyxal_runtime::health::{HealthStatus, ModuleHealthCheck};
use lyxal_runtime::worker::CancellationToken;
use lyxal_runtime::ModuleContext;
use lyxal_scheduler::models::SchedulerValue;
use lyxal_scheduler::{RunContext, TaskHandler};
use lyxal_surreal::{Datetime, RecordId};
use std::net::IpAddr;
use std::time::Duration;
use surrealdb::types::SurrealValue;

use crate::reconcile::{world, World};

const PROJECT: &str = "0b3a6f1e-3c1d-4f2a-9a55-6f3f0a7b2c11";
const ACCOUNT: &str = "infra_account:scw";
const V4: &str = "192.0.2.25";
const V6: &str = "2001:db8:1:2::25";
const NAME: &str = "smtp.exemple.fr";

/// Chemins que l'inventaire a le droit d'appeler.
fn allowed(request: &str) -> bool {
    let segments: Vec<&str> = request.split(['/', ' ']).collect();
    matches!(
        segments.as_slice(),
        [
            "GET",
            "",
            "instance",
            "v1",
            "zones",
            _,
            "ips" | "servers" | "security_groups"
        ] | ["PATCH", "", "instance", "v1", "zones", _, "ips", _]
            | ["GET", "", "ipam", "v1", "regions", _, "ips"]
            | ["GET" | "PATCH", "", "ipam", "v1", "regions", _, "ips", _]
    ) || request == "GET /domain/v2beta1/dns-zones"
}

fn ns(last: u8) -> IpAddr {
    IpAddr::from([192, 0, 2, last])
}

/// Monde de la passe de réconciliation (zone observée une fois), avec un serveur (bloqué pour
/// SMTP), son adresse IPv4 et un préfixe IPv6 dont le serveur porte une adresse.
async fn hosting() -> World {
    let w = world().await;
    w.fake.set_hosting_project(PROJECT);
    w.fake.put_security_group("sg-1", true);
    w.fake.put_server(FakeServer {
        id: "srv-1".into(),
        name: "courrier-1".into(),
        public_ips: vec![V4.into(), V6.into()],
        security_group: Some("sg-1".into()),
    });
    w.fake.put_ip(FakeInstanceIp {
        id: "ip-v4".into(),
        address: V4.into(),
        reverse: Some("0b3a6f1e.pub.instances.scw.cloud".into()),
        server: Some("srv-1".into()),
        zone: "fr-par-1".into(),
    });
    w.fake.put_ipam(FakeIpamIp {
        id: "ipam-1".into(),
        prefix: "2001:db8:1:2::/64".into(),
        region: "fr-par".into(),
        reverses: vec![("autre.exemple.fr".into(), "2001:db8:1:2::99".into())],
    });
    // Passe de la zone (en observation) : serveurs de noms notés, le contrôle du nom voulu
    // interroge les serveurs faisant autorité
    w.reconciler
        .reconcile_zone(&w.zone, &CancellationToken::new())
        .await
        .expect("passe de la zone");
    w.fake.clear_requests();
    w
}

impl World {
    async fn inventory(&self) -> InventoryReport {
        self.reconciler
            .inventory_account(ACCOUNT, &CancellationToken::new())
            .await
            .expect("inventaire")
    }

    async fn declare_reverse(&self, address: &str, reverse: Option<&str>) {
        self.store()
            .ip_reverse_declare(IpReverseDeclareParams {
                address: address.into(),
                reverse: reverse.map(str::to_string),
                owner: "manual".into(),
                subject: format!("ptr-{address}"),
                language: None,
            })
            .await
            .expect("déclaration du nom inverse");
    }

    async fn ip_state(&self, address: &str) -> (IpState, Option<String>) {
        let list = self
            .store()
            .ip_list(IpListParams::default())
            .await
            .expect("adresses");
        let ip = list
            .items
            .into_iter()
            .find(|ip| ip.address == address)
            .expect("adresse inventoriée");
        (ip.state, ip.error.map(|e| e.code))
    }

    /// Le nom voulu résout vers l'adresse sur les serveurs faisant autorité de la zone.
    fn publish_forward(&self, kind: lyxal_infra::models::RecordType, address: &str) {
        for server in [ns(1), ns(2)] {
            self.probe.serve(server, NAME, kind, &[address]);
        }
    }

    fn assert_inventory_paths(&self) {
        for request in self.fake.requests() {
            assert!(allowed(&request), "chemin hors contrat : {request}");
        }
    }
}

#[tokio::test]
async fn the_inventory_reads_addresses_servers_and_smtp_blocking() {
    let w = hosting().await;
    let report = w.inventory().await;
    assert_eq!(report.outcome, Some(InventoryOutcome::Done), "{report:?}");
    assert_eq!((report.ips, report.servers), (2, 1));
    assert_eq!(w.fake.reverse_patches(), 0);
    let ips = w
        .store()
        .ip_list(IpListParams::default())
        .await
        .expect("adresses");
    assert_eq!(ips.total, 2);
    let v4 = ips
        .items
        .iter()
        .find(|ip| ip.version == IpVersion::V4)
        .expect("IPv4");
    let v6 = ips
        .items
        .iter()
        .find(|ip| ip.version == IpVersion::V6)
        .expect("IPv6");
    // Nom par défaut de l'hébergeur lu comme absent ; préfixe suivi par l'adresse du serveur
    assert_eq!(
        (v4.address.as_str(), v4.reverse_observed.as_deref()),
        (V4, None)
    );
    assert_eq!(v6.address, V6);
    assert_eq!(v4.server, v6.server);
    assert!(v4.server.is_some());
    // Clés opaques : jamais d'adresse dans l'identifiant
    assert!(!lyxal_surreal::ToSql::to_sql(&v4.id).contains("192"));
    let servers = w
        .store()
        .server_list(ServerListParams::default())
        .await
        .expect("serveurs");
    assert_eq!(servers.total, 1);
    assert!(servers.items[0].smtp_blocked);
    assert_eq!(servers.items[0].public_ips, [V4, V6]);
    // Nœud du courrier derrière un groupe de sécurité qui bloque SMTP : sonde dégradée, sans adresse
    w.store()
        .ip_update(IpUpdateParams {
            ip: lyxal_surreal::ToSql::to_sql(&v4.id),
            mail_host: true,
            language: None,
        })
        .await
        .expect("nœud du courrier");
    let health = w
        .store()
        .health(HealthParams::default())
        .await
        .expect("sonde");
    assert_eq!(health.ips_smtp_blocked, 1);
    let check = InfraHealthCheck::new(w.store().clone(), true);
    let probe = check
        .check(&ModuleContext::new("lyxal_infra"))
        .await
        .expect("sonde");
    assert_eq!(probe.status, HealthStatus::Degraded);
    let message = probe.message.unwrap_or_default();
    assert!(message.contains("bloque SMTP"), "{message}");
    assert!(
        !message.contains("192.0.2") && !message.contains("courrier-1"),
        "{message}"
    );
    // SMTP ouvert dans la console : la sonde redevient saine
    w.fake.put_security_group("sg-1", false);
    w.inventory().await;
    let probe = check
        .check(&ModuleContext::new("lyxal_infra"))
        .await
        .expect("sonde");
    assert_eq!(probe.status, HealthStatus::Healthy, "{probe:?}");
    w.assert_inventory_paths();
}

#[tokio::test]
async fn the_reverse_waits_for_its_name_then_is_written_verified_and_left_alone() {
    let w = hosting().await;
    w.inventory().await;
    w.declare_reverse(V4, Some(NAME)).await;
    // Le nom ne résout pas encore vers l'adresse : rien n'est écrit
    let report = w.inventory().await;
    assert_eq!(report.waiting_forward, 1, "{report:?}");
    assert_eq!(w.fake.reverse_patches(), 0);
    assert_eq!(
        w.ip_state(V4).await,
        (
            IpState::WaitingForward,
            Some("INFRA_IP_FORWARD_MISSING".into())
        )
    );
    // A publié sur les serveurs faisant autorité : écrit, puis vérifié au passage suivant
    w.publish_forward(lyxal_infra::models::RecordType::A, V4);
    let report = w.inventory().await;
    assert_eq!(report.written, 1, "{report:?}");
    assert_eq!(
        w.fake.ip("ip-v4").and_then(|ip| ip.reverse).as_deref(),
        Some(NAME)
    );
    assert_eq!(w.ip_state(V4).await.0, IpState::Written);
    // DNS inverse pas encore servi : reste écrit
    w.inventory().await;
    assert_eq!(w.ip_state(V4).await.0, IpState::Written);
    w.probe
        .serve_reverse(V4.parse().expect("adresse"), &["smtp.exemple.fr."]);
    let report = w.inventory().await;
    assert_eq!(report.published, 1, "{report:?}");
    assert_eq!(w.ip_state(V4).await.0, IpState::Published);
    // Passe suivante : aucune écriture
    let patches = w.fake.reverse_patches();
    let report = w.inventory().await;
    assert_eq!((report.written, report.restored), (0, 0));
    assert_eq!(w.fake.reverse_patches(), patches);
    w.assert_inventory_paths();
}

#[tokio::test]
async fn a_human_reverse_is_never_touched_until_take_over() {
    let w = hosting().await;
    w.fake.set_ip_reverse("ip-v4", Some("mail.autre.net"));
    w.inventory().await;
    w.declare_reverse(V4, Some(NAME)).await;
    w.publish_forward(lyxal_infra::models::RecordType::A, V4);
    let report = w.inventory().await;
    assert_eq!(report.conflicts, 1, "{report:?}");
    assert_eq!(w.fake.reverse_patches(), 0);
    assert_eq!(
        w.fake.ip("ip-v4").and_then(|ip| ip.reverse).as_deref(),
        Some("mail.autre.net")
    );
    let list = w
        .store()
        .ip_list(IpListParams::default())
        .await
        .expect("adresses");
    let ip = list
        .items
        .iter()
        .find(|ip| ip.address == V4)
        .expect("adresse");
    assert_eq!(ip.state, IpState::Conflict);
    assert_eq!(
        ip.conflict.as_ref().map(|c| c.reason.as_str()),
        Some("foreign_value")
    );
    // Une seconde passe ne touche toujours rien
    w.inventory().await;
    assert_eq!(w.fake.reverse_patches(), 0);
    // take_over : remplacé une fois
    w.store()
        .ip_conflict_resolve(IpConflictResolveParams {
            ip: lyxal_surreal::ToSql::to_sql(&ip.id),
            action: ConflictAction::TakeOver,
            language: None,
        })
        .await
        .expect("take_over");
    let report = w.inventory().await;
    assert_eq!(report.written, 1, "{report:?}");
    assert_eq!(
        w.fake.ip("ip-v4").and_then(|ip| ip.reverse).as_deref(),
        Some(NAME)
    );
    // Une personne le change de nouveau : conflit (drift_modified), jamais réécrit
    w.fake.set_ip_reverse("ip-v4", Some("mail.autre.net"));
    let patches = w.fake.reverse_patches();
    w.inventory().await;
    assert_eq!(w.fake.reverse_patches(), patches);
    let list = w
        .store()
        .ip_list(IpListParams::default())
        .await
        .expect("adresses");
    let ip = list
        .items
        .iter()
        .find(|ip| ip.address == V4)
        .expect("adresse");
    assert_eq!(
        ip.conflict.as_ref().map(|c| c.reason.as_str()),
        Some("drift_modified")
    );
}

#[tokio::test]
async fn a_withdrawal_restores_the_default_only_if_unchanged() {
    let w = hosting().await;
    w.publish_forward(lyxal_infra::models::RecordType::A, V4);
    w.inventory().await;
    w.declare_reverse(V4, Some(NAME)).await;
    w.inventory().await;
    assert_eq!(
        w.fake.ip("ip-v4").and_then(|ip| ip.reverse).as_deref(),
        Some(NAME)
    );
    // Retrait : le nom écrit par Lyxal est remis par défaut
    w.declare_reverse(V4, None).await;
    let report = w.inventory().await;
    assert_eq!(report.restored, 1, "{report:?}");
    assert_eq!(w.fake.ip("ip-v4").and_then(|ip| ip.reverse), None);
    assert_eq!(w.ip_state(V4).await.0, IpState::Unmanaged);
    // Écrit de nouveau, puis changé par une personne avant le retrait : jamais touché
    w.declare_reverse(V4, Some(NAME)).await;
    w.inventory().await;
    w.fake.set_ip_reverse("ip-v4", Some("mail.autre.net"));
    w.declare_reverse(V4, None).await;
    let patches = w.fake.reverse_patches();
    let report = w.inventory().await;
    assert_eq!(report.restored, 0, "{report:?}");
    assert_eq!(w.fake.reverse_patches(), patches);
    assert_eq!(
        w.fake.ip("ip-v4").and_then(|ip| ip.reverse).as_deref(),
        Some("mail.autre.net")
    );
    assert_eq!(w.ip_state(V4).await.0, IpState::Unmanaged);
}

#[tokio::test]
async fn a_withdrawal_after_a_lost_response_restores_the_default() {
    let w = hosting().await;
    w.publish_forward(lyxal_infra::models::RecordType::A, V4);
    w.inventory().await;
    w.declare_reverse(V4, Some(NAME)).await;
    // Nom écrit chez l'hébergeur, réponse perdue : intention laissée sent, passe arrêtée
    w.fake.cut_after_patch(1);
    let report = w.inventory().await;
    assert_eq!(report.unresolved, 1, "{report:?}");
    assert_eq!(
        w.fake.ip("ip-v4").and_then(|ip| ip.reverse).as_deref(),
        Some(NAME)
    );
    // Retrait avant l'inventaire suivant : le nom visé par l'écriture de Lyxal est le sien
    w.declare_reverse(V4, None).await;
    assert_eq!(w.ip_state(V4).await.0, IpState::Pending);
    let report = w.inventory().await;
    assert_eq!(report.restored, 1, "{report:?}");
    assert_eq!(w.fake.ip("ip-v4").and_then(|ip| ip.reverse), None);
    assert_eq!(w.ip_state(V4).await.0, IpState::Unmanaged);
    w.assert_inventory_paths();
}

#[tokio::test]
async fn an_ipv6_reverse_keeps_the_names_of_the_other_addresses() {
    let w = hosting().await;
    w.inventory().await;
    w.declare_reverse(V6, Some(NAME)).await;
    w.publish_forward(lyxal_infra::models::RecordType::Aaaa, V6);
    let report = w.inventory().await;
    assert_eq!(report.written, 1, "{report:?}");
    let mut reverses = w.fake.ipam("ipam-1").expect("préfixe").reverses;
    reverses.sort();
    assert_eq!(
        reverses,
        [
            (
                "autre.exemple.fr".to_string(),
                "2001:db8:1:2::99".to_string()
            ),
            (NAME.to_string(), V6.to_string()),
        ]
    );
    w.probe.serve_reverse(V6.parse().expect("adresse"), &[NAME]);
    w.inventory().await;
    assert_eq!(w.ip_state(V6).await.0, IpState::Published);
    w.assert_inventory_paths();
}

#[tokio::test]
async fn a_refused_reverse_fails_and_a_refused_key_never_stops_the_dns() {
    let w = hosting().await;
    w.inventory().await;
    w.declare_reverse(V4, Some(NAME)).await;
    w.publish_forward(lyxal_infra::models::RecordType::A, V4);
    w.fake.reject_reverse(NAME);
    let report = w.inventory().await;
    assert_eq!(report.failed, 1, "{report:?}");
    assert_eq!(
        w.ip_state(V4).await,
        (IpState::Failed, Some("INFRA_PROVIDER_REJECTED".into()))
    );
    // Échec définitif : plus retenté jusqu'à une nouvelle déclaration
    let patches = w.fake.reverse_patches();
    w.inventory().await;
    assert_eq!(w.fake.reverse_patches(), patches);
    // Clé refusée : inventaire en échec, compte et DNS inchangés
    w.fake.set_token("révoquée");
    let report = w.inventory().await;
    assert_eq!(report.outcome, Some(InventoryOutcome::Failed));
    assert_eq!(report.code.as_deref(), Some("INFRA_PROVIDER_AUTH"));
    let account = w
        .store()
        .account_get(AccountRefParams::new(ACCOUNT))
        .await
        .expect("compte");
    assert_eq!(account.state, AccountState::Active);
    assert_eq!(
        account.inventory_error.map(|e| e.code).as_deref(),
        Some("INFRA_PROVIDER_AUTH")
    );
    let health = w
        .store()
        .health(HealthParams::default())
        .await
        .expect("sonde");
    assert_eq!(health.accounts_inventory_failing, 1);
    assert_eq!(health.accounts_failing, 0);
}

#[tokio::test]
async fn the_inventory_honours_the_cancellation_token() {
    let w = hosting().await;
    // Arrêt avant le début : rien n'est réservé
    let cancelled = CancellationToken::new();
    cancelled.cancel();
    let report = w
        .reconciler
        .inventory_account(ACCOUNT, &cancelled)
        .await
        .expect("inventaire");
    assert_eq!(report.skipped, Some(SkipReason::Cancelled));
    // Arrêt pendant une lecture lente : passe interrompue, réservation levée
    w.fake.set_latency(Duration::from_secs(5));
    let token = CancellationToken::new();
    let started = std::time::Instant::now();
    let (report, ()) = tokio::join!(w.reconciler.inventory_account(ACCOUNT, &token), async {
        tokio::time::sleep(Duration::from_millis(200)).await;
        token.cancel();
    });
    let report = report.expect("inventaire");
    assert!(started.elapsed() < Duration::from_secs(4));
    assert_eq!(report.code.as_deref(), Some("INFRA_PASS_CANCELLED"));
    w.fake.set_latency(Duration::ZERO);
    // Réservation levée, erreur non notée : le compte se réserve de nouveau
    assert_eq!(w.inventory().await.outcome, Some(InventoryOutcome::Done));
    let account = w
        .store()
        .account_get(AccountRefParams::new(ACCOUNT))
        .await
        .expect("compte");
    assert!(account.inventory_error.is_none());
}

#[tokio::test]
async fn the_inventory_task_runs_every_active_account() {
    let w = hosting().await;
    let handler = InventoryHandler::new(w.reconciler.clone());
    assert_eq!(handler.task(), INVENTORY_TASK);
    let output = handler
        .run(RunContext {
            run: RecordId::new("scheduler_run", "essai"),
            tenant: None,
            schedule: None,
            scheduled_for: Datetime::now(),
            attempt: 1,
            max_attempts: 1,
            args: SchedulerValue::None,
            cancellation: CancellationToken::new(),
        })
        .await
        .expect("inventaire");
    let Some(SchedulerValue::Object(result)) = output.result else {
        panic!("résultat attendu");
    };
    assert_eq!(result.get("accounts_done"), Some(&1i64.into_value()));
    assert_eq!(result.get("ips"), Some(&2i64.into_value()));
}
