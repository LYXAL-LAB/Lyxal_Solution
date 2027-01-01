// SPDX-License-Identifier: AGPL-3.0-only

//! Import de fichiers (README, §4 duodecies), sur le nom et les mots de passe d'application de
//! DAV : `POST /api/v1/<service>/<collection>/import` rend `202 { import }`, et
//! `GET /api/v1/imports/<import>` le suivi. Réponses au contrat `{ ok, data, error }`.
//!
//! Le fichier ne quitte pas la mémoire, réservée jusqu'à la fin de l'import, qu'un worker
//! supervisé exécute. Deux imports par nœud : le suivant est prié d'attendre, avant que son
//! fichier soit lu. Le type du contenu est exigé : une page d'un autre site ne peut pas l'envoyer
//! avec le mot de passe que garde un navigateur.

use super::error::DavError;
use super::{finish, DavService, DavSite};
use crate::error::{GroupwareErrorInfo, API_FORBIDDEN, API_MEDIA_TYPE, API_NOT_FOUND, API_TIMEOUT};
use crate::web::body::{self, BodyError};
use crate::web::metrics::{Record, WebMetrics};
use crate::web::Link;
use async_trait::async_trait;
use axum::extract::Request;
use axum::http::{header, HeaderValue, Method, StatusCode, Uri};
use axum::response::{IntoResponse, Response};
use axum::Json;
use lyxal_dav::webdav::ResourcePath;
use lyxal_error::{LyxalCallError, LyxalError};
use lyxal_mail::net::{MemoryClass, MemoryReservation};
use lyxal_runtime::worker::{
    LyxalWorker, RestartPolicy, WorkerContext, WorkerCriticality, WorkerDescriptor, WorkerId,
    WorkerRestartBackoff,
};
use lyxal_runtime::{ModuleId, RuntimeError};
use lyxal_surreal::{LyxalSurrealError, SurrealPool};
use serde_json::{json, Value};
use std::sync::Arc;
use std::time::Duration;
use surrealdb::types::RecordId;
use tokio::sync::{mpsc, Mutex, OwnedSemaphorePermit, Semaphore};
use tokio::task::JoinSet;
use tokio_util::sync::CancellationToken;

/// Début des adresses.
pub(super) const API: &str = "/api/v1/";
/// Imports en même temps sur le nœud.
const PLACES: usize = 2;
/// Attente demandée quand ils sont pris.
const RETRY_BUSY: Duration = Duration::from_secs(30);
/// Délai de lecture d'un fichier entier.
const FILE_TIMEOUT: Duration = Duration::from_secs(120);
/// Mémoire de travail : un lot lu, chiffré et envoyé à la base.
const WORK_BYTES: usize = 32 * 1024 * 1024;
/// Un lot en cours finit avant l'arrêt du nœud.
const DRAIN: Duration = Duration::from_secs(30);

/// Personne qui remet un fichier.
pub struct ImportOwner {
    /// Personne.
    pub identity: RecordId,
    /// Organisation de sa session.
    pub organization: RecordId,
}

/// Import des fichiers d'un service, inscrit avec lui.
#[async_trait]
pub trait Importer: Send + Sync {
    /// Table de ses suivis : le début de leurs identifiants.
    fn table(&self) -> &'static str;
    /// Types de contenu acceptés.
    fn media_types(&self) -> &'static [&'static str];
    /// Octets d'un fichier au plus.
    fn max_bytes(&self) -> usize;
    /// Import dans `collection`, avec les choix de `address` ; `None` s'ils sont illisibles.
    fn prepare(
        &self,
        address: &Uri,
        collection: String,
        owner: ImportOwner,
    ) -> Option<Box<dyn PendingImport>>;
    /// Suivi d'un import, pour la session de la personne.
    async fn status(&self, user: SurrealPool, import: String) -> Result<Value, LyxalSurrealError>;
}

/// Import d'un fichier.
#[async_trait]
pub trait PendingImport: Send {
    /// Vrai si la personne écrit dans la collection : contrôlé avant de lire son fichier.
    async fn writable(&self, user: SurrealPool) -> Result<bool, LyxalSurrealError>;
    /// Ouvre le suivi d'un fichier de `size` octets et rend son identifiant.
    async fn open(&mut self, size: i64) -> Result<String, LyxalSurrealError>;
    /// Range le fichier.
    async fn run(self: Box<Self>, file: Vec<u8>, stop: &CancellationToken) -> ImportEnd;
}

/// Fin d'un import, pour les mesures : aucun nom, aucun identifiant.
#[derive(Debug, Clone, Copy)]
pub struct ImportEnd {
    /// `imports.done`, `imports.interrupted` ou `imports.failed`.
    pub outcome: &'static str,
    /// Éléments écrits.
    pub written: i64,
    /// Éléments refusés.
    pub refused: i64,
}

/// Import accepté et tout ce qu'il tient.
struct Accepted {
    import: Box<dyn PendingImport>,
    file: Vec<u8>,
    _memory: MemoryReservation,
    _place: OwnedSemaphorePermit,
}

/// Places du nœud, et la file de son worker.
pub(super) struct ImportQueue {
    places: Arc<Semaphore>,
    sender: mpsc::Sender<Accepted>,
    receiver: Arc<Mutex<mpsc::Receiver<Accepted>>>,
}

impl Default for ImportQueue {
    fn default() -> Self {
        // Autant que de places : un import accepté y entre toujours
        let (sender, receiver) = mpsc::channel(PLACES);
        Self {
            places: Arc::new(Semaphore::new(PLACES)),
            sender,
            receiver: Arc::new(Mutex::new(receiver)),
        }
    }
}

/// Refus d'une demande de l'API.
pub(super) enum Refusal {
    Request(DavError),
    /// La personne lit la collection, sans pouvoir y écrire.
    Forbidden,
    /// Refus d'une fonction du module.
    Business(Box<LyxalError>),
}

impl Refusal {
    /// Réponse au contrat `{ ok, data, error }`.
    pub(super) fn answer(self, record: &mut Record) -> Response {
        let (error, mut response) = match self {
            Self::Business(error) => {
                let status = error.http_status.and_then(|s| StatusCode::from_u16(s).ok());
                let status = status.unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
                (*error, status.into_response())
            }
            Self::Forbidden => described(API_FORBIDDEN),
            Self::Request(error) => {
                let info = error.info().unwrap_or(match error {
                    DavError::MediaType => API_MEDIA_TYPE,
                    DavError::Timeout => API_TIMEOUT,
                    _ => API_NOT_FOUND,
                });
                record.code = Some(info.code);
                // Statut et en-têtes de DAV : `Retry-After`, `WWW-Authenticate`
                (info.to_lyxal_error(), error.into_response())
            }
        };
        let body = Json(json!({ "ok": false, "data": null, "error": error })).into_response();
        let (parts, body) = body.into_parts();
        response.headers_mut().extend(parts.headers);
        *response.body_mut() = body;
        response
    }
}

impl From<DavError> for Refusal {
    fn from(error: DavError) -> Self {
        Self::Request(error)
    }
}

impl From<LyxalSurrealError> for Refusal {
    fn from(error: LyxalSurrealError) -> Self {
        match error {
            LyxalSurrealError::Call(LyxalCallError::Business(error)) => {
                Self::Business(Box::new(error))
            }
            error => {
                tracing::warn!(%error, "base indisponible");
                Self::Request(DavError::Unavailable)
            }
        }
    }
}

impl DavSite {
    /// Réponse à une adresse de l'API.
    pub(super) async fn import(
        &self,
        request: Request,
        link: &Link,
        mut record: Record,
    ) -> Response {
        let answered = self.answer_import(request, link, &mut record).await;
        let response = answered.unwrap_or_else(|refusal| refusal.answer(&mut record));
        finish(response, record)
    }

    async fn answer_import(
        &self,
        request: Request,
        link: &Link,
        record: &mut Record,
    ) -> Result<Response, Refusal> {
        let (mut session, _guard) = self
            .door
            .admit(request.headers(), link)
            .await
            .map_err(DavError::from)?;
        let refused = |refusal| DavError::from(self.door.refused(refusal, link));
        let path = ResourcePath::parse(request.uri().path()).map_err(|_| DavError::NotFound)?;
        let segments: Vec<&str> = path.segments().collect();
        let issued = session.session();
        let allowed = |service: &&Arc<DavService>| {
            let permissions = &issued.permissions;
            permissions.iter().any(|one| one == service.permission)
        };
        let mut services = self.services.iter().filter(allowed);
        match (request.method(), segments.as_slice()) {
            (&Method::GET, [_, _, "imports", import]) => {
                record.route = "import_status";
                let table = import.split_once(':').map_or("", |(table, _)| table);
                let importer = services
                    .filter_map(|service| service.import.as_ref())
                    .find(|importer| importer.table() == table)
                    .ok_or(DavError::NotFound)?;
                let user = session.client().await.map_err(refused)?;
                let seen = importer.status(user, import.to_string()).await?;
                Ok(answered(StatusCode::OK, seen))
            }
            (&Method::POST, [_, _, segment, collection, "import"]) => {
                record.route = "import";
                let importer = services
                    .find(|service| service.segment == *segment)
                    .and_then(|service| service.import.clone())
                    .ok_or(DavError::NotFound)?;
                let owner = issued.identity.clone().zip(issued.organization.clone());
                let (identity, organization) = owner.ok_or(DavError::NotFound)?;
                if !has_type(&request, importer.media_types()) {
                    return Err(DavError::MediaType.into());
                }
                let owner = ImportOwner {
                    identity,
                    organization,
                };
                let pending = importer.prepare(request.uri(), collection.to_string(), owner);
                let mut pending = pending.ok_or(DavError::BadRequest)?;
                let place = self.imports.places.clone().try_acquire_owned();
                let place = place.map_err(|_| {
                    self.metrics.count("limited.imports", 1);
                    DavError::RateLimited(RETRY_BUSY)
                })?;
                let user = session.client().await.map_err(refused)?;
                if !pending.writable(user).await? {
                    return Err(Refusal::Forbidden);
                }
                let received = self.receive_file(request, importer.max_bytes()).await;
                if received.as_ref().err() == Some(&BodyError::Memory) {
                    self.metrics.count("limited.memory", 1);
                }
                let (file, memory) = received.map_err(DavError::from)?;
                record.received = file.len() as u64;
                if file.is_empty() {
                    return Err(DavError::BadRequest.into());
                }
                let import = pending.open(file.len() as i64).await?;
                let accepted = Accepted {
                    import: pending,
                    file,
                    _memory: memory,
                    _place: place,
                };
                // Refusé seulement si le worker est arrêté : le suivi se dit bientôt interrompu
                let queued = self.imports.sender.try_send(accepted);
                queued.map_err(|_| DavError::Unavailable)?;
                Ok(answered(StatusCode::ACCEPTED, json!({ "import": import })))
            }
            _ => Err(DavError::NotFound.into()),
        }
    }

    /// Lit un fichier. La mémoire de travail est prise d'abord : sans longueur annoncée, elle
    /// manquerait sinon après la lecture.
    async fn receive_file(
        &self,
        request: Request,
        max: usize,
    ) -> Result<(Vec<u8>, MemoryReservation), BodyError> {
        let limit = self.budget.limit();
        let mut memory = self.budget.reservation(MemoryClass::Read, limit);
        if !memory.reserve_to(WORK_BYTES as u64) {
            return Err(BodyError::Memory);
        }
        let needed = |length: usize| WORK_BYTES + length;
        let file = body::receive(request, max, FILE_TIMEOUT, needed, &mut memory).await?;
        Ok((file, memory))
    }

    /// Worker des imports ; `None` si aucun service n'en a.
    pub(crate) fn import_worker(&self) -> Result<Option<ImportWorker>, RuntimeError> {
        if self.services.iter().all(|service| service.import.is_none()) {
            return Ok(None);
        }
        let module = ModuleId::new(lyxal_calendar::MODULE_ID);
        let name = "calendar.import";
        let descriptor = WorkerDescriptor::new(WorkerId::new(&module, name)?, module, name)
            .with_description("Import de fichiers d'agendas et de contacts")
            .with_criticality(WorkerCriticality::Optional)
            .with_restart_policy(RestartPolicy::OnFailure {
                max_retries: 5,
                backoff: WorkerRestartBackoff::default(),
            })
            .with_shutdown_timeout(DRAIN);
        Ok(Some(ImportWorker {
            descriptor,
            receiver: self.imports.receiver.clone(),
            metrics: self.metrics.clone(),
        }))
    }
}

fn described(info: GroupwareErrorInfo) -> (LyxalError, Response) {
    let status = StatusCode::from_u16(info.http_status);
    let status = status.unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
    (info.to_lyxal_error(), status.into_response())
}

pub(super) fn answered(status: StatusCode, data: Value) -> Response {
    let body = Json(json!({ "ok": true, "data": data, "error": null }));
    let private = HeaderValue::from_static("private, no-store");
    (status, [(header::CACHE_CONTROL, private)], body).into_response()
}

pub(super) fn has_type(request: &Request, accepted: &[&str]) -> bool {
    let sent = request.headers().get(header::CONTENT_TYPE);
    let sent = sent.and_then(|value| value.to_str().ok());
    let sent = sent.map(|value| value.split(';').next().unwrap_or_default().trim());
    sent.is_some_and(|sent| accepted.iter().any(|one| one.eq_ignore_ascii_case(sent)))
}

/// Exécute les imports acceptés.
pub(crate) struct ImportWorker {
    descriptor: WorkerDescriptor,
    receiver: Arc<Mutex<mpsc::Receiver<Accepted>>>,
    metrics: Arc<WebMetrics>,
}

#[async_trait]
impl LyxalWorker for ImportWorker {
    fn descriptor(&self) -> &WorkerDescriptor {
        &self.descriptor
    }

    async fn run(&self, ctx: WorkerContext) -> Result<(), RuntimeError> {
        let mut receiver = self.receiver.lock().await;
        let mut running = JoinSet::new();
        loop {
            tokio::select! {
                () = ctx.cancellation.cancelled() => break,
                Some(accepted) = receiver.recv() => {
                    running.spawn(run(accepted, self.metrics.clone(), ctx.cancellation.clone()));
                }
                Some(done) = running.join_next() => ended(done),
            }
        }
        // Acceptés sans avoir commencé : leur suivi se dit interrompu tout de suite
        while let Ok(accepted) = receiver.try_recv() {
            running.spawn(run(
                accepted,
                self.metrics.clone(),
                ctx.cancellation.clone(),
            ));
        }
        while let Some(done) = running.join_next().await {
            ended(done);
        }
        Ok(())
    }
}

/// Un calcul arrêté net laisse un suivi qui se dit interrompu de lui-même.
fn ended(done: Result<(), tokio::task::JoinError>) {
    if let Err(error) = done {
        tracing::error!(%error, "import arrêté avant sa fin");
    }
}

async fn run(accepted: Accepted, metrics: Arc<WebMetrics>, stop: CancellationToken) {
    let Accepted {
        import,
        file,
        _memory,
        _place,
    } = accepted;
    let started = std::time::Instant::now();
    let bytes = file.len();
    let end = import.run(file, &stop).await;
    let count = |number: i64| u64::try_from(number).unwrap_or_default();
    metrics.count(end.outcome, 1);
    metrics.count("imports.written", count(end.written));
    metrics.count("imports.refused", count(end.refused));
    let elapsed = started.elapsed();
    let micros = u64::try_from(elapsed.as_micros()).unwrap_or(u64::MAX);
    metrics.count("imports.micros", micros);
    tracing::info!(
        outcome = end.outcome,
        bytes,
        written = end.written,
        refused = end.refused,
        milliseconds = elapsed.as_millis() as u64,
        "import d'un fichier"
    );
}
