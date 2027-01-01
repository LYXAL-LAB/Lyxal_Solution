// SPDX-License-Identifier: AGPL-3.0-only

//! Adresses `.ics` secrètes (README, §4 duodecies) : `GET /feeds/<jeton>.ics`, sans connexion, et
//! `POST /api/v1/calendars/<agenda>/feeds`, qui en crée une avec le jeton d'accès (`Bearer`) d'une
//! session de `lyxal-server`. Lister et révoquer sont des fonctions SurrealQL.
//!
//! L'adresse est un secret : ni le journal ni les mesures ne la connaissent, et une adresse
//! inconnue rend la même réponse qu'une adresse révoquée.

use super::body;
use super::error::DavError;
use super::import::{answered, has_type, Refusal, API};
use super::{finish, refuse, DavService, DavSite};
use crate::web::body::{receive, whole, BodyError, BODY_TIMEOUT, CHUNK};
use crate::web::metrics::Record;
use crate::web::Link;
use axum::body::{Body, Bytes};
use axum::extract::Request;
use axum::http::{header, HeaderMap, HeaderName, HeaderValue, Method, StatusCode};
use axum::response::{IntoResponse, Response};
use lyxal_calendar::models::{CalendarDatetime, CalendarGetParams, PersonRef};
use lyxal_calendar::{CalendarError, CalendarFeeds, CalendarStore, FeedRequest, NewFeed};
use lyxal_crypto::SecretString;
use lyxal_dav::webdav::{DavMethod, ResourcePath};
use lyxal_mail::login::LoginRefusal;
use lyxal_mail::net::{AccountGuard, AccountLimits, IpRateLimiter, MemoryClass, WindowLimit};
use lyxal_surreal::{SurrealValue, ToSql};
use serde::Deserialize;
use serde_json::json;
use std::collections::HashMap;
use std::convert::Infallible;
use std::str::FromStr;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

/// Début des adresses.
pub(super) const PUBLIC: &str = "/feeds/";
/// Durée des compteurs.
const WINDOW: Duration = Duration::from_secs(3_600);
/// Échecs par heure d'une adresse IP et de ses deux réseaux.
const FAILURES: [u64; 3] = [300, 900, 2_700];
/// Demandes et lectures entières d'une adresse par heure.
const ASKED: u32 = 600;
const RENDERED: u32 = 30;
/// Lectures entières d'une adresse en même temps.
const TOGETHER: u32 = 2;
/// Adresses suivies ; au-delà, les compteurs repartent de zéro.
const TRACKED: usize = 100_000;
/// Demande de création la plus longue, et jeton d'accès le plus long.
const REQUEST: usize = 4 * 1024;
const BEARER: usize = 8 * 1024;

/// Débits du nœud, en mémoire.
pub(super) struct FeedLimits {
    failures: IpRateLimiter,
    counts: Mutex<Counts>,
    together: Arc<AccountLimits>,
}

struct Counts {
    since: Instant,
    /// Par empreinte d'une adresse qui existe : demandes, lectures entières.
    addresses: HashMap<String, [u32; 2]>,
}

/// Ce qu'une adresse demande.
#[derive(Clone, Copy)]
enum Ask {
    /// Dire si elle a changé.
    State = 0,
    /// Tout écrire.
    Whole = 1,
}

impl Default for FeedLimits {
    fn default() -> Self {
        Self {
            failures: IpRateLimiter::new(vec![WindowLimit {
                window: WINDOW,
                limits: FAILURES,
            }]),
            counts: Mutex::new(Counts {
                since: Instant::now(),
                addresses: HashMap::new(),
            }),
            together: Arc::new(AccountLimits::new(TOGETHER, u32::MAX)),
        }
    }
}

impl FeedLimits {
    /// Attente demandée si l'adresse a épuisé son heure. Avec `count`, la demande est comptée : à ne
    /// faire que d'une adresse qui existe.
    fn wait(&self, digest: &str, ask: Ask, count: bool) -> Option<Duration> {
        self.wait_at(digest, ask, count, Instant::now())
    }

    fn wait_at(&self, digest: &str, ask: Ask, count: bool, now: Instant) -> Option<Duration> {
        let mut counts = self.counts.lock().unwrap_or_else(PoisonError::into_inner);
        if now.duration_since(counts.since) >= WINDOW {
            counts.since = now;
            counts.addresses.clear();
        }
        let limit = [ASKED, RENDERED][ask as usize];
        let seen = counts.addresses.get(digest);
        if seen.is_some_and(|seen| seen[ask as usize] >= limit) {
            return Some(WINDOW.saturating_sub(now.duration_since(counts.since)));
        }
        if count {
            if counts.addresses.len() >= TRACKED && !counts.addresses.contains_key(digest) {
                counts.addresses.clear();
            }
            counts.addresses.entry(digest.to_string()).or_default()[ask as usize] += 1;
        }
        None
    }
}

/// Création demandée.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Asked {
    label: String,
    level: String,
    #[serde(default)]
    expires_at: Option<String>,
}

/// Agenda dont une adresse est demandée.
pub(super) fn requested(request: &Request) -> Option<String> {
    if request.method() != Method::POST || !request.uri().path().starts_with(API) {
        return None;
    }
    let path = ResourcePath::parse(request.uri().path()).ok()?;
    match path.segments().collect::<Vec<_>>().as_slice() {
        [_, _, "calendars", calendar, "feeds"] => Some(calendar.to_string()),
        _ => None,
    }
}

/// Le refus d'une fonction est rendu tel quel ; tout le reste est une panne.
fn failed(error: CalendarError) -> Refusal {
    match error {
        CalendarError::Surreal(error) => (*error).into(),
        error => {
            tracing::warn!(code = %error.code(), "adresse .ics : échec");
            DavError::Unavailable.into()
        }
    }
}

fn bearer(headers: &HeaderMap) -> Option<SecretString> {
    let mut presented = headers.get_all(header::AUTHORIZATION).iter();
    let text = presented.next()?.to_str().ok()?;
    let (scheme, token) = text.split_once(' ')?;
    let alone = presented.next().is_none() && token.len() <= BEARER;
    if !alone || !scheme.eq_ignore_ascii_case("bearer") {
        return None;
    }
    SecretString::new(token.trim().to_string()).ok()
}

impl DavSite {
    fn calendar_feeds(&self) -> Option<&CalendarFeeds> {
        let mut services = self.services.iter();
        services.find_map(|service: &Arc<DavService>| service.feeds.as_ref())
    }

    /// Crée une adresse de `calendar`, rendue cette seule fois.
    pub(super) async fn create_feed(
        &self,
        request: Request,
        calendar: &str,
        authority: &str,
        link: &Link,
        mut record: Record,
    ) -> Response {
        record.route = "feed_create";
        let created = self.answer_create(request, calendar, authority, link, &mut record);
        let response = match created.await {
            Ok(response) => response,
            Err(refusal) => {
                let mut response = refusal.answer(&mut record);
                if response.status() == StatusCode::UNAUTHORIZED {
                    let challenge = HeaderValue::from_static("Bearer realm=\"Lyxal\"");
                    response
                        .headers_mut()
                        .insert(header::WWW_AUTHENTICATE, challenge);
                }
                response
            }
        };
        finish(response, record)
    }

    async fn answer_create(
        &self,
        request: Request,
        calendar: &str,
        authority: &str,
        link: &Link,
        record: &mut Record,
    ) -> Result<Response, Refusal> {
        let feeds = self.calendar_feeds().ok_or(DavError::NotFound)?;
        let refused = |refusal| DavError::from(self.door.refused(refusal, link));
        let token = bearer(request.headers()).ok_or_else(|| refused(LoginRefusal::Invalid))?;
        let session = self.door.logins.interactive(&token).await;
        let (caller, user) = session.map_err(refused)?;
        let owner = caller.identity.zip(caller.organization);
        let (identity, organization) = owner.ok_or(DavError::NotFound)?;
        let person = PersonRef {
            identity: identity.to_sql(),
            tenant: organization.to_sql(),
        };
        let _guard = self.door.limit(&person.identity).map_err(DavError::from)?;
        if !has_type(&request, &["application/json"]) {
            return Err(DavError::MediaType.into());
        }
        let mut memory = (self.budget).reservation(MemoryClass::Read, self.budget.limit());
        // Le texte, puis ses champs
        let needed = |length: usize| 2 * length;
        let body = receive(request, REQUEST, BODY_TIMEOUT, needed, &mut memory).await;
        if body.as_ref().err() == Some(&BodyError::Memory) {
            self.metrics.count("limited.memory", 1);
        }
        let body = body.map_err(DavError::from)?;
        record.received = body.len() as u64;
        let asked: Asked = serde_json::from_slice(&body).map_err(|_| DavError::BadRequest)?;
        let expires_at = asked.expires_at.as_deref().map(CalendarDatetime::from_str);
        let expires_at = expires_at.transpose().map_err(|_| DavError::BadRequest)?;
        // Sous les droits de sa session, qui peuvent être plus étroits que ceux de la personne
        let calendar = calendar.to_string();
        let user = CalendarStore::new(user);
        let params = CalendarGetParams {
            calendar: calendar.clone(),
        };
        user.collection_get(params).await?;
        let request = FeedRequest {
            calendar,
            label: asked.label,
            level: asked.level,
            expires_at,
            person,
        };
        let NewFeed { feed, token } = feeds.create(request).await.map_err(failed)?;
        let url = format!("https://{authority}{PUBLIC}{}.ics", token.expose_secret());
        let data = json!({
            "feed": feed.feed.to_sql(),
            "url": url,
            "label": feed.label,
            "level": feed.level.into_value().into_json_value(),
            "expires_at": feed.expires_at.map(|one| one.to_string()),
        });
        Ok(answered(StatusCode::CREATED, data))
    }

    /// Lit une adresse.
    pub(super) async fn feed(&self, request: Request, link: &Link, mut record: Record) -> Response {
        record.route = "feed";
        if !matches!(*request.method(), Method::GET | Method::HEAD) {
            let allow = [(header::ALLOW, HeaderValue::from_static("GET, HEAD"))];
            let response = (StatusCode::METHOD_NOT_ALLOWED, allow).into_response();
            return finish(sealed(response), record);
        }
        match self.answer_feed(request, link, &mut record).await {
            Ok(Answer::Short(response)) => finish(sealed(response), record),
            Ok(Answer::Long {
                mut response,
                body,
                memory,
                guard,
            }) => {
                record.status = response.status().as_u16();
                *response.body_mut() = whole(body, memory, guard, record, &link.answers);
                sealed(response)
            }
            Err(error) => sealed(refuse(error, record)),
        }
    }

    async fn answer_feed(
        &self,
        request: Request,
        link: &Link,
        record: &mut Record,
    ) -> Result<Answer, DavError> {
        let limits = &self.feeds;
        let limited = |delay| {
            self.metrics.count("limited.feeds", 1);
            DavError::RateLimited(delay)
        };
        if !limits.failures.can_add(link.remote, Instant::now(), 1) {
            return Err(limited(WINDOW));
        }
        let unknown = || {
            limits.failures.try_add(link.remote, Instant::now(), 1);
            DavError::NotFound
        };
        let token = request.uri().path().strip_prefix(PUBLIC);
        let token = token.and_then(|name| name.strip_suffix(".ics"));
        let digest = token.and_then(CalendarFeeds::digest).ok_or_else(unknown)?;
        let feeds = self.calendar_feeds().ok_or_else(unknown)?;
        if let Some(delay) = limits.wait(&digest, Ask::State, false) {
            return Err(limited(delay));
        }
        let failed = |error: CalendarError| {
            if error.refusal() == Some("CALENDAR_FEED_NOT_FOUND") {
                return unknown();
            }
            if matches!(error, CalendarError::Memory) {
                self.metrics.count("limited.memory", 1);
            }
            tracing::warn!(code = %error.code(), "adresse .ics : lecture en échec");
            DavError::Unavailable
        };
        let feed = feeds.open(&digest).await.map_err(failed)?;
        if let Some(delay) = limits.wait(&digest, Ask::State, true) {
            return Err(limited(delay));
        }
        let etag = format!("\"{}\"", feed.etag());
        let mut headers = HeaderMap::new();
        if let Ok(value) = HeaderValue::from_str(&etag) {
            headers.insert(header::ETAG, value);
        }
        if unchanged(request.headers(), &etag) {
            let response = (StatusCode::NOT_MODIFIED, headers).into_response();
            return Ok(Answer::Short(response));
        }
        let calendar = HeaderValue::from_static("text/calendar; charset=utf-8");
        headers.insert(header::CONTENT_TYPE, calendar);
        if request.method() == Method::HEAD {
            // Sans longueur : il faudrait tout écrire pour la connaître
            let unknown = futures::stream::empty::<Result<Bytes, Infallible>>();
            let response = (headers, Body::from_stream(unknown)).into_response();
            return Ok(Answer::Short(response));
        }
        let Some(guard) = limits.together.acquire(&digest) else {
            return Err(limited(Duration::from_secs(1)));
        };
        if let Some(delay) = limits.wait(&digest, Ask::Whole, true) {
            return Err(limited(delay));
        }
        let received = body::receive(request, DavMethod::Get, &self.budget, &self.limits);
        let (_, mut memory) = received.await?;
        let read = feeds.render(&feed, &mut memory).await.map_err(failed)?;
        self.metrics.count("feeds.cut", u64::from(read.cut));
        self.metrics.count("feeds.unreadable", read.unreadable);
        let body = Bytes::from(read.text);
        headers.insert(header::CONTENT_LENGTH, HeaderValue::from(body.len()));
        if body.len() <= CHUNK {
            record.sent = body.len() as u64;
            return Ok(Answer::Short((headers, Body::from(body)).into_response()));
        }
        Ok(Answer::Long {
            response: (headers, Body::empty()).into_response(),
            body,
            memory: Box::new(memory),
            guard,
        })
    }
}

enum Answer {
    Short(Response),
    /// Plus d'un morceau : suivi jusqu'à ce que la connexion ait tout pris.
    Long {
        response: Response,
        body: Bytes,
        memory: Box<body::RequestMemory>,
        guard: AccountGuard,
    },
}

/// En-têtes communs à toute réponse : l'adresse ne part ni vers un autre site, ni dans un moteur de
/// recherche, ni dans un cache partagé.
fn sealed(mut response: Response) -> Response {
    let headers = response.headers_mut();
    for (name, value) in [
        (header::CACHE_CONTROL, "private, no-cache"),
        (header::REFERRER_POLICY, "no-referrer"),
        (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
        (HeaderName::from_static("x-robots-tag"), "noindex"),
    ] {
        headers.insert(name, HeaderValue::from_static(value));
    }
    response
}

/// `If-None-Match` (RFC 9110 §13.1.2) : comparaison faible.
fn unchanged(headers: &HeaderMap, etag: &str) -> bool {
    let known = headers.get_all(header::IF_NONE_MATCH).iter();
    let known = known.filter_map(|value| value.to_str().ok());
    let mut known = known.flat_map(|value| value.split(',')).map(str::trim);
    known.any(|one| one == "*" || one.strip_prefix("W/").unwrap_or(one) == etag)
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn an_address_has_its_hour() {
        let limits = FeedLimits::default();
        let start = Instant::now();
        for (ask, times) in [(Ask::State, ASKED), (Ask::Whole, RENDERED)] {
            for _ in 0..times {
                assert!(limits.wait_at("a", ask, true, start).is_none());
            }
            assert!(limits.wait_at("a", ask, false, start).is_some());
            assert!(limits.wait_at("b", ask, false, start).is_none());
        }
        // Demander sans exister ne laisse rien en mémoire
        assert_eq!(limits.counts.lock().unwrap().addresses.len(), 1);
        let later = start + WINDOW + Duration::from_secs(1);
        assert!(limits.wait_at("a", Ask::Whole, true, later).is_none());
    }

    #[test]
    fn a_known_text_is_recognized_in_every_form() {
        let headers = |value: &str| {
            let value = HeaderValue::from_str(value).unwrap();
            HeaderMap::from_iter([(header::IF_NONE_MATCH, value)])
        };
        for known in ["\"a\"", "W/\"a\"", "\"b\", \"a\"", "*"] {
            assert!(unchanged(&headers(known), "\"a\""), "{known}");
        }
        assert!(!unchanged(&headers("\"b\""), "\"a\"") && !unchanged(&HeaderMap::new(), "\"a\""));
    }

    #[test]
    fn only_one_bearer_token_is_read() {
        let headers = |value: &'static str| {
            HeaderMap::from_iter([(header::AUTHORIZATION, HeaderValue::from_static(value))])
        };
        assert_eq!(
            bearer(&headers("bearer a.b")).unwrap().expose_secret(),
            "a.b"
        );
        assert!(bearer(&headers("Basic YTpi")).is_none() && bearer(&headers("Bearer")).is_none());
        let mut two = headers("Bearer a");
        two.append(header::AUTHORIZATION, HeaderValue::from_static("Bearer b"));
        assert!(bearer(&two).is_none());
    }
}
