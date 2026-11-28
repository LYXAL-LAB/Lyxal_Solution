//! Tâches du planificateur et module : planifications créées une fois (rejouable), handler
//! `infra.zone_reconcile` (succès, échec passager ou définitif, argument manquant), handler
//! `infra.tick` (essais de comptes, zones échues mises en file une fois, vérifications), sonde
//! de santé.

use lyxal_infra::models::{RecordMode, RecordType};
use lyxal_infra::provider::fake::FakeFailure;
use lyxal_infra::tasks::{TickHandler, ZoneReconcileHandler, TICK_TASK, ZONE_RECONCILE_TASK};
use lyxal_infra::{ensure_schedules, InfraHealthCheck, InfraModule};
use lyxal_runtime::health::{HealthStatus, ModuleHealthCheck};
use lyxal_runtime::worker::CancellationToken;
use lyxal_runtime::{LyxalModule, ModuleContext};
use lyxal_scheduler::models::{ScheduleListParams, SchedulerValue};
use lyxal_scheduler::{RunContext, SchedulerClient, SchedulerStore, TaskHandler};
use lyxal_surreal::{Datetime, RecordId};
use surrealdb::types::{Object, SurrealValue};

use crate::reconcile::{record, world};

fn context(args: SchedulerValue) -> RunContext {
    RunContext {
        run: RecordId::new("scheduler_run", "essai"),
        tenant: None,
        schedule: None,
        scheduled_for: Datetime::now(),
        attempt: 1,
        max_attempts: 3,
        args,
        cancellation: CancellationToken::new(),
    }
}

fn zone_args(zone: &str) -> SchedulerValue {
    let mut args = Object::new();
    args.insert("zone", zone.to_string().into_value());
    SchedulerValue::Object(args)
}

fn field<'a>(output: &'a lyxal_scheduler::TaskOutput, name: &str) -> Option<&'a SchedulerValue> {
    match output.result.as_ref()? {
        SchedulerValue::Object(object) => object.get(name),
        _ => None,
    }
}

#[tokio::test]
async fn install_creates_the_schedules_once() {
    let w = world().await;
    let module = InfraModule::new(w.bench.client.clone());
    assert_eq!(module.descriptor().id.as_str(), "lyxal_infra");
    module
        .install(&ModuleContext::new("lyxal_infra"))
        .await
        .expect("installation");
    let client = SchedulerClient::new(SchedulerStore::new(w.bench.client.clone()));
    // Rejouable : aucune planification en double
    assert_eq!(ensure_schedules(&client).await.expect("planifications"), 0);
    let schedules = SchedulerStore::new(w.bench.client.clone())
        .schedule_list(ScheduleListParams::default())
        .await
        .expect("planifications");
    let mut names: Vec<_> = schedules
        .items
        .iter()
        .filter(|s| s.name.starts_with("infra-"))
        .map(|s| s.name.clone())
        .collect();
    names.sort();
    assert_eq!(names, ["infra-inventory", "infra-purge", "infra-tick"]);
}

#[tokio::test]
async fn the_zone_handler_maps_pass_outcomes_to_the_scheduler() {
    let w = world().await;
    let handler = ZoneReconcileHandler::new(w.reconciler.clone());
    assert_eq!(handler.task(), ZONE_RECONCILE_TASK);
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
    let output = handler
        .run(context(zone_args(&w.zone)))
        .await
        .expect("passe");
    assert_eq!(
        field(&output, "outcome"),
        Some(&"applied".to_string().into_value())
    );
    assert_eq!(w.ours().len(), 1);
    // Échec passager : nouvelle tentative demandée au planificateur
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
    for _ in 0..3 {
        w.fake.fail_next(FakeFailure::server_error().on("PATCH"));
    }
    let failure = handler
        .run(context(zone_args(&w.zone)))
        .await
        .expect_err("échec passager");
    assert_eq!(failure.code, "INFRA_PROVIDER_UNAVAILABLE");
    assert!(failure.retryable);
    // Clé refusée : échec définitif
    w.fake.set_token("révoquée");
    let failure = handler
        .run(context(zone_args(&w.zone)))
        .await
        .expect_err("clé refusée");
    assert_eq!(failure.code, "INFRA_PROVIDER_AUTH");
    assert!(!failure.retryable);
    // Argument manquant
    let failure = handler
        .run(context(SchedulerValue::None))
        .await
        .expect_err("argument");
    assert_eq!(failure.code, "INFRA_INVALID_PARAMETERS");
}

#[tokio::test]
async fn the_tick_queues_due_zones_once_and_verifies() {
    let w = world().await;
    let scheduler = SchedulerClient::new(SchedulerStore::new(w.bench.client.clone()));
    let handler = TickHandler::new(w.reconciler.clone(), scheduler);
    assert_eq!(handler.task(), TICK_TASK);
    // Zone rattachée : passe demandée (reconcile_requested_at) → mise en file
    let output = handler
        .run(context(SchedulerValue::None))
        .await
        .expect("passage");
    assert_eq!(field(&output, "zones_queued"), Some(&1i64.into_value()));
    let again = handler
        .run(context(SchedulerValue::None))
        .await
        .expect("passage");
    assert_eq!(field(&again, "zones_queued"), Some(&1i64.into_value()));
    // Unique par zone : une seule exécution en attente
    let mut response = w
        .bench
        .client
        .query("RETURN count(SELECT id FROM scheduler_run WHERE task = scheduler_task:⟨infra.zone_reconcile⟩ AND args.zone = $zone)")
        .bind(("zone", w.zone.clone()))
        .await
        .expect("exécutions");
    let runs: Option<i64> = response.take(0).expect("total");
    assert_eq!(runs, Some(1));
}

#[tokio::test]
async fn the_health_check_counts_without_names() {
    let w = world().await;
    let check = InfraHealthCheck::new(w.store().clone(), true);
    let ctx = ModuleContext::new("lyxal_infra");
    let healthy = check.check(&ctx).await.expect("sonde");
    assert_eq!(healthy.status, HealthStatus::Healthy, "{healthy:?}");
    // Sans clé maîtresse : dégradé
    let blind = InfraHealthCheck::new(w.store().clone(), false);
    assert_eq!(
        blind.check(&ctx).await.expect("sonde").status,
        HealthStatus::Degraded
    );
    // Clé refusée : compte et zone en échec, dégradé, sans nom
    w.managed().await;
    w.fake.set_token("révoquée");
    w.reconciler
        .reconcile_zone(&w.zone, &CancellationToken::new())
        .await
        .expect("passe");
    let degraded = check.check(&ctx).await.expect("sonde");
    assert_eq!(degraded.status, HealthStatus::Degraded);
    let message = degraded.message.unwrap_or_default();
    assert!(message.contains("1 compte(s) en échec"), "{message}");
    assert!(!message.contains("exemple.fr"), "{message}");
}
