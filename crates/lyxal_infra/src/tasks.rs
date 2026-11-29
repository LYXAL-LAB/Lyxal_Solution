//! Handlers des tâches `lyxal_scheduler` du module (décision I10), déclarées par
//! `seeds/infra_initial.surql` et inscrites par l'hôte qui a ce code (`lyxal-server`) :
//!
//! * `infra.zone_reconcile` (argument `zone`) : une passe de la zone ([`Reconciler`]) ; échec
//!   passager : nouvelle tentative du planificateur ; échec définitif (clé refusée, zone
//!   disparue, quota) : exécution terminée en échec, l'état est noté sur la zone et le compte ;
//! * `infra.tick` (chaque minute) : comptes à essayer, zones échues (une passe mise en file pour
//!   chacune, unique par zone), vérifications de publication dues ;
//! * `infra.inventory` (toutes les 15 minutes, ou mise en file par une déclaration de nom
//!   inverse) : une passe d'inventaire par compte actif (adresses IP, serveurs, blocage SMTP,
//!   nom inverse) ;
//! * `infra.purge` est une tâche `function` (`fn::infra_purge`) : aucun code Rust.
//!
//! Sans clé maîtresse du coffre-fort sur le nœud, les handlers ne lisent aucune clé et rendent
//! `{ skipped: "master_key_missing" }` (la sonde est « dégradé »).

use async_trait::async_trait;
use lyxal_scheduler::models::{RunEnqueueParams, SchedulerValue};
use lyxal_scheduler::{RunContext, SchedulerClient, TaskFailure, TaskHandler, TaskOutput};
use lyxal_surreal::ToSql;
use std::sync::Arc;
use surrealdb::types::{Object, SurrealValue};

use crate::error::InfraError;
use crate::inventory::InventoryReport;
use crate::models::{InventoryOutcome, WorkerBatchParams};
use crate::reconcile::Reconciler;

/// Tâche d'une passe de réconciliation d'une zone.
pub const ZONE_RECONCILE_TASK: &str = "infra.zone_reconcile";
/// Tâche du passage périodique.
pub const TICK_TASK: &str = "infra.tick";
/// Tâche de la purge (fonction `fn::infra_purge`).
pub const PURGE_TASK: &str = "infra.purge";
/// Tâche de l'inventaire (adresses IP, serveurs, nom inverse).
pub const INVENTORY_TASK: &str = "infra.inventory";

/// Comptes essayés par passage.
const ACCOUNTS_PER_TICK: i64 = 20;
/// Zones mises en file par passage.
const ZONES_PER_TICK: i64 = 100;
/// Vérifications par passage.
const VERIFICATIONS_PER_TICK: i64 = 200;
/// Comptes inventoriés par exécution.
const ACCOUNTS_PER_INVENTORY: i64 = 100;

fn result(pairs: &[(&str, SchedulerValue)]) -> TaskOutput {
    let mut object = Object::new();
    for (name, value) in pairs {
        object.insert(*name, value.clone());
    }
    TaskOutput::with_result(SchedulerValue::Object(object))
}

fn number(value: impl TryInto<i64>) -> SchedulerValue {
    value.try_into().unwrap_or(i64::MAX).into_value()
}

fn failure(error: &InfraError) -> TaskFailure {
    TaskFailure {
        code: error.code(),
        message: error.to_string(),
        retryable: error.is_retryable(),
    }
}

/// Zone de l'argument d'une exécution (`{ zone: "infra_zone:<clé>" }`, contrôlé par le schéma
/// de la tâche).
fn zone_argument(args: &SchedulerValue) -> Option<String> {
    match args {
        SchedulerValue::Object(object) => match object.get("zone") {
            Some(SchedulerValue::String(zone)) => Some(zone.clone()),
            _ => None,
        },
        _ => None,
    }
}

/// Handler de `infra.zone_reconcile`.
pub struct ZoneReconcileHandler {
    reconciler: Reconciler,
}

impl ZoneReconcileHandler {
    /// Handler sur la passe `reconciler`.
    pub fn new(reconciler: Reconciler) -> Self {
        Self { reconciler }
    }
}

#[async_trait]
impl TaskHandler for ZoneReconcileHandler {
    fn task(&self) -> &str {
        ZONE_RECONCILE_TASK
    }

    async fn run(&self, ctx: RunContext) -> Result<TaskOutput, TaskFailure> {
        let Some(zone) = zone_argument(&ctx.args) else {
            return Err(TaskFailure::terminal(
                "INFRA_INVALID_PARAMETERS",
                "argument zone absent",
            ));
        };
        let report = self
            .reconciler
            .reconcile_zone(&zone, &ctx.cancellation)
            .await
            .map_err(|error| failure(&error))?;
        if let Some(reason) = report.skipped {
            return Ok(result(&[("skipped", reason.as_str().into_value())]));
        }
        if let Some(code) = &report.code {
            let message = format!(
                "passe de la zone en échec ({} écrites, {} refusées)",
                report.done, report.failed
            );
            return Err(if report.is_retryable_failure() {
                TaskFailure::retryable(code.clone(), message)
            } else {
                TaskFailure::terminal(code.clone(), message)
            });
        }
        let outcome = report
            .outcome
            .map(|o| format!("{o:?}").to_lowercase())
            .unwrap_or_default();
        Ok(result(&[
            ("outcome", outcome.into_value()),
            ("observed", number(report.observed)),
            ("planned", number(report.planned)),
            ("conflicts", number(report.conflicts)),
            ("done", number(report.done)),
            ("failed", number(report.failed)),
            ("requests", number(report.requests)),
        ]))
    }
}

/// Handler de `infra.tick` : essais des comptes, zones échues mises en file, vérifications.
pub struct TickHandler {
    reconciler: Reconciler,
    scheduler: SchedulerClient,
}

impl TickHandler {
    /// Handler sur la passe `reconciler` ; `scheduler` : client de la session système (mise en
    /// file des passes).
    pub fn new(reconciler: Reconciler, scheduler: SchedulerClient) -> Self {
        Self {
            reconciler,
            scheduler,
        }
    }
}

#[async_trait]
impl TaskHandler for TickHandler {
    fn task(&self) -> &str {
        TICK_TASK
    }

    async fn run(&self, ctx: RunContext) -> Result<TaskOutput, TaskFailure> {
        if !self.reconciler.has_credentials() {
            return Ok(result(&[("skipped", "master_key_missing".into_value())]));
        }
        let accounts = self
            .reconciler
            .test_accounts(ACCOUNTS_PER_TICK, &ctx.cancellation)
            .await
            .map_err(|error| failure(&error))?;
        let due = self
            .reconciler
            .store()
            .zone_due(WorkerBatchParams {
                limit: Some(ZONES_PER_TICK),
                language: None,
            })
            .await
            .map_err(|error| failure(&InfraError::from(error)))?;
        let mut queued = 0u64;
        for item in &due.items {
            if ctx.cancellation.is_cancelled() {
                break;
            }
            let zone = item.zone.to_sql();
            let mut args = Object::new();
            args.insert("zone", zone.clone().into_value());
            let mut params = RunEnqueueParams::new(ZONE_RECONCILE_TASK);
            params.args = Some(SchedulerValue::Object(args));
            params.unique_key = Some(zone);
            self.scheduler
                .enqueue(params)
                .await
                .map_err(|error| TaskFailure {
                    code: error.code(),
                    message: error.to_string(),
                    retryable: true,
                })?;
            queued += 1;
        }
        let verified = if ctx.cancellation.is_cancelled() {
            Default::default()
        } else {
            self.reconciler
                .verify_due(VERIFICATIONS_PER_TICK, &ctx.cancellation)
                .await
                .map_err(|error| failure(&error))?
        };
        Ok(result(&[
            ("accounts_tested", number(accounts.tested)),
            ("accounts_failed", number(accounts.failed)),
            ("zones_queued", number(queued)),
            ("verified", number(verified.checked)),
            ("published", number(verified.published)),
            ("not_published", number(verified.timeout)),
            ("dns_unavailable", number(verified.unavailable)),
        ]))
    }
}

/// Handler de `infra.inventory` : une passe d'inventaire par compte actif.
pub struct InventoryHandler {
    reconciler: Reconciler,
}

impl InventoryHandler {
    /// Handler sur la passe `reconciler`.
    pub fn new(reconciler: Reconciler) -> Self {
        Self { reconciler }
    }
}

#[async_trait]
impl TaskHandler for InventoryHandler {
    fn task(&self) -> &str {
        INVENTORY_TASK
    }

    async fn run(&self, ctx: RunContext) -> Result<TaskOutput, TaskFailure> {
        if !self.reconciler.has_credentials() {
            return Ok(result(&[("skipped", "master_key_missing".into_value())]));
        }
        let reports = self
            .reconciler
            .inventory_due(ACCOUNTS_PER_INVENTORY, &ctx.cancellation)
            .await
            .map_err(|error| failure(&error))?;
        let mut total = InventoryReport::default();
        let mut done = 0u64;
        let mut failed = 0u64;
        let mut skipped = 0u64;
        for report in &reports {
            total.add(report);
            match (report.outcome, report.skipped) {
                (Some(InventoryOutcome::Done), _) => done += 1,
                (Some(InventoryOutcome::Failed), _) => failed += 1,
                _ => skipped += 1,
            }
        }
        // Un compte en échec est noté sur son inventaire (sonde « dégradé ») ; les autres
        // comptes sont inventoriés : l'exécution elle-même réussit
        Ok(result(&[
            ("accounts_done", number(done)),
            ("accounts_failed", number(failed)),
            ("accounts_skipped", number(skipped)),
            ("ips", number(total.ips)),
            ("servers", number(total.servers)),
            ("written", number(total.written)),
            ("restored", number(total.restored)),
            ("failed", number(total.failed)),
            ("waiting_forward", number(total.waiting_forward)),
            ("published", number(total.published)),
            ("conflicts", number(total.conflicts)),
            ("dns_unavailable", number(total.dns_unavailable)),
        ]))
    }
}

/// Les trois handlers du module, à inscrire dans le registre du planificateur de l'hôte.
pub fn handlers(reconciler: Reconciler, scheduler: SchedulerClient) -> [Arc<dyn TaskHandler>; 3] {
    [
        Arc::new(ZoneReconcileHandler::new(reconciler.clone())),
        Arc::new(TickHandler::new(reconciler.clone(), scheduler)),
        Arc::new(InventoryHandler::new(reconciler)),
    ]
}
