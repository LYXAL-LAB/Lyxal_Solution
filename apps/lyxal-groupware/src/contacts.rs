// SPDX-License-Identifier: AGPL-3.0-only

//! Contacts (`lyxal_contacts`) : service DAV et tâche `contacts.maintenance`.

use crate::dav::DavService;
use async_trait::async_trait;
use lyxal_contacts::{ContactsDav, ContactsMaintenance, ContactsPerson, ContactsStore};
use lyxal_dav::xml::{XmlName, XmlNamespace};
use lyxal_scheduler::{RunContext, TaskFailure, TaskHandler, TaskOutput};
use lyxal_secrets::SealedTexts;
use lyxal_surreal::SurrealPool;
use std::{sync::Arc, time::Duration};
use surrealdb::types::{Object, SurrealValue, Value};

/// Tâche de fond : carnets supprimés, personnes parties, clés après une rotation.
pub const CONTACTS_MAINTENANCE_TASK: &str = "contacts.maintenance";
/// Sa planification.
pub const CONTACTS_MAINTENANCE_SCHEDULE: &str = "contacts-maintenance";
/// Intervalle entre deux passages.
pub(crate) const CONTACTS_MAINTENANCE_EVERY: Duration = Duration::from_secs(600);

/// Service DAV des contacts. `database` : session système de l'hôte.
pub(crate) fn service(database: &SurrealPool, bodies: &SealedTexts) -> DavService {
    let host = ContactsStore::new(database.clone());
    let bodies = bodies.clone();
    DavService {
        segment: "contacts",
        permission: "contacts.access",
        capabilities: &["addressbook"],
        home: XmlName::new(XmlNamespace::CardDav, "addressbook-home-set"),
        store: Arc::new(move |user, owner| {
            let person = ContactsPerson {
                identity: owner.identity.clone(),
                organization: owner.organization.clone(),
                home: owner.home.clone(),
                principal: owner.principal.clone(),
            };
            let user = ContactsStore::new(user);
            Arc::new(ContactsDav::new(user, host.clone(), bodies.clone(), person))
        }),
    }
}

/// Handler de `contacts.maintenance`.
pub(crate) struct ContactsMaintenanceHandler(pub(crate) ContactsMaintenance);

#[async_trait]
impl TaskHandler for ContactsMaintenanceHandler {
    fn task(&self) -> &str {
        CONTACTS_MAINTENANCE_TASK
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
