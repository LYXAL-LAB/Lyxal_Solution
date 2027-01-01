// SPDX-License-Identifier: AGPL-3.0-only

//! Contacts (`lyxal_contacts`) : service DAV et tâche `contacts.maintenance`.

use crate::dav::{DavService, ImportEnd, ImportOwner, Importer, PendingImport};
use async_trait::async_trait;
use axum::http::Uri;
use lyxal_contacts::models::{
    BookGetParams, ImportGetParams, ImportOpenParams, ImportOptions, ImportState, OnDuplicate,
    OnSimilar, PersonRef,
};
use lyxal_contacts::{
    ContactsDav, ContactsImports, ContactsMaintenance, ContactsPerson, ContactsStore, ImportJob,
};
use lyxal_dav::xml::{XmlName, XmlNamespace};
use lyxal_scheduler::{RunContext, TaskFailure, TaskHandler, TaskOutput};
use lyxal_secrets::SealedTexts;
use lyxal_surreal::{LyxalSurrealError, SurrealPool};
use serde_json::Value as Json;
use std::{sync::Arc, time::Duration};
use surrealdb::types::{Object, RecordId, SurrealValue, ToSql, Value};
use tokio_util::sync::CancellationToken;

/// Tâche de fond : carnets supprimés, personnes parties, clés après une rotation.
pub const CONTACTS_MAINTENANCE_TASK: &str = "contacts.maintenance";
/// Sa planification.
pub const CONTACTS_MAINTENANCE_SCHEDULE: &str = "contacts-maintenance";
/// Intervalle entre deux passages.
pub(crate) const CONTACTS_MAINTENANCE_EVERY: Duration = Duration::from_secs(600);

/// Contacts lus par JMAP : session système de l'hôte, et textes des fiches.
#[derive(Clone)]
pub struct ContactsHost {
    pub(crate) store: ContactsStore,
    pub(crate) bodies: SealedTexts,
}

/// Service DAV des contacts. `database` : session système de l'hôte.
pub(crate) fn service(database: &SurrealPool, bodies: &SealedTexts) -> DavService {
    let host = ContactsStore::new(database.clone());
    let importer = FileImporter(Arc::new(Imports {
        host: host.clone(),
        service: ContactsImports::new(host.clone(), bodies.clone()),
    }));
    let bodies = bodies.clone();
    DavService {
        import: Some(Arc::new(importer)),
        feeds: None,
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

/// Import de fichiers `.vcf`.
struct FileImporter(Arc<Imports>);

/// Ce que partagent les imports.
struct Imports {
    /// Session système de l'hôte.
    host: ContactsStore,
    service: ContactsImports,
}

#[async_trait]
impl Importer for FileImporter {
    fn table(&self) -> &'static str {
        "contacts_import"
    }

    fn media_types(&self) -> &'static [&'static str] {
        &["text/vcard", "text/x-vcard", "text/directory"]
    }

    fn max_bytes(&self) -> usize {
        lyxal_contacts::MAX_IMPORT_BYTES
    }

    fn prepare(
        &self,
        address: &Uri,
        book: String,
        owner: ImportOwner,
    ) -> Option<Box<dyn PendingImport>> {
        Some(Box::new(FileImport {
            imports: self.0.clone(),
            book,
            options: import_options(address.query().unwrap_or_default())?,
            owner,
            opened: None,
        }))
    }

    async fn status(&self, user: SurrealPool, import: String) -> Result<Json, LyxalSurrealError> {
        let store = ContactsStore::new(user);
        let seen = store.import_get(ImportGetParams { import });
        Ok(seen.await?.into_value().into_json_value())
    }
}

/// `duplicates=skip|replace` et `similar=import|skip` ; rien d'autre.
fn import_options(query: &str) -> Option<ImportOptions> {
    let mut options = ImportOptions::default();
    for choice in query.split('&').filter(|choice| !choice.is_empty()) {
        match choice.split_once('=')? {
            ("duplicates", "skip") => options.on_duplicate = OnDuplicate::Skip,
            ("duplicates", "replace") => options.on_duplicate = OnDuplicate::Replace,
            ("similar", "import") => options.similar = OnSimilar::Import,
            ("similar", "skip") => options.similar = OnSimilar::Skip,
            _ => return None,
        }
    }
    Some(options)
}

/// Un fichier.
struct FileImport {
    imports: Arc<Imports>,
    book: String,
    options: ImportOptions,
    owner: ImportOwner,
    opened: Option<RecordId>,
}

#[async_trait]
impl PendingImport for FileImport {
    async fn writable(&self, user: SurrealPool) -> Result<bool, LyxalSurrealError> {
        let book = self.book.clone();
        let store = ContactsStore::new(user);
        let seen = store.book_get(BookGetParams { book });
        Ok(seen.await?.level.writes())
    }

    async fn open(&mut self, size: i64) -> Result<String, LyxalSurrealError> {
        let opened = self.imports.host.import_open(ImportOpenParams {
            book: self.book.clone(),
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
            book: self.book,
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
            ("imports", report.imports),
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
