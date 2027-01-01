// SPDX-License-Identifier: AGPL-3.0-only

//! DAV de l'hôte (README, §4 duodecies) : agendas et contacts sur l'écoute HTTPS
//! `super::net::https`, pour le seul nom `dav.host`.
//!
//! Une requête est connectée par un mot de passe d'application (`crate::login`, protocole `dav`),
//! comptée dans les limites de son compte, puis lue dans le budget mémoire du nœud. Les services
//! ([`DavService`]) sont inscrits au démarrage ; sans aucun, personne ne peut se connecter.

mod body;
mod error;
mod feeds;
mod import;
mod site;

#[cfg(test)]
#[allow(dead_code, clippy::unwrap_used)]
#[path = "../../../../crates/lyxal_dav/tests/support/memory_store.rs"]
mod memory_store;

use crate::config::DavSection;
use crate::error::DAV_UNAVAILABLE;
use crate::login::AppLogins;
use crate::web::body::{whole, CHUNK};
use crate::web::metrics::{Record, WebMetrics};
use crate::web::{Answers, Door, Link};
use axum::body::{Body, Bytes};
use axum::extract::Request;
use axum::http::{header, HeaderMap, HeaderValue, Method, StatusCode};
use axum::response::{IntoResponse, Response};
use body::RequestMemory;
use error::DavError;
use feeds::FeedLimits;
use import::ImportQueue;
pub(crate) use import::ImportWorker;
pub use import::{ImportEnd, ImportOwner, Importer, PendingImport};
use lyxal_auth::services::AppProtocol;
use lyxal_calendar::CalendarFeeds;
use lyxal_dav::webdav::{
    DavBody, DavCall, DavContext, DavEngine, DavFailure, DavHeaders, DavLimits, DavMethod,
    DavReply, DavStore, ResourcePath, METHODS,
};
use lyxal_dav::xml::XmlName;
use lyxal_mail::login::LoginRefusal;
use lyxal_mail::net::{AccountGuard, AccountLimits, MemoryBudget};
use lyxal_surreal::SurrealPool;
use site::{Site, ROOT};
use std::collections::BTreeMap;
use std::sync::Arc;
use surrealdb::types::RecordId;

const XML_CONTENT: &str = "application/xml; charset=utf-8";
/// Service DAV inscrit au démarrage par le module qui le porte.
pub struct DavService {
    /// Segment de ses adresses : `/dav/<organisation>/<segment>/<identité>/`.
    pub segment: &'static str,
    /// Permission exigée ; sans elle, rien ne montre que le service existe.
    pub permission: &'static str,
    /// Capacités annoncées dans l'en-tête `DAV`.
    pub capabilities: &'static [&'static str],
    /// Propriété de la personne qui donne l'adresse du dossier personnel.
    pub home: XmlName,
    /// Magasin de tout ce qui est sous son segment.
    pub store: OpenStore,
    /// Import de fichiers.
    pub import: Option<Arc<dyn Importer>>,
    /// Adresses `.ics` secrètes.
    pub feeds: Option<CalendarFeeds>,
}

impl DavService {
    /// Service publié pour la découverte par l'adresse électronique (RFC 6764).
    pub(crate) fn discovery(&self) -> Option<&'static str> {
        let has = |name| self.capabilities.contains(&name);
        if has("calendar-access") {
            Some("caldavs")
        } else {
            has("addressbook").then_some("carddavs")
        }
    }
}

/// Personne connectée et ses adresses dans un service.
pub struct DavOwner {
    /// Personne.
    pub identity: RecordId,
    /// Organisation de sa session.
    pub organization: RecordId,
    /// Son dossier dans le service.
    pub home: ResourcePath,
    /// Son adresse de personne.
    pub principal: ResourcePath,
}

/// Ouvre le magasin d'un service pour la session SurrealDB d'une personne.
pub type OpenStore = Arc<dyn Fn(SurrealPool, &DavOwner) -> Arc<dyn DavStore> + Send + Sync>;

/// Site DAV du nœud.
pub(crate) struct DavSite {
    host: String,
    door: Door,
    budget: MemoryBudget,
    limits: DavLimits,
    services: Vec<Arc<DavService>>,
    /// Début des jetons de synchronisation.
    sync_prefix: String,
    /// En-tête `DAV`.
    capabilities: HeaderValue,
    metrics: Arc<WebMetrics>,
    imports: ImportQueue,
    feeds: FeedLimits,
}

impl DavSite {
    /// Site de la section `[dav]`. `None` si une capacité n'est pas un texte d'en-tête.
    pub(crate) fn new(
        section: &DavSection,
        host: &str,
        logins: AppLogins,
        budget: MemoryBudget,
        services: Vec<DavService>,
    ) -> Option<Self> {
        let mut capabilities = "1, 3, access-control".to_string();
        for capability in services.iter().flat_map(|service| service.capabilities) {
            capabilities.push_str(", ");
            capabilities.push_str(capability);
        }
        if services.is_empty() {
            tracing::warn!(
                "[dav] est actif sans aucun service (agendas, contacts) : toute connexion est refusée"
            );
        }
        let metrics = Arc::new(WebMetrics::new("DAV", DAV_UNAVAILABLE.code));
        Some(Self {
            host: host.to_ascii_lowercase(),
            door: Door {
                logins,
                protocol: AppProtocol::Dav,
                permissions: services.iter().map(|service| service.permission).collect(),
                limits: Arc::new(AccountLimits::new(
                    section.concurrent_requests_per_account,
                    section.requests_per_minute_per_account,
                )),
                metrics: metrics.clone(),
            },
            budget,
            limits: DavLimits::default(),
            services: services.into_iter().map(Arc::new).collect(),
            sync_prefix: format!("https://{host}/ns/sync/"),
            capabilities: HeaderValue::from_str(&capabilities).ok()?,
            metrics,
            imports: ImportQueue::default(),
            feeds: FeedLimits::default(),
        })
    }

    /// Nom servi, en minuscules.
    pub(crate) fn host(&self) -> &str {
        &self.host
    }

    /// Mesures.
    pub(crate) fn snapshot(&self) -> BTreeMap<String, u64> {
        self.metrics.snapshot()
    }

    /// Réponse à une requête en HTTPS pour ce site. `authority` : nom demandé, avec son port.
    pub(crate) async fn respond(
        self: Arc<Self>,
        request: Request,
        authority: &str,
        link: &Link,
    ) -> Response {
        let mut record = Record::new(self.metrics.clone(), request.method());
        if is_well_known(request.uri().path()) {
            record.route = "well_known";
            return finish(moved(&format!("/{ROOT}/")), record);
        }
        if request.uri().path().starts_with(feeds::PUBLIC) {
            return self.feed(request, link, record).await;
        }
        if request.method() == Method::OPTIONS {
            let mut response = StatusCode::OK.into_response();
            let headers = response.headers_mut();
            headers.insert("dav", self.capabilities.clone());
            headers.insert(header::ALLOW, HeaderValue::from_static(METHODS));
            return finish(response, record);
        }
        if let Some(calendar) = feeds::requested(&request) {
            return self
                .create_feed(request, &calendar, authority, link, record)
                .await;
        }
        if request.uri().path().starts_with(import::API) {
            return self.import(request, link, record).await;
        }
        let (session, guard) = match self.door.admit(request.headers(), link).await {
            Ok(admitted) => admitted,
            Err(refused) => return refuse(refused.into(), record),
        };
        let path = match request.uri().query() {
            None => ResourcePath::parse(request.uri().path()).ok(),
            Some(_) => None,
        };
        let permissions = &session.session().permissions;
        let services = self.services.iter();
        let services =
            services.filter(|service| permissions.iter().any(|p| p == service.permission));
        let services = services.cloned().collect();
        let Some((path, site)) = path.zip(Site::new(session, services)) else {
            return refuse(DavError::NotFound, record);
        };
        let route = site.route(&path);
        let method = DavMethod::parse(request.method().as_str());
        let answered = self.answer(request, method, authority, &path, site, &mut record);
        match answered.await {
            Ok((reply, memory)) => {
                if reply.status != StatusCode::NOT_FOUND {
                    record.route = route;
                }
                let sent = Sent {
                    memory,
                    guard,
                    record,
                    answers: &link.answers,
                };
                self.reply(reply, method, sent).await
            }
            Err(error) => {
                record.route = route;
                refuse(error, record)
            }
        }
    }

    /// Lit la requête, puis l'exécute.
    async fn answer(
        &self,
        request: Request,
        method: DavMethod,
        authority: &str,
        path: &ResourcePath,
        site: Site,
        record: &mut Record,
    ) -> Result<(DavReply, RequestMemory), DavError> {
        let headers = dav_headers(request.headers(), authority)?;
        let (call, mut memory) = self.read(request, method, &headers, record).await?;
        let context = DavContext {
            principal: site.principal.clone(),
            principals: site.principals.clone(),
            authority: authority.to_string(),
            sync_prefix: self.sync_prefix.clone(),
        };
        let refusal = site.refusal.clone();
        let engine = DavEngine::new(Arc::new(site), context);
        let reply = engine.answer(path, &headers, call, &mut memory).await;
        let reply = reply.map_err(|failure| match refusal.get() {
            Some(LoginRefusal::Full) => self.door.full().into(),
            _ => self.failed(failure),
        });
        Ok((reply?, memory))
    }

    /// Le magasin a déjà écrit son échec au journal.
    fn failed(&self, failure: DavFailure) -> DavError {
        if failure == DavFailure::Memory {
            self.metrics.count("limited.memory", 1);
        }
        DavError::Unavailable
    }

    /// Réponse HTTP du moteur.
    async fn reply(&self, reply: DavReply, method: DavMethod, sent: Sent<'_>) -> Response {
        let mut record = sent.record;
        // Statuts choisis par le moteur, tous valides
        let status = StatusCode::from_u16(reply.status);
        let status = status.unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
        record.status = status.as_u16();
        let mut response = Response::new(Body::empty());
        *response.status_mut() = status;
        let headers = response.headers_mut();
        for (name, value) in reply.headers {
            match HeaderValue::from_str(&value) {
                Ok(value) => {
                    headers.insert(name, value);
                }
                Err(_) => tracing::warn!(name, "DAV : en-tête illisible non rendu"),
            }
        }
        // Une adresse illisible, refusée avant le moteur, rend la même réponse qu'une absente
        if method == DavMethod::Propfind && status != StatusCode::NOT_FOUND {
            headers.insert("dav", self.capabilities.clone());
        }
        // Donné par le moteur : texte d'un objet ou export d'un agenda
        if headers.contains_key(header::CONTENT_TYPE) {
            // Texte d'une personne : jamais interprété par un navigateur ni gardé par un relais
            let nosniff = HeaderValue::from_static("nosniff");
            headers.insert(header::X_CONTENT_TYPE_OPTIONS, nosniff);
            let private = HeaderValue::from_static("private, no-cache");
            headers.insert(header::CACHE_CONTROL, private);
        } else if matches!(reply.body, DavBody::Document(_) | DavBody::Listing(_)) {
            headers.insert(header::CONTENT_TYPE, HeaderValue::from_static(XML_CONTENT));
        }
        let body = match reply.body {
            DavBody::Empty => return response,
            DavBody::Length(length) => {
                headers.insert(header::CONTENT_LENGTH, HeaderValue::from(length));
                return response;
            }
            DavBody::Content(bytes) => Bytes::from(bytes),
            DavBody::Document(text) => Bytes::from(text),
            DavBody::Listing(listing) => {
                let (memory, guard) = (sent.memory, sent.guard);
                return match body::respond(*listing, memory, guard, record, sent.answers).await {
                    Ok((body, _record)) => {
                        *response.body_mut() = body;
                        response
                    }
                    Err((failure, record)) => refuse(self.failed(failure), record),
                };
            }
        };
        if body.len() > CHUNK {
            headers.insert(header::CONTENT_LENGTH, HeaderValue::from(body.len()));
            *response.body_mut() = whole(body, sent.memory, sent.guard, record, sent.answers);
            return response;
        }
        record.sent = body.len() as u64;
        *response.body_mut() = Body::from(body);
        response
    }

    /// Lit le corps, puis l'analyse, hors de la boucle asynchrone s'il est long.
    async fn read(
        &self,
        request: Request,
        method: DavMethod,
        headers: &DavHeaders,
        record: &mut Record,
    ) -> Result<(DavCall, RequestMemory), DavError> {
        let received = body::receive(request, method, &self.budget, &self.limits).await;
        if matches!(received, Err(DavError::Unavailable)) {
            self.metrics.count("limited.memory", 1);
        }
        let (bytes, memory) = received?;
        record.received = bytes.len() as u64;
        if bytes.len() <= CHUNK || !method.has_document() {
            return Ok((method.read(headers, bytes, &self.limits)?, memory));
        }
        let (headers, limits) = (headers.clone(), self.limits.clone());
        // La réservation suit la lecture : une requête abandonnée la garde jusqu'à sa fin
        tokio::task::spawn_blocking(move || Ok((method.read(&headers, bytes, &limits)?, memory)))
            .await
            .unwrap_or_else(|error| {
                tracing::error!(%error, "DAV : lecture d'une requête interrompue");
                Err(DavError::Unavailable)
            })
    }
}

/// Ce qui accompagne une réponse jusqu'à sa fin.
struct Sent<'a> {
    memory: RequestMemory,
    guard: AccountGuard,
    record: Record,
    answers: &'a Answers,
}

/// Adresse HTTP en clair : `/.well-known` renvoie vers HTTPS ; tout le reste est refusé, sans
/// jamais demander un mot de passe.
pub(crate) fn redirect(site: &DavSite, path: &str) -> Response {
    if is_well_known(path) {
        moved(&format!("https://{}/{ROOT}/", site.host))
    } else {
        StatusCode::FORBIDDEN.into_response()
    }
}

/// Adresses de découverte (RFC 6764 §5).
fn is_well_known(path: &str) -> bool {
    matches!(
        path.trim_end_matches('/'),
        "/.well-known/caldav" | "/.well-known/carddav"
    )
}

fn moved(location: &str) -> Response {
    match HeaderValue::from_str(location) {
        Ok(location) => (
            StatusCode::MOVED_PERMANENTLY,
            [(header::LOCATION, location)],
            Body::empty(),
        )
            .into_response(),
        // `dav.host` est contrôlé au démarrage
        Err(_) => StatusCode::NOT_FOUND.into_response(),
    }
}

fn refuse(error: DavError, mut record: Record) -> Response {
    record.code = error.info().map(|info| info.code);
    finish(error.into_response(), record)
}

/// Réponse courte : comptée tout de suite.
fn finish(response: Response, mut record: Record) -> Response {
    record.status = response.status().as_u16();
    response
}

fn dav_headers(headers: &HeaderMap, authority: &str) -> Result<DavHeaders, DavError> {
    let read = headers
        .iter()
        .map(|(name, value)| (name.as_str(), value.as_bytes()));
    Ok(DavHeaders::read(read, authority)?)
}
