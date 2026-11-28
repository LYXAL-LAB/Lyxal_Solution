//! Client HTTP à adresses fixes des API d'hébergeur (plan §5.2, décisions I8, I9, I17).
//!
//! * Adresse fixée dans le code (`https://api.scaleway.com`) : aucune valeur de la base ni d'une
//!   personne ne choisit l'hôte appelé ; [`Endpoints::local`] est réservé aux essais sur la
//!   boucle locale.
//! * `reqwest` (déjà dans l'arbre) avec la configuration TLS de
//!   `lyxal_crypto::tls_client_config(WebPki)` (autorités figées de `webpki-roots`, fournisseur
//!   `aws-lc-rs` explicite) remise par `use_preconfigured_tls` : aucune configuration TLS n'est
//!   construite hors de `lyxal_crypto`.
//! * Aucune redirection, aucun mandataire, délai de connexion 10 s, requête 30 s, réponse lue
//!   sur 4 Mio au plus, `User-Agent: lyxal-infra`.
//! * En-tête `X-Auth-Token` construit à chaque requête depuis la clé (`SecretString`), marqué
//!   sensible ; jamais journalisé.
//! * Débit : un seau à jetons par compte (`requests_per_second`, rafale du double) ; `429` :
//!   attente de `Retry-After` (60 s au plus), sinon recul exponentiel à gigue complète (1 s,
//!   plafond 30 s) ; lecture (`GET`) en `5xx`, en panne de réseau ou en délai dépassé : idem ;
//!   3 essais, puis l'erreur est rendue (la passe échoue, le planificateur la reprend). Aucune
//!   erreur n'est masquée.
//! * Écriture (`PATCH`) : reprise sur le seul `429`, refus certain avant exécution. Une écriture
//!   partie dont la réponse manque (coupure, délai dépassé, réponse interrompue, `5xx`) a pu être
//!   appliquée : elle n'est jamais rejouée, l'erreur porte `outcome_unknown` et la passe
//!   suivante relit la zone. Une connexion impossible n'a rien envoyé : issue certaine.
//! * Jeton d'annulation de la passe : vérifié avant chaque envoi et pendant les attentes (débit,
//!   recul, `Retry-After`) ; une lecture en cours est abandonnée ; une écriture partie est menée
//!   à son terme (son issue doit être connue), bornée par le délai de la requête.

use lyxal_crypto::{tls_client_config, SecretString, TlsClientOptions, TlsServerVerification};
use lyxal_runtime::worker::CancellationToken;
use reqwest::header::{HeaderValue, CONTENT_TYPE, RETRY_AFTER};
use reqwest::redirect::Policy;
use reqwest::{Client, Url};
use std::net::IpAddr;
use std::time::{Duration, Instant};
use tokio::sync::Mutex;

use super::{ProviderError, ProviderErrorClass, CODE_AUTH, CODE_NOT_FOUND, CODE_QUOTA};
use super::{CODE_RATE_LIMITED, CODE_REJECTED, CODE_UNAVAILABLE};
use crate::InfraMetrics;

/// Adresse de l'API Scaleway (constante du code).
pub const SCALEWAY_API: &str = "https://api.scaleway.com";
/// Nom envoyé dans `User-Agent`.
pub const USER_AGENT: &str = "lyxal-infra";

/// Adresses des API.
#[derive(Debug, Clone)]
pub struct Endpoints {
    scaleway: Url,
    https_only: bool,
}

fn parse(url: &str) -> Result<Url, ProviderError> {
    Url::parse(url).map_err(|_| {
        ProviderError::new(
            ProviderErrorClass::Permanent,
            CODE_REJECTED,
            "adresse d'API invalide",
        )
    })
}

impl Endpoints {
    /// Adresses de production (constantes du code), HTTPS seulement.
    pub fn production() -> Result<Self, ProviderError> {
        Ok(Self {
            scaleway: parse(SCALEWAY_API)?,
            https_only: true,
        })
    }

    /// Réservé aux essais : faux fournisseur servi sous `base` (`http://127.0.0.1:<port>`).
    /// Toute adresse hors de la boucle locale est refusée.
    pub fn local(base: &str) -> Result<Self, ProviderError> {
        let url = parse(base)?;
        let loopback = match url.host_str() {
            Some("localhost") => true,
            Some(host) => host
                .trim_start_matches('[')
                .trim_end_matches(']')
                .parse::<IpAddr>()
                .is_ok_and(|ip| ip.is_loopback()),
            None => false,
        };
        if url.scheme() != "http" || !loopback {
            return Err(ProviderError::new(
                ProviderErrorClass::Permanent,
                CODE_REJECTED,
                "faux fournisseur : http://127.0.0.1 seulement",
            ));
        }
        Ok(Self {
            scaleway: url,
            https_only: false,
        })
    }

    /// Adresse de base de l'API Scaleway.
    pub(crate) fn scaleway(&self) -> &Url {
        &self.scaleway
    }
}

/// Reprises d'un appel dans une passe (décision I17).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RetryPolicy {
    /// Essais au plus (le premier compris).
    pub attempts: u32,
    /// Premier recul.
    pub base_delay: Duration,
    /// Plafond du recul.
    pub max_delay: Duration,
    /// Plafond de l'attente demandée par `Retry-After`.
    pub max_retry_after: Duration,
}

impl Default for RetryPolicy {
    fn default() -> Self {
        Self {
            attempts: 3,
            base_delay: Duration::from_secs(1),
            max_delay: Duration::from_secs(30),
            max_retry_after: Duration::from_secs(60),
        }
    }
}

impl RetryPolicy {
    /// Recul à gigue complète avant l'essai `attempt + 1` (`attempt` à partir de 1) : tiré entre
    /// zéro et `min(max_delay, base_delay × 2^(attempt-1))`.
    pub fn backoff(&self, attempt: u32) -> Duration {
        let factor = 2u32.saturating_pow(attempt.saturating_sub(1));
        let ceiling = self.base_delay.saturating_mul(factor).min(self.max_delay);
        let millis = u64::try_from(ceiling.as_millis()).unwrap_or(u64::MAX);
        Duration::from_millis(fastrand::u64(0..=millis))
    }

    /// Attente avant de reprendre après `error` : `Retry-After` borné, sinon recul.
    pub fn wait(&self, error: &ProviderError, attempt: u32) -> Duration {
        match error.retry_after {
            Some(wait) => wait.min(self.max_retry_after),
            None => self.backoff(attempt),
        }
    }
}

/// Réglages du client HTTP.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HttpSettings {
    /// Délai de connexion.
    pub connect_timeout: Duration,
    /// Délai d'une requête (connexion, envoi, réponse).
    pub request_timeout: Duration,
    /// Taille maximale d'une réponse lue.
    pub max_response_bytes: usize,
    /// Reprises.
    pub retry: RetryPolicy,
}

impl Default for HttpSettings {
    fn default() -> Self {
        Self {
            connect_timeout: Duration::from_secs(10),
            request_timeout: Duration::from_secs(30),
            max_response_bytes: 4 * 1024 * 1024,
            retry: RetryPolicy::default(),
        }
    }
}

/// Seau à jetons d'un compte : `rate` requêtes par seconde, rafale du double.
pub(crate) struct RateLimiter {
    state: Mutex<Bucket>,
}

struct Bucket {
    rate: f64,
    tokens: f64,
    last: Instant,
}

impl RateLimiter {
    pub(crate) fn new(rate: u32) -> Self {
        let rate = f64::from(rate.max(1));
        Self {
            state: Mutex::new(Bucket {
                rate,
                tokens: rate * 2.0,
                last: Instant::now(),
            }),
        }
    }

    /// Débit changé (réglage relu à chaque passe).
    pub(crate) fn set_rate(&self, rate: u32) {
        if let Ok(mut bucket) = self.state.try_lock() {
            bucket.rate = f64::from(rate.max(1));
            bucket.tokens = bucket.tokens.min(bucket.rate * 2.0);
        }
    }

    /// Attend un jeton.
    pub(crate) async fn acquire(&self) {
        loop {
            let wait = {
                let mut bucket = self.state.lock().await;
                let now = Instant::now();
                let elapsed = now.duration_since(bucket.last).as_secs_f64();
                bucket.tokens = (bucket.tokens + elapsed * bucket.rate).min(bucket.rate * 2.0);
                bucket.last = now;
                if bucket.tokens >= 1.0 {
                    bucket.tokens -= 1.0;
                    return;
                }
                Duration::from_secs_f64((1.0 - bucket.tokens) / bucket.rate)
            };
            tokio::time::sleep(wait).await;
        }
    }
}

/// Méthode d'un appel (lecture ou modification groupée).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Method {
    Get,
    Patch,
}

/// Appel à une API : chemin en segments (encodés un à un), paramètres, corps JSON.
pub(crate) struct ApiCall<'a> {
    pub(crate) method: Method,
    pub(crate) path: &'a [&'a str],
    pub(crate) query: Vec<(&'static str, String)>,
    pub(crate) body: Option<Vec<u8>>,
    /// Opération, pour le détail des erreurs (jamais de nom).
    pub(crate) operation: &'static str,
}

/// Client des API d'hébergeur.
pub(crate) struct ApiClient {
    client: Client,
    endpoints: Endpoints,
    settings: HttpSettings,
    metrics: InfraMetrics,
}

impl ApiClient {
    pub(crate) fn new(
        endpoints: Endpoints,
        settings: HttpSettings,
        metrics: InfraMetrics,
    ) -> Result<Self, ProviderError> {
        let tls = tls_client_config(&TlsClientOptions {
            verification: TlsServerVerification::WebPki,
            ..TlsClientOptions::default()
        })
        .map_err(|_| {
            ProviderError::new(
                ProviderErrorClass::Permanent,
                CODE_REJECTED,
                "configuration TLS impossible",
            )
        })?;
        let client = Client::builder()
            .use_preconfigured_tls((*tls).clone())
            .https_only(endpoints.https_only)
            .redirect(Policy::none())
            .no_proxy()
            .connect_timeout(settings.connect_timeout)
            .timeout(settings.request_timeout)
            .user_agent(USER_AGENT)
            .build()
            .map_err(|_| {
                ProviderError::new(
                    ProviderErrorClass::Permanent,
                    CODE_REJECTED,
                    "client HTTP impossible",
                )
            })?;
        Ok(Self {
            client,
            endpoints,
            settings,
            metrics,
        })
    }

    pub(crate) fn endpoints(&self) -> &Endpoints {
        &self.endpoints
    }

    /// Appel avec débit et reprises : corps de la réponse réussie. `cancellation` arrête l'appel
    /// avant un envoi ou pendant une attente (`CODE_CANCELLED`) et abandonne une lecture en
    /// cours ; une écriture partie est attendue jusqu'à sa réponse ou son délai.
    pub(crate) async fn call(
        &self,
        base: &Url,
        limiter: &RateLimiter,
        token: &SecretString,
        call: ApiCall<'_>,
        cancellation: &CancellationToken,
    ) -> Result<Vec<u8>, ProviderError> {
        let retry = self.settings.retry;
        let write = call.method == Method::Patch;
        let mut attempt = 1;
        loop {
            tokio::select! {
                biased;
                _ = cancellation.cancelled() => return Err(ProviderError::cancelled(call.operation)),
                _ = limiter.acquire() => {}
            }
            let started = Instant::now();
            let outcome = if write {
                // Jamais abandonnée en route : son issue serait inconnue
                self.once(base, token, &call).await
            } else {
                tokio::select! {
                    biased;
                    _ = cancellation.cancelled() => return Err(ProviderError::cancelled(call.operation)),
                    outcome = self.once(base, token, &call) => outcome,
                }
            };
            self.metrics
                .provider_call(outcome.as_ref().map(|_| ()), started.elapsed());
            match outcome {
                Ok(body) => return Ok(body),
                Err(error) => {
                    // Écriture : reprise sur le seul refus certain avant exécution (429)
                    let again = if write {
                        error.class == ProviderErrorClass::RateLimited && !error.outcome_unknown
                    } else {
                        error.class == ProviderErrorClass::RateLimited
                            || error.code == CODE_UNAVAILABLE
                    };
                    if !again || attempt >= retry.attempts {
                        if error.outcome_unknown {
                            tracing::warn!(
                                operation = call.operation,
                                code = error.code,
                                status = error.status,
                                attempt,
                                "écriture chez l'hébergeur d'issue inconnue : non rejouée, relue à la passe suivante"
                            );
                        } else {
                            tracing::warn!(
                                operation = call.operation,
                                code = error.code,
                                status = error.status,
                                attempt,
                                "appel à l'hébergeur en échec"
                            );
                        }
                        return Err(error);
                    }
                    let wait = retry.wait(&error, attempt);
                    tracing::info!(
                        operation = call.operation,
                        code = error.code,
                        status = error.status,
                        attempt,
                        wait_ms = u64::try_from(wait.as_millis()).unwrap_or(u64::MAX),
                        "appel à l'hébergeur repris"
                    );
                    tokio::select! {
                        biased;
                        _ = cancellation.cancelled() => return Err(ProviderError::cancelled(call.operation)),
                        _ = tokio::time::sleep(wait) => {}
                    }
                    attempt += 1;
                }
            }
        }
    }

    async fn once(
        &self,
        base: &Url,
        token: &SecretString,
        call: &ApiCall<'_>,
    ) -> Result<Vec<u8>, ProviderError> {
        let mut url = base.clone();
        url.path_segments_mut()
            .map_err(|_| ProviderError::invalid_response("adresse d'API invalide"))?
            .pop_if_empty()
            .extend(call.path);
        if !call.query.is_empty() {
            let mut pairs = url.query_pairs_mut();
            for (name, value) in &call.query {
                pairs.append_pair(name, value);
            }
        }
        let mut header = HeaderValue::from_str(token.expose_secret())
            .map_err(|_| ProviderError::credentials("clé d'API mal formée"))?;
        header.set_sensitive(true);
        let request = match call.method {
            Method::Get => self.client.get(url),
            Method::Patch => self.client.patch(url),
        }
        .header("X-Auth-Token", header);
        let request = match &call.body {
            Some(body) => request
                .header(CONTENT_TYPE, "application/json")
                .body(body.clone()),
            None => request,
        };
        let write = call.method == Method::Patch;
        let mut response = request.send().await.map_err(|error| {
            // Connexion impossible : rien n'est parti ; sinon la requête a pu être reçue
            let unsent = error.is_connect();
            let reason = if unsent {
                "connexion impossible"
            } else if error.is_timeout() {
                "délai dépassé"
            } else {
                "échange interrompu"
            };
            let mut error = ProviderError::new(
                ProviderErrorClass::Transient,
                CODE_UNAVAILABLE,
                format!("{} : {reason}", call.operation),
            );
            error.outcome_unknown = write && !unsent;
            error
        })?;
        let status = response.status().as_u16();
        let retry_after = response
            .headers()
            .get(RETRY_AFTER)
            .and_then(|value| value.to_str().ok())
            .and_then(|value| value.trim().parse::<u64>().ok())
            .map(Duration::from_secs);
        let mut body = Vec::new();
        loop {
            match response.chunk().await {
                Ok(Some(chunk)) => {
                    if body.len() + chunk.len() > self.settings.max_response_bytes {
                        let mut error = ProviderError::invalid_response(format!(
                            "{} : réponse trop grande",
                            call.operation
                        ))
                        .with_status(status);
                        // Écriture reçue, réponse illisible : issue inconnue
                        error.outcome_unknown = write;
                        return Err(error);
                    }
                    body.extend_from_slice(&chunk);
                }
                Ok(None) => break,
                Err(_) => {
                    let mut error = ProviderError::new(
                        ProviderErrorClass::Transient,
                        CODE_UNAVAILABLE,
                        format!("{} : réponse interrompue", call.operation),
                    )
                    .with_status(status);
                    error.outcome_unknown = write;
                    return Err(error);
                }
            }
        }
        if (200..300).contains(&status) {
            return Ok(body);
        }
        let mut error = classify(call.operation, status, &body, retry_after);
        // 5xx : l'hébergeur a pu appliquer l'écriture avant d'échouer
        error.outcome_unknown = write && status >= 500;
        Err(error)
    }
}

/// Type d'erreur d'une réponse Scaleway (`{ "type": "…" }`), réduit aux lettres et `_`.
fn error_type(body: &[u8]) -> Option<String> {
    let value: serde_json::Value = serde_json::from_slice(body).ok()?;
    let kind = value.get("type")?.as_str()?;
    let kind: String = kind
        .chars()
        .filter(|c| c.is_ascii_lowercase() || *c == '_')
        .take(48)
        .collect();
    (!kind.is_empty()).then_some(kind)
}

/// Classement d'une réponse en échec (plan §5.3).
pub(crate) fn classify(
    operation: &str,
    status: u16,
    body: &[u8],
    retry_after: Option<Duration>,
) -> ProviderError {
    let kind = error_type(body);
    // Type d'erreur de l'API d'abord, statut HTTP ensuite
    let by_type = match kind.as_deref() {
        _ if status == 429 => Some((ProviderErrorClass::RateLimited, CODE_RATE_LIMITED)),
        Some("denied_authentication" | "permissions_denied") => {
            Some((ProviderErrorClass::Auth, CODE_AUTH))
        }
        Some("quotas_exceeded") => Some((ProviderErrorClass::Permanent, CODE_QUOTA)),
        Some("transient_state" | "locked") => {
            Some((ProviderErrorClass::Transient, CODE_UNAVAILABLE))
        }
        Some("not_found" | "unknown_resource") => {
            Some((ProviderErrorClass::Permanent, CODE_NOT_FOUND))
        }
        _ => None,
    };
    let (class, code) = by_type.unwrap_or(match status {
        401 | 403 => (ProviderErrorClass::Auth, CODE_AUTH),
        404 => (ProviderErrorClass::Permanent, CODE_NOT_FOUND),
        500..=599 => (ProviderErrorClass::Transient, CODE_UNAVAILABLE),
        _ => (ProviderErrorClass::Permanent, CODE_REJECTED),
    });
    ProviderError {
        class,
        code,
        status: Some(status),
        retry_after: if class == ProviderErrorClass::RateLimited {
            retry_after
        } else {
            None
        },
        detail: match kind {
            Some(kind) => format!("{operation} : HTTP {status}, {kind}"),
            None => format!("{operation} : HTTP {status}"),
        },
        outcome_unknown: false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn responses_are_classified_as_the_plan_says() {
        let body = |kind: &str| format!(r#"{{"type":"{kind}","message":"secret exemple.fr"}}"#);
        let cases = [
            (
                401,
                body("denied_authentication"),
                CODE_AUTH,
                ProviderErrorClass::Auth,
            ),
            (
                403,
                body("permissions_denied"),
                CODE_AUTH,
                ProviderErrorClass::Auth,
            ),
            (403, String::new(), CODE_AUTH, ProviderErrorClass::Auth),
            (
                400,
                body("invalid_arguments"),
                CODE_REJECTED,
                ProviderErrorClass::Permanent,
            ),
            (
                412,
                body("precondition_failed"),
                CODE_REJECTED,
                ProviderErrorClass::Permanent,
            ),
            (
                403,
                body("quotas_exceeded"),
                CODE_QUOTA,
                ProviderErrorClass::Permanent,
            ),
            (
                404,
                body("not_found"),
                CODE_NOT_FOUND,
                ProviderErrorClass::Permanent,
            ),
            (
                409,
                body("transient_state"),
                CODE_UNAVAILABLE,
                ProviderErrorClass::Transient,
            ),
            (
                409,
                body("locked"),
                CODE_UNAVAILABLE,
                ProviderErrorClass::Transient,
            ),
            (
                503,
                String::from("<html>"),
                CODE_UNAVAILABLE,
                ProviderErrorClass::Transient,
            ),
            (
                429,
                String::new(),
                CODE_RATE_LIMITED,
                ProviderErrorClass::RateLimited,
            ),
        ];
        for (status, body, code, class) in cases {
            let error = classify("records", status, body.as_bytes(), None);
            assert_eq!((error.code, error.class), (code, class), "{status} {body}");
            // Jamais le corps de la réponse ni un nom dans le détail
            assert!(!error.detail.contains("exemple.fr") && !error.detail.contains("secret"));
        }
    }

    #[test]
    fn retry_after_is_kept_for_rate_limits_and_bounded() {
        let error = classify("records", 429, b"", Some(Duration::from_secs(600)));
        let policy = RetryPolicy::default();
        assert_eq!(error.retry_after, Some(Duration::from_secs(600)));
        assert_eq!(policy.wait(&error, 1), Duration::from_secs(60));
        let error = classify("records", 503, b"", Some(Duration::from_secs(5)));
        assert_eq!(error.retry_after, None);
    }

    #[test]
    fn backoff_is_full_jitter_and_capped() {
        let policy = RetryPolicy::default();
        for attempt in 1..=10 {
            let ceiling = Duration::from_secs(1)
                .saturating_mul(2u32.saturating_pow(attempt - 1))
                .min(Duration::from_secs(30));
            for _ in 0..50 {
                assert!(policy.backoff(attempt) <= ceiling);
            }
        }
    }

    #[tokio::test]
    async fn rate_limiter_allows_a_burst_then_spaces_requests() {
        let limiter = RateLimiter::new(50);
        let started = Instant::now();
        // Rafale du double (100), puis 25 jetons à 50 par seconde : 0,5 s environ
        for _ in 0..125 {
            limiter.acquire().await;
        }
        let elapsed = started.elapsed();
        assert!(elapsed >= Duration::from_millis(400), "{elapsed:?}");
        assert!(elapsed < Duration::from_secs(3), "{elapsed:?}");
    }

    #[test]
    fn local_endpoints_accept_the_loopback_only() {
        assert!(Endpoints::local("http://127.0.0.1:8080").is_ok());
        assert!(Endpoints::local("http://[::1]:8080").is_ok());
        assert!(Endpoints::local("https://127.0.0.1:8080").is_err());
        assert!(Endpoints::local("http://api.scaleway.com").is_err());
        assert!(Endpoints::local("http://10.0.0.1").is_err());
        assert!(Endpoints::production().is_ok_and(|e| e.https_only));
    }

    #[test]
    fn client_builds_with_the_tls_configuration_of_lyxal_crypto() {
        let client = ApiClient::new(
            Endpoints::production().expect("adresses"),
            HttpSettings::default(),
            InfraMetrics::new(),
        );
        assert!(client.is_ok());
    }
}
