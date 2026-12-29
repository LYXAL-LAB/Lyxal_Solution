// SPDX-License-Identifier: AGPL-3.0-only

//! Agendas (`lyxal_calendar`) : service DAV, invitations et tâche `calendar.maintenance`.

use crate::dav::DavService;
use async_trait::async_trait;
use lyxal_calendar::{
    CalendarDav, CalendarMaintenance, CalendarPerson, CalendarStore, ScheduleSignal,
};
use lyxal_dav::xml::{XmlName, XmlNamespace};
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
