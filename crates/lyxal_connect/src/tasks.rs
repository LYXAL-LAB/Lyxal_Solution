//! Tâches `lyxal_scheduler` du module, déclarées par `seeds/connect_tasks.surql` :
//!
//! * `connect.refresh` (handler, toutes les 15 minutes) : connexions dont le jeton de
//!   renouvellement risque d'expirer faute d'usage (`fn::connect_refresh_due`), renouvelées une à
//!   une par [`TokenSource::refresh`] (réservation à génération ; une connexion réservée par un
//!   autre nœud est laissée à ce nœud) ; inscrite par l'hôte qui a ce code (`lyxal-server`) ;
//! * `connect.purge` (fonction `fn::connect_purge_due`, toutes les heures) : aucun code Rust.
//!
//! Les planifications sont créées par le hook d'installation de [`crate::ConnectModule`]
//! ([`ensure_schedules`], rejouable). Aucun `tokio::spawn` : le travail de fond passe par le
//! planificateur.

use async_trait::async_trait;
use lyxal_scheduler::models::{Overlap, ScheduleCreateParams, ScheduleSpec, SchedulerValue};
use lyxal_scheduler::{
    RunContext, SchedulerClient, SchedulerResult, TaskFailure, TaskHandler, TaskOutput,
};
use lyxal_surreal::ToSql;
use std::time::Duration;
use surrealdb::types::{Object, SurrealValue};

use crate::models::RefreshDueParams;
use crate::tokens::{TokenSource, REFRESH_IN_PROGRESS};

/// Tâche du renouvellement de fond.
pub const REFRESH_TASK: &str = "connect.refresh";
/// Tâche de la purge (fonction `fn::connect_purge_due`).
pub const PURGE_TASK: &str = "connect.purge";
/// Planification du renouvellement de fond (toutes les 15 minutes).
pub const REFRESH_SCHEDULE: &str = "connect-refresh";
/// Planification de la purge (toutes les heures).
pub const PURGE_SCHEDULE: &str = "connect-purge";

/// Connexions renouvelées par exécution.
const CONNECTIONS_PER_RUN: i64 = 200;

async fn ensure(client: &SchedulerClient, params: ScheduleCreateParams) -> SchedulerResult<bool> {
    match client.schedule(params).await {
        Ok(_) => Ok(true),
        Err(error) if error.is_code("SCHEDULER_SCHEDULE_EXISTS") => Ok(false),
        Err(error) => Err(error),
    }
}

/// Crée, s'ils sont absents, la planification de `connect.refresh` (toutes les 15 minutes) et
/// celle de `connect.purge` (toutes les heures), sans chevauchement. Rend le nombre créé.
/// Rejouable.
pub async fn ensure_schedules(client: &SchedulerClient) -> SchedulerResult<u32> {
    let mut refresh = ScheduleSpec::new("UTC");
    refresh.every = vec![Duration::from_secs(15 * 60).into()];
    let mut refresh = ScheduleCreateParams::new(REFRESH_SCHEDULE, REFRESH_TASK, refresh);
    refresh.overlap = Some(Overlap::Skip);
    let mut purge = ScheduleSpec::new("UTC");
    purge.every = vec![Duration::from_secs(60 * 60).into()];
    let mut purge = ScheduleCreateParams::new(PURGE_SCHEDULE, PURGE_TASK, purge);
    purge.overlap = Some(Overlap::Skip);
    let mut created = 0;
    for params in [refresh, purge] {
        if ensure(client, params).await? {
            created += 1;
        }
    }
    Ok(created)
}

/// Handler de `connect.refresh`.
pub struct RefreshHandler {
    tokens: TokenSource,
}

impl RefreshHandler {
    /// Handler sur la source des jetons du nœud.
    pub fn new(tokens: TokenSource) -> Self {
        Self { tokens }
    }
}

fn number(value: u64) -> SchedulerValue {
    i64::try_from(value).unwrap_or(i64::MAX).into_value()
}

#[async_trait]
impl TaskHandler for RefreshHandler {
    fn task(&self) -> &str {
        REFRESH_TASK
    }

    async fn run(&self, ctx: RunContext) -> Result<TaskOutput, TaskFailure> {
        let due = self
            .tokens
            .store()
            .refresh_due(RefreshDueParams {
                limit: Some(CONNECTIONS_PER_RUN),
                language: None,
            })
            .await
            .map_err(|error| {
                let error = crate::error::ConnectError::from(error);
                TaskFailure {
                    code: error.code(),
                    message: error.to_string(),
                    retryable: error.is_retryable(),
                }
            })?;
        let (mut refreshed, mut busy, mut failed) = (0u64, 0u64, 0u64);
        for item in &due.items {
            if ctx.cancellation.is_cancelled() {
                break;
            }
            match self.tokens.refresh_once(&item.connection.to_sql()).await {
                Ok(()) => refreshed += 1,
                Err(error) if error.is_code(REFRESH_IN_PROGRESS) => busy += 1,
                // Échec enregistré sur la connexion (compté, abandon après les jours réglés)
                Err(_) => failed += 1,
            }
        }
        let mut object = Object::new();
        object.insert("due", number(due.items.len() as u64));
        object.insert("refreshed", number(refreshed));
        object.insert("busy", number(busy));
        object.insert("failed", number(failed));
        Ok(TaskOutput::with_result(SchedulerValue::Object(object)))
    }
}
