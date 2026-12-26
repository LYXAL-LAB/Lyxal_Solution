// SPDX-License-Identifier: AGPL-3.0-only

//! DAV de l'hôte (plan du lot 15 de `lyxal_dav`, §4) : agendas et contacts sur l'écoute HTTPS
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
mod fixed;
mod metrics;

use crate::config::DavSection;
use crate::login::{AppLogins, UserSession};
use axum::body::Body;
use axum::extract::Request;
use axum::http::{header, HeaderMap, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use body::CHUNK;
use error::DavError;
use fixed::{Fixed, Person, ROOT};
use lyxal_auth::models::ClientInfo;
use lyxal_auth::services::{AppPasswordAttempt, AppProtocol};
use lyxal_crypto::{SecretBytes, SecretString};
use lyxal_dav::webdav::{
    parse_propfind, parse_report, DavCondition, DavHeaders, DavLimits, Depth, ResourcePath,
    ReturnPreference,
};
use lyxal_dav::xml::XmlName;
use lyxal_mail::login::LoginRefusal;
use lyxal_mail::net::{AccountGuard, AccountLimits, MemoryBudget};
use lyxal_surreal::ToSql;
use metrics::{DavMetrics, Record, Route};
use std::collections::BTreeMap;
use std::net::IpAddr;
use std::sync::Arc;
use std::time::Duration;
use tokio_util::sync::CancellationToken;

const XML_CONTENT: &str = "application/xml; charset=utf-8";
/// Méthodes des ressources fixes.
const ALLOW: &str = "OPTIONS, PROPFIND, REPORT";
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
}

/// Site DAV du nœud.
pub(crate) struct DavSite {
    host: String,
    logins: AppLogins,
    budget: MemoryBudget,
    limits: DavLimits,
    accounts: Arc<AccountLimits>,
    services: Vec<DavService>,
    /// En-tête `DAV`.
    capabilities: HeaderValue,
    metrics: Arc<DavMetrics>,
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
            services,
            capabilities: HeaderValue::from_str(&capabilities).ok()?,
            metrics: Arc::new(DavMetrics::default()),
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

    /// Réponse à une requête en HTTPS pour ce site. `authority` : nom demandé, avec son port ;
    /// `close` : ferme la connexion après la réponse.
    pub(crate) async fn respond(
        self: Arc<Self>,
        request: Request,
        remote: IpAddr,
        authority: &str,
        close: &CancellationToken,
    ) -> Response {
        let mut record = Record::new(self.metrics.clone(), request.method());
        if is_well_known(request.uri().path()) {
            record.route = Route::WellKnown;
            return finish(moved(&format!("/{ROOT}/")), record);
        }
        let method = request.method().as_str().to_string();
        if method == "OPTIONS" {
            let mut response = StatusCode::OK.into_response();
            let headers = response.headers_mut();
            headers.insert("dav", self.capabilities.clone());
            headers.insert(header::ALLOW, HeaderValue::from_static(ALLOW));
            return finish(response, record);
        }
        let (session, guard) = match self.admit(request.headers(), remote, close).await {
            Ok(admitted) => admitted,
            Err(error) => return refuse(error, record),
        };
        let path = match request.uri().query() {
            None => ResourcePath::parse(request.uri().path()).ok(),
            Some(_) => None,
        };
        let issued = session.session();
        let services = self
            .services
            .iter()
            .filter(|service| issued.permissions.iter().any(|p| p == service.permission))
            .collect();
        let Some(person) = Person::new(
            issued.organization.as_ref(),
            issued.identity.as_ref(),
            services,
        ) else {
            return refuse(DavError::NotFound, record);
        };
        let Some(resource) = path.and_then(|path| Fixed::find(&path, &person)) else {
            return refuse(DavError::NotFound, record);
        };
        record.route = resource.route();
        match method.as_str() {
            "PROPFIND" => {
                self.propfind(request, authority, resource, &person, guard, record)
                    .await
            }
            "REPORT" => {
                let error = self.report(request, &mut record).await;
                refuse(error, record)
            }
            // Droits modifiés dans l'application seulement ; corps non lu
            "ACL" => refuse(DavError::Forbidden(None), record),
            _ => refuse(DavError::MethodNotAllowed, record),
        }
    }

    /// Connexion par le mot de passe d'application de la requête, puis limites du compte.
    async fn admit(
        &self,
        headers: &HeaderMap,
        remote: IpAddr,
        close: &CancellationToken,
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
                        ip: Some(remote.to_string()),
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
            close.cancel();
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

    async fn propfind(
        &self,
        request: Request,
        authority: &str,
        resource: Fixed<'_>,
        person: &Person<'_>,
        guard: AccountGuard,
        mut record: Record,
    ) -> Response {
        let written = async {
            let headers = dav_headers(request.headers(), authority)?;
            let minimal = headers.prefer.returns == Some(ReturnPreference::Minimal);
            // Absent, `Depth` vaut `infinity` (RFC 4918 §9.1)
            if matches!(headers.depth, None | Some(Depth::Infinity)) {
                return Err(DavError::Forbidden(Some(DavCondition::FiniteDepth)));
            }
            let (query, memory) = self.read(request, &mut record, parse_propfind).await?;
            let document = resource.propfind(person, &query, minimal)?;
            Ok((document, memory, minimal))
        }
        .await;
        let (document, memory, minimal) = match written {
            Ok(written) => written,
            Err(error) => return refuse(error, record),
        };
        record.status = StatusCode::MULTI_STATUS.as_u16();
        let write = |out: body::Output| async move {
            // Client parti : rien à lui dire
            let _: Result<(), body::Gone> = out.send(document).await;
            Ok(())
        };
        let (body, _record) = match body::respond(write, memory, guard, record).await {
            Ok(response) => response,
            Err((error, record)) => return refuse(error, record),
        };
        let mut response = Response::new(body);
        *response.status_mut() = StatusCode::MULTI_STATUS;
        let headers = response.headers_mut();
        headers.insert(header::CONTENT_TYPE, HeaderValue::from_static(XML_CONTENT));
        headers.insert("dav", self.capabilities.clone());
        headers.insert(header::VARY, HeaderValue::from_static("Brief, Prefer"));
        if minimal {
            headers.insert(
                "preference-applied",
                HeaderValue::from_static("return=minimal"),
            );
        }
        response
    }

    /// Aucun rapport ne porte sur les ressources fixes : une demande lisible est refusée avec la
    /// précondition de la norme, une demande illisible comme telle.
    async fn report(&self, request: Request, record: &mut Record) -> DavError {
        match self.read(request, record, parse_report).await {
            Ok(_) => DavError::Forbidden(Some(DavCondition::SupportedReport)),
            Err(error) => error,
        }
    }

    /// Lit le corps, puis l'analyse par `parse`, hors de la boucle asynchrone s'il est long.
    async fn read<T: Send + 'static>(
        &self,
        request: Request,
        record: &mut Record,
        parse: fn(&[u8], &DavLimits) -> Result<T, lyxal_dav::webdav::DavRequestError>,
    ) -> Result<(T, lyxal_mail::net::MemoryReservation), DavError> {
        let received = match body::receive(request, &self.budget, &self.limits).await {
            Ok(received) => received,
            Err(error) => {
                if matches!(error, DavError::Unavailable) {
                    self.metrics.count("limited.memory", 1);
                }
                return Err(error);
            }
        };
        record.received = received.bytes.len() as u64;
        if received.bytes.len() <= CHUNK {
            return Ok((parse(&received.bytes, &self.limits)?, received.memory));
        }
        let limits = self.limits.clone();
        // La réservation suit la lecture : une requête abandonnée la garde jusqu'à sa fin
        tokio::task::spawn_blocking(move || Ok((parse(&received.bytes, &limits)?, received.memory)))
            .await
            .unwrap_or_else(|error| {
                tracing::error!(%error, "DAV : lecture d'une requête interrompue");
                Err(DavError::Unavailable)
            })
    }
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
