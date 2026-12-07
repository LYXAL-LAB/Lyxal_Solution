// SPDX-License-Identifier: AGPL-3.0-only

//! [`HickoryResolver`] : résolveur de production (décision S3) ; lectures validées de DANE
//! (sous-lot 7e, décision W2) par un groupe de serveurs `hickory` sans cache, questions posées
//! avec les bits `DO` et `AD`, bit `AD` de la réponse cru (serveurs en boucle locale ou listés).

use super::dnssec::SharedDnssecState;
use super::{normalize_name, reverse_name, Answer, DnsError, DnsResult, MailResolver, MxRecord};
use super::{DnssecMode, DnssecState, SecureAnswer, SecureResult, TlsaData};
use super::{MAX_RECORDS_PER_ANSWER, MAX_TXT_BYTES};
use async_trait::async_trait;
use futures::StreamExt;
use hickory_resolver::config::{NameServerConfig, ResolverConfig, ResolverOpts};
use hickory_resolver::net::runtime::TokioRuntimeProvider;
use hickory_resolver::net::{DnsError as HickoryDnsError, DnsHandle, NetError};
use hickory_resolver::proto::op::{
    DnsRequest, DnsRequestOptions, DnsResponse, Query, ResponseCode,
};
use hickory_resolver::proto::rr::{Name, RData, RecordType};
use hickory_resolver::{NameServerPool, PoolContext, TlsConfig, TokioResolver};
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};
use std::sync::Arc;
use std::time::Duration;

/// TTL maximal d'une réponse positive gardée en cache (décision S3).
const POSITIVE_MAX_TTL: Duration = Duration::from_secs(3_600);
/// TTL maximal d'une réponse négative gardée en cache (décision S3).
const NEGATIVE_MAX_TTL: Duration = Duration::from_secs(300);
/// Serveurs hors de la boucle locale dont le bit `AD` peut être cru, au plus.
pub const MAX_TRUSTED_AD_SERVERS: usize = 8;

/// Réglages du résolveur (section `[dns]` de l'hôte, plan du lot 5, §11.2). Les bornes sont
/// contrôlées par la configuration de l'hôte ; [`HickoryResolver::new`] les contrôle encore.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DnsConfig {
    /// Serveurs interrogés (UDP puis TCP) ; vide : configuration du système
    /// (`/etc/resolv.conf`).
    pub servers: Vec<SocketAddr>,
    /// Délai par requête (1 à 30 s ; 5 s par défaut).
    pub timeout: Duration,
    /// Essais par requête (1 à 5 ; 2 par défaut).
    pub attempts: usize,
    /// Réponses gardées en cache (0 à 1 000 000 ; 16 384 par défaut).
    pub cache_size: u64,
    /// DNSSEC (sous-lot 7e) : `Off` par défaut ; `TrustAd` exige des serveurs explicites, tous
    /// en boucle locale ou dans `trusted_ad_servers`.
    pub dnssec: DnssecMode,
    /// Serveurs hors de la boucle locale dont le bit `AD` est cru (vide par défaut ;
    /// [`MAX_TRUSTED_AD_SERVERS`] au plus).
    pub trusted_ad_servers: Vec<IpAddr>,
}

impl Default for DnsConfig {
    fn default() -> Self {
        Self {
            servers: Vec::new(),
            timeout: Duration::from_secs(5),
            attempts: 2,
            cache_size: 16_384,
            dnssec: DnssecMode::Off,
            trusted_ad_servers: Vec::new(),
        }
    }
}

/// Construction du résolveur impossible.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum DnsSetupError {
    /// Réglage hors de ses bornes.
    #[error("réglage DNS invalide : {0}")]
    InvalidConfig(&'static str),
    /// Configuration DNS du système illisible.
    #[error("configuration DNS du système illisible")]
    SystemConfig,
    /// Aucun serveur DNS configuré.
    #[error("aucun serveur DNS configuré")]
    NoServers,
}

impl DnsConfig {
    /// Contrôle des bornes du plan (§11.2 du lot 5 ; §9.2 du lot 7).
    pub fn validate(&self) -> Result<(), DnsSetupError> {
        if !(Duration::from_secs(1)..=Duration::from_secs(30)).contains(&self.timeout) {
            return Err(DnsSetupError::InvalidConfig("timeout_seconds : 1 à 30"));
        }
        if !(1..=5).contains(&self.attempts) {
            return Err(DnsSetupError::InvalidConfig("attempts : 1 à 5"));
        }
        if self.cache_size > 1_000_000 {
            return Err(DnsSetupError::InvalidConfig("cache_size : 0 à 1 000 000"));
        }
        if self.trusted_ad_servers.len() > MAX_TRUSTED_AD_SERVERS {
            return Err(DnsSetupError::InvalidConfig(
                "trusted_ad_servers : 8 au plus",
            ));
        }
        if self.dnssec == DnssecMode::TrustAd {
            // Le bit AD n'est cru que d'un résolveur dont le chemin ne peut pas être falsifié
            if self.servers.is_empty() {
                return Err(DnsSetupError::InvalidConfig(
                    "dnssec = trust_ad : serveurs explicites exigés (servers), résolveur local qui valide",
                ));
            }
            if self.servers.iter().any(|server| {
                !server.ip().to_canonical().is_loopback()
                    && !self.trusted_ad_servers.contains(&server.ip())
            }) {
                return Err(DnsSetupError::InvalidConfig(
                    "dnssec = trust_ad : chaque serveur doit être en boucle locale ou dans trusted_ad_servers",
                ));
            }
        }
        Ok(())
    }
}

/// Résolveur `hickory-resolver` d'un nœud, partagé par toutes les sessions (cloner l'instance
/// partage le cache et l'état de la sonde DNSSEC).
#[derive(Clone)]
pub struct HickoryResolver {
    resolver: TokioResolver,
    /// Lectures validées (`dnssec = trust_ad`).
    secure: Option<Arc<SecureLookup>>,
}

/// Groupe de serveurs des lectures validées : sans cache (le résolveur local a le sien), bits
/// `DO` et `AD` posés dans chaque question.
struct SecureLookup {
    pool: NameServerPool<TokioRuntimeProvider>,
    attempts: usize,
    state: SharedDnssecState,
}

impl std::fmt::Debug for HickoryResolver {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("HickoryResolver")
            .field("dnssec", &self.dnssec_state())
            .finish_non_exhaustive()
    }
}

impl HickoryResolver {
    /// Résolveur sur les serveurs configurés, ou ceux du système si la liste est vide. Aucune
    /// validation DNSSEC locale, pas de DNS chiffré ; le fichier `hosts` n'est pas lu (le
    /// courrier suit le DNS). Avec `dnssec = TrustAd`, lectures validées par les mêmes serveurs.
    pub fn new(config: &DnsConfig) -> Result<Self, DnsSetupError> {
        config.validate()?;
        let provider = TokioRuntimeProvider::default();
        let mut builder = if config.servers.is_empty() {
            TokioResolver::builder(provider).map_err(|_| DnsSetupError::SystemConfig)?
        } else {
            let servers = config
                .servers
                .iter()
                .map(|server| name_server(*server))
                .collect();
            TokioResolver::builder_with_config(ResolverConfig::from_name_servers(servers), provider)
        };
        let options = builder.options_mut();
        options.timeout = config.timeout;
        options.attempts = config.attempts;
        options.cache_size = config.cache_size;
        options.positive_max_ttl = Some(POSITIVE_MAX_TTL);
        options.negative_max_ttl = Some(NEGATIVE_MAX_TTL);
        options.use_hosts_file = hickory_resolver::config::ResolveHosts::Never;
        options.preserve_intermediates = false;
        let resolver = builder.build().map_err(|_| DnsSetupError::SystemConfig)?;
        let secure = match config.dnssec {
            DnssecMode::Off => None,
            DnssecMode::TrustAd => {
                let mut options = ResolverOpts::default();
                options.timeout = config.timeout;
                options.attempts = config.attempts;
                options.cache_size = 0;
                let tls = TlsConfig::new().map_err(|_| DnsSetupError::SystemConfig)?;
                let context = Arc::new(PoolContext::new(options, tls));
                let pool = NameServerPool::from_config(
                    config.servers.iter().map(|server| name_server(*server)),
                    context,
                    TokioRuntimeProvider::default(),
                );
                Some(Arc::new(SecureLookup {
                    pool,
                    attempts: config.attempts,
                    state: SharedDnssecState::new(DnssecState::Unknown),
                }))
            }
        };
        Ok(Self { resolver, secure })
    }

    async fn lookup<T>(
        &self,
        name: &str,
        record_type: RecordType,
        mut convert: impl FnMut(&RData) -> Option<T>,
    ) -> DnsResult<T> {
        let name = normalize_name(name).ok_or(DnsError::InvalidName)?;
        let lookup = self
            .resolver
            .lookup(format!("{name}."), record_type)
            .await
            .map_err(map_error)?;
        let records: Vec<T> = lookup
            .answers()
            .iter()
            .filter_map(|record| convert(&record.data))
            .take(MAX_RECORDS_PER_ANSWER)
            .collect();
        if records.is_empty() {
            return Err(DnsError::NoRecords);
        }
        Ok(Answer { records })
    }

    /// Question validée : réponse entière (bit `AD` compris). Les dénégations (`NXDOMAIN`,
    /// aucun enregistrement) rendent `NotFound` et `NoRecords`, sans leur bit `AD`.
    async fn secure_query(
        &self,
        name: Name,
        record_type: RecordType,
    ) -> Result<DnsResponse, DnsError> {
        let secure = self.secure.as_ref().ok_or(DnsError::Temporary)?;
        let mut options = DnsRequestOptions::default();
        options.use_edns = true;
        options.edns_set_dnssec_ok = true;
        options.recursion_desired = true;
        let mut request = DnsRequest::from_query(Query::query(name, record_type), options);
        // AD dans la question : réponse validée demandée (RFC 6840 §5.7)
        request.metadata.authentic_data = true;
        let mut last = DnsError::Temporary;
        for _ in 0..secure.attempts.max(1) {
            match secure.pool.send(request.clone()).next().await {
                Some(Ok(response)) => return Ok(response),
                Some(Err(error)) => {
                    last = map_error(error);
                    if !last.is_temporary() {
                        return Err(last);
                    }
                }
                None => last = DnsError::Temporary,
            }
        }
        Err(last)
    }

    /// Lecture validée d'un nom : enregistrements convertis, bit `AD`, dernier nom d'une suite
    /// de `CNAME`.
    async fn secure_lookup<T>(
        &self,
        name: &str,
        record_type: RecordType,
        mut convert: impl FnMut(&RData) -> Option<T>,
    ) -> SecureResult<T> {
        let name = normalize_name(name).ok_or(DnsError::InvalidName)?;
        let query = Name::from_ascii(format!("{name}.")).map_err(|_| DnsError::InvalidName)?;
        let response = self.secure_query(query, record_type).await?;
        if response.metadata.truncation {
            return Err(DnsError::Temporary);
        }
        let mut target = None;
        let mut records = Vec::new();
        for record in &response.answers {
            if let RData::CNAME(cname) = &record.data {
                target = Some(name_text(&cname.0));
            } else if let Some(converted) = convert(&record.data) {
                if records.len() < MAX_RECORDS_PER_ANSWER {
                    records.push(converted);
                }
            }
        }
        if records.is_empty() {
            return Err(DnsError::NoRecords);
        }
        Ok(SecureAnswer {
            records,
            secure: response.metadata.authentic_data,
            target: target.filter(|target| *target != name),
        })
    }
}

/// Serveur `ip:port` en UDP puis TCP.
fn name_server(server: SocketAddr) -> NameServerConfig {
    let mut name_server = NameServerConfig::udp_and_tcp(server.ip());
    for connection in &mut name_server.connections {
        connection.port = server.port();
    }
    name_server
}

fn map_error(error: NetError) -> DnsError {
    if error.is_nx_domain() {
        DnsError::NotFound
    } else if error.is_no_records_found() {
        DnsError::NoRecords
    } else if matches!(
        error,
        NetError::Dns(HickoryDnsError::ResponseCode(ResponseCode::Refused))
    ) {
        DnsError::Refused
    } else {
        DnsError::Temporary
    }
}

/// Nom d'un enregistrement en minuscules, sans point final.
fn name_text(name: &hickory_resolver::proto::rr::Name) -> String {
    let text = name.to_ascii().to_ascii_lowercase();
    match text.strip_suffix('.') {
        Some(stripped) => stripped.to_string(),
        None => text,
    }
}

#[async_trait]
impl MailResolver for HickoryResolver {
    async fn txt(&self, name: &str) -> DnsResult<String> {
        self.lookup(name, RecordType::TXT, |data| match data {
            RData::TXT(txt) => {
                let length: usize = txt.txt_data.iter().map(|part| part.len()).sum();
                if length > MAX_TXT_BYTES {
                    return None;
                }
                let bytes: Vec<u8> = txt
                    .txt_data
                    .iter()
                    .flat_map(|part| part.iter())
                    .copied()
                    .collect();
                Some(String::from_utf8_lossy(&bytes).into_owned())
            }
            _ => None,
        })
        .await
    }

    async fn mx(&self, name: &str) -> DnsResult<MxRecord> {
        self.lookup(name, RecordType::MX, |data| match data {
            RData::MX(mx) => Some(MxRecord {
                preference: mx.preference,
                exchange: name_text(&mx.exchange),
            }),
            _ => None,
        })
        .await
    }

    async fn ipv4(&self, name: &str) -> DnsResult<Ipv4Addr> {
        self.lookup(name, RecordType::A, |data| match data {
            RData::A(a) => Some(a.0),
            _ => None,
        })
        .await
    }

    async fn ipv6(&self, name: &str) -> DnsResult<Ipv6Addr> {
        self.lookup(name, RecordType::AAAA, |data| match data {
            RData::AAAA(aaaa) => Some(aaaa.0),
            _ => None,
        })
        .await
    }

    async fn ptr(&self, ip: IpAddr) -> DnsResult<String> {
        self.lookup(
            &reverse_name(ip.to_canonical()),
            RecordType::PTR,
            |data| match data {
                RData::PTR(ptr) => Some(name_text(&ptr.0)),
                _ => None,
            },
        )
        .await
    }

    fn dnssec_state(&self) -> DnssecState {
        self.secure
            .as_ref()
            .map_or(DnssecState::Off, |secure| secure.state.get())
    }

    async fn dnssec_probe(&self) -> DnssecState {
        let Some(secure) = &self.secure else {
            return DnssecState::Off;
        };
        // La racine est signée : un résolveur qui valide pose AD sur son SOA
        let state = match self.secure_query(Name::root(), RecordType::SOA).await {
            Ok(response) if response.metadata.authentic_data => DnssecState::Validating,
            _ => DnssecState::NotValidating,
        };
        secure.state.set(state);
        state
    }

    async fn mx_secure(&self, name: &str) -> SecureResult<MxRecord> {
        self.secure_lookup(name, RecordType::MX, |data| match data {
            RData::MX(mx) => Some(MxRecord {
                preference: mx.preference,
                exchange: name_text(&mx.exchange),
            }),
            _ => None,
        })
        .await
    }

    async fn addresses_secure(&self, name: &str, ipv6: bool) -> SecureResult<IpAddr> {
        if ipv6 {
            self.secure_lookup(name, RecordType::AAAA, |data| match data {
                RData::AAAA(aaaa) => Some(IpAddr::V6(aaaa.0)),
                _ => None,
            })
            .await
        } else {
            self.secure_lookup(name, RecordType::A, |data| match data {
                RData::A(a) => Some(IpAddr::V4(a.0)),
                _ => None,
            })
            .await
        }
    }

    async fn cname_secure(&self, name: &str) -> SecureResult<String> {
        let name = normalize_name(name).ok_or(DnsError::InvalidName)?;
        let query = Name::from_ascii(format!("{name}.")).map_err(|_| DnsError::InvalidName)?;
        let response = self.secure_query(query, RecordType::CNAME).await?;
        if response.metadata.truncation {
            return Err(DnsError::Temporary);
        }
        // Seul le CNAME du nom lui-même : le bit AD porte alors sur ce maillon seul
        let records: Vec<String> = response
            .answers
            .iter()
            .filter(|record| name_text(&record.name) == name)
            .filter_map(|record| match &record.data {
                RData::CNAME(cname) => Some(name_text(&cname.0)),
                _ => None,
            })
            .take(1)
            .collect();
        if records.is_empty() {
            return Err(DnsError::NoRecords);
        }
        Ok(SecureAnswer {
            records,
            secure: response.metadata.authentic_data,
            target: None,
        })
    }

    async fn tlsa(&self, name: &str) -> SecureResult<TlsaData> {
        self.secure_lookup(name, RecordType::TLSA, |data| match data {
            RData::TLSA(tlsa) => Some(TlsaData {
                usage: u8::from(tlsa.cert_usage),
                selector: u8::from(tlsa.selector),
                matching: u8::from(tlsa.matching),
                data: tlsa.cert_data.clone(),
            }),
            _ => None,
        })
        .await
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;

    #[test]
    fn bornes_des_reglages() {
        assert!(DnsConfig::default().validate().is_ok());
        let mut config = DnsConfig {
            timeout: Duration::from_secs(31),
            ..DnsConfig::default()
        };
        assert!(config.validate().is_err());
        config.timeout = Duration::from_secs(5);
        config.attempts = 0;
        assert!(config.validate().is_err());
        config.attempts = 2;
        config.cache_size = 1_000_001;
        assert!(config.validate().is_err());
        config.cache_size = 0;
        config.dnssec = DnssecMode::TrustAd;
        assert!(
            config.validate().is_err(),
            "trust_ad sans serveur explicite"
        );
        config.servers = vec!["127.0.0.1:53".parse().unwrap(), "[::1]:53".parse().unwrap()];
        assert!(config.validate().is_ok());
        config.servers.push("192.0.2.53:53".parse().unwrap());
        assert!(
            config.validate().is_err(),
            "serveur hors de la boucle locale"
        );
        config.trusted_ad_servers = vec!["192.0.2.53".parse().unwrap()];
        assert!(config.validate().is_ok(), "serveur listé");
        config.trusted_ad_servers = vec!["192.0.2.53".parse().unwrap(); 9];
        assert!(config.validate().is_err());
    }

    #[tokio::test]
    async fn serveurs_explicites_sans_reseau() {
        // Construction seulement : aucune requête n'est envoyée.
        let config = DnsConfig {
            servers: vec!["127.0.0.1:5353".parse().unwrap()],
            ..DnsConfig::default()
        };
        let resolver = HickoryResolver::new(&config).unwrap();
        assert_eq!(
            resolver.txt("nom invalide").await,
            Err(DnsError::InvalidName)
        );
        assert_eq!(resolver.dnssec_state(), DnssecState::Off);
        assert_eq!(resolver.dnssec_probe().await, DnssecState::Off);
        assert_eq!(
            resolver.tlsa("_25._tcp.mx.exemple.test").await,
            Err(DnsError::Temporary),
            "aucune lecture validée sans dnssec"
        );
        let secure = HickoryResolver::new(&DnsConfig {
            dnssec: DnssecMode::TrustAd,
            ..config
        })
        .unwrap();
        assert_eq!(secure.dnssec_state(), DnssecState::Unknown);
    }
}
