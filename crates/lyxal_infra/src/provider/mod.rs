//! Contrat des fournisseurs : un adaptateur par hébergeur, derrière les traits
//! [`DnsProvider`] (zones et enregistrements DNS) et [`HostingProvider`] (adresses IP, nom
//! inverse, serveurs), construit pour un compte par le [`ProviderRegistry`] avec la clé lue dans
//! `lyxal_secrets`. Les valeurs échangées avec le reste du crate sont en forme canonique
//! ([`canonical`]) ; le format propre à chaque API reste dans son adaptateur.
//!
//! Le code n'appelle que les chemins de lecture des zones, des enregistrements, des adresses IP,
//! des serveurs et des groupes de sécurité, le chemin de la modification groupée des
//! enregistrements et celui du nom inverse d'une adresse : achat, renouvellement, suppression ou
//! vidage de zone, création, modification ou suppression de serveur, changement d'un groupe de
//! sécurité (le port 25 compris) n'existent pas dans ce crate.

//!
//! Les appels HTTP passent par le client sortant commun `lyxal_outbound` (décision L3 du plan des
//! connecteurs) : adresse fixe ([`Endpoints`]), TLS de `lyxal_crypto`, débit par compte, reprises
//! des règles I17, `outcome_unknown` ; ce crate garde la traduction en codes `INFRA_*` et le
//! classement des réponses Scaleway (`scaleway`).

pub mod canonical;
#[cfg(any(test, feature = "test-provider"))]
pub mod fake;
pub(crate) mod scaleway;

use async_trait::async_trait;
use lyxal_crypto::SecretBytes;
use lyxal_outbound::{
    AttemptObserver, Failure, FixedUrl, HttpSettings, OutboundClient, OutboundError,
    OutboundResponse, RateLimiter,
};
use lyxal_runtime::worker::CancellationToken;
use std::collections::HashMap;
use std::fmt;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use crate::models::{
    DiscoveredZone, IpVersion, ObservedRecord, ProviderZoneStatus, ScalewaySettings, SentChange,
};

/// Clé refusée par l'hébergeur.
pub const CODE_AUTH: &str = "INFRA_PROVIDER_AUTH";
/// Changement ou requête refusé.
pub const CODE_REJECTED: &str = "INFRA_PROVIDER_REJECTED";
/// Zone disparue chez l'hébergeur.
pub const CODE_NOT_FOUND: &str = "INFRA_PROVIDER_NOT_FOUND";
/// Quota atteint.
pub const CODE_QUOTA: &str = "INFRA_PROVIDER_QUOTA";
/// Débit dépassé (`429`).
pub const CODE_RATE_LIMITED: &str = "INFRA_PROVIDER_RATE_LIMITED";
/// Hébergeur indisponible (`5xx`, réseau, délai).
pub const CODE_UNAVAILABLE: &str = "INFRA_PROVIDER_UNAVAILABLE";
/// Réponse illisible.
pub const CODE_RESPONSE_INVALID: &str = "INFRA_PROVIDER_RESPONSE_INVALID";
/// Clé illisible (coffre-fort, format).
pub const CODE_CREDENTIALS_UNAVAILABLE: &str = "INFRA_CREDENTIALS_UNAVAILABLE";
/// Arrêt demandé (jeton d'annulation de la tâche) avant l'envoi d'une requête.
pub const CODE_CANCELLED: &str = "INFRA_PASS_CANCELLED";

/// Classe d'une erreur de l'hébergeur : elle décide de la reprise.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProviderErrorClass {
    /// Refus définitif (`4xx`, quota, zone disparue) : aucune reprise.
    Permanent,
    /// Échec passager (`5xx`, `transient_state`, `locked`, réseau, délai, réponse illisible).
    Transient,
    /// Débit dépassé (`429`), attente de `Retry-After` puis reprise.
    RateLimited,
    /// Clé refusée : le compte passe en échec, aucune autre zone du compte n'est tentée.
    Auth,
}

/// Erreur d'un appel à l'hébergeur. `detail` ne porte ni clé, ni corps de réponse, ni nom de
/// domaine : opération, statut HTTP et type d'erreur de l'API seulement.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{code} : {detail}")]
pub struct ProviderError {
    /// Classe.
    pub class: ProviderErrorClass,
    /// Code `INFRA_PROVIDER_*` ou `INFRA_CREDENTIALS_UNAVAILABLE`.
    pub code: &'static str,
    /// Statut HTTP de la réponse.
    pub status: Option<u16>,
    /// Attente demandée par l'hébergeur (`Retry-After`, bornée).
    pub retry_after: Option<Duration>,
    /// Détail sans secret ni nom.
    pub detail: String,
    /// Écriture dont l'issue est inconnue : requête partie, puis coupure, délai dépassé, réponse
    /// interrompue ou `5xx`. Elle a pu être appliquée : elle n'est jamais rejouée, la passe
    /// suivante relit la zone.
    pub outcome_unknown: bool,
}

impl ProviderError {
    /// Erreur de la classe et du code donnés.
    pub fn new(class: ProviderErrorClass, code: &'static str, detail: impl Into<String>) -> Self {
        Self {
            class,
            code,
            status: None,
            retry_after: None,
            detail: detail.into(),
            outcome_unknown: false,
        }
    }

    /// Arrêt demandé avant l'envoi d'une requête (rien n'est parti).
    pub fn cancelled(operation: &str) -> Self {
        Self::new(
            ProviderErrorClass::Transient,
            CODE_CANCELLED,
            format!("{operation} : arrêt demandé"),
        )
    }

    /// Vrai si l'appel a été arrêté par le jeton d'annulation avant l'envoi.
    pub fn is_cancelled(&self) -> bool {
        self.code == CODE_CANCELLED
    }

    /// Réponse illisible (format inattendu, trop grande).
    pub fn invalid_response(detail: impl Into<String>) -> Self {
        Self::new(ProviderErrorClass::Transient, CODE_RESPONSE_INVALID, detail)
    }

    /// Clé absente, illisible ou mal formée.
    pub fn credentials(detail: impl Into<String>) -> Self {
        Self::new(
            ProviderErrorClass::Transient,
            CODE_CREDENTIALS_UNAVAILABLE,
            detail,
        )
    }

    /// Statut HTTP noté.
    pub fn with_status(mut self, status: u16) -> Self {
        self.status = Some(status);
        self
    }

    /// Vrai si une passe suivante peut réussir sans intervention humaine.
    pub fn is_retryable(&self) -> bool {
        matches!(
            self.class,
            ProviderErrorClass::Transient | ProviderErrorClass::RateLimited
        )
    }
}

/// Hébergeur d'un compte.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProviderKind {
    /// Scaleway (`/domain/v2beta1`).
    Scaleway,
}

impl ProviderKind {
    /// Fournisseur d'un compte (`infra_account.provider`) ; inconnu : `None`.
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "scaleway" => Some(Self::Scaleway),
            _ => None,
        }
    }

    /// Nom du fournisseur.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Scaleway => "scaleway",
        }
    }
}

/// Ce que sait faire l'API d'un fournisseur.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DnsCapabilities {
    /// Champ de commentaire (marque `lyxal:<clé>`).
    pub comment: bool,
    /// Plusieurs changements en une requête.
    pub batch: bool,
    /// Types d'enregistrements écrits.
    pub types: &'static [&'static str],
    /// Taille maximale d'une chaîne d'un TXT, en octets.
    pub txt_chunk: usize,
}

/// Zone chez le fournisseur (`infra_zone.provider_ref`).
#[derive(Clone, PartialEq, Eq)]
pub struct ZoneRef {
    /// Nom de la zone chez le fournisseur.
    pub name: String,
}

impl fmt::Debug for ZoneRef {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Nom de domaine hors des journaux
        f.debug_struct("ZoneRef").finish_non_exhaustive()
    }
}

/// Zone lue chez le fournisseur.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProviderZone {
    /// Statut.
    pub status: ProviderZoneStatus,
    /// Serveurs de noms (minuscules, sans point final).
    pub nameservers: Vec<String>,
}

/// Résultat de l'essai d'un compte : clé acceptée et zones visibles.
#[derive(Debug, Clone, PartialEq)]
pub struct AccountProbe {
    /// Zones visibles (1 000 au plus).
    pub zones: Vec<DiscoveredZone>,
}

/// Fournisseur DNS d'un compte (une instance par compte et par passe, clé lue du coffre-fort).
#[async_trait]
pub trait DnsProvider: Send + Sync {
    /// Hébergeur.
    fn kind(&self) -> ProviderKind;

    /// Ce que sait faire son API.
    fn capabilities(&self) -> DnsCapabilities;

    /// Clé valide et zones visibles.
    async fn probe(&self) -> Result<AccountProbe, ProviderError>;

    /// Statut et serveurs de noms d'une zone.
    async fn zone(&self, zone: &ZoneRef) -> Result<ProviderZone, ProviderError>;

    /// Tous les enregistrements d'une zone, en forme canonique.
    async fn records(&self, zone: &ZoneRef) -> Result<Vec<ObservedRecord>, ProviderError>;

    /// Écrit les changements en une requête (tout ou rien) ; rend, rang pour rang,
    /// l'identifiant attribué à chaque ajout (`None` s'il n'a pas pu être retrouvé : la marque
    /// `lyxal:` le rattachera à la passe suivante), `None` pour une modification ou une
    /// suppression. Une erreur `outcome_unknown` dit que l'écriture a pu être faite : elle
    /// n'est pas rejouée.
    async fn apply(
        &self,
        zone: &ZoneRef,
        changes: &[SentChange],
    ) -> Result<Vec<Option<String>>, ProviderError>;
}

/// Adresse IP lue chez l'hébergeur, en forme canonique.
#[derive(Clone, PartialEq, Eq)]
pub struct ProviderIp {
    /// Identifiant chez le fournisseur.
    pub provider_id: String,
    /// Adresse canonique (IPv4 pointée, IPv6 compressée en minuscules) : pour un préfixe IPv6,
    /// l'adresse suivie (adresse du serveur dans le préfixe, sinon la première du préfixe).
    pub address: String,
    /// Famille.
    pub version: IpVersion,
    /// Zone de disponibilité (IPv4, API Instance).
    pub provider_zone: Option<String>,
    /// Région (IPv6, API IPAM).
    pub region: Option<String>,
    /// Serveur qui porte l'adresse (identifiant chez le fournisseur), s'il est connu.
    pub server: Option<String>,
    /// Nom inverse (minuscules, sans point final) ; `None` : nom par défaut de l'hébergeur.
    pub reverse: Option<String>,
}

impl fmt::Debug for ProviderIp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Adresse et nom hors des journaux
        f.debug_struct("ProviderIp")
            .field("version", &self.version)
            .finish_non_exhaustive()
    }
}

/// Adresse IP dont le nom inverse est écrit.
#[derive(Clone, PartialEq, Eq)]
pub struct ProviderIpRef {
    /// Identifiant chez le fournisseur.
    pub provider_id: String,
    /// Adresse canonique.
    pub address: String,
    /// Famille.
    pub version: IpVersion,
    /// Zone de disponibilité (IPv4).
    pub provider_zone: Option<String>,
    /// Région (IPv6).
    pub region: Option<String>,
}

impl fmt::Debug for ProviderIpRef {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ProviderIpRef")
            .field("version", &self.version)
            .finish_non_exhaustive()
    }
}

/// Serveur lu chez l'hébergeur (lecture seule).
#[derive(Clone, PartialEq, Eq)]
pub struct ProviderServer {
    /// Identifiant chez le fournisseur.
    pub provider_id: String,
    /// Nom.
    pub name: String,
    /// Zone de disponibilité.
    pub provider_zone: Option<String>,
    /// État (`running`, `stopped`…).
    pub state: String,
    /// Type commercial.
    pub commercial_type: String,
    /// Adresses publiques (forme canonique).
    pub public_ips: Vec<String>,
    /// Groupes de sécurité (identifiants).
    pub security_groups: Vec<String>,
    /// Le groupe de sécurité bloque le courrier sortant (Scaleway : `enable_default_security`).
    pub smtp_blocked: bool,
}

impl fmt::Debug for ProviderServer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ProviderServer")
            .field("smtp_blocked", &self.smtp_blocked)
            .finish_non_exhaustive()
    }
}

/// Adresses IP, nom inverse et serveurs d'un compte (lot 3) : lecture seule, sauf le nom
/// inverse d'une adresse.
#[async_trait]
pub trait HostingProvider: Send + Sync {
    /// Adresses IP publiques du compte (zone et région de ses réglages), noms inverses compris.
    async fn ips(&self) -> Result<Vec<ProviderIp>, ProviderError>;

    /// Écrit le nom inverse de l'adresse (`None` : nom par défaut de l'hébergeur). Une erreur
    /// `outcome_unknown` dit que l'écriture a pu être faite : elle n'est pas rejouée.
    async fn set_reverse(
        &self,
        ip: &ProviderIpRef,
        reverse: Option<&str>,
    ) -> Result<(), ProviderError>;

    /// Serveurs du compte, avec le blocage SMTP de leur groupe de sécurité.
    async fn servers(&self) -> Result<Vec<ProviderServer>, ProviderError>;
}

/// Compte pour lequel construire un fournisseur.
#[derive(Debug, Clone, Copy)]
pub struct ProviderAccount<'a> {
    /// Clé du compte (`infra_account:<clé>`) : un seau de débit par compte.
    pub account: &'a str,
    /// Fournisseur (`infra_account.provider`).
    pub provider: &'a str,
    /// Réglages du fournisseur.
    pub settings: &'a ScalewaySettings,
    /// Débit permis (requêtes par seconde, `infra_settings.requests_per_second`).
    pub requests_per_second: u32,
    /// Jeton d'annulation de la passe : vérifié avant chaque requête et pendant les attentes
    /// (débit, recul, `Retry-After`) ; une lecture en cours est abandonnée, une écriture partie
    /// est menée à son terme.
    pub cancellation: &'a CancellationToken,
}

fn unknown_provider() -> ProviderError {
    ProviderError::new(
        ProviderErrorClass::Permanent,
        CODE_REJECTED,
        "fournisseur inconnu",
    )
}

/// Adresse de l'API Scaleway (constante du code).
pub const SCALEWAY_API: &str = "https://api.scaleway.com";
/// Nom envoyé dans `User-Agent`.
pub const USER_AGENT: &str = "lyxal-infra";

/// Adresses des API : fixées dans le code ; aucune valeur de la base ni d'une personne ne choisit
/// l'hôte appelé.
#[derive(Debug, Clone)]
pub struct Endpoints {
    scaleway: FixedUrl,
}

impl Endpoints {
    /// Adresses de production (constantes du code), HTTPS seulement.
    pub fn production() -> Result<Self, ProviderError> {
        Ok(Self {
            scaleway: FixedUrl::production(SCALEWAY_API)
                .map_err(|_| rejected("adresse d'API invalide"))?,
        })
    }

    /// Réservé aux essais : faux fournisseur servi sous `base` (`http://127.0.0.1:<port>`).
    /// Toute adresse hors de la boucle locale est refusée.
    pub fn local(base: &str) -> Result<Self, ProviderError> {
        Ok(Self {
            scaleway: FixedUrl::local(base)
                .map_err(|_| rejected("faux fournisseur : http://127.0.0.1 seulement"))?,
        })
    }

    /// Adresse de base de l'API Scaleway.
    pub(crate) fn scaleway(&self) -> &FixedUrl {
        &self.scaleway
    }
}

fn rejected(detail: &str) -> ProviderError {
    ProviderError::new(ProviderErrorClass::Permanent, CODE_REJECTED, detail)
}

/// Classe d'un échec de transport (sans réponse), pour les mesures et la traduction.
pub(crate) fn transport_class(error: &OutboundError) -> ProviderErrorClass {
    match error.failure {
        Failure::Forbidden | Failure::Invalid => ProviderErrorClass::Permanent,
        _ => ProviderErrorClass::Transient,
    }
}

/// Mesures de chaque essai d'un appel à l'hébergeur, classé comme sa traduction en code.
struct MetricsObserver(crate::InfraMetrics);

impl AttemptObserver for MetricsObserver {
    fn attempt(
        &self,
        _operation: &'static str,
        outcome: Result<&OutboundResponse, &OutboundError>,
        elapsed: Duration,
    ) {
        let outcome = match outcome {
            Ok(response) if response.is_success() => Ok(()),
            Ok(response) => Err(scaleway::response_class(response)),
            Err(error) => Err(transport_class(error)),
        };
        self.0.provider_call(outcome, elapsed);
    }
}

/// Construit l'adaptateur d'un compte : client sortant commun (`lyxal_outbound`), un seau de
/// débit par compte (gardé d'une passe à l'autre). Une copie partage le client et les seaux.
#[derive(Clone)]
pub struct ProviderRegistry {
    http: Arc<OutboundClient>,
    endpoints: Endpoints,
    limiters: Arc<Mutex<HashMap<String, Arc<RateLimiter>>>>,
}

impl fmt::Debug for ProviderRegistry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ProviderRegistry").finish_non_exhaustive()
    }
}

impl ProviderRegistry {
    /// Registre sur les adresses `endpoints` (production, ou faux fournisseur des essais) ;
    /// `settings` : délais, taille des réponses et reprises du client sortant.
    pub fn new(
        endpoints: Endpoints,
        settings: HttpSettings,
        metrics: crate::InfraMetrics,
    ) -> Result<Self, ProviderError> {
        let http = OutboundClient::new(USER_AGENT, settings)
            .map_err(|error| rejected(error.detail))?
            .with_observer(Arc::new(MetricsObserver(metrics)));
        Ok(Self {
            http: Arc::new(http),
            endpoints,
            limiters: Arc::new(Mutex::new(HashMap::new())),
        })
    }

    fn limiter(&self, account: &str, requests_per_second: u32) -> Arc<RateLimiter> {
        let mut limiters = self.limiters.lock().unwrap_or_else(PoisonError::into_inner);
        let limiter = limiters
            .entry(account.to_string())
            .or_insert_with(|| Arc::new(RateLimiter::new(requests_per_second)))
            .clone();
        limiter.set_rate(requests_per_second);
        limiter
    }

    fn scaleway(
        &self,
        account: &ProviderAccount<'_>,
        credentials: SecretBytes,
    ) -> Result<scaleway::ScalewayClient, ProviderError> {
        let credentials = scaleway::ScalewayCredentials::from_json(credentials)?;
        Ok(scaleway::ScalewayClient::new(
            self.http.clone(),
            self.endpoints.scaleway().clone(),
            self.limiter(account.account, account.requests_per_second),
            credentials,
            account.cancellation.clone(),
        ))
    }

    /// Adaptateur DNS du compte `account`, avec sa clé (valeur JSON du coffre-fort, effacée de
    /// la mémoire à la libération). Fournisseur inconnu : `INFRA_PROVIDER_REJECTED` ; clé mal
    /// formée : `INFRA_CREDENTIALS_UNAVAILABLE`.
    pub fn build(
        &self,
        account: ProviderAccount<'_>,
        credentials: SecretBytes,
    ) -> Result<Arc<dyn DnsProvider>, ProviderError> {
        match ProviderKind::parse(account.provider) {
            Some(ProviderKind::Scaleway) => Ok(Arc::new(scaleway::dns::ScalewayDns::new(
                self.scaleway(&account, credentials)?,
                account.settings,
            ))),
            None => Err(unknown_provider()),
        }
    }

    /// Adaptateur d'inventaire (adresses IP, nom inverse, serveurs) du compte `account` : même
    /// clé, même client et même seau de débit que le DNS du compte. Les adresses et serveurs lus
    /// sont ceux de la zone et de la région des réglages du compte (`default_zone`,
    /// `default_region`). Fournisseur inconnu : `INFRA_PROVIDER_REJECTED` ; clé mal formée :
    /// `INFRA_CREDENTIALS_UNAVAILABLE`.
    pub fn build_hosting(
        &self,
        account: ProviderAccount<'_>,
        credentials: SecretBytes,
    ) -> Result<Arc<dyn HostingProvider>, ProviderError> {
        match ProviderKind::parse(account.provider) {
            Some(ProviderKind::Scaleway) => Ok(Arc::new(scaleway::instance::ScalewayHosting::new(
                self.scaleway(&account, credentials)?,
                account.settings,
            ))),
            None => Err(unknown_provider()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn local_endpoints_accept_the_loopback_only() {
        assert!(Endpoints::local("http://127.0.0.1:8080").is_ok());
        assert!(Endpoints::local("http://[::1]:8080").is_ok());
        assert!(Endpoints::local("https://127.0.0.1:8080").is_err());
        assert!(Endpoints::local("http://api.scaleway.com").is_err());
        assert!(Endpoints::local("http://10.0.0.1").is_err());
        assert!(Endpoints::production().is_ok_and(|e| !e.scaleway().is_local()));
    }

    #[test]
    fn registry_builds_with_the_tls_configuration_of_lyxal_crypto() {
        let registry = ProviderRegistry::new(
            Endpoints::production().expect("adresses"),
            HttpSettings::default(),
            crate::InfraMetrics::new(),
        );
        assert!(registry.is_ok());
    }
}
