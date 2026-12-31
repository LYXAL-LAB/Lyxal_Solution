// SPDX-License-Identifier: AGPL-3.0-only

//! Commun aux sites en HTTPS où une personne se connecte (`crate::dav`, `crate::jmap`) : mot de
//! passe d'application, limites du compte, corps lus et réponses longues dans le budget mémoire
//! du nœud, mesures.
//!
//! **Connexion refusée** : mot de passe faux, compte inconnu, protocole ou droit manquant et
//! adresse verrouillée rendent la même réponse, et la connexion est fermée ensuite. Un nouvel
//! essai coûte donc une connexion, comptée par les limites par réseau de l'hôte, comme en IMAP.
//! La raison ne va qu'aux mesures.

pub(crate) mod body;
pub(crate) mod metrics;

use crate::login::{AppLogins, UserSession};
use axum::http::{header, HeaderMap, HeaderValue};
use base64::engine::general_purpose::STANDARD;
use base64::Engine;
pub(crate) use body::Answers;
use futures::future::BoxFuture;
use lyxal_auth::models::ClientInfo;
use lyxal_auth::services::{AppPasswordAttempt, AppProtocol};
use lyxal_crypto::{SecretBytes, SecretString};
use lyxal_mail::login::LoginRefusal;
use lyxal_mail::net::{AccountGuard, AccountLimits};
use lyxal_surreal::ToSql;
use metrics::WebMetrics;
use std::net::IpAddr;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;
use tokio_util::sync::CancellationToken;

/// En-tête `Authorization` le plus long : un identifiant de 254 octets et un mot de passe
/// d'application tiennent dans moins.
const MAX_AUTHORIZATION: usize = 2 * 1024;
/// Nom du logiciel gardé au journal de la personne.
const MAX_CLIENT_NAME: usize = 64;
/// Attente demandée quand le compte a déjà toutes ses requêtes en cours.
const RETRY_CONCURRENT: Duration = Duration::from_secs(1);
/// Attente demandée quand la mémoire, la base ou les clés manquent.
pub(crate) const RETRY_UNAVAILABLE: Duration = Duration::from_secs(5);
/// Attente demandée quand le nœud n'a plus de place pour la session d'une personne.
pub(crate) const RETRY_FULL: Duration = Duration::from_secs(30);

/// Connexion qui porte une requête.
#[derive(Clone)]
pub(crate) struct Link {
    /// Adresse réelle du client.
    pub(crate) remote: IpAddr,
    /// Ferme la connexion après les réponses en cours.
    pub(crate) close: CancellationToken,
    /// Ses réponses longues.
    pub(crate) answers: Answers,
    /// Ce qui la sert après HTTP.
    pub(crate) upgraded: Upgraded,
}

/// Suite d'une connexion qui quitte HTTP (WebSocket), servie par la tâche de la connexion : elle
/// garde ainsi ses places et sa mémoire, et finit avec elle.
#[derive(Clone, Default)]
pub(crate) struct Upgraded(Arc<Mutex<Option<BoxFuture<'static, ()>>>>);

impl Upgraded {
    pub(crate) fn set(&self, next: BoxFuture<'static, ()>) {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) = Some(next);
    }

    pub(crate) fn take(&self) -> Option<BoxFuture<'static, ()>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner).take()
    }
}

/// Entrée d'un site : qui peut s'y connecter, et à quel rythme.
pub(crate) struct Door {
    pub(crate) logins: AppLogins,
    pub(crate) protocol: AppProtocol,
    /// La session doit porter au moins une de ces permissions.
    pub(crate) permissions: Vec<&'static str>,
    pub(crate) limits: Arc<AccountLimits>,
    pub(crate) metrics: Arc<WebMetrics>,
}

/// Requête non admise.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Refused {
    /// Aucun mot de passe, ou connexion refusée : une seule réponse pour toutes les raisons.
    Unauthorized,
    /// Session sans personne : rien à montrer.
    NoIdentity,
    /// Le compte a déjà toutes ses requêtes en cours ; attente demandée.
    Concurrent(Duration),
    /// Trop de requêtes en une minute ; attente demandée.
    Requests(Duration),
    /// Base ou clés indisponibles.
    Unavailable,
    /// Le nœud n'a plus de place pour la session d'une personne ; attente demandée.
    SessionsFull(Duration),
}

impl Door {
    /// Connexion par le mot de passe d'application de la requête, puis limites du compte.
    pub(crate) async fn admit(
        &self,
        headers: &HeaderMap,
        link: &Link,
    ) -> Result<(UserSession, AccountGuard), Refused> {
        let mut presented = headers.get_all(header::AUTHORIZATION).iter();
        let Some(authorization) = presented.next() else {
            self.metrics.count("logins.missing", 1);
            return Err(Refused::Unauthorized);
        };
        let session = match credentials(authorization).filter(|_| presented.next().is_none()) {
            Some((username, password)) => {
                let attempt = AppPasswordAttempt {
                    username,
                    password,
                    protocol: self.protocol,
                    client: ClientInfo {
                        ip: Some(link.remote.to_string()),
                        user_agent: None,
                    },
                    client_name: client_name(headers),
                    secure: true,
                };
                self.logins.open(attempt, &self.permissions).await
            }
            None => Err(LoginRefusal::Invalid),
        };
        let session = session.map_err(|refusal| self.refused(refusal, link))?;
        let Some(identity) = session.session().identity.as_ref().map(ToSql::to_sql) else {
            return Err(Refused::NoIdentity);
        };
        let guard = self.limit(&identity)?;
        Ok((session, guard))
    }

    /// Place d'une requête de la personne connectée `identity`, dans ses limites.
    pub(crate) fn limit(&self, identity: &str) -> Result<AccountGuard, Refused> {
        let guard = self.place(identity)?;
        self.metrics.count("logins.accepted", 1);
        Ok(guard)
    }

    /// Comme [`Self::limit`], pour une requête d'une connexion déjà admise.
    pub(crate) fn place(&self, identity: &str) -> Result<AccountGuard, Refused> {
        let guard = self.limits.acquire(identity).ok_or_else(|| {
            self.metrics.count("limited.concurrent", 1);
            Refused::Concurrent(RETRY_CONCURRENT)
        })?;
        if let Some(delay) = self.limits.command(identity) {
            self.metrics.count("limited.requests", 1);
            return Err(Refused::Requests(delay));
        }
        Ok(guard)
    }

    /// Compte un refus faute de place pour la session de la personne.
    pub(crate) fn full(&self) -> Refused {
        self.metrics.count("logins.full", 1);
        Refused::SessionsFull(RETRY_FULL)
    }

    /// Compte un refus de connexion ; la connexion est fermée, sauf en cas de panne ou de nœud plein.
    pub(crate) fn refused(&self, refusal: LoginRefusal, link: &Link) -> Refused {
        self.metrics.count(
            match refusal {
                LoginRefusal::Invalid => "logins.invalid",
                LoginRefusal::Forbidden => "logins.forbidden",
                LoginRefusal::Locked => "logins.locked",
                LoginRefusal::Unavailable => "logins.unavailable",
                LoginRefusal::Full => "logins.full",
            },
            1,
        );
        match refusal {
            LoginRefusal::Unavailable => Refused::Unavailable,
            LoginRefusal::Full => Refused::SessionsFull(RETRY_FULL),
            LoginRefusal::Invalid | LoginRefusal::Forbidden | LoginRefusal::Locked => {
                link.close.cancel();
                Refused::Unauthorized
            }
        }
    }
}

/// Mot de passe demandé.
pub(crate) const CHALLENGE: HeaderValue =
    HeaderValue::from_static("Basic realm=\"Lyxal\", charset=\"UTF-8\"");

/// Attente demandée, en secondes entières, une au moins.
pub(crate) fn retry_after(delay: Duration) -> HeaderValue {
    HeaderValue::from(
        delay
            .as_secs()
            .saturating_add(u64::from(delay.subsec_nanos() > 0))
            .max(1),
    )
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
