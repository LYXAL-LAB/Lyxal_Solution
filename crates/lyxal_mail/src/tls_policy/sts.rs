// SPDX-License-Identifier: AGPL-3.0-only

//! MTA-STS côté envoi (RFC 8461 §3, §5 ; plan du lot 7, §5.1, §5.3).
//!
//! Pour un domaine destinataire (hors route locale et hors relais) :
//!
//! 1. cache mémoire du nœud ([`MEMORY_CACHE_TTL`], [`MEMORY_CACHE_ENTRIES`] domaines au plus,
//!    absences de politique comprises) ;
//! 2. politique valide du cache partagé (`fn::mail_sts_policy_get`) ;
//! 3. TXT `_mta-sts.<domaine>` par le résolveur du nœud : aucun enregistrement `v=STSv1`, ou
//!    plusieurs → pas de nouvelle politique (une politique en cache reste appliquée jusqu'à son
//!    expiration, RFC 8461 §5.1) ; même `id` que la politique en cache → appliquée sans requête ;
//! 4. sinon lecture HTTPS ([`PolicyFetcher`] ; en production [`OutboundPolicyFetcher`] :
//!    `lyxal_outbound` en destination choisie, contrôle SSRF complet, aucune redirection, 64 Kio,
//!    aucune reprise) puis rangement (`fn::mail_sts_policy_store`) ; en échec, la politique en
//!    cache reste appliquée (échec noté sur elle) ; sans politique en cache, le domaine est
//!    traité sans politique et l'échec est rendu ([`StsLookup::FetchFailed`]) pour TLS-RPT.
//!
//! Une politique en mode `none` est traitée comme une absence de politique. Une panne de la base
//! n'empêche pas l'envoi : elle est journalisée et le domaine est lu comme sans cache.

use async_trait::async_trait;
use lyxal_mail_proto::tls_policy::{
    discover, is_policy_content_type, parse_policy, MxPattern, StsDiscovery, StsMode, StsPolicy,
    MAX_POLICY_BYTES,
};
use lyxal_outbound::{
    header, BodyRead, Destination, HostRule, HttpSettings, HttpVersion, Method, OutboundClient,
    OutboundError, OutboundRequest, RetryPolicy,
};
use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use super::TlsFailure;
use crate::dns::MailResolver;
use crate::error::MailError;
use crate::models::{
    MailDatetime, StsDueParams, StsPolicyGetParams, StsPolicyStoreParams, StsStoredPolicy,
};
use crate::outbound::OutboundMetrics;
use crate::store::MailStore;

/// Durée d'une réponse dans le cache mémoire du nœud.
pub const MEMORY_CACHE_TTL: Duration = Duration::from_secs(300);
/// Domaines gardés au plus dans le cache mémoire du nœud.
pub const MEMORY_CACHE_ENTRIES: usize = 10_000;
/// Domaines relus au plus par passage de `mail.sts_refresh`.
const REFRESH_LIMIT: i64 = 1_000;
/// `User-Agent` des lectures de politique.
const USER_AGENT: &str = "lyxal-mail";

/// Politique MTA-STS appliquée à un domaine.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AppliedPolicy {
    /// Identifiant `id=` du TXT lu avec la politique (`policy-id` du rapport TLS).
    pub id: String,
    /// Politique.
    pub policy: StsPolicy,
    /// Lignes de la politique (`policy-string` du rapport TLS).
    pub lines: Vec<String>,
}

impl AppliedPolicy {
    fn new(id: String, policy: StsPolicy) -> Self {
        let lines = policy.lines();
        Self { id, policy, lines }
    }

    /// Mode `enforce`.
    pub fn enforced(&self) -> bool {
        self.policy.mode == StsMode::Enforce
    }
}

/// Politique d'un domaine pour l'envoi.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StsLookup {
    /// Aucune politique (ni TXT ni cache, ou politique en mode `none`) : envoi du lot 6.
    NoPolicy,
    /// Politique annoncée par le DNS, illisible et absente du cache : envoi du lot 6, échec
    /// compté pour TLS-RPT (`sts-policy-fetch-error`, `sts-policy-invalid`).
    FetchFailed(TlsFailure),
    /// Politique `testing` ou `enforce` à appliquer.
    Policy(Arc<AppliedPolicy>),
}

/// Lecture HTTPS d'une politique (`https://mta-sts.<domaine>/.well-known/mta-sts.txt`).
#[async_trait]
pub trait PolicyFetcher: Send + Sync {
    /// Politique lue et contrôlée, ou type d'échec (`sts-policy-fetch-error`,
    /// `sts-policy-invalid`).
    async fn fetch(&self, domain: &str) -> Result<StsPolicy, TlsFailure>;
}

/// Lecture par le client sortant commun `lyxal_outbound` (§11.6 des standards) : destination
/// choisie par un tiers (`UserChosen`, tout hôte public, résolution vérifiée et épinglée,
/// réseaux internes refusés), TLS `WebPki` de `lyxal_crypto`, aucune redirection suivie (RFC 8461
/// §3.3), réponse de [`MAX_POLICY_BYTES`] au plus, aucune reprise (la reprise est celle de la
/// file) ; `200` et `text/plain` exigés.
pub struct OutboundPolicyFetcher {
    client: OutboundClient,
}

impl OutboundPolicyFetcher {
    /// Réglages du client : délai de la requête `timeout` (connexion : 10 s au plus).
    pub fn settings(timeout: Duration) -> HttpSettings {
        HttpSettings {
            connect_timeout: timeout.min(Duration::from_secs(10)),
            request_timeout: timeout,
            max_response_bytes: MAX_POLICY_BYTES,
            retry: RetryPolicy::NONE,
            version: HttpVersion::Http1,
            system_proxy: false,
        }
    }

    /// Lecteur de production, délai de requête `timeout`.
    pub fn new(timeout: Duration) -> Result<Self, OutboundError> {
        Ok(Self {
            client: OutboundClient::new(USER_AGENT, Self::settings(timeout))?,
        })
    }

    /// Lecteur sur un client déjà construit (essais : `OutboundClient::for_local_tests`).
    pub fn with_client(client: OutboundClient) -> Self {
        Self { client }
    }

    /// `User-Agent` des lectures.
    pub fn user_agent() -> &'static str {
        USER_AGENT
    }
}

#[async_trait]
impl PolicyFetcher for OutboundPolicyFetcher {
    async fn fetch(&self, domain: &str) -> Result<StsPolicy, TlsFailure> {
        let url = format!("https://mta-sts.{domain}/.well-known/mta-sts.txt");
        let request = OutboundRequest::new(
            "mail.sts_policy",
            Method::GET,
            Destination::UserChosen {
                url: &url,
                hosts: HostRule::AnyPublic,
                allowed_hosts: &[],
            },
        )
        .read(BodyRead::Strict)
        .max_attempts(1);
        let response = self.client.send(request).await.map_err(|error| {
            tracing::debug!(failure = ?error.failure, "politique MTA-STS illisible");
            TlsFailure::StsPolicyFetchError
        })?;
        // Redirection jamais suivie (RFC 8461 §3.3) : tout autre statut que 200 est un échec
        if response.status != 200 {
            return Err(TlsFailure::StsPolicyFetchError);
        }
        let content_type = response
            .headers
            .get(header::CONTENT_TYPE)
            .and_then(|value| value.to_str().ok())
            .unwrap_or_default();
        if !is_policy_content_type(content_type) {
            return Err(TlsFailure::StsPolicyInvalid);
        }
        parse_policy(response.body_bytes()).map_err(|_| TlsFailure::StsPolicyInvalid)
    }
}

/// Nom de domaine ASCII utilisable dans `_mta-sts.<domaine>` et l'adresse de la politique.
fn valid_domain(domain: &str) -> Option<String> {
    let domain = domain.trim_end_matches('.').to_ascii_lowercase();
    let ok = !domain.is_empty()
        && domain.len() <= 253
        && domain.contains('.')
        && domain.split('.').all(|label| {
            !label.is_empty()
                && label.len() <= 63
                && label
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
        });
    ok.then_some(domain)
}

/// Politique du cache partagé encore valide.
struct Cached {
    policy: Arc<AppliedPolicy>,
    expires: Instant,
}

fn from_stored(stored: &StsStoredPolicy) -> Option<Cached> {
    let mode = StsMode::parse(&stored.mode)?;
    let mx = stored
        .mx
        .iter()
        .map(|pattern| MxPattern::parse(pattern))
        .collect::<Option<Vec<_>>>()?;
    let remaining = stored
        .expires_at
        .timestamp()
        .saturating_sub(MailDatetime::now().timestamp());
    let remaining = u64::try_from(remaining).ok().filter(|left| *left > 0)?;
    Some(Cached {
        policy: Arc::new(AppliedPolicy::new(
            stored.txt_id.clone(),
            StsPolicy {
                mode,
                mx,
                max_age: u64::try_from(stored.max_age).unwrap_or(0),
            },
        )),
        expires: Instant::now() + Duration::from_secs(remaining),
    })
}

/// Résolution des politiques MTA-STS du nœud.
pub struct StsResolver {
    resolver: Arc<dyn MailResolver>,
    store: MailStore,
    fetcher: Arc<dyn PolicyFetcher>,
    metrics: Arc<OutboundMetrics>,
    memory: Mutex<HashMap<String, (Instant, StsLookup)>>,
}

impl std::fmt::Debug for StsResolver {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StsResolver").finish_non_exhaustive()
    }
}

/// Issue de la relecture d'un domaine par `mail.sts_refresh`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Refreshed {
    Stored,
    Absent,
    Failed,
}

impl StsResolver {
    /// Résolution par le résolveur DNS du nœud, le cache partagé de la session système `store`
    /// et le lecteur `fetcher` ; mesures de l'envoi `metrics`.
    pub fn new(
        resolver: Arc<dyn MailResolver>,
        store: MailStore,
        fetcher: Arc<dyn PolicyFetcher>,
        metrics: Arc<OutboundMetrics>,
    ) -> Self {
        Self {
            resolver,
            store,
            fetcher,
            metrics,
            memory: Mutex::new(HashMap::new()),
        }
    }

    fn remembered(&self, domain: &str) -> Option<StsLookup> {
        let memory = self.memory.lock().unwrap_or_else(PoisonError::into_inner);
        memory
            .get(domain)
            .filter(|(until, _)| *until > Instant::now())
            .map(|(_, lookup)| lookup.clone())
    }

    fn remember(&self, domain: &str, lookup: &StsLookup, until: Instant) {
        let mut memory = self.memory.lock().unwrap_or_else(PoisonError::into_inner);
        if memory.len() >= MEMORY_CACHE_ENTRIES && !memory.contains_key(domain) {
            let now = Instant::now();
            memory.retain(|_, (until, _)| *until > now);
            if memory.len() >= MEMORY_CACHE_ENTRIES {
                memory.clear();
            }
        }
        memory.insert(domain.to_string(), (until, lookup.clone()));
    }

    fn forget(&self, domain: &str) {
        self.memory
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .remove(domain);
    }

    async fn shared(&self, domain: &str) -> Option<Cached> {
        match self
            .store
            .sts_policy_get(StsPolicyGetParams {
                domains: vec![domain.to_string()],
            })
            .await
        {
            Ok(found) => found
                .policies
                .iter()
                .find(|policy| policy.domain == domain)
                .and_then(from_stored),
            Err(error) => {
                tracing::warn!(code = %MailError::from(error).code(), "cache des politiques MTA-STS illisible : domaine lu sans cache");
                None
            }
        }
    }

    async fn txt_id(&self, domain: &str) -> Option<String> {
        match self.resolver.txt(&format!("_mta-sts.{domain}")).await {
            Ok(answer) => match discover(answer.records.iter().map(String::as_str)) {
                StsDiscovery::Found(record) => Some(record.id),
                StsDiscovery::None | StsDiscovery::Invalid => None,
            },
            Err(error) => {
                if !error.is_absent() {
                    tracing::debug!(%error, "TXT _mta-sts illisible");
                }
                None
            }
        }
    }

    async fn store_policy(&self, domain: &str, id: &str, policy: &StsPolicy) {
        let params = StsPolicyStoreParams {
            domain: domain.to_string(),
            txt_id: Some(id.to_string()),
            mode: Some(policy.mode.as_str().to_string()),
            mx: Some(policy.mx.iter().map(ToString::to_string).collect()),
            max_age: Some(i64::try_from(policy.max_age).unwrap_or(i64::MAX)),
            error: None,
        };
        if let Err(error) = self.store.sts_policy_store(params).await {
            tracing::warn!(code = %MailError::from(error).code(), "politique MTA-STS non rangée : appliquée par ce nœud seulement");
        }
    }

    async fn note_failure(&self, domain: &str, failure: TlsFailure) {
        let params = StsPolicyStoreParams {
            domain: domain.to_string(),
            error: Some(failure.as_str().to_string()),
            ..StsPolicyStoreParams::default()
        };
        if let Err(error) = self.store.sts_policy_store(params).await {
            tracing::warn!(code = %MailError::from(error).code(), "échec de lecture MTA-STS non noté");
        }
    }

    /// Politique à appliquer à `domain` (domaine destinataire extérieur).
    pub async fn lookup(&self, domain: &str) -> StsLookup {
        let Some(domain) = valid_domain(domain) else {
            return StsLookup::NoPolicy;
        };
        if let Some(lookup) = self.remembered(&domain) {
            self.metrics.sts_cache_hit();
            return lookup;
        }
        let cached = self.shared(&domain).await;
        let txt = self.txt_id(&domain).await;
        let (lookup, valid_until) = match (txt, cached) {
            (Some(id), Some(cached)) if cached.policy.id == id => {
                self.metrics.sts_cache_hit();
                (StsLookup::Policy(cached.policy), Some(cached.expires))
            }
            (Some(id), cached) => match self.fetcher.fetch(&domain).await {
                Ok(policy) => {
                    self.metrics.sts_fetched();
                    self.store_policy(&domain, &id, &policy).await;
                    let expires = Instant::now() + Duration::from_secs(policy.max_age);
                    (
                        StsLookup::Policy(Arc::new(AppliedPolicy::new(id, policy))),
                        Some(expires),
                    )
                }
                Err(failure) => {
                    self.metrics.sts_fetch_failed(failure);
                    match cached {
                        Some(cached) => {
                            // Politique encore valide : elle s'applique (RFC 8461 §5.1)
                            self.note_failure(&domain, failure).await;
                            (StsLookup::Policy(cached.policy), Some(cached.expires))
                        }
                        None => (StsLookup::FetchFailed(failure), None),
                    }
                }
            },
            (None, Some(cached)) => {
                self.metrics.sts_cache_hit();
                (StsLookup::Policy(cached.policy), Some(cached.expires))
            }
            (None, None) => (StsLookup::NoPolicy, None),
        };
        let lookup = match lookup {
            StsLookup::Policy(policy) if policy.policy.mode == StsMode::None => StsLookup::NoPolicy,
            other => other,
        };
        let mut until = Instant::now() + MEMORY_CACHE_TTL;
        if let Some(valid_until) = valid_until {
            until = until.min(valid_until);
        }
        self.remember(&domain, &lookup, until);
        lookup
    }

    /// Relecture d'un domaine dont la politique expire bientôt : TXT puis HTTPS ; sans TXT, la
    /// politique expire d'elle-même.
    async fn refresh(&self, domain: &str) -> Refreshed {
        let Some(domain) = valid_domain(domain) else {
            return Refreshed::Absent;
        };
        self.forget(&domain);
        let Some(id) = self.txt_id(&domain).await else {
            return Refreshed::Absent;
        };
        match self.fetcher.fetch(&domain).await {
            Ok(policy) => {
                self.metrics.sts_fetched();
                self.store_policy(&domain, &id, &policy).await;
                Refreshed::Stored
            }
            Err(failure) => {
                self.metrics.sts_fetch_failed(failure);
                self.note_failure(&domain, failure).await;
                Refreshed::Failed
            }
        }
    }
}

/// Bilan d'un passage de `mail.sts_refresh`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct StsRefreshReport {
    /// Politiques relues et rangées.
    pub refreshed: u64,
    /// Domaines sans TXT `_mta-sts` (politique laissée à son expiration).
    pub absent: u64,
    /// Relectures en échec (notées sur la politique en cache).
    pub failed: u64,
    /// Politiques expirées depuis plus de 7 jours retirées.
    pub expired: u64,
}

/// Tâche `mail.sts_refresh` (toutes les heures) : politiques qui expirent dans les 24 heures
/// relues, politiques expirées depuis plus de 7 jours retirées (`fn::mail_sts_due`).
#[derive(Clone)]
pub struct StsRefresher {
    resolver: Arc<StsResolver>,
    store: MailStore,
}

impl StsRefresher {
    /// Relecture par `resolver`, sur la session système `store`.
    pub fn new(resolver: Arc<StsResolver>, store: MailStore) -> Self {
        Self { resolver, store }
    }

    /// Un passage.
    pub async fn run(&self) -> Result<StsRefreshReport, MailError> {
        let due = self
            .store
            .sts_due(StsDueParams {
                limit: Some(REFRESH_LIMIT),
            })
            .await?;
        let mut report = StsRefreshReport {
            expired: u64::try_from(due.expired).unwrap_or(0),
            ..StsRefreshReport::default()
        };
        for domain in &due.refresh {
            match self.resolver.refresh(domain).await {
                Refreshed::Stored => report.refreshed += 1,
                Refreshed::Absent => report.absent += 1,
                Refreshed::Failed => report.failed += 1,
            }
        }
        Ok(report)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn domaines_utilisables() {
        assert_eq!(valid_domain("Exemple.FR."), Some("exemple.fr".into()));
        assert_eq!(valid_domain("localhost"), None);
        assert_eq!(valid_domain("a b.fr"), None);
        assert_eq!(valid_domain("x/y.fr"), None);
    }

    #[test]
    fn reglages_du_client() {
        let settings = OutboundPolicyFetcher::settings(Duration::from_secs(30));
        assert_eq!(settings.max_response_bytes, MAX_POLICY_BYTES);
        assert_eq!(settings.retry.attempts, 1);
        assert_eq!(settings.connect_timeout, Duration::from_secs(10));
    }
}
