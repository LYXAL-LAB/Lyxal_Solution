// SPDX-License-Identifier: AGPL-3.0-only

//! Agendas (`lyxal_calendar`) : service DAV, invitations envoyées et reçues par courrier, et tâche `calendar.maintenance`.

use crate::dav::DavService;
use crate::error::GroupwareError;
use async_trait::async_trait;
use lyxal_calendar::{
    CalendarDav, CalendarMaintenance, CalendarPerson, CalendarStore, MailOutcomeConsumer,
    ReceivedMailConsumer, ScheduleSignal, MAIL_OUTCOME_HANDLER, MAIL_RECEIVED_HANDLER,
    MAIL_RECEIVED_SUBSCRIPTION, MAIL_SUBSCRIPTIONS,
};
use lyxal_dav::xml::{XmlName, XmlNamespace};
use lyxal_event::EventSubscription;
use lyxal_runtime::{LyxalRuntime, RuntimeError};
use lyxal_scheduler::{RunContext, TaskFailure, TaskHandler, TaskOutput};
use lyxal_secrets::SealedTexts;
use lyxal_surreal::SurrealPool;
use std::{sync::Arc, time::Duration};
use surrealdb::types::{Object, SurrealValue, Value};

/// Tâche de fond : agendas supprimés, personnes parties, clés après une rotation.
pub const CALENDAR_MAINTENANCE_TASK: &str = "calendar.maintenance";
/// Sa planification.
pub const CALENDAR_MAINTENANCE_SCHEDULE: &str = "calendar-maintenance";
/// Intervalle entre deux passages.
pub(crate) const CALENDAR_MAINTENANCE_EVERY: Duration = Duration::from_secs(600);

/// Essais d'un événement du courrier avant sa mise de côté.
const MAIL_ATTEMPTS: u32 = 10;

/// Service DAV des agendas. `database` : session système de l'hôte ; `signal` : réveil
/// du worker des invitations.
pub(crate) fn service(
    database: &SurrealPool,
    bodies: &SealedTexts,
    signal: &ScheduleSignal,
) -> DavService {
    let host = CalendarStore::new(database.clone());
    let (bodies, signal) = (bodies.clone(), signal.clone());
    DavService {
        segment: "calendars",
        permission: "calendar.access",
        capabilities: &[
            "calendar-access",
            "calendar-auto-schedule",
            "calendar-availability",
        ],
        home: XmlName::new(XmlNamespace::CalDav, "calendar-home-set"),
        store: Arc::new(move |user, owner| {
            let person = CalendarPerson {
                identity: owner.identity.clone(),
                organization: owner.organization.clone(),
                home: owner.home.clone(),
                principal: owner.principal.clone(),
            };
            let user = CalendarStore::new(user);
            let (host, bodies) = (host.clone(), bodies.clone());
            Arc::new(CalendarDav::new(user, host, bodies, person, signal.clone()))
        }),
    }
}

/// Ce que les agendas apprennent du courrier.
#[derive(Clone)]
pub(crate) struct MailFollowers {
    /// Échecs d'envoi des invitations.
    pub(crate) outcomes: MailOutcomeConsumer,
    /// Invitations et réponses reçues.
    pub(crate) received: ReceivedMailConsumer,
}

/// Après l'installation des modules : abonnements des agendas aux événements du courrier.
pub(crate) async fn follow_mail(
    runtime: &LyxalRuntime,
    followers: MailFollowers,
) -> Result<(), GroupwareError> {
    let MailFollowers { outcomes, received } = followers;
    runtime.register_event_consumer(Arc::new(outcomes)).await;
    runtime.register_event_consumer(Arc::new(received)).await;
    let store = runtime.event_store().ok_or(RuntimeError::StoreMissing {
        component: "event_store",
    })?;
    let outcomes = MAIL_SUBSCRIPTIONS.map(|one| (one, MAIL_OUTCOME_HANDLER));
    let received = (MAIL_RECEIVED_SUBSCRIPTION, MAIL_RECEIVED_HANDLER);
    for ((name, event_type), handler) in outcomes.into_iter().chain([received]) {
        let subscription = EventSubscription {
            id: None,
            name: name.to_string(),
            target_module: lyxal_calendar::MODULE_ID.to_string(),
            host: crate::modules::HOST_ID.to_string(),
            event_pattern: event_type.to_string(),
            handler_name: handler.to_string(),
            is_active: true,
            max_attempts: MAIL_ATTEMPTS,
            created_at: None,
        };
        let done = store.register_subscription(&subscription).await;
        done.map_err(|error| GroupwareError::ModuleInstall {
            module: lyxal_calendar::MODULE_ID.to_string(),
            message: format!("abonnement {name} : {error}"),
        })?;
    }
    Ok(())
}

/// Handler de `calendar.maintenance`.
pub(crate) struct CalendarMaintenanceHandler(pub(crate) CalendarMaintenance);

#[async_trait]
impl TaskHandler for CalendarMaintenanceHandler {
    fn task(&self) -> &str {
        CALENDAR_MAINTENANCE_TASK
    }

    async fn run(&self, ctx: RunContext) -> Result<TaskOutput, TaskFailure> {
        let report = self.0.run(&ctx.cancellation).await;
        let report = report.map_err(|error| TaskFailure {
            code: error.code(),
            message: error.to_string(),
            retryable: error.refusal().is_none(),
        })?;
        let mut result = Object::new();
        for (name, count) in [
            ("deleting", report.deleting),
            ("tombstones", report.tombstones),
            ("messages", report.messages),
            ("departed", report.departed),
            ("settings", report.settings),
            ("keys_resealed", report.keys_resealed),
            ("keys_released", report.keys_released),
            ("keys_failed", report.keys_failed),
        ] {
            result.insert(name, i64::try_from(count).unwrap_or(i64::MAX).into_value());
        }
        if ctx.cancellation.is_cancelled() {
            result.insert("interrupted", true.into_value());
        }
        Ok(TaskOutput::with_result(Value::Object(result)))
    }
}
