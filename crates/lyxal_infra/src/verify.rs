//! Vérification de la publication (décision I16) : un enregistrement écrit devient
//! publié quand **tous** les serveurs faisant autorité de la zone le servent. Les serveurs de
//! noms sont ceux lus chez l'hébergeur ; leurs adresses sont résolues, puis chacun est interrogé
//! directement, sans récursion ni cache. Le rattachement de la zone à sa zone parente est aussi
//! contrôlé (serveurs de noms vus par un résolveur récursif).
//!
//! DNS inverse (lot 3) : avant d'écrire le nom inverse d'une adresse, Lyxal contrôle que le nom
//! voulu résout vers l'adresse (`A` ou `AAAA`) sur les serveurs faisant autorité de la zone
//! rattachée qui le couvre, ou par le résolveur récursif si aucune zone rattachée ne le couvre
//! ([`Verifier::forward`]) ; après l'écriture, il lit le nom inverse (`PTR`) par le résolveur
//! récursif ([`Verifier::reverse`]).
//!
//! [`DnsProbe`] est le contrat des questions DNS ; [`HickoryProbe`] l'implémente avec
//! `hickory-resolver` (licence `MIT OR Apache-2.0`, déjà dans l'arbre par `lyxal_auth`) ;
//! [`StaticProbe`] rend des réponses fixées par les essais. Le résolveur de `lyxal_mail` n'est
//! pas réutilisé : il est sous licence AGPL.

use async_trait::async_trait;
use hickory_resolver::config::{NameServerConfig, ResolverConfig};
use hickory_resolver::net::runtime::TokioRuntimeProvider;
use hickory_resolver::proto::rr::{Name, RData, RecordType as WireType};
use hickory_resolver::TokioResolver;
use std::collections::{BTreeSet, HashMap};
use std::net::IpAddr;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use crate::models::{RecordType, VerifyItem};
use crate::provider::canonical;

/// Serveurs faisant autorité injoignables.
pub const CODE_DNS_UNAVAILABLE: &str = "INFRA_DNS_UNAVAILABLE";

/// Échec d'une question DNS (serveur muet, délai, réponse refusée).
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("question DNS en échec : {0}")]
pub struct DnsProbeError(pub String);

/// Questions DNS de la vérification.
#[async_trait]
pub trait DnsProbe: Send + Sync {
    /// Adresses d'un serveur de noms (résolveur récursif).
    async fn addresses(&self, host: &str) -> Result<Vec<IpAddr>, DnsProbeError>;

    /// Valeurs canoniques servies par le serveur faisant autorité `server` pour `name` et
    /// `kind` (aucune : liste vide).
    async fn authoritative(
        &self,
        server: IpAddr,
        name: &str,
        kind: RecordType,
    ) -> Result<Vec<String>, DnsProbeError>;

    /// Serveurs de noms de la zone vus par un résolveur récursif (rattachement à la zone
    /// parente) ; zone inconnue d'Internet : liste vide.
    async fn delegation(&self, zone: &str) -> Result<Vec<String>, DnsProbeError>;

    /// Valeurs canoniques servies par un résolveur récursif pour `name` et `kind` (contrôle du
    /// nom d'un nom inverse hors des zones rattachées) ; aucune : liste vide.
    async fn resolve(&self, name: &str, kind: RecordType) -> Result<Vec<String>, DnsProbeError>;

    /// Noms inverses (`PTR`) de `address` vus par un résolveur récursif ; aucun : liste vide.
    async fn reverse(&self, address: IpAddr) -> Result<Vec<String>, DnsProbeError>;
}

/// Contrôle du nom voulu d'un nom inverse : le nom résout-il vers l'adresse ?
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ForwardAnswer {
    /// Le nom résout vers l'adresse (sur tous les serveurs faisant autorité interrogés).
    Pointing,
    /// Le nom ne résout pas vers l'adresse (absent ou autre adresse).
    Missing,
    /// La question n'a pas abouti (`INFRA_DNS_UNAVAILABLE`).
    Unavailable,
}

/// Réponse de la vérification d'un enregistrement.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VerifyAnswer {
    /// Servi par tous les serveurs faisant autorité.
    pub published: bool,
    /// `INFRA_DNS_UNAVAILABLE` si au moins un serveur n'a pas répondu.
    pub code: Option<&'static str>,
}

/// Vérification de la publication sur les serveurs faisant autorité.
#[derive(Clone)]
pub struct Verifier {
    probe: Arc<dyn DnsProbe>,
}

impl std::fmt::Debug for Verifier {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Verifier").finish_non_exhaustive()
    }
}

fn wire_kind(kind: RecordType) -> &'static str {
    match kind {
        RecordType::A => "A",
        RecordType::Aaaa => "AAAA",
        RecordType::Cname => "CNAME",
        RecordType::Mx => "MX",
        RecordType::Txt => "TXT",
        RecordType::Srv => "SRV",
        RecordType::Caa => "CAA",
    }
}

impl Verifier {
    /// Vérification par `probe`.
    pub fn new(probe: Arc<dyn DnsProbe>) -> Self {
        Self { probe }
    }

    /// Adresses de tous les serveurs de noms ; un nom sans adresse ou injoignable : `Err`.
    async fn servers(&self, nameservers: &[String]) -> Result<Vec<IpAddr>, DnsProbeError> {
        let mut addresses = BTreeSet::new();
        for host in nameservers {
            let found = self.probe.addresses(host).await?;
            if found.is_empty() {
                return Err(DnsProbeError("serveur de noms sans adresse".into()));
            }
            addresses.extend(found);
        }
        Ok(addresses.into_iter().collect())
    }

    /// L'enregistrement est-il servi par tous les serveurs faisant autorité de sa zone ?
    pub async fn verify(&self, item: &VerifyItem) -> VerifyAnswer {
        let unavailable = VerifyAnswer {
            published: false,
            code: Some(CODE_DNS_UNAVAILABLE),
        };
        if item.nameservers.is_empty() {
            return unavailable;
        }
        let servers = match self.servers(&item.nameservers).await {
            Ok(servers) => servers,
            Err(error) => {
                tracing::info!(record = %lyxal_surreal::ToSql::to_sql(&item.record), %error, "serveurs faisant autorité introuvables");
                return unavailable;
            }
        };
        let kind = wire_kind(item.r#type);
        let wanted: BTreeSet<String> = item
            .values
            .iter()
            .map(|v| canonical::value(kind, v))
            .collect();
        let mut published = true;
        let mut silent = false;
        for server in servers {
            match self
                .probe
                .authoritative(server, &item.fqdn, item.r#type)
                .await
            {
                Ok(values) => {
                    let served: BTreeSet<String> =
                        values.iter().map(|v| canonical::value(kind, v)).collect();
                    if !wanted.is_subset(&served) {
                        published = false;
                    }
                }
                Err(_) => {
                    published = false;
                    silent = true;
                }
            }
        }
        VerifyAnswer {
            published,
            code: silent.then_some(CODE_DNS_UNAVAILABLE),
        }
    }

    /// Le nom `name` résout-il vers `address` ? Sur les serveurs faisant autorité `nameservers`
    /// (zone rattachée qui couvre le nom : tous doivent servir l'adresse), sinon par le
    /// résolveur récursif. Une adresse illisible n'est jamais servie.
    pub async fn forward(
        &self,
        name: &str,
        address: &str,
        nameservers: &[String],
    ) -> ForwardAnswer {
        let Ok(ip) = address.parse::<IpAddr>() else {
            return ForwardAnswer::Missing;
        };
        let kind = if ip.is_ipv4() {
            RecordType::A
        } else {
            RecordType::Aaaa
        };
        let wanted = canonical::value(wire_kind(kind), address);
        let contains = |values: &[String]| {
            values
                .iter()
                .any(|v| canonical::value(wire_kind(kind), v) == wanted)
        };
        if nameservers.is_empty() {
            return match self.probe.resolve(name, kind).await {
                Ok(values) if contains(&values) => ForwardAnswer::Pointing,
                Ok(_) => ForwardAnswer::Missing,
                Err(error) => {
                    tracing::info!(%error, "contrôle du nom d'un nom inverse non abouti");
                    ForwardAnswer::Unavailable
                }
            };
        }
        let servers = match self.servers(nameservers).await {
            Ok(servers) => servers,
            Err(error) => {
                tracing::info!(%error, "serveurs faisant autorité introuvables");
                return ForwardAnswer::Unavailable;
            }
        };
        let mut answer = ForwardAnswer::Pointing;
        for server in servers {
            match self.probe.authoritative(server, name, kind).await {
                Ok(values) if contains(&values) => {}
                Ok(_) => {
                    if answer == ForwardAnswer::Pointing {
                        answer = ForwardAnswer::Missing;
                    }
                }
                Err(_) => answer = ForwardAnswer::Unavailable,
            }
        }
        answer
    }

    /// Le DNS inverse de `address` sert-il le nom `name` ?
    pub async fn reverse(&self, address: &str, name: &str) -> VerifyAnswer {
        let Ok(ip) = address.parse::<IpAddr>() else {
            return VerifyAnswer {
                published: false,
                code: None,
            };
        };
        match self.probe.reverse(ip).await {
            Ok(names) => VerifyAnswer {
                published: names
                    .iter()
                    .any(|n| canonical::name(n) == canonical::name(name)),
                code: None,
            },
            Err(error) => {
                tracing::info!(%error, "DNS inverse non lu");
                VerifyAnswer {
                    published: false,
                    code: Some(CODE_DNS_UNAVAILABLE),
                }
            }
        }
    }

    /// Rattachement de la zone `zone` à sa zone parente : `Some(true)` si les serveurs de noms
    /// vus d'Internet comptent ceux de l'hébergeur, `Some(false)` sinon (zone inconnue
    /// comprise), `None` si la question n'a pas abouti.
    pub async fn delegated(&self, zone: &str, provider_nameservers: &[String]) -> Option<bool> {
        if provider_nameservers.is_empty() {
            return None;
        }
        match self.probe.delegation(zone).await {
            Ok(seen) => {
                let seen: BTreeSet<String> = seen.iter().map(|n| canonical::name(n)).collect();
                Some(
                    provider_nameservers
                        .iter()
                        .any(|ns| seen.contains(&canonical::name(ns))),
                )
            }
            Err(error) => {
                tracing::info!(%error, "rattachement de la zone non vérifié");
                None
            }
        }
    }
}

/// Réglages de [`HickoryProbe`] (section `[infra]` de l'hôte).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DnsSettings {
    /// Résolveurs récursifs (adresses des serveurs de noms, rattachement) ; vide : ceux du
    /// système.
    pub servers: Vec<IpAddr>,
    /// Délai d'une question.
    pub timeout: Duration,
}

impl Default for DnsSettings {
    fn default() -> Self {
        Self {
            servers: Vec::new(),
            timeout: Duration::from_secs(5),
        }
    }
}

/// Questions DNS par `hickory-resolver` : un résolveur récursif (système ou réglé) pour les
/// adresses et le rattachement, et une question directe sans récursion ni cache à chaque
/// serveur faisant autorité.
pub struct HickoryProbe {
    recursive: TokioResolver,
    timeout: Duration,
    authoritative: Mutex<HashMap<IpAddr, TokioResolver>>,
}

impl std::fmt::Debug for HickoryProbe {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("HickoryProbe").finish_non_exhaustive()
    }
}

fn setup_error(error: impl std::fmt::Display) -> DnsProbeError {
    DnsProbeError(format!("résolveur : {error}"))
}

impl HickoryProbe {
    /// Résolveur récursif du système (`/etc/resolv.conf`) ou des serveurs `settings.servers`.
    pub fn new(settings: &DnsSettings) -> Result<Self, DnsProbeError> {
        let builder = if settings.servers.is_empty() {
            TokioResolver::builder_tokio().map_err(setup_error)?
        } else {
            let servers = settings
                .servers
                .iter()
                .map(|ip| NameServerConfig::udp_and_tcp(*ip))
                .collect();
            TokioResolver::builder_with_config(
                ResolverConfig::from_name_servers(servers),
                TokioRuntimeProvider::default(),
            )
        };
        let mut builder = builder;
        let options = builder.options_mut();
        options.timeout = settings.timeout;
        options.attempts = 2;
        options.cache_size = 0;
        let recursive = builder.build().map_err(setup_error)?;
        Ok(Self {
            recursive,
            timeout: settings.timeout,
            authoritative: Mutex::new(HashMap::new()),
        })
    }

    fn server(&self, address: IpAddr) -> Result<TokioResolver, DnsProbeError> {
        let mut servers = self
            .authoritative
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        if let Some(resolver) = servers.get(&address) {
            return Ok(resolver.clone());
        }
        let mut builder = TokioResolver::builder_with_config(
            ResolverConfig::from_name_servers(vec![NameServerConfig::udp_and_tcp(address)]),
            TokioRuntimeProvider::default(),
        );
        let options = builder.options_mut();
        options.timeout = self.timeout;
        options.attempts = 2;
        options.cache_size = 0;
        options.recursion_desired = false;
        let resolver = builder.build().map_err(setup_error)?;
        servers.insert(address, resolver.clone());
        Ok(resolver)
    }
}

fn wire_type(kind: RecordType) -> WireType {
    match kind {
        RecordType::A => WireType::A,
        RecordType::Aaaa => WireType::AAAA,
        RecordType::Cname => WireType::CNAME,
        RecordType::Mx => WireType::MX,
        RecordType::Txt => WireType::TXT,
        RecordType::Srv => WireType::SRV,
        RecordType::Caa => WireType::CAA,
    }
}

/// Valeur de présentation d'une réponse (ramenée ensuite en forme canonique).
fn presented(data: &RData) -> Option<String> {
    Some(match data {
        RData::A(a) => a.0.to_string(),
        RData::AAAA(a) => a.0.to_string(),
        RData::CNAME(name) => name.0.to_ascii(),
        RData::MX(mx) => format!("{} {}", mx.preference, mx.exchange.to_ascii()),
        RData::SRV(srv) => format!(
            "{} {} {} {}",
            srv.priority,
            srv.weight,
            srv.port,
            srv.target.to_ascii()
        ),
        RData::TXT(txt) => txt
            .txt_data
            .iter()
            .map(|part| String::from_utf8_lossy(part).into_owned())
            .collect::<String>(),
        RData::CAA(caa) => format!(
            "{} {} \"{}\"",
            caa.flags(),
            caa.tag,
            String::from_utf8_lossy(&caa.value)
        ),
        _ => return None,
    })
}

fn absolute(name: &str) -> String {
    format!("{}.", canonical::name(name))
}

#[async_trait]
impl DnsProbe for HickoryProbe {
    async fn addresses(&self, host: &str) -> Result<Vec<IpAddr>, DnsProbeError> {
        let lookup = self
            .recursive
            .lookup_ip(absolute(host))
            .await
            .map_err(|e| DnsProbeError(e.to_string()))?;
        Ok(lookup.iter().collect())
    }

    async fn authoritative(
        &self,
        server: IpAddr,
        name: &str,
        kind: RecordType,
    ) -> Result<Vec<String>, DnsProbeError> {
        let resolver = self.server(server)?;
        match resolver.lookup(absolute(name), wire_type(kind)).await {
            Ok(lookup) => Ok(lookup
                .answers()
                .iter()
                .filter(|record| record.record_type() == wire_type(kind))
                .filter_map(|record| presented(&record.data))
                .collect()),
            Err(error) if error.is_no_records_found() => Ok(Vec::new()),
            Err(error) => Err(DnsProbeError(error.to_string())),
        }
    }

    async fn resolve(&self, name: &str, kind: RecordType) -> Result<Vec<String>, DnsProbeError> {
        match self.recursive.lookup(absolute(name), wire_type(kind)).await {
            Ok(lookup) => Ok(lookup
                .answers()
                .iter()
                .filter(|record| record.record_type() == wire_type(kind))
                .filter_map(|record| presented(&record.data))
                .collect()),
            Err(error) if error.is_no_records_found() => Ok(Vec::new()),
            Err(error) => Err(DnsProbeError(error.to_string())),
        }
    }

    async fn reverse(&self, address: IpAddr) -> Result<Vec<String>, DnsProbeError> {
        match self
            .recursive
            .lookup(Name::from(address), WireType::PTR)
            .await
        {
            Ok(lookup) => Ok(lookup
                .answers()
                .iter()
                .filter_map(|record| match &record.data {
                    RData::PTR(ptr) => Some(canonical::name(&ptr.0.to_ascii())),
                    _ => None,
                })
                .collect()),
            Err(error) if error.is_no_records_found() => Ok(Vec::new()),
            Err(error) => Err(DnsProbeError(error.to_string())),
        }
    }

    async fn delegation(&self, zone: &str) -> Result<Vec<String>, DnsProbeError> {
        match self.recursive.lookup(absolute(zone), WireType::NS).await {
            Ok(lookup) => Ok(lookup
                .answers()
                .iter()
                .filter_map(|record| match &record.data {
                    RData::NS(ns) => Some(canonical::name(&ns.0.to_ascii())),
                    _ => None,
                })
                .collect()),
            Err(error) if error.is_no_records_found() => Ok(Vec::new()),
            Err(error) => Err(DnsProbeError(error.to_string())),
        }
    }
}

/// Réponses fixées (essais) : adresses par nom de serveur, réponses par (adresse, nom, type),
/// serveurs muets, rattachement par zone. Une question sans réponse fixée rend une liste vide.
#[derive(Default)]
pub struct StaticProbe {
    state: Mutex<StaticState>,
}

#[derive(Default)]
struct StaticState {
    addresses: HashMap<String, Vec<IpAddr>>,
    answers: HashMap<(IpAddr, String, &'static str), Vec<String>>,
    silent: BTreeSet<IpAddr>,
    delegations: HashMap<String, Vec<String>>,
    failing_delegations: BTreeSet<String>,
    recursive: HashMap<(String, &'static str), Vec<String>>,
    reverses: HashMap<IpAddr, Vec<String>>,
    failing_reverses: BTreeSet<IpAddr>,
}

impl std::fmt::Debug for StaticProbe {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StaticProbe").finish_non_exhaustive()
    }
}

impl StaticProbe {
    /// Aucune réponse fixée.
    pub fn new() -> Self {
        Self::default()
    }

    fn with<T>(&self, f: impl FnOnce(&mut StaticState) -> T) -> T {
        f(&mut self.state.lock().unwrap_or_else(PoisonError::into_inner))
    }

    /// Adresses d'un serveur de noms.
    pub fn set_addresses(&self, host: &str, addresses: &[IpAddr]) {
        self.with(|s| {
            s.addresses
                .insert(canonical::name(host), addresses.to_vec())
        });
    }

    /// Valeurs servies par `server` pour `name` et `kind`.
    pub fn serve(&self, server: IpAddr, name: &str, kind: RecordType, values: &[&str]) {
        self.with(|s| {
            s.answers.insert(
                (server, canonical::name(name), wire_kind(kind)),
                values.iter().map(|v| v.to_string()).collect(),
            )
        });
    }

    /// Serveur muet (ou de nouveau joignable).
    pub fn set_silent(&self, server: IpAddr, silent: bool) {
        self.with(|s| {
            if silent {
                s.silent.insert(server);
            } else {
                s.silent.remove(&server);
            }
        });
    }

    /// Serveurs de noms d'une zone vus d'Internet.
    pub fn set_delegation(&self, zone: &str, nameservers: &[&str]) {
        self.with(|s| {
            s.delegations.insert(
                canonical::name(zone),
                nameservers.iter().map(|n| n.to_string()).collect(),
            )
        });
    }

    /// Question de rattachement en échec.
    pub fn fail_delegation(&self, zone: &str) {
        self.with(|s| s.failing_delegations.insert(canonical::name(zone)));
    }

    /// Valeurs servies par le résolveur récursif pour `name` et `kind`.
    pub fn resolve_to(&self, name: &str, kind: RecordType, values: &[&str]) {
        self.with(|s| {
            s.recursive.insert(
                (canonical::name(name), wire_kind(kind)),
                values.iter().map(|v| v.to_string()).collect(),
            )
        });
    }

    /// Noms inverses servis pour `address` (liste vide : aucun).
    pub fn serve_reverse(&self, address: IpAddr, names: &[&str]) {
        self.with(|s| {
            s.reverses
                .insert(address, names.iter().map(|n| n.to_string()).collect())
        });
    }

    /// Question du DNS inverse de `address` en échec (ou de nouveau joignable).
    pub fn fail_reverse(&self, address: IpAddr, failing: bool) {
        self.with(|s| {
            if failing {
                s.failing_reverses.insert(address);
            } else {
                s.failing_reverses.remove(&address);
            }
        });
    }
}

#[async_trait]
impl DnsProbe for StaticProbe {
    async fn addresses(&self, host: &str) -> Result<Vec<IpAddr>, DnsProbeError> {
        Ok(self.with(|s| {
            s.addresses
                .get(&canonical::name(host))
                .cloned()
                .unwrap_or_default()
        }))
    }

    async fn authoritative(
        &self,
        server: IpAddr,
        name: &str,
        kind: RecordType,
    ) -> Result<Vec<String>, DnsProbeError> {
        self.with(|s| {
            if s.silent.contains(&server) {
                return Err(DnsProbeError("serveur muet".into()));
            }
            Ok(s.answers
                .get(&(server, canonical::name(name), wire_kind(kind)))
                .cloned()
                .unwrap_or_default())
        })
    }

    async fn resolve(&self, name: &str, kind: RecordType) -> Result<Vec<String>, DnsProbeError> {
        Ok(self.with(|s| {
            s.recursive
                .get(&(canonical::name(name), wire_kind(kind)))
                .cloned()
                .unwrap_or_default()
        }))
    }

    async fn reverse(&self, address: IpAddr) -> Result<Vec<String>, DnsProbeError> {
        self.with(|s| {
            if s.failing_reverses.contains(&address) {
                return Err(DnsProbeError("délai dépassé".into()));
            }
            Ok(s.reverses.get(&address).cloned().unwrap_or_default())
        })
    }

    async fn delegation(&self, zone: &str) -> Result<Vec<String>, DnsProbeError> {
        let zone = canonical::name(zone);
        self.with(|s| {
            if s.failing_delegations.contains(&zone) {
                return Err(DnsProbeError("délai dépassé".into()));
            }
            Ok(s.delegations.get(&zone).cloned().unwrap_or_default())
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use lyxal_surreal::{Datetime, RecordId};

    const NS0: &str = "ns0.dom.scw.cloud";
    const NS1: &str = "ns1.dom.scw.cloud";

    fn ip(last: u8) -> IpAddr {
        IpAddr::from([192, 0, 2, last])
    }

    fn item(kind: RecordType, values: &[&str]) -> VerifyItem {
        VerifyItem {
            record: RecordId::new("infra_record", "r"),
            zone: RecordId::new("infra_zone", "z"),
            zone_name: "exemple.fr".into(),
            nameservers: vec![NS0.into(), NS1.into()],
            fqdn: "www.exemple.fr".into(),
            r#type: kind,
            values: values.iter().map(|v| v.to_string()).collect(),
            written_at: Datetime::now(),
        }
    }

    fn probe() -> Arc<StaticProbe> {
        let probe = Arc::new(StaticProbe::new());
        probe.set_addresses(NS0, &[ip(1)]);
        probe.set_addresses(NS1, &[ip(2)]);
        probe
    }

    #[tokio::test]
    async fn published_only_when_every_server_serves_every_value() {
        let probe = probe();
        let verifier = Verifier::new(probe.clone());
        let wanted = item(RecordType::A, &["192.0.2.10", "192.0.2.11"]);
        let not_yet = VerifyAnswer {
            published: false,
            code: None,
        };
        // Absent partout
        assert_eq!(verifier.verify(&wanted).await, not_yet);
        // Partiel : un seul serveur
        let both = ["192.0.2.10", "192.0.2.11"];
        probe.serve(ip(1), "www.exemple.fr", RecordType::A, &both);
        assert_eq!(verifier.verify(&wanted).await, not_yet);
        // Le second ne sert qu'une valeur
        probe.serve(ip(2), "www.exemple.fr", RecordType::A, &["192.0.2.10"]);
        assert_eq!(verifier.verify(&wanted).await, not_yet);
        let more = ["192.0.2.11", "192.0.2.10", "192.0.2.99"];
        probe.serve(ip(2), "WWW.exemple.fr.", RecordType::A, &more);
        let published = VerifyAnswer {
            published: true,
            code: None,
        };
        assert_eq!(verifier.verify(&wanted).await, published);
        // Serveur muet : non publié, signalé
        probe.set_silent(ip(2), true);
        let silent = VerifyAnswer {
            published: false,
            code: Some(CODE_DNS_UNAVAILABLE),
        };
        assert_eq!(verifier.verify(&wanted).await, silent);
    }

    #[tokio::test]
    async fn answers_are_compared_in_canonical_form() {
        let probe = probe();
        let verifier = Verifier::new(probe.clone());
        for server in [ip(1), ip(2)] {
            probe.serve(
                server,
                "www.exemple.fr",
                RecordType::Aaaa,
                &["2001:DB8:0:0::1"],
            );
            probe.serve(
                server,
                "www.exemple.fr",
                RecordType::Mx,
                &["10 MX.exemple.fr."],
            );
        }
        let aaaa = item(RecordType::Aaaa, &["2001:db8::1"]);
        assert!(verifier.verify(&aaaa).await.published);
        let mx = item(RecordType::Mx, &["10 mx.exemple.fr"]);
        assert!(verifier.verify(&mx).await.published);
    }

    #[tokio::test]
    async fn unknown_nameservers_make_the_check_unavailable() {
        let verifier = Verifier::new(Arc::new(StaticProbe::new()));
        let answer = verifier.verify(&item(RecordType::A, &["192.0.2.10"])).await;
        assert_eq!(answer.code, Some(CODE_DNS_UNAVAILABLE));
        assert!(!answer.published);
        let mut lonely = item(RecordType::A, &["192.0.2.10"]);
        lonely.nameservers.clear();
        assert_eq!(
            verifier.verify(&lonely).await.code,
            Some(CODE_DNS_UNAVAILABLE)
        );
    }

    #[tokio::test]
    async fn a_reverse_name_must_first_point_to_its_address() {
        let probe = probe();
        let verifier = Verifier::new(probe.clone());
        let servers = [NS0.to_string(), NS1.to_string()];
        let name = "smtp.exemple.fr";
        // Zone rattachée : tous les serveurs faisant autorité doivent servir l'adresse
        assert_eq!(
            verifier.forward(name, "192.0.2.25", &servers).await,
            ForwardAnswer::Missing
        );
        probe.serve(ip(1), name, RecordType::A, &["192.0.2.25"]);
        assert_eq!(
            verifier.forward(name, "192.0.2.25", &servers).await,
            ForwardAnswer::Missing
        );
        probe.serve(ip(2), name, RecordType::A, &["192.0.2.25"]);
        assert_eq!(
            verifier.forward(name, "192.0.2.25", &servers).await,
            ForwardAnswer::Pointing
        );
        probe.set_silent(ip(2), true);
        assert_eq!(
            verifier.forward(name, "192.0.2.25", &servers).await,
            ForwardAnswer::Unavailable
        );
        // Hors zone rattachée : résolveur récursif, IPv6 comparée en forme canonique
        assert_eq!(
            verifier
                .forward("mx.ailleurs.net", "2001:db8::25", &[])
                .await,
            ForwardAnswer::Missing
        );
        probe.resolve_to("mx.ailleurs.net", RecordType::Aaaa, &["2001:DB8:0::25"]);
        assert_eq!(
            verifier
                .forward("mx.ailleurs.net", "2001:db8::25", &[])
                .await,
            ForwardAnswer::Pointing
        );
        assert_eq!(
            verifier.forward(name, "pas une adresse", &servers).await,
            ForwardAnswer::Missing
        );
    }

    #[tokio::test]
    async fn the_reverse_answer_is_compared_in_canonical_form() {
        let probe = probe();
        let verifier = Verifier::new(probe.clone());
        let address = IpAddr::from([192, 0, 2, 25]);
        assert!(
            !verifier
                .reverse("192.0.2.25", "smtp.exemple.fr")
                .await
                .published
        );
        probe.serve_reverse(address, &["SMTP.exemple.fr."]);
        assert!(
            verifier
                .reverse("192.0.2.25", "smtp.exemple.fr")
                .await
                .published
        );
        probe.fail_reverse(address, true);
        assert_eq!(
            verifier.reverse("192.0.2.25", "smtp.exemple.fr").await.code,
            Some(CODE_DNS_UNAVAILABLE)
        );
    }

    #[tokio::test]
    async fn delegation_is_checked_against_the_parent() {
        let probe = probe();
        let verifier = Verifier::new(probe.clone());
        let provider = [NS0.to_string(), NS1.to_string()];
        probe.set_delegation("exemple.fr", &["NS0.DOM.SCW.CLOUD.", "ns1.dom.scw.cloud"]);
        assert_eq!(
            verifier.delegated("exemple.fr", &provider).await,
            Some(true)
        );
        // Zone déléguée ailleurs, ou inconnue d'Internet
        probe.set_delegation("ailleurs.fr", &["ns1.autre.net"]);
        assert_eq!(
            verifier.delegated("ailleurs.fr", &provider).await,
            Some(false)
        );
        assert_eq!(
            verifier.delegated("inconnue.fr", &provider).await,
            Some(false)
        );
        // Question en échec : non vérifié
        probe.fail_delegation("panne.fr");
        assert_eq!(verifier.delegated("panne.fr", &provider).await, None);
        assert_eq!(verifier.delegated("exemple.fr", &[]).await, None);
    }
}
