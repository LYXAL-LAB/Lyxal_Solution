//! Passe de réconciliation contre le faux fournisseur Scaleway (serveur HTTP de la boucle
//! locale) et des réponses DNS fixées : observation sans écriture, passe gérée, idempotence,
//! humain jamais touché, modification et suppression par un humain, reprise après un arrêt entre
//! l'écriture et son résultat, deux passes simultanées, seuil de suppression et approbation, clé
//! refusée, limites de débit et pannes, modification refusée en bloc, pagination, grande zone,
//! vérification de la publication, rattachement, tâches du planificateur. Aucun chemin hors du
//! contrat n'est appelé.

use lyxal_infra::models::{
    AccountCreateParams, AccountState, ChangeListParams, DeclaredRecord, PassOutcome, RecordMode,
    RecordRefParams, RecordState, RecordType, RecordsDeclareParams, RecordsReleaseParams,
    ScalewaySettings, SettingsUpdateParams, ZoneAttachParams, ZoneMode, ZonePlanApproveParams,
    ZoneRefParams, ZoneState, ZoneUpdateParams,
};
use lyxal_infra::provider::fake::{FakeFailure, FakeRecord, FakeScaleway};
use lyxal_infra::provider::http::{Endpoints, HttpSettings, RetryPolicy};
use lyxal_infra::provider::ProviderRegistry;
use lyxal_infra::verify::{StaticProbe, Verifier};
use lyxal_infra::{InfraMetrics, InfraStore, Reconciler, SkipReason};
use lyxal_runtime::worker::CancellationToken;
use lyxal_surreal::ToSql;
use std::net::IpAddr;
use std::sync::Arc;
use std::time::{Duration, Instant};

use crate::support::{bench, put_secret, run, vault, Bench};

const SECRET: &str = "11111111-2222-3333-4444-555555555555";
const PROJECT: &str = "0b3a6f1e-3c1d-4f2a-9a55-6f3f0a7b2c11";
const ZONE: &str = "exemple.fr";
const NS0: &str = "ns0.dom.scw.cloud";
const NS1: &str = "ns1.dom.scw.cloud";

/// Chemins que le code a le droit d'appeler (plan §5.3).
fn allowed(request: &str) -> bool {
    request == "GET /domain/v2beta1/dns-zones"
        || (request.starts_with("GET /domain/v2beta1/dns-zones/") && request.ends_with("/records"))
        || (request.starts_with("PATCH /domain/v2beta1/dns-zones/")
            && request.ends_with("/records"))
}

/// Reprises rapides pour les essais.
fn fast_http() -> HttpSettings {
    HttpSettings {
        retry: RetryPolicy {
            attempts: 3,
            base_delay: Duration::from_millis(5),
            max_delay: Duration::from_millis(20),
            max_retry_after: Duration::from_millis(50),
        },
        ..HttpSettings::default()
    }
}

fn ip(last: u8) -> IpAddr {
    IpAddr::from([192, 0, 2, last])
}

pub(crate) struct World {
    pub(crate) bench: Bench,
    pub(crate) fake: FakeScaleway,
    pub(crate) probe: Arc<StaticProbe>,
    pub(crate) reconciler: Reconciler,
    pub(crate) metrics: InfraMetrics,
    pub(crate) zone: String,
}

impl World {
    pub(crate) fn store(&self) -> &InfraStore {
        &self.bench.store
    }

    async fn pass(&self) -> lyxal_infra::PassReport {
        self.reconciler
            .reconcile_zone(&self.zone, &CancellationToken::new())
            .await
            .expect("passe")
    }

    pub(crate) async fn managed(&self) {
        self.store()
            .zone_update(ZoneUpdateParams {
                zone: self.zone.clone(),
                mode: Some(ZoneMode::Managed),
                ..ZoneUpdateParams::default()
            })
            .await
            .expect("zone gérée");
    }

    pub(crate) async fn declare(&self, subject: &str, records: Vec<DeclaredRecord>) {
        self.store()
            .records_declare(RecordsDeclareParams {
                owner: "manual".into(),
                subject: subject.into(),
                tenant: None,
                records,
                language: None,
            })
            .await
            .expect("déclaration");
    }

    async fn state(&self, subject: &str, fqdn: &str, kind: &str) -> RecordState {
        let mut response = self
            .bench
            .client
            .query("SELECT VALUE state FROM ONLY fn::infra__record_key('manual', $subject, $fqdn, $kind)")
            .bind(("subject", subject.to_string()))
            .bind(("fqdn", fqdn.to_string()))
            .bind(("kind", kind.to_string()))
            .await
            .expect("état");
        let state: Option<String> = response.take(0).expect("état lu");
        match state.as_deref() {
            Some("pending") => RecordState::Pending,
            Some("written") => RecordState::Written,
            Some("published") => RecordState::Published,
            Some("conflict") => RecordState::Conflict,
            Some("failed") => RecordState::Failed,
            Some("releasing") => RecordState::Releasing,
            Some("released") => RecordState::Released,
            Some("yielded") => RecordState::Yielded,
            _ => RecordState::Unmanaged,
        }
    }

    pub(crate) fn ours(&self) -> Vec<FakeRecord> {
        self.fake
            .records(ZONE)
            .into_iter()
            .filter(|r| {
                r.comment
                    .as_deref()
                    .is_some_and(|c| c.starts_with("lyxal:"))
            })
            .collect()
    }

    fn assert_paths(&self) {
        for request in self.fake.requests() {
            assert!(allowed(&request), "chemin hors contrat : {request}");
        }
    }
}

pub(crate) fn record(
    fqdn: &str,
    kind: RecordType,
    values: &[&str],
    mode: RecordMode,
) -> DeclaredRecord {
    DeclaredRecord {
        fqdn: fqdn.into(),
        r#type: kind,
        values: values.iter().map(|v| v.to_string()).collect(),
        ttl: None,
        mode,
        singleton_prefix: None,
    }
}

/// Base installée, faux fournisseur avec la zone `exemple.fr`, clé dans le coffre-fort, compte
/// essayé (zone visible) et zone rattachée en observation ; DNS : `ns0` et `ns1` joignables, zone
/// rattachée chez sa parente.
async fn world_with(http: HttpSettings) -> World {
    let bench = bench().await;
    let fake = FakeScaleway::start(SECRET).await.expect("faux fournisseur");
    fake.add_zone(ZONE, "active", PROJECT);
    let vault = vault(&bench.client);
    put_secret(
        &bench.client,
        &vault,
        "infra/scaleway",
        &format!(r#"{{ "secret_key": "{SECRET}", "access_key": "SCWTESTTESTTESTTEST1" }}"#),
    )
    .await;
    let probe = Arc::new(StaticProbe::new());
    probe.set_addresses(NS0, &[ip(1)]);
    probe.set_addresses(NS1, &[ip(2)]);
    probe.set_delegation(ZONE, &[NS0, NS1]);
    let metrics = InfraMetrics::new();
    let providers = ProviderRegistry::new(
        Endpoints::local(&fake.base_url()).expect("adresse locale"),
        http,
        metrics.clone(),
    )
    .expect("fournisseurs");
    let reconciler = Reconciler::new(
        bench.store.clone(),
        Some(vault),
        providers,
        Verifier::new(probe.clone()),
        metrics.clone(),
    );
    bench
        .store
        .settings_update(SettingsUpdateParams {
            requests_per_second: Some(100),
            ..SettingsUpdateParams::default()
        })
        .await
        .expect("réglages");
    bench
        .store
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
    let tested = reconciler
        .test_accounts(10, &CancellationToken::new())
        .await
        .expect("essai du compte");
    assert_eq!((tested.tested, tested.ok), (1, 1));
    let zone = bench
        .store
        .zone_attach(ZoneAttachParams {
            account: "infra_account:scw".into(),
            name: ZONE.into(),
            mode: None,
            tenants: Vec::new(),
            language: None,
        })
        .await
        .expect("zone")
        .id
        .to_sql();
    World {
        bench,
        fake,
        probe,
        reconciler,
        metrics,
        zone,
    }
}

pub(crate) async fn world() -> World {
    world_with(fast_http()).await
}

#[tokio::test]
async fn observe_then_manage_writes_once_and_is_idempotent() {
    let w = world().await;
    let human = w.fake.insert(ZONE, "docs", "A", "198.51.100.7", 3600);
    w.declare(
        "site",
        vec![
            record(
                "www.exemple.fr",
                RecordType::A,
                &["192.0.2.10"],
                RecordMode::Exclusive,
            ),
            record(
                "exemple.fr",
                RecordType::Txt,
                &["site-verification=abc"],
                RecordMode::Shared,
            ),
        ],
    )
    .await;

    // Observation : plan calculé, rien n'est écrit chez l'hébergeur
    let observed = w.pass().await;
    assert_eq!(observed.outcome, Some(PassOutcome::Observed));
    assert_eq!(observed.planned, 2);
    assert_eq!(w.fake.patches(), 0);
    assert_eq!(
        w.state("site", "www.exemple.fr", "A").await,
        RecordState::Pending
    );

    // Zone gérée : une seule modification groupée, marque lyxal:, identifiants notés
    w.managed().await;
    let applied = w.pass().await;
    assert_eq!(applied.outcome, Some(PassOutcome::Applied), "{applied:?}");
    assert_eq!((applied.done, applied.failed, applied.requests), (2, 0, 1));
    assert_eq!(w.fake.patches(), 1);
    let ours = w.ours();
    assert_eq!(ours.len(), 2);
    let txt = ours.iter().find(|r| r.r#type == "TXT").expect("TXT écrit");
    assert_eq!(txt.data, "\"site-verification=abc\"");
    assert_eq!(txt.name, "");
    assert_eq!(
        w.state("site", "www.exemple.fr", "A").await,
        RecordState::Written
    );
    let record = w
        .store()
        .record_get(RecordRefParams {
            record: w
                .bench
                .client
                .query("RETURN <string> fn::infra__record_key('manual', 'site', 'www.exemple.fr', 'A')")
                .await
                .expect("clé")
                .take::<Option<String>>(0)
                .expect("clé")
                .expect("clé"),
            language: None,
        })
        .await
        .expect("enregistrement");
    assert_eq!(record.applied_values, ["192.0.2.10"]);
    assert_eq!(record.state, RecordState::Written);

    // Seconde passe : aucun appel d'écriture
    w.fake.clear_requests();
    let again = w.pass().await;
    assert_eq!(again.outcome, Some(PassOutcome::Noop));
    assert_eq!(w.fake.patches(), 0);
    // L'enregistrement humain n'a jamais été touché
    assert!(w
        .fake
        .records(ZONE)
        .iter()
        .any(|r| r.id == human && r.data == "198.51.100.7"));
    w.assert_paths();
    let metrics = w.metrics.snapshot();
    assert_eq!(metrics.passes_observed, 1);
    assert_eq!(metrics.passes_applied, 1);
    assert_eq!(metrics.passes_noop, 1);
    assert_eq!(metrics.changes_add, 2);
}

#[tokio::test]
async fn human_records_are_never_touched_and_drift_is_handled() {
    let w = world().await;
    w.managed().await;
    let spf = w.fake.insert(
        ZONE,
        "",
        "TXT",
        "\"v=spf1 include:_spf.google.com -all\"",
        3600,
    );
    let mut spf_record = record(
        "exemple.fr",
        RecordType::Txt,
        &["v=spf1 a:mx.exemple.fr -all"],
        RecordMode::Shared,
    );
    spf_record.singleton_prefix = Some("v=spf1".into());
    w.declare(
        "courrier",
        vec![
            spf_record,
            record(
                "a.exemple.fr",
                RecordType::A,
                &["192.0.2.20"],
                RecordMode::Exclusive,
            ),
            record(
                "b.exemple.fr",
                RecordType::A,
                &["192.0.2.21"],
                RecordMode::Exclusive,
            ),
        ],
    )
    .await;
    let first = w.pass().await;
    assert_eq!(first.outcome, Some(PassOutcome::Applied));
    assert_eq!(first.conflicts, 1);
    assert_eq!(
        w.state("courrier", "exemple.fr", "TXT").await,
        RecordState::Conflict
    );
    // Le SPF humain est intact, aucun second SPF
    let spfs: Vec<_> = w
        .fake
        .records(ZONE)
        .into_iter()
        .filter(|r| r.r#type == "TXT" && r.data.contains("v=spf1"))
        .collect();
    assert_eq!(spfs.len(), 1);
    assert_eq!(spfs[0].id, spf);

    // Un humain modifie a, supprime b
    let a = w.ours().into_iter().find(|r| r.name == "a").expect("a");
    let b = w.ours().into_iter().find(|r| r.name == "b").expect("b");
    w.fake.modify(ZONE, &a.id, "192.0.2.99");
    w.fake.remove(ZONE, &b.id);
    let second = w.pass().await;
    assert_eq!(second.outcome, Some(PassOutcome::Applied), "{second:?}");
    assert_eq!(
        w.state("courrier", "a.exemple.fr", "A").await,
        RecordState::Conflict
    );
    assert_eq!(
        w.state("courrier", "b.exemple.fr", "A").await,
        RecordState::Written
    );
    let records = w.fake.records(ZONE);
    // a n'est jamais réécrit ; b est recréé une fois
    assert!(records
        .iter()
        .any(|r| r.id == a.id && r.data == "192.0.2.99"));
    assert_eq!(records.iter().filter(|r| r.name == "b").count(), 1);
    let changes = w
        .store()
        .change_list(ChangeListParams {
            zone: Some(w.zone.clone()),
            ..ChangeListParams::default()
        })
        .await
        .expect("journal");
    assert!(changes
        .items
        .iter()
        .any(|c| c.action == lyxal_infra::models::ChangeAction::DriftDeleted));
    w.assert_paths();
}

#[tokio::test]
async fn a_stop_between_the_write_and_its_result_never_duplicates() {
    let w = world().await;
    w.managed().await;
    w.declare(
        "reprise",
        vec![record(
            "api.exemple.fr",
            RecordType::Aaaa,
            &["2001:db8::5"],
            RecordMode::Exclusive,
        )],
    )
    .await;
    // Une passe écrit chez l'hébergeur puis s'arrête avant d'en noter le résultat : simulée en
    // écrivant la ligne marquée, l'intention restant « sent »
    let store = w.store();
    let claim = store
        .zone_claim(lyxal_infra::models::ZoneClaimParams {
            zone: w.zone.clone(),
            ttl_seconds: None,
            language: None,
        })
        .await
        .expect("réservation");
    let observed = w
        .fake
        .records(ZONE)
        .into_iter()
        .map(|r| lyxal_infra::models::ObservedRecord {
            provider_id: r.id,
            fqdn: if r.name.is_empty() {
                ZONE.into()
            } else {
                format!("{}.{ZONE}", r.name)
            },
            r#type: r.r#type,
            value: r.data,
            ttl: i64::from(r.ttl),
            comment: r.comment,
        })
        .collect();
    store
        .zone_observe(lyxal_infra::models::ZoneObserveParams {
            zone: w.zone.clone(),
            claim: claim.claim.clone(),
            status: lyxal_infra::models::ProviderZoneStatus::Active,
            nameservers: vec![NS0.into(), NS1.into()],
            delegated: Some(true),
            records: observed,
            language: None,
        })
        .await
        .expect("photo");
    let plan = store
        .zone_plan(lyxal_infra::models::ZoneClaimRefParams {
            zone: w.zone.clone(),
            claim: claim.claim.clone(),
            language: None,
        })
        .await
        .expect("plan");
    let begun = store
        .zone_apply_begin(lyxal_infra::models::ApplyBeginParams {
            zone: w.zone.clone(),
            claim: claim.claim.clone(),
            plan_hash: plan.hash,
            language: None,
        })
        .await
        .expect("début");
    let change = &begun.changes[0];
    w.fake.push(
        ZONE,
        FakeRecord {
            id: "scw-perdu".into(),
            name: "api".into(),
            r#type: "AAAA".into(),
            data: "2001:db8::5".into(),
            ttl: 3600,
            priority: 0,
            comment: Some(change.comment.clone()),
        },
    );
    store
        .zone_release(lyxal_infra::models::ZoneReleaseParams {
            zone: w.zone.clone(),
            claim: claim.claim,
            outcome: PassOutcome::Failed,
            code: Some("INFRA_PROVIDER_UNAVAILABLE".into()),
            language: None,
        })
        .await
        .expect("fin");

    // Passe suivante : l'écriture est retrouvée par sa marque, aucun ajout
    let next = w.pass().await;
    assert_eq!(next.outcome, Some(PassOutcome::Noop), "{next:?}");
    assert_eq!(w.fake.patches(), 0);
    assert_eq!(
        w.fake
            .records(ZONE)
            .iter()
            .filter(|r| r.name == "api")
            .count(),
        1
    );
    assert_eq!(
        w.state("reprise", "api.exemple.fr", "AAAA").await,
        RecordState::Written
    );
}

impl World {
    /// Entrées du journal de la zone.
    async fn journal(&self) -> Vec<lyxal_infra::models::ChangeEntry> {
        self.store()
            .change_list(ChangeListParams {
                zone: Some(self.zone.clone()),
                limit: Some(500),
                ..ChangeListParams::default()
            })
            .await
            .expect("journal")
            .items
    }

    /// Réservation de la zone en cours (`locked_until`), lue en base.
    async fn locked(&self) -> bool {
        let mut response = self
            .bench
            .client
            .query("SELECT VALUE locked_until FROM ONLY type::record($zone)")
            .bind(("zone", self.zone.clone()))
            .await
            .expect("zone");
        let until: Option<surrealdb::types::Datetime> = response.take(0).expect("réservation");
        until.is_some()
    }

    /// Modifications groupées demandées (comptées dès leur arrivée, avant la latence).
    fn patch_requests(&self) -> usize {
        self.fake
            .requests()
            .iter()
            .filter(|r| r.starts_with("PATCH"))
            .count()
    }
}

#[tokio::test]
async fn an_uncertain_write_is_never_replayed_and_the_next_pass_finds_it() {
    use lyxal_infra::models::{ChangeAction, ChangeState};
    let w = world().await;
    w.managed().await;
    w.declare(
        "incertain",
        vec![record(
            "api.exemple.fr",
            RecordType::A,
            &["192.0.2.40"],
            RecordMode::Exclusive,
        )],
    )
    .await;
    // Ajout appliqué chez l'hébergeur, connexion coupée avant la réponse
    w.fake.cut_after_patch(1);
    let cut = w.pass().await;
    assert_eq!(cut.outcome, Some(PassOutcome::Failed), "{cut:?}");
    assert_eq!(cut.code.as_deref(), Some("INFRA_PROVIDER_UNAVAILABLE"));
    assert!(cut.is_retryable_failure());
    // Jamais rejoué : une seule modification, une seule ligne
    assert_eq!(w.fake.patches(), 1);
    assert_eq!(w.ours().len(), 1);
    assert!(!w.locked().await, "zone libérée");
    // Issue inconnue : l'intention reste « sent », rien n'est noté refusé
    let journal = w.journal().await;
    let adds: Vec<_> = journal
        .iter()
        .filter(|c| c.action == ChangeAction::Add)
        .collect();
    assert_eq!(adds.len(), 1);
    assert_eq!(adds[0].state, ChangeState::Sent);
    // Passe suivante : nouvelle photo, l'écriture est retrouvée par sa marque, aucun ajout
    let next = w.pass().await;
    assert_eq!(next.outcome, Some(PassOutcome::Noop), "{next:?}");
    assert_eq!(w.fake.patches(), 1);
    assert_eq!(w.ours().len(), 1);
    assert_eq!(
        w.state("incertain", "api.exemple.fr", "A").await,
        RecordState::Written
    );

    // Changement de valeur (suppression puis ajout) appliqué, connexion coupée
    w.declare(
        "incertain",
        vec![record(
            "api.exemple.fr",
            RecordType::A,
            &["192.0.2.41"],
            RecordMode::Exclusive,
        )],
    )
    .await;
    w.fake.cut_after_patch(1);
    let cut = w.pass().await;
    assert_eq!(cut.code.as_deref(), Some("INFRA_PROVIDER_UNAVAILABLE"));
    assert_eq!(w.fake.patches(), 2);
    let next = w.pass().await;
    assert_eq!(next.outcome, Some(PassOutcome::Noop), "{next:?}");
    assert_eq!(w.fake.patches(), 2);
    assert_eq!(
        w.ours().iter().map(|r| r.data.as_str()).collect::<Vec<_>>(),
        ["192.0.2.41"]
    );
    // La suppression faite par Lyxal n'est pas notée comme une suppression humaine
    assert!(!w
        .journal()
        .await
        .iter()
        .any(|c| c.action == ChangeAction::DriftDeleted));

    // Retrait : suppression appliquée, connexion coupée ; jamais rejouée ni notée refusée
    w.store()
        .records_release(RecordsReleaseParams {
            owner: "manual".into(),
            subject: "incertain".into(),
            keep_at_provider: false,
            language: None,
        })
        .await
        .expect("retrait");
    w.fake.cut_after_patch(1);
    let cut = w.pass().await;
    assert_eq!(cut.code.as_deref(), Some("INFRA_PROVIDER_UNAVAILABLE"));
    assert_eq!(w.fake.patches(), 3);
    assert!(w.ours().is_empty());
    let next = w.pass().await;
    assert_eq!(next.outcome, Some(PassOutcome::Noop), "{next:?}");
    assert_eq!(w.fake.patches(), 3);
    assert_eq!(
        w.state("incertain", "api.exemple.fr", "A").await,
        RecordState::Released
    );
    assert!(!w
        .journal()
        .await
        .iter()
        .any(|c| c.state == ChangeState::Failed));
    w.assert_paths();
}

#[tokio::test]
async fn a_cancellation_during_a_slow_read_stops_before_any_write() {
    let w = world().await;
    w.managed().await;
    w.declare(
        "site",
        vec![record(
            "www.exemple.fr",
            RecordType::A,
            &["192.0.2.10"],
            RecordMode::Exclusive,
        )],
    )
    .await;
    w.fake.set_latency(Duration::from_millis(400));
    w.fake.clear_requests();
    let token = CancellationToken::new();
    // Annulation dès que la première lecture est partie (elle dure 400 ms)
    let cancel = async {
        while w.fake.requests().is_empty() {
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
        token.cancel();
    };
    let started = Instant::now();
    let (report, ()) = tokio::join!(w.reconciler.reconcile_zone(&w.zone, &token), cancel);
    let report = report.expect("passe");
    // Lecture lente abandonnée : la passe rend la main sans attendre les lectures suivantes
    assert!(
        started.elapsed() < Duration::from_millis(1200),
        "{:?}",
        started.elapsed()
    );
    assert_eq!(report.outcome, Some(PassOutcome::Failed), "{report:?}");
    assert_eq!(report.code.as_deref(), Some("INFRA_PASS_CANCELLED"));
    assert!(report.is_retryable_failure());
    // Aucune écriture envoyée, même après la fin de la lecture lente
    tokio::time::sleep(Duration::from_millis(600)).await;
    assert_eq!(w.patch_requests(), 0, "{:?}", w.fake.requests());
    // Zone libérée, toujours échue, sans erreur notée
    assert!(!w.locked().await);
    let zone = w
        .store()
        .zone_get(ZoneRefParams {
            zone: w.zone.clone(),
            language: None,
        })
        .await
        .expect("zone");
    assert!(zone.last_error.is_none(), "{:?}", zone.last_error);
    assert!(!w
        .store()
        .zone_due(lyxal_infra::models::WorkerBatchParams::default())
        .await
        .expect("zones échues")
        .items
        .is_empty());
    // Passe suivante, sans annulation : écrite une fois
    w.fake.set_latency(Duration::ZERO);
    let applied = w.pass().await;
    assert_eq!(applied.outcome, Some(PassOutcome::Applied), "{applied:?}");
    assert_eq!(w.fake.patches(), 1);
    assert_eq!(w.ours().len(), 1);
}

#[tokio::test]
async fn a_cancellation_stops_the_change_by_change_retry_and_keeps_the_results() {
    let w = world().await;
    w.managed().await;
    w.declare(
        "lot",
        ["a", "b", "c"]
            .iter()
            .enumerate()
            .map(|(i, name)| {
                record(
                    &format!("{name}.exemple.fr"),
                    RecordType::A,
                    &[&format!("192.0.2.{}", 30 + i)],
                    RecordMode::Exclusive,
                )
            })
            .collect(),
    )
    .await;
    // Lot refusé en bloc, puis reprise changement par changement ; annulation pendant la
    // première écriture isolée (lente) : elle est menée à son terme et notée, aucune autre
    w.fake.reject_data(Some("192.0.2.32"));
    w.fake.set_latency(Duration::from_millis(200));
    let token = CancellationToken::new();
    let cancel = async {
        while w.patch_requests() < 2 {
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
        token.cancel();
    };
    let (report, ()) = tokio::join!(w.reconciler.reconcile_zone(&w.zone, &token), cancel);
    let report = report.expect("passe");
    assert_eq!(
        report.code.as_deref(),
        Some("INFRA_PASS_CANCELLED"),
        "{report:?}"
    );
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert_eq!(w.patch_requests(), 2, "{:?}", w.fake.requests());
    assert_eq!((report.done, report.failed), (1, 0));
    assert_eq!(
        w.ours().iter().map(|r| r.name.as_str()).collect::<Vec<_>>(),
        ["a"]
    );
    assert_eq!(
        w.state("lot", "a.exemple.fr", "A").await,
        RecordState::Written
    );
    assert!(!w.locked().await);
}

#[tokio::test]
async fn two_simultaneous_passes_write_once() {
    let w = world().await;
    w.managed().await;
    w.fake.set_latency(Duration::from_millis(50));
    w.declare(
        "double",
        vec![record(
            "www.exemple.fr",
            RecordType::A,
            &["192.0.2.10"],
            RecordMode::Exclusive,
        )],
    )
    .await;
    let (one, two) = tokio::join!(w.pass(), w.pass());
    let reports = [one, two];
    assert_eq!(
        reports
            .iter()
            .filter(|r| r.skipped == Some(SkipReason::Busy))
            .count(),
        1,
        "{reports:?}"
    );
    assert_eq!(
        reports
            .iter()
            .filter(|r| r.outcome == Some(PassOutcome::Applied))
            .count(),
        1
    );
    assert_eq!(w.fake.patches(), 1);
    assert_eq!(w.ours().len(), 1);
}

#[tokio::test]
async fn deletion_threshold_blocks_until_the_exact_plan_is_approved() {
    let w = world().await;
    w.managed().await;
    let many = (0..12)
        .map(|i| {
            record(
                &format!("h{i}.exemple.fr"),
                RecordType::A,
                &[&format!("192.0.2.{}", 100 + i)],
                RecordMode::Exclusive,
            )
        })
        .collect();
    w.declare("lot", many).await;
    assert_eq!(w.pass().await.done, 12);
    w.store()
        .records_release(RecordsReleaseParams {
            owner: "manual".into(),
            subject: "lot".into(),
            keep_at_provider: false,
            language: None,
        })
        .await
        .expect("retrait");
    w.fake.clear_requests();
    let blocked = w.pass().await;
    assert_eq!(blocked.outcome, Some(PassOutcome::Blocked));
    assert_eq!(w.fake.patches(), 0);
    let zone = w
        .store()
        .zone_get(ZoneRefParams {
            zone: w.zone.clone(),
            language: None,
        })
        .await
        .expect("zone");
    assert_eq!(zone.state, ZoneState::Blocked);
    let hash = zone.last_plan.expect("plan rangé").hash;
    w.store()
        .zone_plan_approve(ZonePlanApproveParams {
            zone: w.zone.clone(),
            plan_hash: hash,
            language: None,
        })
        .await
        .expect("approbation");
    let applied = w.pass().await;
    assert_eq!(applied.outcome, Some(PassOutcome::Applied));
    assert_eq!(applied.done, 12);
    assert!(w.ours().is_empty());
}

#[tokio::test]
async fn a_refused_key_marks_the_account_failing_without_a_call_loop() {
    let w = world().await;
    w.managed().await;
    w.declare(
        "site",
        vec![record(
            "www.exemple.fr",
            RecordType::A,
            &["192.0.2.10"],
            RecordMode::Exclusive,
        )],
    )
    .await;
    w.fake.set_token("révoquée");
    w.fake.clear_requests();
    let failed = w.pass().await;
    assert_eq!(failed.outcome, Some(PassOutcome::Failed));
    assert_eq!(failed.code.as_deref(), Some("INFRA_PROVIDER_AUTH"));
    assert!(!failed.is_retryable_failure());
    // Un seul appel : une clé refusée n'est jamais reprise dans la passe
    assert_eq!(w.fake.requests().len(), 1, "{:?}", w.fake.requests());
    let account = w
        .store()
        .account_get(lyxal_infra::models::AccountRefParams {
            account: "infra_account:scw".into(),
            language: None,
        })
        .await
        .expect("compte");
    assert_eq!(account.state, AccountState::Failing);
    let zone = w
        .store()
        .zone_get(ZoneRefParams {
            zone: w.zone.clone(),
            language: None,
        })
        .await
        .expect("zone");
    assert_eq!(zone.state, ZoneState::Failing);
    // Passe suivante : aucun appel chez l'hébergeur
    w.fake.clear_requests();
    let next = w.pass().await;
    assert_eq!(next.code.as_deref(), Some("INFRA_PROVIDER_AUTH"));
    assert!(w.fake.requests().is_empty());
}

#[tokio::test]
async fn rate_limits_and_server_errors_are_retried_then_reported() {
    let w = world().await;
    w.managed().await;
    w.declare(
        "site",
        vec![record(
            "www.exemple.fr",
            RecordType::A,
            &["192.0.2.10"],
            RecordMode::Exclusive,
        )],
    )
    .await;
    // 429 sur une lecture et sur l'écriture (refus certain avant exécution), 500 sur une
    // lecture : repris dans la passe, qui réussit
    w.fake.fail_next(FakeFailure::rate_limited(1));
    w.fake.fail_next(FakeFailure::server_error().on("GET"));
    w.fake.fail_next(FakeFailure::rate_limited(1).on("PATCH"));
    let applied = w.pass().await;
    assert_eq!(applied.outcome, Some(PassOutcome::Applied), "{applied:?}");
    assert_eq!(w.patch_requests(), 2);
    assert_eq!(w.ours().len(), 1);
    let metrics = w.metrics.snapshot();
    assert_eq!(metrics.provider_calls_rate_limited, 2);
    assert_eq!(metrics.provider_calls_transient, 1);
    // 5xx sur l'écriture : issue inconnue, jamais rejouée dans la passe ; la passe échoue, à
    // reprendre ; le faux a refusé avant d'écrire, la passe suivante écrit
    w.declare(
        "site",
        vec![record(
            "www.exemple.fr",
            RecordType::A,
            &["192.0.2.11"],
            RecordMode::Exclusive,
        )],
    )
    .await;
    w.fake.clear_requests();
    w.fake.fail_next(FakeFailure::server_error().on("PATCH"));
    let failed = w.pass().await;
    assert_eq!(failed.outcome, Some(PassOutcome::Failed));
    assert_eq!(failed.code.as_deref(), Some("INFRA_PROVIDER_UNAVAILABLE"));
    assert!(failed.is_retryable_failure());
    assert_eq!(w.patch_requests(), 1);
    assert_eq!(
        w.state("site", "www.exemple.fr", "A").await,
        RecordState::Pending
    );
    let recovered = w.pass().await;
    assert_eq!(
        recovered.outcome,
        Some(PassOutcome::Applied),
        "{recovered:?}"
    );
    assert_eq!(
        w.ours().iter().map(|r| r.data.as_str()).collect::<Vec<_>>(),
        ["192.0.2.11"]
    );
}

#[tokio::test]
async fn the_rate_limit_spaces_requests_per_account() {
    let w = world().await;
    w.store()
        .settings_update(SettingsUpdateParams {
            requests_per_second: Some(5),
            ..SettingsUpdateParams::default()
        })
        .await
        .expect("réglages");
    let started = Instant::now();
    // Rafale de 10, puis 5 par seconde : 15 passes d'observation (2 requêtes chacune) ≥ 4 s
    for _ in 0..15 {
        w.pass().await;
    }
    let elapsed = started.elapsed();
    assert!(elapsed >= Duration::from_secs(3), "{elapsed:?}");
}

#[tokio::test]
async fn a_batch_refused_as_a_whole_is_retried_change_by_change() {
    let w = world().await;
    w.managed().await;
    w.declare(
        "lot",
        vec![
            record(
                "ok.exemple.fr",
                RecordType::A,
                &["192.0.2.30"],
                RecordMode::Exclusive,
            ),
            record(
                "ko.exemple.fr",
                RecordType::A,
                &["192.0.2.31"],
                RecordMode::Exclusive,
            ),
        ],
    )
    .await;
    w.fake.reject_data(Some("192.0.2.31"));
    let report = w.pass().await;
    assert_eq!(report.outcome, Some(PassOutcome::Applied), "{report:?}");
    assert_eq!((report.done, report.failed, report.requests), (1, 1, 3));
    assert_eq!(
        w.state("lot", "ok.exemple.fr", "A").await,
        RecordState::Written
    );
    assert_eq!(
        w.state("lot", "ko.exemple.fr", "A").await,
        RecordState::Failed
    );
    assert_eq!(w.ours().len(), 1);
}

#[tokio::test]
async fn added_ids_are_found_by_rereading_when_the_response_omits_them() {
    let w = world().await;
    w.managed().await;
    w.fake.hide_added(true);
    w.declare(
        "site",
        vec![record(
            "www.exemple.fr",
            RecordType::A,
            &["192.0.2.10"],
            RecordMode::Exclusive,
        )],
    )
    .await;
    let report = w.pass().await;
    assert_eq!(report.outcome, Some(PassOutcome::Applied), "{report:?}");
    assert_eq!(report.done, 1);
    assert_eq!(
        w.state("site", "www.exemple.fr", "A").await,
        RecordState::Written
    );
    assert_eq!(w.pass().await.outcome, Some(PassOutcome::Noop));
}

#[tokio::test]
async fn pages_are_all_read_and_a_large_zone_is_measured() {
    let w = world().await;
    w.managed().await;
    for i in 0..5000 {
        w.fake
            .insert(ZONE, &format!("n{i}"), "A", "198.51.100.1", 3600);
    }
    w.declare(
        "site",
        vec![record(
            "www.exemple.fr",
            RecordType::A,
            &["192.0.2.10"],
            RecordMode::Exclusive,
        )],
    )
    .await;
    w.fake.clear_requests();
    let started = Instant::now();
    let first = w.pass().await;
    let first_time = started.elapsed();
    assert_eq!(first.outcome, Some(PassOutcome::Applied), "{first:?}");
    assert_eq!(first.observed, 5000);
    let pages = w
        .fake
        .requests()
        .iter()
        .filter(|r| r.starts_with("GET") && r.ends_with("/records"))
        .count();
    assert_eq!(pages, 5);
    let started = Instant::now();
    let second = w.pass().await;
    let second_time = started.elapsed();
    assert_eq!(second.outcome, Some(PassOutcome::Noop));
    assert_eq!(second.observed, 5001);
    println!(
        "zone de 5 000 lignes : première passe {first_time:?} ({} requêtes), seconde {second_time:?}",
        w.fake.requests().len()
    );
}

#[tokio::test]
async fn publication_is_verified_on_the_authoritative_servers() {
    let w = world().await;
    w.managed().await;
    w.declare(
        "site",
        vec![record(
            "www.exemple.fr",
            RecordType::A,
            &["192.0.2.10"],
            RecordMode::Exclusive,
        )],
    )
    .await;
    w.pass().await;
    let due = "UPDATE infra_record SET next_verify_at = time::now() - 1s WHERE state = 'written'";
    // Servi par un seul serveur : pas encore publié
    w.probe
        .serve(ip(1), "www.exemple.fr", RecordType::A, &["192.0.2.10"]);
    run(&w.bench.client, due).await;
    // Arrêt demandé : aucune question, rien n'est noté (la vérification reste due)
    let stopped = CancellationToken::new();
    stopped.cancel();
    let none = w
        .reconciler
        .verify_due(10, &stopped)
        .await
        .expect("vérification");
    assert_eq!(none.checked, 0);
    let pending = w
        .reconciler
        .verify_due(10, &CancellationToken::new())
        .await
        .expect("vérification");
    assert_eq!((pending.checked, pending.published), (1, 0));
    assert_eq!(
        w.state("site", "www.exemple.fr", "A").await,
        RecordState::Written
    );
    // Servi par les deux : publié (événement infra.record.published)
    w.probe
        .serve(ip(2), "www.exemple.fr", RecordType::A, &["192.0.2.10"]);
    run(&w.bench.client, due).await;
    let published = w
        .reconciler
        .verify_due(10, &CancellationToken::new())
        .await
        .expect("vérification");
    assert_eq!(published.published, 1);
    assert_eq!(
        w.state("site", "www.exemple.fr", "A").await,
        RecordState::Published
    );
    // Serveur muet : signalé, non publié
    w.declare(
        "autre",
        vec![record(
            "api.exemple.fr",
            RecordType::A,
            &["192.0.2.12"],
            RecordMode::Exclusive,
        )],
    )
    .await;
    w.pass().await;
    w.probe.set_silent(ip(2), true);
    run(&w.bench.client, due).await;
    let silent = w
        .reconciler
        .verify_due(10, &CancellationToken::new())
        .await
        .expect("vérification");
    assert_eq!((silent.checked, silent.unavailable), (1, 1));
    // Au-delà du délai : en échec (INFRA_DNS_NOT_PUBLISHED)
    run(
        &w.bench.client,
        "UPDATE infra_record SET written_at = time::now() - 25h, next_verify_at = time::now() - 1s WHERE state = 'written'",
    )
    .await;
    let timeout = w
        .reconciler
        .verify_due(10, &CancellationToken::new())
        .await
        .expect("vérification");
    assert_eq!(timeout.timeout, 1);
    assert_eq!(
        w.state("autre", "api.exemple.fr", "A").await,
        RecordState::Failed
    );
    let metrics = w.metrics.snapshot();
    assert_eq!(metrics.verify_published, 1);
    assert_eq!(metrics.verify_timeout, 1);
}

#[tokio::test]
async fn a_zone_not_delegated_by_its_parent_is_reported() {
    let w = world().await;
    w.probe.set_delegation(ZONE, &["ns1.ailleurs.net"]);
    let report = w.pass().await;
    assert_eq!(report.outcome, Some(PassOutcome::Observed));
    let zone = w
        .store()
        .zone_get(ZoneRefParams {
            zone: w.zone.clone(),
            language: None,
        })
        .await
        .expect("zone");
    assert_eq!(zone.state, ZoneState::NotDelegated);
    // De nouveau rattachée : état normal
    w.probe.set_delegation(ZONE, &[NS0, NS1]);
    w.pass().await;
    let zone = w
        .store()
        .zone_get(ZoneRefParams {
            zone: w.zone.clone(),
            language: None,
        })
        .await
        .expect("zone");
    assert_eq!(zone.state, ZoneState::Ok);
}

#[tokio::test]
async fn without_the_master_key_nothing_is_called() {
    let w = world().await;
    let blind = Reconciler::new(
        w.store().clone(),
        None,
        ProviderRegistry::new(
            Endpoints::local(&w.fake.base_url()).expect("adresse"),
            fast_http(),
            InfraMetrics::new(),
        )
        .expect("fournisseurs"),
        Verifier::new(w.probe.clone()),
        InfraMetrics::new(),
    );
    w.fake.clear_requests();
    let report = blind
        .reconcile_zone(&w.zone, &CancellationToken::new())
        .await
        .expect("passe");
    assert_eq!(report.skipped, Some(SkipReason::MasterKeyMissing));
    assert!(w.fake.requests().is_empty());
}

#[tokio::test]
async fn a_refused_key_at_the_account_test_is_noted() {
    let w = world().await;
    w.fake.set_token("révoquée");
    w.store()
        .account_test_request(lyxal_infra::models::AccountRefParams {
            account: "infra_account:scw".into(),
            language: None,
        })
        .await
        .expect("essai demandé");
    // Arrêt demandé pendant l'essai (lecture lente) : abandonné, rien n'est noté
    w.fake.set_latency(Duration::from_millis(400));
    w.fake.clear_requests();
    let token = CancellationToken::new();
    let cancel = async {
        while w.fake.requests().is_empty() {
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
        token.cancel();
    };
    let (stopped, ()) = tokio::join!(w.reconciler.test_accounts(10, &token), cancel);
    assert_eq!(stopped.expect("essai").tested, 0);
    w.fake.set_latency(Duration::ZERO);
    let report = w
        .reconciler
        .test_accounts(10, &CancellationToken::new())
        .await
        .expect("essai");
    assert_eq!((report.tested, report.failed), (1, 1));
    let account = w
        .store()
        .account_get(lyxal_infra::models::AccountRefParams {
            account: "infra_account:scw".into(),
            language: None,
        })
        .await
        .expect("compte");
    assert_eq!(account.state, AccountState::Failing);
    assert_eq!(
        account.last_test.and_then(|t| t.code).as_deref(),
        Some("INFRA_PROVIDER_AUTH")
    );
}

/// Essai réel sur le compte Scaleway du CTO (plan §10.1), jamais lancé par défaut. Il lit tout
/// dans l'environnement du processus, aucune clé n'est écrite dans le code :
/// `LYXAL_INFRA_LIVE_SECRET_KEY` (clé secrète d'une application IAM limitée au projet d'essai),
/// `LYXAL_INFRA_LIVE_PROJECT_ID`, `LYXAL_INFRA_LIVE_ZONE` (sous-zone d'essai). Lecture seule :
/// essai du compte et photo de la zone, aucune écriture.
/// `cargo test -p lyxal_infra --test it -- --ignored live_scaleway_read_only`.
#[tokio::test]
#[ignore = "essai réel : demande un compte Scaleway (variables LYXAL_INFRA_LIVE_*)"]
async fn live_scaleway_read_only() {
    let (Ok(secret), Ok(project), Ok(zone)) = (
        std::env::var("LYXAL_INFRA_LIVE_SECRET_KEY"),
        std::env::var("LYXAL_INFRA_LIVE_PROJECT_ID"),
        std::env::var("LYXAL_INFRA_LIVE_ZONE"),
    ) else {
        eprintln!("essai réel ignoré : LYXAL_INFRA_LIVE_SECRET_KEY, _PROJECT_ID et _ZONE requis");
        return;
    };
    let registry = ProviderRegistry::new(
        Endpoints::production().expect("adresses"),
        HttpSettings::default(),
        InfraMetrics::new(),
    )
    .expect("client");
    let settings = ScalewaySettings {
        project_id: Some(project.parse().expect("UUID du projet")),
        ..ScalewaySettings::default()
    };
    let credentials = lyxal_crypto::SecretBytes::new(
        serde_json::json!({ "secret_key": secret })
            .to_string()
            .into_bytes(),
    )
    .expect("clé");
    let provider = registry
        .build(
            lyxal_infra::provider::ProviderAccount {
                account: "infra_account:live",
                provider: "scaleway",
                settings: &settings,
                requests_per_second: 2,
                cancellation: &CancellationToken::new(),
            },
            credentials,
        )
        .expect("adaptateur");
    let probe = provider.probe().await.expect("essai du compte");
    assert!(
        probe.zones.iter().any(|z| z.name == zone),
        "zone absente du projet"
    );
    let zone_ref = lyxal_infra::provider::ZoneRef { name: zone };
    let remote = provider.zone(&zone_ref).await.expect("zone");
    let records = provider.records(&zone_ref).await.expect("enregistrements");
    eprintln!(
        "zone {:?}, {} serveurs de noms, {} lignes",
        remote.status,
        remote.nameservers.len(),
        records.len()
    );
}
