// SPDX-License-Identifier: AGPL-3.0-only

//! Agendas (`lyxal_calendar`) : service DAV, invitations envoyées et reçues par courrier, et tâche `calendar.maintenance`.

use crate::dav::{DavService, ImportEnd, ImportOwner, Importer, PendingImport};
use crate::error::GroupwareError;
use async_trait::async_trait;
use axum::http::Uri;
use lyxal_calendar::models::{
    CalendarGetParams, Elsewhere, ImportGetParams, ImportOpenParams, ImportOptions, ImportState,
    OnDuplicate, PersonRef,
};
use lyxal_calendar::{
    CalendarDav, CalendarFeeds, CalendarImports, CalendarMaintenance, CalendarPerson,
    CalendarStore, ImportJob, MailOutcomeConsumer, ReceivedMailConsumer, ScheduleSignal,
    MAIL_OUTCOME_HANDLER, MAIL_RECEIVED_HANDLER, MAIL_RECEIVED_SUBSCRIPTION, MAIL_SUBSCRIPTIONS,
};
use lyxal_dav::xml::{XmlName, XmlNamespace};
use lyxal_event::EventSubscription;
use lyxal_runtime::{LyxalRuntime, RuntimeError};
use lyxal_scheduler::{RunContext, TaskFailure, TaskHandler, TaskOutput};
use lyxal_secrets::SealedTexts;
use lyxal_surreal::{LyxalSurrealError, SurrealPool};
use serde_json::Value as Json;
use std::{sync::Arc, time::Duration};
use surrealdb::types::{Object, RecordId, SurrealValue, ToSql, Value};
use tokio_util::sync::CancellationToken;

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
    let importer = FileImporter(Arc::new(Imports {
        host: host.clone(),
        service: CalendarImports::new(host.clone(), bodies.clone()),
    }));
    let feeds = CalendarFeeds::new(host.clone(), bodies.clone());
    let (bodies, signal) = (bodies.clone(), signal.clone());
    DavService {
        import: Some(Arc::new(importer)),
        feeds: Some(feeds),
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

/// Agendas lus par JMAP : session système de l'hôte, et textes des événements.
#[derive(Clone)]
pub struct CalendarHost {
    pub(crate) store: CalendarStore,
    pub(crate) bodies: SealedTexts,
}

/// Import de fichiers `.ics`.
struct FileImporter(Arc<Imports>);

/// Ce que partagent les imports.
struct Imports {
    /// Session système de l'hôte.
    host: CalendarStore,
    service: CalendarImports,
}

#[async_trait]
impl Importer for FileImporter {
    fn table(&self) -> &'static str {
        "calendar_import"
    }

    fn media_types(&self) -> &'static [&'static str] {
        &["text/calendar"]
    }

    fn max_bytes(&self) -> usize {
        lyxal_calendar::MAX_IMPORT_BYTES
    }

    fn prepare(
        &self,
        address: &Uri,
        calendar: String,
        owner: ImportOwner,
    ) -> Option<Box<dyn PendingImport>> {
        Some(Box::new(FileImport {
            imports: self.0.clone(),
            calendar,
            options: import_options(address.query().unwrap_or_default())?,
            owner,
            opened: None,
        }))
    }

    async fn status(&self, user: SurrealPool, import: String) -> Result<Json, LyxalSurrealError> {
        let store = CalendarStore::new(user);
        let seen = store.import_get(ImportGetParams { import });
        Ok(seen.await?.into_value().into_json_value())
    }
}

/// `duplicates=skip|replace` et `elsewhere=skip|import` ; rien d'autre.
fn import_options(query: &str) -> Option<ImportOptions> {
    let mut options = ImportOptions::default();
    for choice in query.split('&').filter(|choice| !choice.is_empty()) {
        match choice.split_once('=')? {
            ("duplicates", "skip") => options.on_duplicate = OnDuplicate::Skip,
            ("duplicates", "replace") => options.on_duplicate = OnDuplicate::Replace,
            ("elsewhere", "skip") => options.elsewhere = Elsewhere::Skip,
            ("elsewhere", "import") => options.elsewhere = Elsewhere::Import,
            _ => return None,
        }
    }
    Some(options)
}

/// Un fichier.
struct FileImport {
    imports: Arc<Imports>,
    calendar: String,
    options: ImportOptions,
    owner: ImportOwner,
    opened: Option<RecordId>,
}

#[async_trait]
impl PendingImport for FileImport {
    async fn writable(&self, user: SurrealPool) -> Result<bool, LyxalSurrealError> {
        let calendar = self.calendar.clone();
        let store = CalendarStore::new(user);
        let seen = store.collection_get(CalendarGetParams { calendar });
        Ok(seen.await?.level.writes())
    }

    async fn open(&mut self, size: i64) -> Result<String, LyxalSurrealError> {
        let opened = self.imports.host.import_open(ImportOpenParams {
            calendar: self.calendar.clone(),
            size,
            options: self.options,
            person: PersonRef {
                identity: self.owner.identity.to_sql(),
                tenant: self.owner.organization.to_sql(),
            },
        });
        let import = opened.await?.import;
        let name = import.to_sql();
        self.opened = Some(import);
        Ok(name)
    }

    async fn run(self: Box<Self>, file: Vec<u8>, stop: &CancellationToken) -> ImportEnd {
        let mut end = ImportEnd {
            outcome: "imports.failed",
            written: 0,
            refused: 0,
        };
        let Some(import) = self.opened else {
            return end;
        };
        let job = ImportJob {
            import,
            calendar: self.calendar,
            options: self.options,
            identity: self.owner.identity,
            tenant: self.owner.organization,
            file,
        };
        let report = self.imports.service.run(job, stop).await;
        end.outcome = match report.state {
            ImportState::Done => "imports.done",
            ImportState::Running | ImportState::Interrupted => "imports.interrupted",
            ImportState::Failed => "imports.failed",
        };
        end.written = report.counts.created + report.counts.replaced;
        end.refused = report.counts.refused;
        end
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
            ("imports", report.imports),
            ("reminders", report.reminders),
            ("feeds", report.feeds),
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
