// SPDX-License-Identifier: AGPL-3.0-only

//! DAV de l'hôte (README, §4 duodecies) : agendas et contacts sur l'écoute HTTPS
//! `super::net::https`, pour le seul nom `dav.host`.
//!
//! Une requête est connectée par un mot de passe d'application (`crate::login`, protocole `dav`),
//! comptée dans les limites de son compte, puis lue dans le budget mémoire du nœud. Les services
//! ([`DavService`]) sont inscrits au démarrage ; sans aucun, personne ne peut se connecter.
//!
//! **Connexion refusée** : mot de passe faux, compte inconnu, protocole ou droit manquant et
//! adresse verrouillée rendent la même réponse, et la connexion est fermée ensuite. Un nouvel
//! essai coûte donc une connexion, comptée par les limites par réseau de l'hôte, comme en IMAP.
//! La raison ne va qu'aux mesures.

mod body;
mod error;
mod import;
mod metrics;
mod site;

#[cfg(test)]
#[allow(dead_code, clippy::unwrap_used)]
#[path = "../../../../crates/lyxal_dav/tests/support/memory_store.rs"]
mod memory_store;

use crate::config::DavSection;
use crate::login::{AppLogins, UserSession};
use axum::body::{Body, Bytes};
use axum::extract::Request;
use axum::http::{header, HeaderMap, HeaderValue, Method, StatusCode};
use axum::response::{IntoResponse, Response};
use base64::engine::general_purpose::STANDARD;
use base64::Engine;
pub(crate) use body::Answers;
use body::{RequestMemory, CHUNK};
use error::DavError;
use import::ImportQueue;
pub(crate) use import::ImportWorker;
pub use import::{ImportEnd, ImportOwner, Importer, PendingImport};
use lyxal_auth::models::ClientInfo;
use lyxal_auth::services::{AppPasswordAttempt, AppProtocol};
use lyxal_crypto::{SecretBytes, SecretString};
use lyxal_dav::webdav::{
    DavBody, DavCall, DavContext, DavEngine, DavFailure, DavHeaders, DavLimits, DavMethod,
    DavReply, DavStore, ResourcePath, METHODS,
};
use lyxal_dav::xml::XmlName;
use lyxal_mail::login::LoginRefusal;
use lyxal_mail::net::{AccountGuard, AccountLimits, MemoryBudget};
use lyxal_surreal::{SurrealPool, ToSql};
use metrics::{DavMetrics, Record, Route};
use site::{Site, ROOT};
use std::collections::BTreeMap;
use std::net::IpAddr;
use std::sync::Arc;
use std::time::Duration;
use surrealdb::types::RecordId;
use tokio_util::sync::CancellationToken;

const XML_CONTENT: &str = "application/xml; charset=utf-8";
/// En-tête `Authorization` le plus long : un identifiant de 254 octets et un mot de passe
/// d'application tiennent dans moins.
const MAX_AUTHORIZATION: usize = 2 * 1024;
/// Nom du logiciel gardé au journal de la personne.
const MAX_CLIENT_NAME: usize = 64;
/// Attente demandée quand le compte a déjà toutes ses requêtes en cours.
const RETRY_CONCURRENT: Duration = Duration::from_secs(1);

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

/// Connexion qui porte une requête.
#[derive(Clone)]
pub(crate) struct Link {
    /// Adresse réelle du client.
    pub(crate) remote: IpAddr,
    /// Ferme la connexion après les réponses en cours.
    pub(crate) close: CancellationToken,
    /// Ses réponses longues.
    pub(crate) answers: Answers,
}

/// Site DAV du nœud.
pub(crate) struct DavSite {
    host: String,
    logins: AppLogins,
    budget: MemoryBudget,
    limits: DavLimits,
    accounts: Arc<AccountLimits>,
    services: Vec<Arc<DavService>>,
    /// Début des jetons de synchronisation.
    sync_prefix: String,
    /// En-tête `DAV`.
    capabilities: HeaderValue,
    metrics: Arc<DavMetrics>,
    imports: ImportQueue,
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
        Some(Self {
            host: host.to_ascii_lowercase(),
            logins,
            budget,
            limits: DavLimits::default(),
            accounts: Arc::new(AccountLimits::new(
                section.concurrent_requests_per_account,
                section.requests_per_minute_per_account,
            )),
            services: services.into_iter().map(Arc::new).collect(),
            sync_prefix: format!("https://{host}/ns/sync/"),
            capabilities: HeaderValue::from_str(&capabilities).ok()?,
            metrics: Arc::new(DavMetrics::default()),
            imports: ImportQueue::default(),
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
            record.route = Route::WellKnown;
            return finish(moved(&format!("/{ROOT}/")), record);
        }
        if request.method() == Method::OPTIONS {
            let mut response = StatusCode::OK.into_response();
            let headers = response.headers_mut();
            headers.insert("dav", self.capabilities.clone());
            headers.insert(header::ALLOW, HeaderValue::from_static(METHODS));
            return finish(response, record);
        }
        if request.uri().path().starts_with(import::API) {
            return self.import(request, link, record).await;
        }
        let (session, guard) = match self.admit(request.headers(), link).await {
            Ok(admitted) => admitted,
            Err(error) => return refuse(error, record),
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
        let engine = DavEngine::new(Arc::new(site), context);
        let reply = engine.answer(path, &headers, call, &mut memory).await;
        Ok((reply.map_err(|failure| self.failed(failure))?, memory))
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
            *response.body_mut() = body::whole(body, sent.memory, sent.guard, record, sent.answers);
            return response;
        }
        record.sent = body.len() as u64;
        *response.body_mut() = Body::from(body);
        response
    }

    /// Connexion par le mot de passe d'application de la requête, puis limites du compte.
    async fn admit(
        &self,
        headers: &HeaderMap,
        link: &Link,
    ) -> Result<(UserSession, AccountGuard), DavError> {
        let mut presented = headers.get_all(header::AUTHORIZATION).iter();
        let Some(authorization) = presented.next() else {
            self.metrics.count("logins.missing", 1);
            return Err(DavError::Unauthorized);
        };
        let session = match credentials(authorization).filter(|_| presented.next().is_none()) {
            Some((username, password)) => {
                let permissions: Vec<_> = self.services.iter().map(|s| s.permission).collect();
                let attempt = AppPasswordAttempt {
                    username,
                    password,
                    protocol: AppProtocol::Dav,
                    client: ClientInfo {
                        ip: Some(link.remote.to_string()),
                        user_agent: None,
                    },
                    client_name: client_name(headers),
                    secure: true,
                };
                self.logins.open(attempt, &permissions).await
            }
            None => Err(LoginRefusal::Invalid),
        };
        let session = session.map_err(|refusal| {
            self.metrics.count(
                match refusal {
                    LoginRefusal::Invalid => "logins.invalid",
                    LoginRefusal::Forbidden => "logins.forbidden",
                    LoginRefusal::Locked => "logins.locked",
                    LoginRefusal::Unavailable => "logins.unavailable",
                },
                1,
            );
            if refusal == LoginRefusal::Unavailable {
                return DavError::Unavailable;
            }
            link.close.cancel();
            DavError::Unauthorized
        })?;
        let Some(identity) = session.session().identity.as_ref().map(ToSql::to_sql) else {
            return Err(DavError::NotFound);
        };
        let guard = self.accounts.acquire(&identity).ok_or_else(|| {
            self.metrics.count("limited.concurrent", 1);
            DavError::RateLimited(RETRY_CONCURRENT)
        })?;
        if let Some(delay) = self.accounts.command(&identity) {
            self.metrics.count("limited.requests", 1);
            return Err(DavError::RateLimited(delay));
        }
        self.metrics.count("logins.accepted", 1);
        Ok((session, guard))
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

/// Identifiant et mot de passe d'un en-tête `Basic` (RFC 7617) ; `None` s'il est illisible.
fn credentials(authorization: &HeaderValue) -> Option<(String, SecretString)> {
    let text = authorization.to_str().ok()?;
    let (scheme, encoded) = text.split_once(' ')?;
    if !scheme.eq_ignore_ascii_case("basic") || encoded.len() > MAX_AUTHORIZATION {
        return None;
    }
    let decoded = SecretBytes::new(STANDARD.decode(encoded.trim()).ok()?).ok()?;
    let text = std::str::from_utf8(decoded.expose_secret()).ok()?;
    let (username, password) = text.split_once(':')?;
    Some((
        username.to_string(),
        SecretString::new(password.to_string()).ok()?,
    ))
}

/// Nom du logiciel (`User-Agent`), pour le journal des connexions de la personne.
fn client_name(headers: &HeaderMap) -> Option<String> {
    let name: String = headers
        .get(header::USER_AGENT)?
        .to_str()
        .ok()?
        .chars()
        .take(MAX_CLIENT_NAME)
        .collect();
    let name = name.trim();
    (!name.is_empty()).then(|| name.to_string())
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    fn read(value: &str) -> Option<(String, String)> {
        let (username, password) = credentials(&HeaderValue::from_str(value).unwrap())?;
        Some((username, password.expose_secret().to_string()))
    }

    #[test]
    fn basic_credentials_are_read_or_refused() {
        let encoded = |text: &str| STANDARD.encode(text);
        let ok = Some(("a@b.test".to_string(), "x:y".to_string()));
        assert_eq!(read(&format!("Basic {}", encoded("a@b.test:x:y"))), ok);
        assert_eq!(read(&format!("bAsIc  {}", encoded("a@b.test:x:y"))), ok);
        for value in [
            "Basic".to_string(),
            format!("Basic {}", encoded("a@b.test")),
            "Basic ***".to_string(),
            format!("Bearer {}", encoded("a:b")),
            format!("Basic {}", STANDARD.encode([0xff, b':', b'a'])),
            format!("Basic {}", encoded(&format!("a:{}", "b".repeat(2_000)))),
        ] {
            assert_eq!(read(&value), None, "{value}");
        }
    }

    #[test]
    fn a_client_name_is_short_and_printable() {
        let mut headers = HeaderMap::new();
        assert_eq!(client_name(&headers), None);
        headers.insert(header::USER_AGENT, HeaderValue::from_static(" DAVx5/4.5 "));
        assert_eq!(client_name(&headers).unwrap(), "DAVx5/4.5");
        let long = HeaderValue::from_str(&"a".repeat(200)).unwrap();
        headers.insert(header::USER_AGENT, long);
        assert_eq!(client_name(&headers).unwrap().len(), MAX_CLIENT_NAME);
    }
}
