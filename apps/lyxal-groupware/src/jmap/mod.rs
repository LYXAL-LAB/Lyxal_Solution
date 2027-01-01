// SPDX-License-Identifier: AGPL-3.0-only

//! JMAP de l'hôte (README, §4 terdecies) : le courrier, les contacts et les agendas, sur l'écoute
//! HTTPS `super::net::https`, pour le seul nom `jmap.host`. HTTP et WebSocket seulement ; les
//! méthodes sont dans `lyxal_mail::jmap`, `lyxal_contacts::jmap` et
//! `lyxal_calendar::jmap`.
//!
//! | Adresse | Rôle |
//! | :--- | :--- |
//! | `GET /.well-known/jmap` | objet session |
//! | `POST /jmap/api` | requête |
//! | `POST /jmap/upload/<compte>/` | fichier téléversé |
//! | `GET /jmap/download/<compte>/<contenu>/<nom>?type=` | contenu |
//! | `GET /jmap/eventsource/?types=&closeafter=&ping=` | changements ([`event_source`]) |
//! | `GET /jmap/ws/` | WebSocket ([`web_socket`]) |
//!
//! Connexion, limites et mémoire : `crate::web`. Un contenu téléchargé vient d'inconnus : il est
//! toujours une pièce jointe, d'un type que le navigateur ne devine pas, dans un bac à sable.

mod error;
mod event_source;
mod push;
mod web_socket;

use crate::calendar::CalendarHost;
use crate::config::JmapSection;
use crate::contacts::ContactsHost;
use crate::error::JMAP_UNAVAILABLE;
use crate::login::{AppLogins, UserSession};
use crate::web::body::{self, whole, Cut, Reception, BODY_TIMEOUT, CHUNK};
use crate::web::metrics::{Record, WebMetrics};
use crate::web::{Door, Link};
use axum::body::{Body, Bytes};
use axum::extract::Request;
use axum::http::{header, HeaderMap, HeaderName, HeaderValue, Method, StatusCode};
use axum::response::{IntoResponse, Response};
use error::JmapError;
use futures::StreamExt;
use lyxal_auth::services::AppProtocol;
use lyxal_calendar::jmap::CalendarJmap;
use lyxal_contacts::jmap::ContactsJmap;
use lyxal_jmap::error::RequestError;
use lyxal_jmap::request::{CoreLimits, Request as JmapRequest};
use lyxal_jmap::service::{
    request_weight, Download, JmapServer, JmapService, JmapUrls, Login, Meter,
};
use lyxal_mail::changes::ChangeHub;
use lyxal_mail::jmap::{MailJmap, MailParts};
use lyxal_mail::net::{AccountGuard, AccountLimits, MemoryBudget, MemoryClass, MemoryReservation};
use push::{Kind, Push};
use serde::Serialize;
use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::Duration;
use tokio::time::Instant;

const WELL_KNOWN: &str = "/.well-known/jmap";
const API: &str = "/jmap/api";
const DOWNLOAD: &str = "/jmap/download/";
const UPLOAD: &str = "/jmap/upload/";
const EVENT_SOURCE: &str = "/jmap/eventsource/";
const WEB_SOCKET: &str = "/jmap/ws/";
/// Un téléversement est coupé sans octet pendant ce temps…
const UPLOAD_IDLE: Duration = Duration::from_secs(30);
/// … et après ce temps en tout.
const UPLOAD_TIMEOUT: Duration = Duration::from_secs(600);
/// Attente demandée quand le compte a tous ses téléversements en cours.
const RETRY_UPLOAD: Duration = Duration::from_secs(5);
/// Mémoire d'un contenu remis en flux : morceaux déchiffrés et décodés en attente.
const STREAM_BYTES: u64 = 256 * 1024;
/// Nom de fichier proposé au plus, en octets.
const MAX_FILE_NAME: usize = 255;

/// Vrai si JMAP répond à cette adresse ; toute autre d'un nom commun est à DAV.
pub(crate) fn serves(path: &str) -> bool {
    path == WELL_KNOWN || path.starts_with("/jmap/")
}

/// Site JMAP du nœud.
pub(crate) struct JmapSite {
    host: String,
    door: Door,
    budget: MemoryBudget,
    max_response_bytes: u64,
    server: Arc<JmapServer>,
    mail: MailJmap,
    contacts: Option<ContactsJmap>,
    calendars: Option<CalendarJmap>,
    /// Places de téléversement de chaque compte.
    uploads: Arc<AccountLimits>,
    push: Push,
    metrics: Arc<WebMetrics>,
}

/// Services servis en plus du courrier, si `[jmap]` les ouvre.
pub(crate) struct OtherServices {
    pub(crate) contacts: Option<ContactsHost>,
    pub(crate) calendars: Option<CalendarHost>,
}

/// Ce qui est servi à une adresse.
enum Route<'a> {
    Session,
    Api,
    EventSource,
    WebSocket,
    Upload {
        account: &'a str,
    },
    Download {
        account: &'a str,
        blob: &'a str,
        name: &'a str,
    },
}

impl<'a> Route<'a> {
    fn of(path: &'a str) -> Option<Self> {
        if let Some(rest) = path.strip_prefix(DOWNLOAD) {
            let mut segments = rest.splitn(3, '/');
            let (account, blob) = (segments.next()?, segments.next()?);
            let name = segments.next().filter(|name| !name.contains('/'))?;
            return Some(Self::Download {
                account,
                blob,
                name,
            });
        }
        if let Some(rest) = path.strip_prefix(UPLOAD) {
            let account = rest.strip_suffix('/')?;
            return (!account.is_empty() && !account.contains('/'))
                .then_some(Self::Upload { account });
        }
        match path {
            WELL_KNOWN => Some(Self::Session),
            API => Some(Self::Api),
            EVENT_SOURCE => Some(Self::EventSource),
            WEB_SOCKET => Some(Self::WebSocket),
            _ => None,
        }
    }

    fn name(&self) -> &'static str {
        match self {
            Self::Session => "session",
            Self::Api => "api",
            Self::EventSource => "eventsource",
            Self::WebSocket => "websocket",
            Self::Upload { .. } => "upload",
            Self::Download { .. } => "download",
        }
    }

    fn method(&self) -> Method {
        match self {
            Self::Api | Self::Upload { .. } => Method::POST,
            Self::Session | Self::EventSource | Self::WebSocket | Self::Download { .. } => {
                Method::GET
            }
        }
    }
}

/// Réponse choisie, avant son envoi.
struct Reply {
    headers: HeaderMap,
    content: Content,
}

enum Content {
    /// Texte entier, et la mémoire qui le compte.
    Text(Bytes, Meter),
    Blob(Bytes, Download),
}

impl JmapSite {
    /// Site de la section `[jmap]`.
    pub(crate) fn new(
        section: &JmapSection,
        host: &str,
        logins: AppLogins,
        budget: MemoryBudget,
        parts: MailParts,
        others: OtherServices,
        hub: ChangeHub,
    ) -> Self {
        let host = host.to_ascii_lowercase();
        let limits = CoreLimits {
            max_concurrent_requests: section.concurrent_requests_per_account.into(),
            ..CoreLimits::default()
        };
        let mail = MailJmap::new(parts, budget.clone(), limits);
        let base = format!("https://{host}");
        let urls = JmapUrls {
            api: format!("{base}{API}"),
            download: format!("{base}{DOWNLOAD}{{accountId}}/{{blobId}}/{{name}}?type={{type}}"),
            upload: format!("{base}{UPLOAD}{{accountId}}/"),
            event_source: format!(
                "{base}{EVENT_SOURCE}?types={{types}}&closeafter={{closeafter}}&ping={{ping}}"
            ),
            web_socket: format!("wss://{host}{WEB_SOCKET}"),
        };
        let OtherServices {
            contacts,
            calendars,
        } = others;
        let contacts = contacts.map(|host| ContactsJmap::new(host.store, host.bodies, limits));
        let calendars = calendars.map(|host| CalendarJmap::new(host.store, host.bodies, limits));
        // Le courrier d'abord : il donne son identifiant au compte personnel
        let mut services: Vec<Arc<dyn JmapService>> = vec![Arc::new(mail.clone())];
        if let Some(contacts) = &contacts {
            services.push(Arc::new(contacts.clone()));
        }
        if let Some(calendars) = &calendars {
            services.push(Arc::new(calendars.clone()));
        }
        let server = JmapServer::new(services, limits, urls);
        let metrics = Arc::new(WebMetrics::new("JMAP", JMAP_UNAVAILABLE.code));
        Self {
            push: Push::new(section, hub, budget.clone(), metrics.clone()),
            host,
            door: Door {
                logins,
                protocol: AppProtocol::Jmap,
                permissions: server.permissions(),
                limits: Arc::new(AccountLimits::new(
                    section.concurrent_requests_per_account,
                    section.requests_per_minute_per_account,
                )),
                metrics: metrics.clone(),
            },
            budget,
            max_response_bytes: section.max_response_bytes,
            server: Arc::new(server),
            mail,
            contacts,
            calendars,
            // La cadence est celle des requêtes, comptée à l'entrée
            uploads: Arc::new(AccountLimits::new(
                u32::try_from(limits.max_concurrent_upload).unwrap_or(u32::MAX),
                u32::MAX,
            )),
            metrics,
        }
    }

    /// Nom servi, en minuscules.
    pub(crate) fn host(&self) -> &str {
        &self.host
    }

    /// Mesures.
    pub(crate) fn snapshot(&self) -> BTreeMap<String, u64> {
        let mut values = self.metrics.snapshot();
        values.extend(self.mail.snapshot());
        values.extend(self.contacts.iter().flat_map(ContactsJmap::snapshot));
        values.extend(self.calendars.iter().flat_map(CalendarJmap::snapshot));
        values.extend(self.push.hub.snapshot());
        values.insert("push.open".into(), self.push.open().into());
        values
    }

    /// Réponse à une requête en HTTPS pour ce site.
    pub(crate) async fn respond(self: &Arc<Self>, request: Request, link: &Link) -> Response {
        let mut record = Record::new(self.metrics.clone(), request.method());
        let path = request.uri().path().to_owned();
        let Some(route) = Route::of(&path) else {
            return refuse(JmapError::NotFound, record);
        };
        record.route = route.name();
        if request.method() != route.method() {
            return refuse(JmapError::Method(route.method()), record);
        }
        match route {
            Route::EventSource => return self.event_source(request, link, record).await,
            Route::WebSocket => return self.web_socket(request, link, record).await,
            _ => {}
        }
        let (parts, body) = request.into_parts();
        let (session, mut guard) = match self.door.admit(&parts.headers, link).await {
            Ok(admitted) => admitted,
            Err(refused) => return refuse(refused.into(), record),
        };
        // Un téléversement prend une place à part, et rend celle des requêtes
        if matches!(route, Route::Upload { .. }) {
            let Some(place) = self.uploads.acquire(guard.account()) else {
                self.metrics.count("limited.concurrent", 1);
                return refuse(JmapError::ConcurrentUpload(RETRY_UPLOAD), record);
            };
            // L'affectation libère la place des requêtes
            guard = place;
        }
        let request = Request::from_parts(parts, body);
        let answered = self.answer(&route, request, session, link, &mut record);
        match answered.await {
            Ok(reply) => send(reply, guard, record, link),
            Err(error) => {
                if matches!(error, JmapError::Unavailable) {
                    self.metrics.count("unavailable", 1);
                }
                refuse(error, record)
            }
        }
    }

    async fn event_source(&self, request: Request, link: &Link, mut record: Record) -> Response {
        let (parts, _) = request.into_parts();
        let parameters = match event_source::parameters(&parts.uri) {
            Ok(parameters) => parameters,
            Err(error) => return refuse(error, record),
        };
        let headers = &parts.headers;
        match self.follow(Kind::EventSource, headers, link).await {
            Ok(opened) => {
                record.status = StatusCode::OK.as_u16();
                let (first, rest, guard) =
                    self.events(opened, parameters, headers, link.close.clone());
                let body = body::stream(first, rest, None, guard, record, &link.answers);
                let mut response = Response::new(body);
                let headers = response.headers_mut();
                let kind = HeaderValue::from_static("text/event-stream");
                headers.insert(header::CONTENT_TYPE, kind);
                headers.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
                response
            }
            Err(error) => refuse(error, record),
        }
    }

    async fn web_socket(
        self: &Arc<Self>,
        mut request: Request,
        link: &Link,
        mut record: Record,
    ) -> Response {
        let response = match web_socket::handshake(&request) {
            Ok(response) => response,
            Err(error) => return refuse(error, record),
        };
        let upgrade = hyper::upgrade::on(&mut request);
        let (parts, _) = request.into_parts();
        match self.follow(Kind::WebSocket, &parts.headers, link).await {
            Ok(opened) => {
                record.status = response.status().as_u16();
                let socket = web_socket::run(self.clone(), opened, upgrade, link.clone(), record);
                link.upgraded.set(Box::pin(socket));
                response
            }
            Err(error) => refuse(error, record),
        }
    }

    async fn answer(
        &self,
        route: &Route<'_>,
        request: Request,
        mut session: UserSession,
        link: &Link,
        record: &mut Record,
    ) -> Result<Reply, JmapError> {
        let client = session.client().await;
        let login = Login {
            client: client.map_err(|refusal| self.door.refused(refusal, link))?,
            credential: session.app_password().clone(),
        };
        let reservation = self
            .budget
            .reservation(MemoryClass::Read, self.max_response_bytes);
        match route {
            Route::Session => {
                let mut meter = Meter::new(reservation);
                let opened = self.server.open(login).await?;
                let text = serde_json::to_vec(opened.session()).map_err(|_| JmapError::Failed)?;
                meter.take(text.len() as u64)?;
                let mut headers = json();
                let none = HeaderValue::from_static("no-cache, no-store, must-revalidate");
                headers.insert(header::CACHE_CONTROL, none);
                Ok(Reply {
                    headers,
                    content: Content::Text(text.into(), meter),
                })
            }
            Route::Api => {
                let (request, mut meter) = self.read(request, reservation, record).await?;
                let opened = self.server.open(login).await?;
                let text = self.server.run(&opened, request, &mut meter).await?;
                Ok(Reply {
                    headers: json(),
                    content: Content::Text(text.into(), meter),
                })
            }
            // Servies avant d'arriver ici
            Route::EventSource | Route::WebSocket => Err(JmapError::Failed),
            Route::Upload { account } => self.upload(login, account, request, record).await,
            Route::Download {
                account,
                blob,
                name,
            } => {
                let asked = query_value(request.uri().query().unwrap_or_default(), "type");
                let headers = download_headers(name, asked.as_deref());
                self.download(login, account, blob, Meter::new(reservation), headers)
                    .await
            }
        }
    }

    /// Range un fichier au fur et à mesure de sa réception ; coupé, il n'en reste rien.
    async fn upload(
        &self,
        login: Login,
        account: &str,
        request: Request,
        record: &mut Record,
    ) -> Result<Reply, JmapError> {
        let (parts, body) = request.into_parts();
        let header = |name: HeaderName| parts.headers.get(name)?.to_str().ok();
        let media_type = header(header::CONTENT_TYPE)
            .and_then(|text| text.split(';').next())
            .map(|media| media.trim().to_ascii_lowercase())
            .filter(|media| is_media_type(media));
        let size = header(header::CONTENT_LENGTH).and_then(|text| text.parse().ok());
        let reception = Arc::new(Reception::default());
        let content = reception.stream(body, UPLOAD_IDLE, Instant::now() + UPLOAD_TIMEOUT);
        let stored = self.mail.upload(login, account, media_type, size, content);
        let stored = stored.await;
        record.received = reception.received();
        if let Some(cut) = reception.failure() {
            return Err(cut.into());
        }
        let text = serde_json::to_vec(&stored?).map_err(|_| JmapError::Failed)?;
        let mut meter = Meter::new(self.budget.reservation(MemoryClass::Read, 64 * 1024));
        meter.take(text.len() as u64)?;
        Ok(Reply {
            headers: json(),
            content: Content::Text(text.into(), meter),
        })
    }

    /// Lit le corps d'une requête, puis l'analyse, hors de la boucle asynchrone s'il est long.
    async fn read(
        &self,
        request: Request,
        mut reservation: MemoryReservation,
        record: &mut Record,
    ) -> Result<(JmapRequest, Meter), JmapError> {
        if !is_json(request.headers()) {
            return Err(RequestError::NotJson.into());
        }
        let max = self.server.limits().max_size_request;
        let bytes = body::receive(
            request,
            max,
            BODY_TIMEOUT,
            |length| length,
            &mut reservation,
        )
        .await?;
        record.received = bytes.len() as u64;
        self.parse(bytes, reservation, |server, bytes| Ok(server.parse(bytes)?))
            .await
    }

    /// Analyse un texte reçu, compté par `reservation`, dans la même borne ; hors de la boucle
    /// asynchrone s'il est long.
    async fn parse<T: Send + 'static>(
        &self,
        bytes: Vec<u8>,
        reservation: MemoryReservation,
        parse: impl FnOnce(&JmapServer, &[u8]) -> Result<T, JmapError> + Send + 'static,
    ) -> Result<(T, Meter), JmapError> {
        let mut meter = Meter::new(reservation);
        let received = meter.used();
        let server = self.server.clone();
        let long = bytes.len() > CHUNK;
        let read = move || {
            let weight = request_weight(&bytes);
            if meter.used().saturating_add(weight) > meter.limit() {
                return Err(RequestError::Limit("maxSizeRequest").into());
            }
            meter.take(weight)?;
            let request = parse(&server, &bytes)?;
            drop(bytes);
            meter.release_to(meter.used().saturating_sub(received).max(1));
            Ok((request, meter))
        };
        if !long {
            return read();
        }
        // La réservation suit la lecture : une requête abandonnée la garde jusqu'à sa fin
        tokio::task::spawn_blocking(read)
            .await
            .unwrap_or_else(|error| {
                tracing::error!(%error, "JMAP : lecture d'une requête interrompue");
                Err(JmapError::Failed)
            })
    }

    /// Ouvre un contenu et lit son premier morceau : un échec a encore un statut.
    async fn download(
        &self,
        login: Login,
        account: &str,
        blob: &str,
        mut meter: Meter,
        mut headers: HeaderMap,
    ) -> Result<Reply, JmapError> {
        meter.take(STREAM_BYTES)?;
        let opened = self.server.open(login).await?;
        let found = self.server.download(&opened, account, blob, meter).await?;
        let mut found = found.ok_or(JmapError::NotFound)?;
        let first = match found.content.next().await {
            Some(Ok(first)) => first,
            None if found.size == 0 => Bytes::new(),
            Some(Err(_)) | None => return Err(JmapError::Unavailable),
        };
        headers.insert(header::CONTENT_LENGTH, HeaderValue::from(found.size));
        Ok(Reply {
            headers,
            content: Content::Blob(first, found),
        })
    }
}

fn send(reply: Reply, guard: AccountGuard, mut record: Record, link: &Link) -> Response {
    record.status = StatusCode::OK.as_u16();
    let mut response = Response::new(Body::empty());
    *response.headers_mut() = reply.headers;
    *response.body_mut() = match reply.content {
        Content::Text(text, _) if text.len() <= CHUNK => {
            record.sent = text.len() as u64;
            Body::from(text)
        }
        Content::Text(text, meter) => {
            let length = HeaderValue::from(text.len());
            response
                .headers_mut()
                .insert(header::CONTENT_LENGTH, length);
            let memory = meter.into_reservation();
            whole(text, memory, guard, record, &link.answers)
        }
        Content::Blob(_, blob) if blob.size == 0 => Body::empty(),
        Content::Blob(first, blob) => {
            let rest = blob.content.map(|chunk| {
                // Segment altéré ou fichier perdu : la réponse est coupée, jamais finie
                chunk.map_err(|_| {
                    tracing::error!("JMAP : téléchargement interrompu");
                    Cut::Failed
                })
            });
            let (rest, size) = (rest.boxed(), Some(blob.size));
            body::stream(first, rest, size, guard, record, &link.answers)
        }
    };
    response
}

fn refuse(error: JmapError, mut record: Record) -> Response {
    record.code = error.info().map(|info| info.code);
    let response = error.into_response();
    record.status = response.status().as_u16();
    response
}

fn json() -> HeaderMap {
    HeaderMap::from_iter([
        (
            header::CONTENT_TYPE,
            HeaderValue::from_static("application/json"),
        ),
        (header::CACHE_CONTROL, HeaderValue::from_static("no-store")),
        (
            header::X_CONTENT_TYPE_OPTIONS,
            HeaderValue::from_static("nosniff"),
        ),
    ])
}

fn is_json(headers: &HeaderMap) -> bool {
    headers
        .get(header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok()?.split(';').next())
        .is_some_and(|media| media.trim().eq_ignore_ascii_case("application/json"))
}

/// En-têtes d'un contenu : jamais affiché ni exécuté par un navigateur.
fn download_headers(name: &str, asked: Option<&str>) -> HeaderMap {
    let media = asked
        .filter(|asked| is_media_type(asked))
        .and_then(|asked| HeaderValue::from_str(asked).ok())
        .unwrap_or(HeaderValue::from_static("application/octet-stream"));
    let disposition = format!("attachment; filename*=UTF-8''{}", file_name(name));
    let disposition =
        HeaderValue::from_str(&disposition).unwrap_or(HeaderValue::from_static("attachment"));
    let fixed = [
        (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
        (
            header::CONTENT_SECURITY_POLICY,
            "default-src 'none'; sandbox",
        ),
        (
            HeaderName::from_static("cross-origin-resource-policy"),
            "same-origin",
        ),
        // Un contenu ne change jamais (RFC 8620 §6.2)
        (
            header::CACHE_CONTROL,
            "private, immutable, max-age=31536000",
        ),
    ];
    let mut headers =
        HeaderMap::from_iter(fixed.map(|(name, value)| (name, HeaderValue::from_static(value))));
    headers.insert(header::CONTENT_TYPE, media);
    headers.insert(header::CONTENT_DISPOSITION, disposition);
    headers
}

/// `type/sous-type`, sans paramètre.
fn is_media_type(text: &str) -> bool {
    let token = |text: &str| {
        let known = |byte: u8| byte.is_ascii_alphanumeric() || b"!#$&-^_.+".contains(&byte);
        !text.is_empty() && text.bytes().all(known)
    };
    text.len() <= 127
        && text
            .split_once('/')
            .is_some_and(|(kind, subtype)| token(kind) && token(subtype))
}

/// Nom de fichier d'une adresse, réécrit pour `filename*` (RFC 8187) : ni chemin, ni caractère de
/// contrôle.
fn file_name(segment: &str) -> String {
    let decoded = percent_decoded(segment);
    let mut name = String::new();
    for character in String::from_utf8_lossy(&decoded).chars() {
        if character.is_control() || matches!(character, '/' | '\\') {
            continue;
        }
        if name.len() + character.len_utf8() > MAX_FILE_NAME {
            break;
        }
        name.push(character);
    }
    name.bytes().fold(String::new(), |mut written, byte| {
        if byte.is_ascii_alphanumeric() || b"-._~".contains(&byte) {
            written.push(char::from(byte));
        } else {
            written.push_str(&format!("%{byte:02X}"));
        }
        written
    })
}

/// Valeur décodée du paramètre `name`.
fn query_value(query: &str, name: &str) -> Option<String> {
    let value = query
        .split('&')
        .filter_map(|pair| pair.split_once('='))
        .find_map(|(key, value)| (key == name).then_some(value))?;
    String::from_utf8(percent_decoded(value)).ok()
}

fn percent_decoded(text: &str) -> Vec<u8> {
    let bytes = text.as_bytes();
    let mut decoded = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while let Some(byte) = bytes.get(index) {
        let hex = text
            .get(index + 1..index + 3)
            .filter(|_| *byte == b'%')
            .and_then(|hex| u8::from_str_radix(hex, 16).ok());
        decoded.push(hex.unwrap_or(*byte));
        index += if hex.is_some() { 3 } else { 1 };
    }
    decoded
}

/// Document d'erreur (RFC 7807).
fn problem(status: StatusCode, document: &impl Serialize) -> Response {
    let mut response = status.into_response();
    match serde_json::to_vec(document) {
        Ok(text) => {
            let kind = HeaderValue::from_static("application/problem+json");
            let headers = response.headers_mut();
            headers.insert(header::CONTENT_TYPE, kind);
            headers.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
            *response.body_mut() = Body::from(text);
        }
        // Le statut suffit
        Err(error) => tracing::warn!(%error, "JMAP : document d'erreur non écrit"),
    }
    response
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn each_address_has_its_route() {
        for (path, name) in [
            ("/.well-known/jmap", Some("session")),
            ("/jmap/api", Some("api")),
            ("/jmap/download/a/b/c.txt", Some("download")),
            ("/jmap/download/a/b", None),
            ("/jmap/download/a/b/c/d", None),
            ("/jmap/api/", None),
            ("/jmap/upload/a/", Some("upload")),
            ("/jmap/upload/a", None),
            ("/jmap/upload/a/b/", None),
            ("/jmap/upload//", None),
            ("/jmap/eventsource/", Some("eventsource")),
            ("/jmap/ws/", Some("websocket")),
            ("/jmap/ws", None),
        ] {
            assert_eq!(Route::of(path).map(|route| route.name()), name, "{path}");
            assert!(serves(path));
        }
        assert!(!serves("/dav/") && !serves("/jmapx"));
    }

    #[test]
    fn a_download_is_never_shown_by_a_browser() {
        let value = |headers: &HeaderMap, name: &str| {
            headers.get(name).unwrap().to_str().unwrap().to_string()
        };
        let headers = download_headers("l%27%C3%A9t%C3%A9%2F..%5C%0D%0Aa.html", Some("text/html"));
        assert_eq!(value(&headers, "content-type"), "text/html");
        assert_eq!(
            value(&headers, "content-disposition"),
            "attachment; filename*=UTF-8''l%27%C3%A9t%C3%A9..a.html"
        );
        assert_eq!(value(&headers, "x-content-type-options"), "nosniff");
        assert!(value(&headers, "content-security-policy").contains("sandbox"));
        for wrong in ["", "text", "a/b;c=d", "a/b\r\nx: y", "a/b/c", "é/b"] {
            let headers = download_headers("%", Some(wrong));
            assert_eq!(
                value(&headers, "content-type"),
                "application/octet-stream",
                "{wrong}"
            );
        }
        assert_eq!(file_name(&"é".repeat(300)).len(), 127 * 6);
        assert_eq!(
            query_value("a=b&type=text%2Fplain", "type").unwrap(),
            "text/plain"
        );
        assert_eq!(percent_decoded("%C3%A9%zz%é%"), "é%zz%é%".as_bytes());
    }
}
