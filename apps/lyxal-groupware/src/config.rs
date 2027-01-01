// SPDX-License-Identifier: AGPL-3.0-only

//! Configuration de l'hôte : fichiers `config/default.toml`, `config/<LYXAL_ENV>.toml`, puis
//! variables `LYXAL_GROUPWARE__*` (décision G5 : distinctes des `LYXAL__*` de `lyxal-server`).
//! Le mot de passe de la base, la clé secrète d'un support S3 et les clés maîtresses du
//! coffre-fort ne se lisent que dans l'environnement. Tout est validé avant la connexion à la
//! base.
//!
//! Les sections `[secrets]` et `[storage]` sont celles de `lyxal_host::services`, communes aux
//! hôtes, et `[scheduler]` a la forme de celle de `lyxal-server` : elles reçoivent les mêmes
//! valeurs que dans `lyxal-server` (décision M13 du lot 4) : même clé maîtresse du coffre-fort,
//! mêmes supports nommés (disque partagé ou S3), sans quoi un hôte ne lit pas les fichiers écrits
//! par l'autre.

use crate::dav::DavService;
use crate::error::GroupwareError;
use lyxal_host::config::{load_layered, DatabaseConfig, ObservabilityConfig, RuntimeTimeouts};
use lyxal_host::net::IpNetwork;
use lyxal_host::services::{
    is_backend_name, validate_storage, CryptoConfig, SecretsConfig, StorageConfig, SECRET_KEYS,
};
use lyxal_mail::net::{MailProtocol, TlsMode};
use serde::{Deserialize, Deserializer};
use std::collections::BTreeSet;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};
use std::path::{Path, PathBuf};
use std::time::Duration;

/// Préfixe des variables d'environnement de l'hôte.
pub const ENV_PREFIX: &str = "LYXAL_GROUPWARE";

/// Configuration de l'hôte `lyxal-groupware`.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GroupwareConfig {
    pub application: ApplicationConfig,
    pub http: HttpConfig,
    pub database: DatabaseConfig,
    pub runtime: RuntimeTimeouts,
    #[serde(default)]
    pub limits: LimitsConfig,
    /// Certificats des écoutes chiffrées et délais TLS.
    #[serde(default)]
    pub tls: TlsConfig,
    /// Écoutes de courrier ; aucune par défaut.
    #[serde(default)]
    pub listeners: Vec<ListenerConfig>,
    pub observability: GroupwareObservability,
    /// Clé maîtresse du coffre-fort (clés des fichiers chiffrés du courrier), section commune aux
    /// hôtes (`lyxal_host::services`). Sans clé, aucun message n'est déposé ni lu (chiffrement
    /// obligatoire, décision M1) ; si un bucket chiffré existe déjà dans la base, l'hôte refuse
    /// de démarrer (`GROUPWARE_MASTER_KEY_MISSING`).
    #[serde(default)]
    pub secrets: SecretsConfig,
    /// Clé applicative partagée avec `lyxal-server` (section commune aux hôtes,
    /// `lyxal_host::services`) : vérification des mots de passe d'application du dépôt
    /// authentifié (décision E30). Obligatoire dès qu'une écoute `submission` existe
    /// (`GROUPWARE_APPLICATION_KEY_MISSING`).
    #[serde(default)]
    pub crypto: CryptoConfig,
    /// Supports des fichiers et antivirus, section commune aux hôtes (`lyxal_host::services`).
    #[serde(default)]
    pub storage: StorageConfig,
    /// Exécuteurs du planificateur sur ce nœud.
    #[serde(default)]
    pub scheduler: SchedulerConfig,
    /// Courrier : support de ses fichiers, maintenance.
    #[serde(default)]
    pub mail: MailConfig,
    /// Réception SMTP (écoutes `smtp`) : nom de l'hôte, limites, politique DMARC.
    #[serde(default)]
    pub smtp: SmtpSection,
    /// Résolveur DNS du nœud (contrôles SPF, DKIM, DMARC, nom inverse ; MX de l'envoi).
    #[serde(default)]
    pub dns: DnsSection,
    /// Envoi (worker `lyxal_mail:mail.outbound`, lot 6) : limites, délais, TLS, relais.
    #[serde(default)]
    pub outbound: OutboundSection,
    /// IMAP (écoutes `imap`, lot 8) : bornes de la syntaxe, délais, limites par compte, lots.
    #[serde(default)]
    pub imap: ImapSection,
    /// POP3 (écoutes `pop3`, sous-lot 9e du lot 9) : photographie de la boîte, `\Seen` posé par
    /// `RETR`, connexions par compte.
    #[serde(default)]
    pub pop3: Pop3Section,
    /// ManageSieve (écoutes `managesieve`, sous-lot 10d du lot 10) : connexions et cadence des
    /// commandes par compte.
    #[serde(default)]
    pub managesieve: ManageSieveSection,
    /// Index plein texte du courrier (lot 9, sous-lot 9b) : indexation à la remise, worker du
    /// nœud, recherche d'IMAP par l'index.
    #[serde(default)]
    pub search: SearchSection,
    /// Filtres Sieve à la réception (lot 10, sous-lot 10c) : bornes d'une exécution, cache des
    /// scripts compilés du nœud.
    #[serde(default)]
    pub sieve: SieveSection,
    /// Anti-spam de la remise (lot 11, sous-lot 11c) : bornes de l'analyse d'un message et de
    /// ses questions DNS.
    #[serde(default)]
    pub spam: SpamSection,
    /// Rapports DMARC et TLS (lot 7) : bornes de la lecture d'un rapport reçu (7a), collecte
    /// des résultats TLS de l'envoi (7b).
    #[serde(default)]
    pub reports: ReportsSection,
    /// Écoute HTTPS de la politique MTA-STS de nos domaines (lot 7, sous-lot 7b).
    #[serde(default)]
    pub mta_sts: MtaStsSection,
    /// Agendas et contacts (DAV) en HTTPS.
    #[serde(default)]
    pub dav: DavSection,
    /// Courrier en JMAP, en HTTPS.
    #[serde(default)]
    pub jmap: JmapSection,
}

/// Écoute HTTPS des politiques MTA-STS de nos domaines (plan du lot 7 de `lyxal_mail`, §5.4) :
/// désactivée par défaut. Une seule route, `GET /.well-known/mta-sts.txt`, en TLS sur le magasin
/// `[tls]` (certificat de `mta-sts.<domaine>` fourni par l'exploitant), domaine lu dans le nom
/// demandé (SNI et `Host` égaux, sinon `404`). `host` : nom public de l'écoute, cible des
/// `CNAME mta-sts.<domaine>` publiés par `lyxal_infra` ; `proxy_networks` : réseaux des
/// répartiteurs, depuis lesquels l'en-tête PROXY est exigé (décision G9).
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct MtaStsSection {
    pub enabled: bool,
    /// Adresses liées (`[::]:443`).
    pub bind: Vec<SocketAddr>,
    pub host: Option<String>,
    pub proxy_networks: Vec<IpNetwork>,
}

/// Agendas et contacts (README, §4 duodecies) : désactivé par défaut. HTTPS sur
/// `bind`, avec le magasin `[tls]` ; une adresse de `[mta_sts]` peut y figurer, elle n'est liée
/// qu'une fois. `host` : seul nom servi. La clé applicative est obligatoire.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct DavSection {
    pub enabled: bool,
    /// Adresses liées en HTTPS (`[::]:443`).
    pub bind: Vec<SocketAddr>,
    /// Adresses liées en HTTP clair (port 80) : renvoi de la découverte vers HTTPS, jamais de
    /// mot de passe.
    pub redirect_bind: Vec<SocketAddr>,
    pub host: Option<String>,
    /// Réseaux des répartiteurs, depuis lesquels l'en-tête PROXY est exigé (décision G9).
    pub proxy_networks: Vec<IpNetwork>,
    pub requests_per_minute_per_account: u32,
    pub concurrent_requests_per_account: u32,
}

impl Default for DavSection {
    fn default() -> Self {
        Self {
            enabled: false,
            bind: Vec::new(),
            redirect_bind: Vec::new(),
            host: None,
            proxy_networks: Vec::new(),
            requests_per_minute_per_account: 600,
            concurrent_requests_per_account: 8,
        }
    }
}

/// Courrier en JMAP (README, §4 terdecies) : désactivé par défaut. HTTPS sur `bind`, avec le
/// magasin `[tls]` ; une adresse de `[mta_sts]` ou de `[dav]` peut y figurer, elle n'est liée
/// qu'une fois. `host` : seul nom servi, qui peut être celui de `[dav]`. La clé applicative est
/// obligatoire.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct JmapSection {
    pub enabled: bool,
    /// Adresses liées en HTTPS (`[::]:443`).
    pub bind: Vec<SocketAddr>,
    pub host: Option<String>,
    /// Réseaux des répartiteurs, depuis lesquels l'en-tête PROXY est exigé (décision G9).
    pub proxy_networks: Vec<IpNetwork>,
    pub requests_per_minute_per_account: u32,
    /// Contacts servis en JMAP (faux par défaut).
    pub contacts: bool,
    /// Agendas lus en JMAP (faux par défaut).
    pub calendars: bool,
    /// Annoncées aux clients (`maxConcurrentRequests`).
    pub concurrent_requests_per_account: u32,
    /// Mémoire d'une requête et de sa réponse, en octets (16 Mio à 256 Mio).
    pub max_response_bytes: u64,
    /// Connexions de notification ouvertes, EventSource et WebSocket ensemble : par compte…
    pub streams_per_account: u32,
    /// … par personne…
    pub streams_per_person: u32,
    /// … et sur le nœud.
    pub streams_per_node: u32,
    /// Notifications application fermée (`PushSubscription`), par les services push des appareils.
    pub push: bool,
    /// Contact de l'exploitant donné aux services push (`mailto:` ou `https:`), exigé avec `push`.
    pub push_contact: Option<String>,
    /// Services push ajoutés aux services connus : noms d'hôte exacts, d'adresses publiques.
    pub push_hosts: Vec<String>,
}

impl Default for JmapSection {
    fn default() -> Self {
        Self {
            enabled: false,
            bind: Vec::new(),
            host: None,
            proxy_networks: Vec::new(),
            contacts: false,
            calendars: false,
            requests_per_minute_per_account: 600,
            concurrent_requests_per_account: 4,
            max_response_bytes: 32 * 1024 * 1024,
            streams_per_account: 10,
            streams_per_person: 20,
            streams_per_node: 2_000,
            push: false,
            push_contact: None,
            push_hosts: Vec::new(),
        }
    }
}

/// Rapports DMARC et TLS reçus (plan du lot 7 de `lyxal_mail`, §6.1) : bornes de la lecture
/// d'un rapport par `lyxal_mail_proto::report` (valeurs par défaut de `ReportLimits`), contrôlées
/// au démarrage (réglage fautif nommé). Un rapport au-delà d'une borne est accepté et écarté
/// (compté), jamais renvoyé à son émetteur. Le nombre de rapports par domaine et par jour et
/// leur conservation sont réglés dans `mail_settings` (`reports_per_domain_per_day`,
/// `report_retention_days`).
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct ReportsSection {
    /// Rapports émis par l'installation (faux par défaut, décision W9) : collecte des résultats
    /// TLS de l'envoi et des résultats DMARC de la réception par le registre du nœud (worker
    /// `lyxal_mail:mail.report_ledger`, sous-lots 7b et 7c), envoi quotidien des rapports par la
    /// tâche `mail.report_send`. Sans effet sur les rapports reçus.
    pub enabled: bool,
    /// Nom de l'organisation qui rapporte (`org_name`, `organization-name` ; 1 à 256
    /// caractères), exigé quand `enabled`.
    pub organization: Option<String>,
    /// Adresse de contact écrite dans les rapports (`email`, `contact-info`), exigée quand
    /// `enabled`.
    pub contact: Option<String>,
    /// Expéditeur des messages de rapport : un expéditeur des modules (`module_senders`) d'un
    /// domaine actif de l'installation, contrôlé par `lyxal_mail` à chaque dépôt ; exigé quand
    /// `enabled`.
    pub from: Option<String>,
    /// Taille d'une partie du message qui porte le rapport (64 Kio à 64 Mio).
    pub max_part_bytes: usize,
    /// Taille du rapport décompressé (1 Mio à 256 Mio, au moins `max_part_bytes`).
    pub max_decompressed_bytes: usize,
    /// Rapport de décompression (10 à 1 000).
    pub max_ratio: usize,
    /// Lignes d'un rapport DMARC (1 à 100 000).
    pub max_dmarc_records: usize,
    /// Politiques d'un rapport TLS (1 à 100 000).
    pub max_tls_policies: usize,
    /// Échecs détaillés d'une politique TLS (1 à 1 000).
    pub max_failure_details: usize,
    /// Profondeur d'imbrication du document (8 à 128).
    pub max_xml_depth: usize,
    /// Longueur d'un texte du document, en octets (256 à 4 096).
    pub max_text_bytes: usize,
    /// Parties du message essayées (1 à 16).
    pub max_candidate_parts: usize,
    /// Échéance de la lecture, en secondes (1 à 60).
    pub read_seconds: u64,
}

impl Default for ReportsSection {
    fn default() -> Self {
        let d = lyxal_mail::report::ReportLimits::default();
        Self {
            enabled: false,
            organization: None,
            contact: None,
            from: None,
            max_part_bytes: d.max_part_bytes,
            max_decompressed_bytes: d.max_decompressed_bytes,
            max_ratio: d.max_ratio,
            max_dmarc_records: d.max_dmarc_records,
            max_tls_policies: d.max_tls_policies,
            max_failure_details: d.max_failure_details,
            max_xml_depth: d.max_xml_depth,
            max_text_bytes: d.max_text_bytes,
            max_candidate_parts: d.max_candidate_parts,
            read_seconds: d.max_read_time.as_secs(),
        }
    }
}

impl ReportsSection {
    /// Organisation qui rapporte (sous-lot 7c) quand les rapports émis sont activés : `None`
    /// sinon. Réglage absent ou illisible nommé (`reports.organization`, `reports.contact`,
    /// `reports.from`). Le droit de l'expéditeur est contrôlé par `lyxal_mail` à chaque dépôt
    /// (`MAIL_REPORT_SENDER_INVALID`).
    pub fn identity(&self) -> Result<Option<lyxal_mail::ReportIdentity>, GroupwareError> {
        if !self.enabled {
            return Ok(None);
        }
        let invalid = |name: &str, rule: &str| GroupwareError::Configuration {
            message: format!("reports.{name} : {rule} (exigé quand reports.enabled)"),
        };
        let organization = self
            .organization
            .as_deref()
            .map(str::trim)
            .filter(|name| {
                !name.is_empty()
                    && name.chars().count() <= 256
                    && !name.chars().any(char::is_control)
            })
            .ok_or_else(|| invalid("organization", "nom de 1 à 256 caractères"))?;
        let address = |name: &str, value: &Option<String>| {
            value
                .as_deref()
                .map(str::trim)
                .filter(|address| {
                    address.len() <= 254
                        && address.is_ascii()
                        && address.rsplit_once('@').is_some_and(|(local, domain)| {
                            !local.is_empty() && domain.contains('.')
                        })
                        && !address
                            .bytes()
                            .any(|byte| byte.is_ascii_whitespace() || byte.is_ascii_control())
                })
                .map(str::to_ascii_lowercase)
                .ok_or_else(|| invalid(name, "adresse de courrier ASCII"))
        };
        Ok(Some(lyxal_mail::ReportIdentity {
            organization: organization.to_string(),
            contact: address("contact", &self.contact)?,
            from: address("from", &self.from)?,
        }))
    }

    /// Bornes de lecture ; un réglage hors bornes est nommé.
    pub fn limits(&self) -> Result<lyxal_mail::report::ReportLimits, GroupwareError> {
        let checks: [(&str, u64, u64, u64); 10] = [
            (
                "max_part_bytes",
                self.max_part_bytes as u64,
                64 * 1024,
                64 * 1024 * 1024,
            ),
            (
                "max_decompressed_bytes",
                self.max_decompressed_bytes as u64,
                (self.max_part_bytes as u64).max(1024 * 1024),
                256 * 1024 * 1024,
            ),
            ("max_ratio", self.max_ratio as u64, 10, 1_000),
            (
                "max_dmarc_records",
                self.max_dmarc_records as u64,
                1,
                100_000,
            ),
            ("max_tls_policies", self.max_tls_policies as u64, 1, 100_000),
            (
                "max_failure_details",
                self.max_failure_details as u64,
                1,
                1_000,
            ),
            ("max_xml_depth", self.max_xml_depth as u64, 8, 128),
            ("max_text_bytes", self.max_text_bytes as u64, 256, 4_096),
            (
                "max_candidate_parts",
                self.max_candidate_parts as u64,
                1,
                16,
            ),
            ("read_seconds", self.read_seconds, 1, 60),
        ];
        for (name, value, min, max) in checks {
            if value < min || value > max {
                return Err(GroupwareError::Configuration {
                    message: format!("reports.{name} doit être compris entre {min} et {max}"),
                });
            }
        }
        Ok(lyxal_mail::report::ReportLimits {
            max_part_bytes: self.max_part_bytes,
            max_decompressed_bytes: self.max_decompressed_bytes,
            max_ratio: self.max_ratio,
            max_dmarc_records: self.max_dmarc_records,
            max_tls_policies: self.max_tls_policies,
            max_failure_details: self.max_failure_details,
            max_xml_depth: self.max_xml_depth,
            max_text_bytes: self.max_text_bytes,
            max_candidate_parts: self.max_candidate_parts,
            max_read_time: Duration::from_secs(self.read_seconds),
        })
    }
}

/// Filtres Sieve à la réception (plan du lot 10 de `lyxal_mail`, §6) : valeurs par défaut et
/// bornes de `lyxal_mail::SieveSettings`, contrôlées au démarrage (réglage fautif nommé). Ces
/// réglages protègent le nœud ; ce que les scripts peuvent faire (redirections, réponses
/// d'absence) est réglé par organisation dans `mail_settings`.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct SieveSection {
    /// Filtres actifs (vrai par défaut) ; faux : tout message est remis sans filtre. Exigent
    /// `smtp.hostname` (nom du nœud des réponses d'absence).
    pub enabled: bool,
    /// Instructions au plus par exécution (1 000 à 1 000 000).
    pub max_instructions: usize,
    /// Mémoire d'une exécution, réservée sur le budget du nœud (262 144 à 33 554 432 octets).
    pub max_memory_bytes: usize,
    /// Échéance d'une exécution, en millisecondes (10 à 5 000).
    pub deadline_ms: u64,
    /// Texte lu par `body` et `extracttext` (65 536 à 16 777 216 octets).
    pub max_body_bytes: usize,
    /// Taille d'une variable (256 à 65 536 octets).
    pub max_variable_bytes: usize,
    /// Messages produits au plus par exécution (0 à 10).
    pub max_out_messages: usize,
    /// Scripts compilés gardés par le nœud (0 à 1 000 000).
    pub cache_scripts: usize,
}

impl Default for SieveSection {
    fn default() -> Self {
        let d = lyxal_mail::SieveSettings::default();
        Self {
            enabled: true,
            max_instructions: d.max_instructions,
            max_memory_bytes: d.max_memory_bytes,
            deadline_ms: u64::try_from(d.deadline.as_millis()).unwrap_or(200),
            max_body_bytes: d.max_body_bytes,
            max_variable_bytes: d.max_variable_bytes,
            max_out_messages: d.max_out_messages,
            cache_scripts: d.cache_scripts,
        }
    }
}

impl SieveSection {
    /// Réglages du moteur ; un réglage hors bornes est nommé.
    pub fn settings(&self) -> Result<lyxal_mail::SieveSettings, GroupwareError> {
        let settings = lyxal_mail::SieveSettings {
            max_instructions: self.max_instructions,
            max_memory_bytes: self.max_memory_bytes,
            deadline: Duration::from_millis(self.deadline_ms),
            max_body_bytes: self.max_body_bytes,
            max_variable_bytes: self.max_variable_bytes,
            max_out_messages: self.max_out_messages,
            cache_scripts: self.cache_scripts,
        };
        settings
            .validate()
            .map_err(|message| GroupwareError::Configuration { message })?;
        Ok(settings)
    }
}

/// Anti-spam de la remise (plan du lot 11 de `lyxal_mail`, §5) : valeurs par défaut et bornes de
/// `lyxal_mail::SpamSettings`, contrôlées au démarrage (réglage fautif nommé). Ces réglages
/// protègent le nœud ; les seuils, les scores et les listes DNS interrogées se règlent dans
/// `mail_settings` (organisation, installation).
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct SpamSection {
    /// Anti-spam actif (vrai par défaut) ; faux : tout message est remis sans verdict
    /// (`not_scanned`). Exige le résolveur DNS du nœud (écoute `smtp` ou `outbound.enabled`).
    pub enabled: bool,
    /// Texte lu au plus dans tout le message (65 536 à 16 777 216 octets).
    pub max_message_text_bytes: usize,
    /// Texte lu au plus dans une partie du corps (65 536 à 16 777 216 octets).
    pub max_body_text_bytes: usize,
    /// Texte lu au plus dans une pièce jointe (65 536 à 16 777 216 octets).
    pub max_attachment_text_bytes: usize,
    /// Échéance de l'analyse hors DNS, en millisecondes (20 à 2 000).
    pub analysis_deadline_ms: u64,
    /// Délai global des questions DNS d'un message, en millisecondes (200 à 5 000).
    pub dns_deadline_ms: u64,
    /// Questions DNS en vol par message (1 à 64).
    pub dns_in_flight: usize,
    /// Questions aux listes de domaines par message (0 à 50).
    pub dnsbl_domains: usize,
    /// Questions aux listes de liens par message (0 à 50).
    pub dnsbl_urls: usize,
    /// Mémoire des modèles du classifieur gardés par ce nœud, en octets (0 à 8 Gio) ; 0 :
    /// aucun modèle gardé, règles seules.
    pub model_cache_bytes: usize,
    /// Échantillons appris par lot (1 à 2 000).
    pub train_batch: u32,
    /// Attente du worker d'apprentissage quand rien n'est à apprendre, en secondes (10 à 3 600).
    pub train_interval_seconds: u64,
}

impl Default for SpamSection {
    fn default() -> Self {
        let d = lyxal_mail::SpamSettings::default();
        Self {
            enabled: true,
            max_message_text_bytes: d.max_message_text_bytes,
            max_body_text_bytes: d.max_body_text_bytes,
            max_attachment_text_bytes: d.max_attachment_text_bytes,
            analysis_deadline_ms: d.analysis_deadline_ms,
            dns_deadline_ms: d.dns_deadline_ms,
            dns_in_flight: d.dns_in_flight,
            dnsbl_domains: d.dnsbl_domains,
            dnsbl_urls: d.dnsbl_urls,
            model_cache_bytes: d.model_cache_bytes,
            train_batch: d.train_batch,
            train_interval_seconds: d.train_interval_seconds,
        }
    }
}

impl SpamSection {
    /// Réglages du moteur ; un réglage hors bornes est nommé.
    pub fn settings(&self) -> Result<lyxal_mail::SpamSettings, GroupwareError> {
        let settings = lyxal_mail::SpamSettings {
            max_message_text_bytes: self.max_message_text_bytes,
            max_body_text_bytes: self.max_body_text_bytes,
            max_attachment_text_bytes: self.max_attachment_text_bytes,
            analysis_deadline_ms: self.analysis_deadline_ms,
            dns_deadline_ms: self.dns_deadline_ms,
            dns_in_flight: self.dns_in_flight,
            dnsbl_domains: self.dnsbl_domains,
            dnsbl_urls: self.dnsbl_urls,
            model_cache_bytes: self.model_cache_bytes,
            train_batch: self.train_batch,
            train_interval_seconds: self.train_interval_seconds,
        };
        settings
            .validate()
            .map_err(|message| GroupwareError::Configuration { message })?;
        Ok(settings)
    }
}

/// Index plein texte (plan du lot 9 de `lyxal_mail`, §3.6) : valeurs par défaut et bornes de
/// `lyxal_mail::SearchSettings`, contrôlées au démarrage (réglage fautif nommé).
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct SearchSection {
    /// Index actif (vrai par défaut) : sans lui, IMAP cherche le texte par la lecture bornée du
    /// lot 8 et aucun jeton n'est écrit. Exige la clé maîtresse du coffre-fort.
    pub enabled: bool,
    /// Langues des racines d'un mot cherché, codes ISO 639-1 (1 à 4 ; `fr`, `en` par défaut).
    pub languages: Vec<String>,
    /// Contenus réservés par lot du worker (1 à 32).
    pub batch: u32,
    /// Bail d'une réservation, en secondes (30 à 3 600).
    pub lease_seconds: u32,
    /// Attente du worker quand rien n'est à indexer, en secondes (1 à 600).
    pub idle_seconds: u64,
    /// Délai du découpage d'un message, en secondes (1 à 60).
    pub timeout_seconds: u64,
    /// Octets de texte lus au plus par message (64 Kio à 16 Mio), pièces jointes comprises.
    pub max_text_bytes: usize,
    /// Pièces jointes lues au plus par message (0 à 1 000 ; 0 : noms seulement, sous-lot 9c).
    pub attachment_max_count: usize,
    /// Taille au plus d'un document lu, en octets (1 Mio à 256 Mio).
    pub attachment_max_bytes: usize,
    /// Octets décompressés au plus par partie d'une archive ou flux d'un PDF (1 Mio à 1 Gio).
    pub attachment_max_part_bytes: u64,
    /// Octets décompressés au plus pour toutes les pièces jointes d'un message (1 Mio à 1 Gio).
    pub attachment_max_decompressed_bytes: u64,
    /// Temps au plus de la lecture des pièces jointes d'un message, en secondes (1 à 59, moins
    /// que `timeout_seconds` : le corps reste indexé quand un document est trop lent).
    pub attachment_seconds: u64,
}

impl Default for SearchSection {
    fn default() -> Self {
        let d = lyxal_mail::SearchSettings::default();
        Self {
            enabled: true,
            languages: vec!["fr".into(), "en".into()],
            batch: d.batch,
            lease_seconds: d.lease_seconds,
            idle_seconds: d.idle.as_secs(),
            timeout_seconds: d.timeout.as_secs(),
            max_text_bytes: d.limits.max_text_bytes,
            attachment_max_count: d.limits.attachments.max_attachments,
            attachment_max_bytes: d.limits.attachments.extract.max_input_bytes,
            attachment_max_part_bytes: d.limits.attachments.extract.max_part_bytes,
            attachment_max_decompressed_bytes: d.limits.attachments.extract.max_total_bytes,
            attachment_seconds: d.limits.attachments.time.as_secs(),
        }
    }
}

impl SearchSection {
    /// Réglages de l'index ; un réglage hors bornes est nommé.
    pub fn settings(&self) -> Result<lyxal_mail::SearchSettings, GroupwareError> {
        let invalid = |message: &str| GroupwareError::Configuration {
            message: message.to_string(),
        };
        if self.languages.is_empty() || self.languages.len() > 4 {
            return Err(invalid("search.languages : 1 à 4 langues"));
        }
        let mut languages = Vec::new();
        for code in &self.languages {
            let language = lyxal_mail::search::Language::from_code(code).ok_or_else(|| {
                invalid("search.languages : code ISO 639-1 d'une langue à racines (fr, en, de, es, it, pt, nl, sv, da, no, fi, ru, ar, el, hu, ro, ta, tr)")
            })?;
            if !languages.contains(&language) {
                languages.push(language);
            }
        }
        if !(1..=32).contains(&self.batch) {
            return Err(invalid("search.batch doit être compris entre 1 et 32"));
        }
        if !(30..=3_600).contains(&self.lease_seconds) {
            return Err(invalid(
                "search.lease_seconds doit être compris entre 30 et 3600",
            ));
        }
        if !(1..=600).contains(&self.idle_seconds) {
            return Err(invalid(
                "search.idle_seconds doit être compris entre 1 et 600",
            ));
        }
        if !(1..=60).contains(&self.timeout_seconds) {
            return Err(invalid(
                "search.timeout_seconds doit être compris entre 1 et 60",
            ));
        }
        if !(64 * 1024..=16 * 1024 * 1024).contains(&self.max_text_bytes) {
            return Err(invalid(
                "search.max_text_bytes doit être compris entre 65536 et 16777216",
            ));
        }
        if self.attachment_max_count > 1_000 {
            return Err(invalid(
                "search.attachment_max_count doit être compris entre 0 et 1000",
            ));
        }
        const MIB: u64 = 1024 * 1024;
        if !(MIB..=256 * MIB).contains(&(self.attachment_max_bytes as u64)) {
            return Err(invalid(
                "search.attachment_max_bytes doit être compris entre 1048576 et 268435456",
            ));
        }
        if !(MIB..=1024 * MIB).contains(&self.attachment_max_part_bytes) {
            return Err(invalid(
                "search.attachment_max_part_bytes doit être compris entre 1048576 et 1073741824",
            ));
        }
        if !(MIB..=1024 * MIB).contains(&self.attachment_max_decompressed_bytes) {
            return Err(invalid(
                "search.attachment_max_decompressed_bytes doit être compris entre 1048576 et 1073741824",
            ));
        }
        if self.attachment_seconds == 0 || self.attachment_seconds >= self.timeout_seconds {
            return Err(invalid(
                "search.attachment_seconds doit être d'au moins 1 et inférieur à search.timeout_seconds",
            ));
        }
        let defaults = lyxal_mail::SearchSettings::default();
        let default_language = languages.first().copied();
        let mut attachments = defaults.limits.attachments;
        attachments.max_attachments = self.attachment_max_count;
        attachments.extract.max_input_bytes = self.attachment_max_bytes;
        attachments.extract.max_part_bytes = self.attachment_max_part_bytes;
        attachments.extract.max_total_bytes = self.attachment_max_decompressed_bytes;
        attachments.time = Duration::from_secs(self.attachment_seconds);
        Ok(lyxal_mail::SearchSettings {
            languages,
            limits: lyxal_mail::search::TextLimits {
                max_text_bytes: self.max_text_bytes,
                default_language,
                attachments,
                ..defaults.limits
            },
            batch: self.batch,
            lease_seconds: self.lease_seconds,
            idle: Duration::from_secs(self.idle_seconds),
            timeout: Duration::from_secs(self.timeout_seconds),
            ..defaults
        })
    }
}

/// IMAP (plan du lot 8, §15 et §18.2) : valeurs par défaut et bornes de
/// `lyxal_mail::imap::ImapConfig`, contrôlées au démarrage (réglage fautif nommé).
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct ImapSection {
    pub max_line_bytes: usize,
    pub max_command_bytes: usize,
    pub max_append_bytes: u32,
    pub max_auth_failures: u32,
    pub unauthenticated_timeout_seconds: u64,
    pub authenticated_timeout_seconds: u64,
    pub max_connections_per_account: u32,
    pub commands_per_minute_per_account: u32,
    pub max_selected_messages: u32,
    pub fetch_batch: u32,
    pub max_binary_bytes: u64,
    pub max_copy_messages: u32,
    pub write_attempts: u32,
    /// Veille (`IDLE`, sous-lot 8d) : durée avant `* BYE` (300 à 7 200 s).
    pub idle_timeout_seconds: u64,
    /// Signe de vie pendant une veille (0 à 600 s ; 0 : aucun).
    pub idle_keepalive_seconds: u64,
    /// Relectures d'une session réveillée par les notifications, espacées d'au moins
    /// (10 à 5 000 ms).
    pub notify_coalesce_ms: u64,
    /// Recherche (`SEARCH`, sous-lot 8e) : messages parcourus en base au plus (100 à
    /// 10 000 000) ; au-delà, `NO [LIMIT]`.
    pub search_max_messages: u32,
    /// Durée au plus d'une recherche (5 à 600 s).
    pub search_timeout_seconds: u64,
    /// Messages lus au plus pour chercher dans le texte (`BODY`, `TEXT`, `HEADER` hors
    /// enveloppe), après les autres critères (0 à 20 000 ; 0 : toujours refusé).
    pub search_content_max_messages: u32,
    /// Octets lus au plus pour chercher dans le texte (0 à 1 Gio).
    pub search_content_max_bytes: u64,
    /// Tri (`SORT`, sous-lot 9d) : messages trouvés au plus (100 à 2 000 000) ; au-delà,
    /// `NO [LIMIT]`.
    pub sort_max_messages: u32,
    /// Fils (`THREAD`, sous-lot 9d) : messages trouvés au plus (100 à 1 000 000).
    pub thread_max_messages: u32,
}

impl Default for ImapSection {
    fn default() -> Self {
        let d = lyxal_mail::imap::ImapConfig::default();
        Self {
            max_line_bytes: d.max_line_bytes,
            max_command_bytes: d.max_command_bytes,
            max_append_bytes: d.max_append_bytes,
            max_auth_failures: d.max_auth_failures,
            unauthenticated_timeout_seconds: d.unauthenticated_timeout.as_secs(),
            authenticated_timeout_seconds: d.authenticated_timeout.as_secs(),
            max_connections_per_account: d.max_connections_per_account,
            commands_per_minute_per_account: d.commands_per_minute_per_account,
            max_selected_messages: d.max_selected_messages,
            fetch_batch: d.fetch_batch,
            max_binary_bytes: d.max_binary_bytes,
            max_copy_messages: d.max_copy_messages,
            write_attempts: d.write_attempts,
            idle_timeout_seconds: d.idle_timeout.as_secs(),
            idle_keepalive_seconds: d.idle_keepalive.as_secs(),
            notify_coalesce_ms: u64::try_from(d.notify_coalesce.as_millis()).unwrap_or(u64::MAX),
            search_max_messages: d.search_max_messages,
            search_timeout_seconds: d.search_timeout.as_secs(),
            search_content_max_messages: d.search_content_max_messages,
            search_content_max_bytes: d.search_content_max_bytes,
            sort_max_messages: d.sort_max_messages,
            thread_max_messages: d.thread_max_messages,
        }
    }
}

impl ImapSection {
    /// Réglages de la session IMAP.
    pub fn imap_config(&self) -> lyxal_mail::imap::ImapConfig {
        lyxal_mail::imap::ImapConfig {
            max_line_bytes: self.max_line_bytes,
            max_command_bytes: self.max_command_bytes,
            max_append_bytes: self.max_append_bytes,
            max_auth_failures: self.max_auth_failures,
            unauthenticated_timeout: Duration::from_secs(self.unauthenticated_timeout_seconds),
            authenticated_timeout: Duration::from_secs(self.authenticated_timeout_seconds),
            max_connections_per_account: self.max_connections_per_account,
            commands_per_minute_per_account: self.commands_per_minute_per_account,
            max_selected_messages: self.max_selected_messages,
            fetch_batch: self.fetch_batch,
            max_binary_bytes: self.max_binary_bytes,
            max_copy_messages: self.max_copy_messages,
            write_attempts: self.write_attempts,
            idle_timeout: Duration::from_secs(self.idle_timeout_seconds),
            idle_keepalive: Duration::from_secs(self.idle_keepalive_seconds),
            notify_coalesce: Duration::from_millis(self.notify_coalesce_ms),
            search_max_messages: self.search_max_messages,
            search_timeout: Duration::from_secs(self.search_timeout_seconds),
            search_content_max_messages: self.search_content_max_messages,
            search_content_max_bytes: self.search_content_max_bytes,
            sort_max_messages: self.sort_max_messages,
            thread_max_messages: self.thread_max_messages,
        }
    }
}

/// POP3 (plan du lot 9 de `lyxal_mail`, §6.2) : valeurs par défaut et bornes de
/// `lyxal_mail::pop3::Pop3Config`, contrôlées au démarrage (réglage fautif nommé).
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Pop3Section {
    /// Messages au plus de la photographie de `INBOX` (1 000 à 1 000 000) : au-delà, les plus
    /// anciens seuls.
    pub max_messages: u32,
    /// `RETR` pose `\Seen` (vrai par défaut).
    pub mark_seen: bool,
    /// Connexions par compte, sur ce nœud (1 à 1 000).
    pub max_connections_per_account: u32,
}

impl Default for Pop3Section {
    fn default() -> Self {
        let d = lyxal_mail::pop3::Pop3Config::default();
        Self {
            max_messages: d.max_messages,
            mark_seen: d.mark_seen,
            max_connections_per_account: d.max_connections_per_account,
        }
    }
}

impl Pop3Section {
    /// Réglages de la session POP3.
    pub fn pop3_config(&self) -> lyxal_mail::pop3::Pop3Config {
        lyxal_mail::pop3::Pop3Config {
            max_messages: self.max_messages,
            mark_seen: self.mark_seen,
            max_connections_per_account: self.max_connections_per_account,
        }
    }
}

/// ManageSieve (plan du lot 10 de `lyxal_mail`, §4.6) : valeurs par défaut et bornes de
/// `lyxal_mail::managesieve::ManageSieveConfig`, contrôlées au démarrage (réglage fautif
/// nommé). La taille d'un script et les redirections sont réglées par l'organisation.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct ManageSieveSection {
    /// Connexions par compte, sur ce nœud (1 à 1 000 ; 5 par défaut).
    pub max_connections_per_account: u32,
    /// Commandes par minute et par compte, sur ce nœud, au-delà desquelles chaque commande
    /// attend (10 à 100 000 ; 120 par défaut).
    pub commands_per_minute_per_account: u32,
}

impl Default for ManageSieveSection {
    fn default() -> Self {
        let d = lyxal_mail::managesieve::ManageSieveConfig::default();
        Self {
            max_connections_per_account: d.max_connections_per_account,
            commands_per_minute_per_account: d.commands_per_minute_per_account,
        }
    }
}

impl ManageSieveSection {
    /// Réglages de la session ManageSieve.
    pub fn managesieve_config(&self) -> lyxal_mail::managesieve::ManageSieveConfig {
        lyxal_mail::managesieve::ManageSieveConfig {
            max_connections_per_account: self.max_connections_per_account,
            commands_per_minute_per_account: self.commands_per_minute_per_account,
        }
    }
}

/// Envoi du courrier (plan du lot 6, §5.4, §6, §16.2) : valeurs par défaut et bornes de
/// `lyxal_mail::outbound::OutboundConfig`. Désactivé par défaut ; `smtp.hostname` est alors
/// obligatoire (`EHLO`, `Message-ID`, `Reporting-MTA`).
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct OutboundSection {
    pub enabled: bool,
    pub source_ipv4: Option<Ipv4Addr>,
    pub source_ipv6: Option<Ipv6Addr>,
    /// `ipv4`, `ipv6`, dans l'ordre essayé.
    pub ip_families: Vec<String>,
    /// Port des MX (25 ; autre valeur : essais seulement).
    pub smtp_port: u16,
    /// Adresses privées et de boucle locale permises (essais, développement).
    pub allow_private_networks: bool,
    /// `opportunistic` (STARTTLS quand il est annoncé) ou `disabled` (essais seulement).
    pub tls: String,
    pub max_connections: u32,
    pub connections_per_destination: u32,
    pub messages_per_connection: u32,
    pub recipients_per_transaction: u32,
    /// Destinataires réservés par lecture de la file.
    pub claim_batch: u32,
    pub lease_seconds: u64,
    pub drain_seconds: u64,
    pub connect_timeout_seconds: u64,
    pub greeting_timeout_seconds: u64,
    pub ehlo_timeout_seconds: u64,
    pub starttls_timeout_seconds: u64,
    pub mail_timeout_seconds: u64,
    pub rcpt_timeout_seconds: u64,
    pub data_timeout_seconds: u64,
    pub data_block_timeout_seconds: u64,
    pub data_end_timeout_seconds: u64,
    pub idle_timeout_seconds: u64,
    pub destinations: Vec<OutboundDestination>,
    pub relay: Option<OutboundRelay>,
    /// Politiques MTA-STS des domaines destinataires appliquées (vrai par défaut ; sous-lot 7b).
    pub mta_sts: bool,
    /// DANE appliqué aux domaines destinataires (sous-lot 7e) ; absent : suit `[dns] dnssec`
    /// (actif avec `trust_ad`) ; `true` avec `dnssec = "off"` est refusé.
    pub dane: Option<bool>,
    /// Délai de lecture d'une politique MTA-STS (30 s, 1 à 120).
    pub sts_fetch_timeout_seconds: u64,
}

/// Réglage d'une destination.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OutboundDestination {
    pub domain: String,
    pub connections: Option<u32>,
    pub messages_per_minute: Option<u32>,
}

/// Relais sortant (décision E13) : TLS toujours vérifié, `AUTH PLAIN` si `credentials_path` est
/// donné (chemin `lyxal_secrets` de l'installation, `{ "username": …, "password": … }`).
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OutboundRelay {
    pub host: String,
    pub port: u16,
    /// `starttls` (587) ou `implicit` (465).
    pub tls: String,
    pub credentials_path: Option<String>,
}

impl Default for OutboundSection {
    fn default() -> Self {
        let d = lyxal_mail::outbound::OutboundConfig::new("localhost", "localhost", "n");
        let t = d.timeouts;
        Self {
            enabled: false,
            source_ipv4: None,
            source_ipv6: None,
            ip_families: vec!["ipv4".into(), "ipv6".into()],
            smtp_port: d.smtp_port,
            allow_private_networks: false,
            tls: "opportunistic".into(),
            max_connections: d.max_connections,
            connections_per_destination: d.connections_per_destination,
            messages_per_connection: d.messages_per_connection,
            recipients_per_transaction: d.recipients_per_transaction,
            claim_batch: d.claim_batch,
            lease_seconds: d.lease.as_secs(),
            drain_seconds: d.drain_timeout.as_secs(),
            connect_timeout_seconds: t.connect.as_secs(),
            greeting_timeout_seconds: t.greeting.as_secs(),
            ehlo_timeout_seconds: t.ehlo.as_secs(),
            starttls_timeout_seconds: t.starttls.as_secs(),
            mail_timeout_seconds: t.mail.as_secs(),
            rcpt_timeout_seconds: t.rcpt.as_secs(),
            data_timeout_seconds: t.data.as_secs(),
            data_block_timeout_seconds: t.data_block.as_secs(),
            data_end_timeout_seconds: t.data_end.as_secs(),
            idle_timeout_seconds: d.idle_timeout.as_secs(),
            destinations: Vec::new(),
            relay: None,
            mta_sts: d.mta_sts,
            dane: None,
            sts_fetch_timeout_seconds: d.sts_fetch_timeout.as_secs(),
        }
    }
}

impl OutboundSection {
    /// Réglages du worker d'envoi du nœud `node`, nommé `hostname`, de l'installation
    /// d'`authserv-id` `authserv_id`, validés.
    pub fn outbound_config(
        &self,
        hostname: &str,
        authserv_id: &str,
        node: &str,
        log_domains: bool,
    ) -> Result<lyxal_mail::outbound::OutboundConfig, GroupwareError> {
        use lyxal_mail::outbound::{
            DestinationOverride, IpFamily, OutboundConfig, OutboundTls, RelayConfig, RelayTls,
            Timeouts,
        };
        let invalid = |message: String| GroupwareError::Configuration { message };
        let mut config = OutboundConfig::new(hostname, authserv_id, node);
        config.source_ipv4 = self.source_ipv4;
        config.source_ipv6 = self.source_ipv6;
        config.ip_families = self
            .ip_families
            .iter()
            .map(|family| match family.as_str() {
                "ipv4" => Ok(IpFamily::Ipv4),
                "ipv6" => Ok(IpFamily::Ipv6),
                other => Err(invalid(format!(
                    "outbound.ip_families : famille inconnue « {other} » (ipv4, ipv6)"
                ))),
            })
            .collect::<Result<_, _>>()?;
        config.smtp_port = self.smtp_port;
        config.allow_private_networks = self.allow_private_networks;
        config.tls = match self.tls.as_str() {
            "opportunistic" => OutboundTls::Opportunistic,
            "disabled" => OutboundTls::Disabled,
            other => {
                return Err(invalid(format!(
                    "outbound.tls : mode inconnu « {other} » (opportunistic, disabled)"
                )))
            }
        };
        config.max_connections = self.max_connections;
        config.connections_per_destination = self.connections_per_destination;
        config.messages_per_connection = self.messages_per_connection;
        config.recipients_per_transaction = self.recipients_per_transaction;
        config.claim_batch = self.claim_batch;
        config.lease = Duration::from_secs(self.lease_seconds);
        config.drain_timeout = Duration::from_secs(self.drain_seconds);
        config.timeouts = Timeouts {
            connect: Duration::from_secs(self.connect_timeout_seconds),
            greeting: Duration::from_secs(self.greeting_timeout_seconds),
            ehlo: Duration::from_secs(self.ehlo_timeout_seconds),
            starttls: Duration::from_secs(self.starttls_timeout_seconds),
            mail: Duration::from_secs(self.mail_timeout_seconds),
            rcpt: Duration::from_secs(self.rcpt_timeout_seconds),
            data: Duration::from_secs(self.data_timeout_seconds),
            data_block: Duration::from_secs(self.data_block_timeout_seconds),
            data_end: Duration::from_secs(self.data_end_timeout_seconds),
        };
        config.idle_timeout = Duration::from_secs(self.idle_timeout_seconds);
        config.destinations = self
            .destinations
            .iter()
            .map(|destination| DestinationOverride {
                domain: destination.domain.clone(),
                connections: destination.connections,
                messages_per_minute: destination.messages_per_minute,
            })
            .collect();
        config.relay = match &self.relay {
            None => None,
            Some(relay) => Some(RelayConfig {
                host: relay.host.clone(),
                port: relay.port,
                tls: match relay.tls.as_str() {
                    "starttls" => RelayTls::StartTls,
                    "implicit" => RelayTls::Implicit,
                    other => {
                        return Err(invalid(format!(
                            "outbound.relay.tls : mode inconnu « {other} » (starttls, implicit ; jamais en clair)"
                        )))
                    }
                },
                credentials_path: relay.credentials_path.clone(),
            }),
        };
        config.log_domains = log_domains;
        config.mta_sts = self.mta_sts;
        config.dane = self.dane.unwrap_or(true);
        config.sts_fetch_timeout = Duration::from_secs(self.sts_fetch_timeout_seconds);
        if !(1..=300).contains(&self.drain_seconds) {
            return Err(invalid(
                "outbound.drain_seconds doit être compris entre 1 et 300".into(),
            ));
        }
        config
            .validate()
            .map_err(|error| invalid(format!("{error}")))?;
        Ok(config)
    }
}

/// Réception SMTP (plan du lot 5, §7.6 et §11.2) : valeurs par défaut et bornes de
/// `lyxal_mail::smtp::SmtpConfig`. `hostname` est obligatoire dès qu'une écoute `smtp` existe
/// (bannière, `Received`) ; `authserv_id` l'est avec `hostname`.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct SmtpSection {
    /// Nom du nœud (bannière, `Received`, `EHLO`, `Message-ID`).
    pub hostname: Option<String>,
    /// `authserv-id` de nos `Authentication-Results` (RFC 8601) : nom de l'installation, le même
    /// sur tous ses nœuds (ex. `exemple.fr`) ; toute copie reçue qui le porte est retirée, et le
    /// scellement ARC ne recopie que les résultats écrits sous ce nom.
    pub authserv_id: Option<String>,
    pub max_message_bytes: u64,
    pub max_recipients: usize,
    pub max_messages_per_session: u32,
    pub max_errors: u32,
    pub max_line_bytes: usize,
    pub command_timeout_seconds: u64,
    pub data_timeout_seconds: u64,
    pub session_max_seconds: u64,
    pub data_min_bytes_per_second: u64,
    /// Messages par minute et par réseau : `/32`, `/26`, `/21` (IPv6 : `/64`, `/48`, `/32`).
    pub messages_per_network_per_minute: [u64; 3],
    /// `true` : applique `reject` et `quarantine` de DMARC ; `false` : résultat seulement.
    pub dmarc_enforce: bool,
}

impl Default for SmtpSection {
    fn default() -> Self {
        use lyxal_mail::smtp as d;
        Self {
            hostname: None,
            authserv_id: None,
            max_message_bytes: d::DEFAULT_MAX_MESSAGE_BYTES,
            max_recipients: d::DEFAULT_MAX_RECIPIENTS,
            max_messages_per_session: d::DEFAULT_MAX_MESSAGES_PER_SESSION,
            max_errors: d::DEFAULT_MAX_ERRORS,
            max_line_bytes: d::DEFAULT_MAX_LINE_BYTES,
            command_timeout_seconds: d::DEFAULT_COMMAND_TIMEOUT.as_secs(),
            data_timeout_seconds: d::DEFAULT_DATA_TIMEOUT.as_secs(),
            session_max_seconds: d::DEFAULT_SESSION_MAX.as_secs(),
            data_min_bytes_per_second: d::DEFAULT_DATA_MIN_BYTES_PER_SECOND,
            messages_per_network_per_minute: d::DEFAULT_MESSAGES_PER_NETWORK_PER_MINUTE,
            dmarc_enforce: true,
        }
    }
}

impl SmtpSection {
    /// Nom du nœud et `authserv-id` de l'installation ; `None` sans l'un ou l'autre.
    pub fn identity(&self) -> Option<(&str, &str)> {
        Some((self.hostname.as_deref()?, self.authserv_id.as_deref()?))
    }

    /// Réglages de la réception ; `None` sans `hostname` ou sans `authserv_id`.
    pub fn smtp_config(&self) -> Option<lyxal_mail::smtp::SmtpConfig> {
        let (hostname, authserv_id) = self.identity()?;
        Some(lyxal_mail::smtp::SmtpConfig {
            max_message_bytes: self.max_message_bytes,
            max_recipients: self.max_recipients,
            max_messages_per_session: self.max_messages_per_session,
            max_errors: self.max_errors,
            max_line_bytes: self.max_line_bytes,
            command_timeout: Duration::from_secs(self.command_timeout_seconds),
            data_timeout: Duration::from_secs(self.data_timeout_seconds),
            session_max: Duration::from_secs(self.session_max_seconds),
            data_min_bytes_per_second: self.data_min_bytes_per_second,
            messages_per_network_per_minute: self.messages_per_network_per_minute,
            dmarc_enforce: self.dmarc_enforce,
            ..lyxal_mail::smtp::SmtpConfig::new(hostname, authserv_id)
        })
    }
}

/// Résolveur DNS (décision S3) : serveurs (`ip:port`, ou `ip` pour le port 53 ; vide : ceux du
/// système), délai par requête (5 s, 1 à 30), essais (2, 1 à 5), réponses en cache (16 384,
/// 0 à 1 000 000). DNSSEC (sous-lot 7e, décision W2) : `dnssec = "off"` (défaut) ou
/// `"trust_ad"` (bit `AD` d'un résolveur qui valide cru ; serveurs explicites, tous en boucle
/// locale ou nommés dans `trusted_ad_servers`, 8 au plus) ; sonde au démarrage puis toutes les
/// 10 minutes, DANE suspendu tant qu'elle échoue.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct DnsSection {
    pub servers: Vec<String>,
    pub timeout_seconds: u64,
    pub attempts: usize,
    pub cache_size: u64,
    /// `off` ou `trust_ad`.
    pub dnssec: String,
    /// Serveurs hors de la boucle locale dont le bit `AD` est cru.
    pub trusted_ad_servers: Vec<IpAddr>,
    /// Publication DNS des domaines de courrier par `lyxal_infra` (`[dns.publish]`).
    pub publish: DnsPublishSection,
}

/// Publication DNS des domaines de courrier (README de `lyxal_infra`, §3.1 ; décision I14) : valeurs
/// déclarées pour chaque domaine actif par la tâche `mail.dkim_provision` à `lyxal_infra`, qui
/// les écrit chez l'hébergeur quand une zone rattachée couvre le domaine (sinon : publication à
/// la main, enregistrements lus par `fn::mail_dkim_key_list`). Active par défaut ; valeurs
/// tirées de `smtp.hostname` et de `[outbound]` quand elles ne sont pas données :
/// * `mx_hosts` : `smtp.hostname`, priorité 10 ;
/// * `spf` : `v=spf1 a:<smtp.hostname> [ip4:<outbound.source_ipv4>] [ip6:<outbound.source_ipv6>] -all` ;
///   **obligatoire** avec un relais sortant (`[outbound.relay]`) : jamais déduit de
///   `outbound.relay.host`, dont le nom n'a souvent aucune politique SPF (`permerror`) ;
/// * `dmarc` : `v=DMARC1; p=none` (durcissement décidé domaine par domaine plus tard), sans
///   `rua=` ni `ruf=` : `rua=mailto:<dmarc_report_local>@<domaine>` est ajouté pour chaque
///   domaine, avec l'enregistrement `_smtp._tls` des rapports TLS (sous-lot 7a) ;
/// * `ttl` : 3 600 s.
///
/// Les mêmes valeurs sur tous les nœuds de l'hôte (une seule tâche les déclare à la fois, celle du
/// nœud qui la réserve) : avec plusieurs serveurs MX, les nommer dans `mx_hosts`. Les valeurs
/// sont contrôlées par `lyxal_core` à chaque déclaration (`fn::mail_dns_declare`).
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct DnsPublishSection {
    pub enabled: bool,
    pub mx_hosts: Vec<DnsMxEntry>,
    pub spf: Option<String>,
    pub dmarc: String,
    pub ttl: u32,
}

/// Serveur MX publié.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DnsMxEntry {
    pub priority: u16,
    pub host: String,
}

impl Default for DnsPublishSection {
    fn default() -> Self {
        Self {
            enabled: true,
            mx_hosts: Vec::new(),
            spf: None,
            dmarc: "v=DMARC1; p=none".into(),
            ttl: 3600,
        }
    }
}

impl Default for DnsSection {
    fn default() -> Self {
        let defaults = lyxal_mail::dns::DnsConfig::default();
        Self {
            servers: Vec::new(),
            timeout_seconds: defaults.timeout.as_secs(),
            attempts: defaults.attempts,
            cache_size: defaults.cache_size,
            dnssec: "off".into(),
            trusted_ad_servers: Vec::new(),
            publish: DnsPublishSection::default(),
        }
    }
}

impl DnsSection {
    /// Réglages du résolveur ; le message nomme le réglage ou le serveur à corriger.
    pub fn dns_config(&self) -> Result<lyxal_mail::dns::DnsConfig, GroupwareError> {
        let servers = self
            .servers
            .iter()
            .map(|server| {
                server
                    .parse::<SocketAddr>()
                    .or_else(|_| {
                        server
                            .parse::<std::net::IpAddr>()
                            .map(|ip| SocketAddr::new(ip, 53))
                    })
                    .map_err(|_| GroupwareError::Configuration {
                        message: format!(
                            "dns.servers : « {server} » n'est pas une adresse ip ou ip:port"
                        ),
                    })
            })
            .collect::<Result<Vec<_>, _>>()?;
        let config = lyxal_mail::dns::DnsConfig {
            servers,
            timeout: Duration::from_secs(self.timeout_seconds),
            attempts: self.attempts,
            cache_size: self.cache_size,
            dnssec: self.dnssec_mode()?,
            trusted_ad_servers: self.trusted_ad_servers.clone(),
        };
        config
            .validate()
            .map_err(|error| GroupwareError::Configuration {
                message: format!("dns : {error}"),
            })?;
        Ok(config)
    }

    /// Mode DNSSEC du résolveur (`dns.dnssec`).
    pub fn dnssec_mode(&self) -> Result<lyxal_mail::dns::DnssecMode, GroupwareError> {
        match self.dnssec.as_str() {
            "off" => Ok(lyxal_mail::dns::DnssecMode::Off),
            "trust_ad" => Ok(lyxal_mail::dns::DnssecMode::TrustAd),
            other => Err(GroupwareError::Configuration {
                message: format!("dns.dnssec : mode inconnu « {other} » (off, trust_ad)"),
            }),
        }
    }
}

/// Planificateur (`lyxal_scheduler`) : places de chaque exécuteur de file sur ce nœud,
/// 4 par défaut, de 1 à 64.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SchedulerConfig {
    #[serde(default = "default_scheduler_workers")]
    pub workers: u32,
}

fn default_scheduler_workers() -> u32 {
    lyxal_scheduler::DEFAULT_WORKERS
}

impl Default for SchedulerConfig {
    fn default() -> Self {
        Self {
            workers: default_scheduler_workers(),
        }
    }
}

/// Courrier : support des fichiers des messages (`storage_backend`, `default` par défaut, nom
/// d'un support de `[storage]`), fixé à la création du bucket chiffré `lyxal-mail` de chaque
/// organisation.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MailConfig {
    #[serde(default = "default_mail_backend")]
    pub storage_backend: String,
}

fn default_mail_backend() -> String {
    "default".to_string()
}

impl Default for MailConfig {
    fn default() -> Self {
        Self {
            storage_backend: default_mail_backend(),
        }
    }
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ApplicationConfig {
    pub name: String,
    pub environment: String,
}

/// Port HTTP de l'hôte : santé et mesures (`/live`, `/ready`, `/health`, `/metrics`).
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HttpConfig {
    /// Adresse liée, locale par défaut (`127.0.0.1:8090`) : les routes ne demandent aucun jeton.
    pub bind: SocketAddr,
    /// Délai laissé aux requêtes en cours à l'arrêt.
    pub graceful_shutdown_seconds: u64,
    /// TLS sur le port HTTP (certificats de la section `[tls]`, ALPN `h2` et `http/1.1`).
    #[serde(default)]
    pub tls: bool,
    /// Réseaux des répartiteurs : depuis eux, l'en-tête PROXY est exigé sur le port HTTP.
    #[serde(default)]
    pub proxy_networks: Vec<IpNetwork>,
}

/// Limites des connexions de courrier (décisions G10, G11), partagées par les écoutes du nœud.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct LimitsConfig {
    /// Budget mémoire du processus pour les connexions.
    pub memory_budget_bytes: u64,
    /// Mémoire réservée par chaque connexion à son arrivée.
    pub connection_base_bytes: u64,
    /// Plafond de connexions simultanées de chaque écoute (surchargeable par écoute).
    pub max_connections: u32,
    /// Connexions ouvertes par réseau : adresse, petit réseau, grand réseau (IPv4 `/32`, `/26`,
    /// `/21` ; IPv6 `/64`, `/48`, `/32`).
    pub connections_per_network: [u64; 3],
    /// Connexions nouvelles par minute et par réseau (mêmes niveaux).
    pub connections_per_minute: [u64; 3],
    /// Réseaux suivis par fenêtre au plus.
    pub max_tracked_networks: usize,
    /// Réseaux refusés.
    pub deny_networks: Vec<IpNetwork>,
    /// Réseaux permis ; vide : tous (sauf `deny_networks`).
    pub allow_networks: Vec<IpNetwork>,
    /// Réseaux exemptés des limites par réseau (supervision, relais internes).
    pub exempt_networks: Vec<IpNetwork>,
    /// Délai de drainage des connexions à l'arrêt.
    pub drain_seconds: u64,
    /// Délai de lecture de l'en-tête PROXY d'une connexion venue d'un répartiteur déclaré.
    pub proxy_header_timeout_seconds: u64,
}

impl Default for LimitsConfig {
    fn default() -> Self {
        Self {
            memory_budget_bytes: 512 * MIB,
            connection_base_bytes: 64 * 1024,
            max_connections: 4096,
            connections_per_network: [30, 90, 270],
            connections_per_minute: [300, 900, 2700],
            max_tracked_networks: lyxal_mail::net::DEFAULT_MAX_TRACKED_NETWORKS,
            deny_networks: Vec::new(),
            allow_networks: Vec::new(),
            exempt_networks: Vec::new(),
            drain_seconds: 30,
            proxy_header_timeout_seconds: 5,
        }
    }
}

/// Certificats (décision G8) : fichiers PEM (chaîne, clé) lus par l'hôte, relus quand leur contenu
/// change. Le fichier de clé ne doit être lisible ni par le groupe ni par les autres.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct TlsConfig {
    /// Certificat par défaut : client sans nom (SNI), nom inconnu ou adresse IP.
    pub default: Option<CertificateFiles>,
    /// Certificats par nom.
    pub certificates: Vec<NamedCertificate>,
    /// Intervalle de relecture des fichiers.
    pub reload_interval_seconds: u64,
    /// Délai de la poignée de main (TLS implicite et STARTTLS).
    pub handshake_timeout_seconds: u64,
}

impl Default for TlsConfig {
    fn default() -> Self {
        Self {
            default: None,
            certificates: Vec::new(),
            reload_interval_seconds: 60,
            handshake_timeout_seconds: 30,
        }
    }
}

impl TlsConfig {
    /// Vrai si au moins un certificat est déclaré.
    pub fn has_certificates(&self) -> bool {
        self.default.is_some() || !self.certificates.is_empty()
    }
}

/// Chemins PEM d'un certificat : chaîne (certificat du serveur d'abord) et clé privée.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CertificateFiles {
    pub certificate: PathBuf,
    pub private_key: PathBuf,
}

/// Certificat servi pour des noms (SNI) : nom exact ou joker d'un niveau (`*.exemple.fr`).
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NamedCertificate {
    pub names: Vec<String>,
    pub certificate: PathBuf,
    pub private_key: PathBuf,
}

impl NamedCertificate {
    /// Chemins du certificat.
    pub fn files(&self) -> CertificateFiles {
        CertificateFiles {
            certificate: self.certificate.clone(),
            private_key: self.private_key.clone(),
        }
    }
}

/// Version TLS minimale d'une écoute.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
pub enum TlsMinVersion {
    /// TLS 1.2 et 1.3.
    #[default]
    #[serde(rename = "1.2")]
    Tls12,
    /// TLS 1.3 seulement.
    #[serde(rename = "1.3")]
    Tls13,
}

const MIB: u64 = 1024 * 1024;

/// Une écoute de courrier.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ListenerConfig {
    /// Identifiant (minuscules, chiffres, `_`, 32 caractères au plus).
    pub id: String,
    #[serde(deserialize_with = "protocol")]
    pub protocol: MailProtocol,
    /// Adresses liées (`0.0.0.0:25`, `[::]:25`).
    pub bind: Vec<SocketAddr>,
    #[serde(deserialize_with = "tls_mode")]
    pub tls: TlsMode,
    /// Plafond de connexions simultanées propre à cette écoute.
    #[serde(default)]
    pub max_connections: Option<u32>,
    /// Version TLS minimale (`"1.2"` par défaut, `"1.3"`), écoutes chiffrées seulement.
    #[serde(default)]
    pub tls_min_version: Option<TlsMinVersion>,
    /// Réseaux des répartiteurs de charge : depuis eux, l'en-tête PROXY (v1 ou v2) est exigé ;
    /// ailleurs il n'est jamais lu (décision G9).
    #[serde(default)]
    pub proxy_networks: Vec<IpNetwork>,
}

/// Journal : section `observability` commune aux hôtes, plus l'adresse des clients (G13).
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GroupwareObservability {
    pub log_filter: String,
    pub json_logs: bool,
    pub include_target: bool,
    pub include_thread_ids: bool,
    /// `network` (défaut) : réseau masqué (`/24`, `/48`) ; `full` : adresse complète, au niveau
    /// `debug` seulement.
    #[serde(default)]
    pub log_client_ip: LogClientIp,
    /// Domaines des destinataires de l'envoi au journal (décision E28) : `hash` (défaut,
    /// empreinte courte) ; `full` : en clair, au niveau `debug`, pour le débogage seulement.
    #[serde(default)]
    pub log_recipient_domain: LogRecipientDomain,
}

/// Domaine d'un destinataire de l'envoi dans le journal.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LogRecipientDomain {
    /// Empreinte courte BLAKE3 (12 caractères hexadécimaux).
    #[default]
    Hash,
    /// Nom en clair.
    Full,
}

impl GroupwareObservability {
    /// Section commune, pour `lyxal_host::telemetry`.
    pub fn host(&self) -> ObservabilityConfig {
        ObservabilityConfig {
            log_filter: self.log_filter.clone(),
            json_logs: self.json_logs,
            include_target: self.include_target,
            include_thread_ids: self.include_thread_ids,
        }
    }
}

/// Adresse d'un client dans le journal.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LogClientIp {
    /// Réseau masqué seulement.
    #[default]
    Network,
    /// Adresse complète en plus, au niveau `debug`.
    Full,
}

fn protocol<'de, D: Deserializer<'de>>(deserializer: D) -> Result<MailProtocol, D::Error> {
    let text = String::deserialize(deserializer)?;
    match text.as_str() {
        "smtp" => Ok(MailProtocol::Smtp),
        "submission" => Ok(MailProtocol::Submission),
        "imap" => Ok(MailProtocol::Imap),
        "pop3" => Ok(MailProtocol::Pop3),
        "managesieve" => Ok(MailProtocol::ManageSieve),
        other => Err(serde::de::Error::custom(format!(
            "protocole inconnu « {other} » (smtp, submission, imap, pop3, managesieve)"
        ))),
    }
}

fn tls_mode<'de, D: Deserializer<'de>>(deserializer: D) -> Result<TlsMode, D::Error> {
    let text = String::deserialize(deserializer)?;
    match text.as_str() {
        "none" => Ok(TlsMode::None),
        "starttls" => Ok(TlsMode::StartTls),
        "implicit" => Ok(TlsMode::Implicit),
        other => Err(serde::de::Error::custom(format!(
            "mode TLS inconnu « {other} » (none, starttls, implicit)"
        ))),
    }
}

/// Bornes des réglages (`README.md` de l'hôte, §5 et §6).
const MAX_CONNECTIONS: std::ops::RangeInclusive<u32> = 1..=65_536;
const JMAP_RESPONSE_BYTES: std::ops::RangeInclusive<u64> = 16 << 20..=256 << 20;
const ACCOUNT_REQUESTS_PER_MINUTE: std::ops::RangeInclusive<u32> = 10..=100_000;
const ACCOUNT_CONCURRENT_REQUESTS: std::ops::RangeInclusive<u32> = 1..=256;
const PER_NETWORK: std::ops::RangeInclusive<u64> = 1..=100_000;
const PER_MINUTE: std::ops::RangeInclusive<u64> = 1..=1_000_000;
const TRACKED: std::ops::RangeInclusive<usize> = 1_000..=10_000_000;
const MIN_MEMORY_BUDGET: u64 = 64 * MIB;
const CONNECTION_BASE: std::ops::RangeInclusive<u64> = 4 * 1024..=16 * MIB;
const DRAIN: std::ops::RangeInclusive<u64> = 1..=300;
const PROXY_HEADER_TIMEOUT: std::ops::RangeInclusive<u64> = 1..=60;
const HANDSHAKE_TIMEOUT: std::ops::RangeInclusive<u64> = 1..=300;
const RELOAD_INTERVAL: std::ops::RangeInclusive<u64> = 5..=86_400;

impl GroupwareConfig {
    /// Charge la configuration du dossier `config`.
    pub fn load() -> Result<Self, GroupwareError> {
        Self::load_from("config")
    }

    /// Charge la configuration du dossier `directory`.
    pub fn load_from(directory: impl AsRef<Path>) -> Result<Self, GroupwareError> {
        Self::load_with_environment(directory, None)
    }

    /// Charge la configuration (`<directory>/default.toml`, `<directory>/<LYXAL_ENV>.toml`, puis
    /// variables `LYXAL_GROUPWARE__*`) et la valide ; `variables` remplace les variables
    /// d'environnement du processus (tests).
    pub fn load_with_environment(
        directory: impl AsRef<Path>,
        variables: Option<config::Map<String, String>>,
    ) -> Result<Self, GroupwareError> {
        let secret_keys = [
            &["database.password", "crypto.application_key"],
            SECRET_KEYS,
        ]
        .concat();
        let value: Self = load_layered(
            directory.as_ref(),
            ENV_PREFIX,
            &secret_keys,
            &[
                "limits.connections_per_network",
                "limits.connections_per_minute",
                "limits.deny_networks",
                "limits.allow_networks",
                "limits.exempt_networks",
            ],
            variables,
        )?;
        value.validate()?;
        Ok(value)
    }

    /// Contrôle la cohérence de la configuration ; le message dit quel réglage corriger.
    pub fn validate(&self) -> Result<(), GroupwareError> {
        let invalid = |message: String| Err(GroupwareError::Configuration { message });
        if self.application.name.trim().is_empty() {
            return invalid("application.name ne peut pas être vide".into());
        }
        if self.database.endpoint.trim().is_empty() {
            return invalid("database.endpoint ne peut pas être vide".into());
        }
        if self.database.namespace.trim().is_empty() || self.database.database.trim().is_empty() {
            return invalid("database.namespace et database.database sont obligatoires".into());
        }
        if self.http.graceful_shutdown_seconds == 0 {
            return invalid("http.graceful_shutdown_seconds doit être supérieur à zéro".into());
        }
        if self.http.tls && !self.tls.has_certificates() {
            return invalid("http.tls = true : aucun certificat déclaré (section [tls])".into());
        }
        self.validate_limits()?;
        self.validate_tls()?;
        self.validate_services()?;
        self.validate_smtp()?;
        self.validate_outbound()?;
        self.imap
            .imap_config()
            .validate()
            .map_err(|error| GroupwareError::Configuration {
                message: error.to_string(),
            })?;
        self.pop3
            .pop3_config()
            .validate()
            .map_err(|error| GroupwareError::Configuration {
                message: error.to_string(),
            })?;
        self.managesieve
            .managesieve_config()
            .validate()
            .map_err(|error| GroupwareError::Configuration {
                message: error.to_string(),
            })?;
        self.validate_dns_publish()?;
        self.search.settings()?;
        self.sieve.settings()?;
        self.spam.settings()?;
        self.reports.limits()?;
        self.reports.identity()?;
        self.validate_mta_sts()?;
        self.validate_dav()?;
        self.validate_jmap()?;

        let mut ids = BTreeSet::new();
        let mut addresses = BTreeSet::from([self.http.bind]);
        for address in &self.mta_sts.bind {
            if address.port() != 0 && !addresses.insert(*address) {
                return invalid(format!("mta_sts.bind : adresse {address} liée deux fois"));
            }
        }
        for (field, bind) in [
            ("bind", &self.dav.bind),
            ("redirect_bind", &self.dav.redirect_bind),
        ] {
            for address in bind {
                // Écoute HTTPS commune avec [mta_sts]
                let shared = field == "bind" && self.mta_sts.bind.contains(address);
                if address.port() != 0 && !addresses.insert(*address) && !shared {
                    return invalid(format!("dav.{field} : adresse {address} liée deux fois"));
                }
            }
        }
        let mut own = BTreeSet::new();
        for address in &self.jmap.bind {
            // Écoute HTTPS commune avec [mta_sts] et [dav]
            let shared = self.mta_sts.bind.contains(address) || self.dav.bind.contains(address);
            let twice = !own.insert(*address) || !addresses.insert(*address) && !shared;
            if address.port() != 0 && twice {
                return invalid(format!("jmap.bind : adresse {address} liée deux fois"));
            }
        }
        for listener in &self.listeners {
            let id = &listener.id;
            let valid_id = !id.is_empty()
                && id.len() <= 32
                && id
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_');
            if !valid_id {
                return invalid(format!(
                    "listeners.id « {id} » invalide (minuscules, chiffres et _, 32 caractères au plus)"
                ));
            }
            if !ids.insert(id.as_str()) {
                return invalid(format!("listeners.id « {id} » déclaré deux fois"));
            }
            if listener.bind.is_empty() {
                return invalid(format!("listeners.{id}.bind : au moins une adresse"));
            }
            for address in &listener.bind {
                // Port 0 : port libre choisi par le système, jamais le même deux fois
                if address.port() != 0 && !addresses.insert(*address) {
                    return invalid(format!(
                        "listeners.{id}.bind : adresse {address} liée deux fois"
                    ));
                }
            }
            validate_tls_mode(listener)?;
            if listener.tls != TlsMode::None && !self.tls.has_certificates() {
                return invalid(format!(
                    "listeners.{id}.tls = « {} » : aucun certificat déclaré (section [tls])",
                    listener.tls.as_str()
                ));
            }
            if let Some(max) = listener.max_connections {
                if !MAX_CONNECTIONS.contains(&max) {
                    return invalid(format!(
                        "listeners.{id}.max_connections doit être compris entre 1 et 65536"
                    ));
                }
            }
        }
        Ok(())
    }

    /// `[mta_sts]` actif : adresses, nom public, certificats et nom MX servi exigés.
    fn validate_mta_sts(&self) -> Result<(), GroupwareError> {
        let section = &self.mta_sts;
        if !section.enabled {
            return Ok(());
        }
        let invalid = |message: &str| {
            Err(GroupwareError::Configuration {
                message: message.to_string(),
            })
        };
        if section.bind.is_empty() {
            return invalid("mta_sts.bind : au moins une adresse avec mta_sts.enabled = true");
        }
        if !section.host.as_deref().is_some_and(is_public_name) {
            return invalid("mta_sts.host : nom public de l'écoute (nom DNS complet) obligatoire avec mta_sts.enabled = true");
        }
        if !self.tls.has_certificates() {
            return invalid("mta_sts.enabled = true : aucun certificat déclaré (section [tls])");
        }
        if self.mta_sts_mx().is_empty() {
            return invalid("mta_sts.enabled = true : dns.publish.mx_hosts ou smtp.hostname est obligatoire (MX de la politique)");
        }
        Ok(())
    }

    /// `[dav]` actif : adresses, nom public, certificats et limites exigés.
    fn validate_dav(&self) -> Result<(), GroupwareError> {
        let section = &self.dav;
        if !section.enabled {
            return Ok(());
        }
        let invalid = |message: &str| {
            Err(GroupwareError::Configuration {
                message: message.to_string(),
            })
        };
        if section.bind.is_empty() {
            return invalid("dav.bind : au moins une adresse avec dav.enabled = true");
        }
        if !section.host.as_deref().is_some_and(is_public_name) {
            return invalid("dav.host : nom public de l'écoute (nom DNS complet) obligatoire avec dav.enabled = true");
        }
        if section
            .host
            .as_deref()
            .is_some_and(|host| host.to_ascii_lowercase().starts_with("mta-sts."))
        {
            return invalid("dav.host : un nom « mta-sts. » est réservé aux politiques MTA-STS");
        }
        if !self.tls.has_certificates() {
            return invalid("dav.enabled = true : aucun certificat déclaré (section [tls])");
        }
        let shared = self.mta_sts.enabled
            && section
                .bind
                .iter()
                .any(|address| self.mta_sts.bind.contains(address));
        if shared && section.proxy_networks != self.mta_sts.proxy_networks {
            return invalid("dav.proxy_networks : la même liste que mta_sts.proxy_networks est exigée sur une adresse commune");
        }
        if !ACCOUNT_REQUESTS_PER_MINUTE.contains(&section.requests_per_minute_per_account) {
            return invalid(
                "dav.requests_per_minute_per_account doit être compris entre 10 et 100000",
            );
        }
        if !ACCOUNT_CONCURRENT_REQUESTS.contains(&section.concurrent_requests_per_account) {
            return invalid("dav.concurrent_requests_per_account doit être compris entre 1 et 256");
        }
        Ok(())
    }

    /// `[jmap]` actif : adresses, nom public, certificats et limites exigés.
    fn validate_jmap(&self) -> Result<(), GroupwareError> {
        let section = &self.jmap;
        if !section.enabled {
            return Ok(());
        }
        let invalid = |message: &str| {
            Err(GroupwareError::Configuration {
                message: message.to_string(),
            })
        };
        if section.bind.is_empty() {
            return invalid("jmap.bind : au moins une adresse avec jmap.enabled = true");
        }
        let Some(host) = section.host.as_deref().filter(|host| is_public_name(host)) else {
            return invalid("jmap.host : nom public de l'écoute (nom DNS complet) obligatoire avec jmap.enabled = true");
        };
        if host.to_ascii_lowercase().starts_with("mta-sts.") {
            return invalid("jmap.host : un nom « mta-sts. » est réservé aux politiques MTA-STS");
        }
        if !self.tls.has_certificates() {
            return invalid("jmap.enabled = true : aucun certificat déclaré (section [tls])");
        }
        for (name, enabled, bind, networks) in [
            (
                "mta_sts",
                self.mta_sts.enabled,
                &self.mta_sts.bind,
                &self.mta_sts.proxy_networks,
            ),
            (
                "dav",
                self.dav.enabled,
                &self.dav.bind,
                &self.dav.proxy_networks,
            ),
        ] {
            let shared = enabled && section.bind.iter().any(|address| bind.contains(address));
            if shared && section.proxy_networks != *networks {
                return Err(GroupwareError::Configuration {
                    message: format!("jmap.proxy_networks : la même liste que {name}.proxy_networks est exigée sur une adresse commune"),
                });
            }
        }
        if !ACCOUNT_REQUESTS_PER_MINUTE.contains(&section.requests_per_minute_per_account) {
            return invalid(
                "jmap.requests_per_minute_per_account doit être compris entre 10 et 100000",
            );
        }
        if !ACCOUNT_CONCURRENT_REQUESTS.contains(&section.concurrent_requests_per_account) {
            return invalid(
                "jmap.concurrent_requests_per_account doit être compris entre 1 et 256",
            );
        }
        if !JMAP_RESPONSE_BYTES.contains(&section.max_response_bytes) {
            return invalid(
                "jmap.max_response_bytes doit être compris entre 16777216 et 268435456",
            );
        }
        if !(1..=100).contains(&section.streams_per_account) {
            return invalid("jmap.streams_per_account doit être compris entre 1 et 100");
        }
        if !(1..=200).contains(&section.streams_per_person) {
            return invalid("jmap.streams_per_person doit être compris entre 1 et 200");
        }
        if !(1..=50_000).contains(&section.streams_per_node) {
            return invalid("jmap.streams_per_node doit être compris entre 1 et 50000");
        }
        if section.push {
            let contact = section.push_contact.as_deref().unwrap_or_default();
            let reachable = contact.len() <= 200
                && contact.is_ascii()
                && !contact.contains(|c: char| c.is_whitespace() || c.is_control())
                && (contact.strip_prefix("mailto:"))
                    .map(|address| address.contains('@'))
                    .or(contact
                        .strip_prefix("https://")
                        .map(|rest| !rest.is_empty()))
                    .unwrap_or_default();
            if !reachable {
                return invalid(
                    "jmap.push_contact : adresse mailto: ou https: de l'exploitant obligatoire avec jmap.push = true",
                );
            }
            if section.push_hosts.len() > 20
                || !(section.push_hosts.iter())
                    .all(|host| is_public_name(host) && host.parse::<std::net::IpAddr>().is_err())
            {
                return invalid("jmap.push_hosts : 20 noms DNS complets au plus");
            }
        }
        Ok(())
    }

    fn validate_limits(&self) -> Result<(), GroupwareError> {
        let limits = &self.limits;
        let invalid = |message: &str| {
            Err(GroupwareError::Configuration {
                message: message.to_string(),
            })
        };
        if limits.memory_budget_bytes < MIN_MEMORY_BUDGET {
            return invalid("limits.memory_budget_bytes doit être d'au moins 64 Mio (67108864)");
        }
        if !CONNECTION_BASE.contains(&limits.connection_base_bytes) {
            return invalid("limits.connection_base_bytes doit être compris entre 4 Kio et 16 Mio");
        }
        if !MAX_CONNECTIONS.contains(&limits.max_connections) {
            return invalid("limits.max_connections doit être compris entre 1 et 65536");
        }
        if !limits
            .connections_per_network
            .iter()
            .all(|n| PER_NETWORK.contains(n))
        {
            return invalid("limits.connections_per_network : valeurs entre 1 et 100000");
        }
        if !limits
            .connections_per_minute
            .iter()
            .all(|n| PER_MINUTE.contains(n))
        {
            return invalid("limits.connections_per_minute : valeurs entre 1 et 1000000");
        }
        if !TRACKED.contains(&limits.max_tracked_networks) {
            return invalid("limits.max_tracked_networks doit être compris entre 1000 et 10000000");
        }
        if !DRAIN.contains(&limits.drain_seconds) {
            return invalid("limits.drain_seconds doit être compris entre 1 et 300");
        }
        if !PROXY_HEADER_TIMEOUT.contains(&limits.proxy_header_timeout_seconds) {
            return invalid("limits.proxy_header_timeout_seconds doit être compris entre 1 et 60");
        }
        if limits.drain_seconds >= self.runtime.module_stop_timeout_seconds {
            return invalid(
                "limits.drain_seconds doit être inférieur à runtime.module_stop_timeout_seconds",
            );
        }
        Ok(())
    }

    /// `[smtp]` et `[dns]` : contrôlés dès qu'ils sont donnés ; `smtp.hostname` est obligatoire
    /// avec une écoute `smtp` ou `submission`, `smtp.authserv_id` avec `smtp.hostname` ;
    /// `crypto.application_key_id` avec la clé.
    fn validate_smtp(&self) -> Result<(), GroupwareError> {
        self.dns.dns_config()?;
        if self.smtp.hostname.is_some() && self.smtp.authserv_id.is_none() {
            return Err(GroupwareError::Configuration {
                message: "smtp.authserv_id est obligatoire avec smtp.hostname (authserv-id des Authentication-Results : nom de l'installation, le même sur tous les nœuds)".into(),
            });
        }
        if self.crypto.application_key.is_some() && self.crypto.application_key_id.is_none() {
            return Err(GroupwareError::Configuration {
                message: "crypto.application_key_id est obligatoire avec la clé applicative".into(),
            });
        }
        let has_smtp = self.has_smtp_listener() || self.has_submission_listener();
        match self.smtp.smtp_config() {
            Some(config) => config
                .validate()
                .map_err(|error| GroupwareError::Configuration {
                    message: error.to_string(),
                }),
            None if has_smtp => Err(GroupwareError::Configuration {
                message: "smtp.hostname est obligatoire avec une écoute smtp ou submission (bannière, Received, Authentication-Results, Message-ID)".into(),
            }),
            None => Ok(()),
        }
    }

    /// `[outbound]` : contrôlé dès qu'il est donné ; `smtp.hostname` obligatoire s'il est actif ;
    /// `dane = true` exige `[dns] dnssec = "trust_ad"`.
    fn validate_outbound(&self) -> Result<(), GroupwareError> {
        if self.outbound.dane == Some(true)
            && self.dns.dnssec_mode()? == lyxal_mail::dns::DnssecMode::Off
        {
            return Err(GroupwareError::Configuration {
                message: "outbound.dane = true exige dns.dnssec = \"trust_ad\" (résolveur local qui valide DNSSEC)".into(),
            });
        }
        match self.smtp.identity() {
            Some((hostname, authserv_id)) => self
                .outbound
                .outbound_config(hostname, authserv_id, "validation", false)
                .map(|_| ()),
            None if self.outbound.enabled => Err(GroupwareError::Configuration {
                message: "smtp.hostname est obligatoire avec outbound.enabled = true (EHLO, Message-ID, Reporting-MTA)".into(),
            }),
            None => self
                .outbound
                .outbound_config("localhost", "localhost", "validation", false)
                .map(|_| ()),
        }
    }

    /// `[dns.publish]` avec un relais sortant : `spf` exigé. Le SPF d'un relais ne se déduit pas
    /// de `outbound.relay.host` : le nom de connexion SMTP d'un relais n'a souvent aucune
    /// politique SPF, et `include:` d'un nom sans politique donne `permerror` chez chaque
    /// destinataire (RFC 7208, §5.2) ; le fournisseur du relais publie son propre nom à inclure.
    fn validate_dns_publish(&self) -> Result<(), GroupwareError> {
        if self.dns.publish.enabled
            && self.outbound.relay.is_some()
            && self.dns.publish.spf.is_none()
        {
            return Err(GroupwareError::Configuration {
                message: "dns.publish.spf est obligatoire avec [outbound.relay] et dns.publish.enabled = true : donner le SPF voulu (par exemple v=spf1 include:<nom SPF publié par le fournisseur du relais> -all), ou couper la publication (dns.publish.enabled = false)".into(),
            });
        }
        // Adresses de rapport : ajoutées par lyxal_mail pour chaque domaine (sous-lot 7a)
        let dmarc = self.dns.publish.dmarc.to_ascii_lowercase();
        if dmarc.split(';').any(|tag| {
            matches!(
                tag.trim().split('=').next().map(str::trim),
                Some("rua" | "ruf")
            )
        }) {
            return Err(GroupwareError::Configuration {
                message: "dns.publish.dmarc ne doit porter ni rua= ni ruf= : l'adresse des rapports DMARC de chaque domaine (dmarc_report_local) est ajoutée par lyxal_mail".into(),
            });
        }
        Ok(())
    }

    /// Valeurs publiées pour chaque domaine de courrier (`[dns.publish]`, valeurs tirées de
    /// `smtp.hostname` et de `[outbound]` quand elles manquent) ; aucune si la publication est
    /// coupée, si `smtp.hostname` manque pour tirer une valeur absente, ou si `spf` manque avec un
    /// relais sortant (configuration refusée par `validate`). `dav` : services inscrits.
    pub fn dns_publish(&self, dav: &[DavService]) -> Option<lyxal_mail::models::DnsPublishConfig> {
        use lyxal_mail::models::{DnsMxHost, DnsPublishConfig};
        let publish = &self.dns.publish;
        if !publish.enabled {
            return None;
        }
        let hostname = self.smtp.hostname.as_deref();
        let mx_hosts = if publish.mx_hosts.is_empty() {
            vec![DnsMxHost {
                priority: 10,
                host: hostname?.to_string(),
            }]
        } else {
            publish
                .mx_hosts
                .iter()
                .map(|entry| DnsMxHost {
                    priority: i64::from(entry.priority),
                    host: entry.host.clone(),
                })
                .collect()
        };
        let spf = match (&publish.spf, &self.outbound.relay) {
            (Some(spf), _) => spf.clone(),
            // Refusé par `validate` : rien à tirer de relay.host (cf. validate_dns_publish)
            (None, Some(_)) => return None,
            (None, None) => {
                let mut spf = format!("v=spf1 a:{}", hostname?);
                if let Some(ip) = self.outbound.source_ipv4 {
                    spf.push_str(&format!(" ip4:{ip}"));
                }
                if let Some(ip) = self.outbound.source_ipv6 {
                    spf.push_str(&format!(" ip6:{ip}"));
                }
                spf.push_str(" -all");
                spf
            }
        };
        Some(DnsPublishConfig {
            mx_hosts,
            spf,
            dmarc: publish.dmarc.clone(),
            ttl: Some(i64::from(publish.ttl)),
            mta_sts: self.mta_sts_publish(),
            dav: self.dav_publish(dav),
            jmap: self.jmap_publish(),
        })
    }

    /// Découverte du courrier en JMAP : nom public de `[jmap]`, s'il est actif.
    fn jmap_publish(&self) -> Option<lyxal_mail::models::DnsJmapConfig> {
        let host = self.jmap.host.as_deref().filter(|_| self.jmap.enabled)?;
        Some(lyxal_mail::models::DnsJmapConfig {
            host: host.to_ascii_lowercase(),
        })
    }

    /// Découverte des agendas et des contacts : nom public de `[dav]` et services servis ; aucune
    /// si `[dav]` est coupé ou si aucun service n'est inscrit.
    fn dav_publish(&self, services: &[DavService]) -> Option<lyxal_mail::models::DnsDavConfig> {
        let services: BTreeSet<_> = services
            .iter()
            .filter_map(DavService::discovery)
            .map(str::to_string)
            .collect();
        if !self.dav.enabled || services.is_empty() {
            return None;
        }
        Some(lyxal_mail::models::DnsDavConfig {
            host: self.dav.host.as_deref()?.to_ascii_lowercase(),
            services: services.into_iter().collect(),
        })
    }

    /// Écoute MTA-STS de ce nœud pour la publication DNS : nom public et noms des certificats
    /// (une politique n'est publiée que pour un domaine dont `mta-sts.<domaine>` est couvert).
    pub fn mta_sts_publish(&self) -> Option<lyxal_mail::models::DnsMtaStsConfig> {
        if !self.mta_sts.enabled {
            return None;
        }
        Some(lyxal_mail::models::DnsMtaStsConfig {
            host: self.mta_sts.host.as_deref()?.to_ascii_lowercase(),
            certificates: self
                .tls
                .certificates
                .iter()
                .flat_map(|certificate| certificate.names.iter())
                .map(|name| name.to_ascii_lowercase())
                .collect(),
        })
    }

    /// Noms MX servis par la politique MTA-STS : `[dns.publish] mx_hosts`, sinon `smtp.hostname`.
    pub fn mta_sts_mx(&self) -> Vec<String> {
        if self.dns.publish.mx_hosts.is_empty() {
            self.smtp.hostname.iter().cloned().collect()
        } else {
            self.dns
                .publish
                .mx_hosts
                .iter()
                .map(|entry| entry.host.clone())
                .collect()
        }
    }

    /// Réception SMTP de ce nœud, s'il a une écoute `smtp`.
    pub fn has_smtp_listener(&self) -> bool {
        self.listeners
            .iter()
            .any(|listener| listener.protocol == MailProtocol::Smtp)
    }

    /// Dépôt authentifié de ce nœud, s'il a une écoute `submission` (ports 587 et 465).
    pub fn has_submission_listener(&self) -> bool {
        self.listeners
            .iter()
            .any(|listener| listener.protocol == MailProtocol::Submission)
    }

    /// IMAP sur ce nœud, s'il a une écoute `imap` (ports 143 et 993).
    pub fn has_imap_listener(&self) -> bool {
        self.listeners
            .iter()
            .any(|listener| listener.protocol == MailProtocol::Imap)
    }

    /// POP3 sur ce nœud, s'il a une écoute `pop3` (ports 110 et 995).
    pub fn has_pop3_listener(&self) -> bool {
        self.listeners
            .iter()
            .any(|listener| listener.protocol == MailProtocol::Pop3)
    }

    /// ManageSieve sur ce nœud, s'il a une écoute `managesieve` (port 4190).
    pub fn has_managesieve_listener(&self) -> bool {
        self.listeners
            .iter()
            .any(|listener| listener.protocol == MailProtocol::ManageSieve)
    }

    fn validate_services(&self) -> Result<(), GroupwareError> {
        let invalid = |message: String| Err(GroupwareError::Configuration { message });
        validate_storage(&self.storage)?;
        if !(1..=lyxal_scheduler::MAX_WORKERS).contains(&self.scheduler.workers) {
            return invalid(format!(
                "scheduler.workers doit être compris entre 1 et {}",
                lyxal_scheduler::MAX_WORKERS
            ));
        }
        let backend = &self.mail.storage_backend;
        if !is_backend_name(backend) {
            return invalid(format!(
                "mail.storage_backend « {backend} » : nom de support invalide"
            ));
        }
        if self.storage.has_any_backend() && !self.storage.has_backend(backend) {
            return invalid(format!(
                "mail.storage_backend « {backend} » : aucun support de ce nom dans [storage]"
            ));
        }
        Ok(())
    }

    fn validate_tls(&self) -> Result<(), GroupwareError> {
        let tls = &self.tls;
        let invalid = |message: String| Err(GroupwareError::Configuration { message });
        if !RELOAD_INTERVAL.contains(&tls.reload_interval_seconds) {
            return invalid(
                "tls.reload_interval_seconds doit être compris entre 5 et 86400".into(),
            );
        }
        if !HANDSHAKE_TIMEOUT.contains(&tls.handshake_timeout_seconds) {
            return invalid(
                "tls.handshake_timeout_seconds doit être compris entre 1 et 300".into(),
            );
        }
        let mut names = BTreeSet::new();
        for certificate in &tls.certificates {
            if certificate.names.is_empty() {
                return invalid(format!(
                    "tls.certificates ({}) : au moins un nom",
                    certificate.certificate.display()
                ));
            }
            for name in &certificate.names {
                if !names.insert(name.to_ascii_lowercase()) {
                    return invalid(format!(
                        "tls.certificates : nom « {name} » déclaré deux fois"
                    ));
                }
            }
        }
        let empty_path = tls
            .default
            .iter()
            .map(|files| (&files.certificate, &files.private_key))
            .chain(
                tls.certificates
                    .iter()
                    .map(|named| (&named.certificate, &named.private_key)),
            )
            .any(|(certificate, key)| {
                certificate.as_os_str().is_empty() || key.as_os_str().is_empty()
            });
        if empty_path {
            return invalid("tls : chemin de certificat ou de clé vide".into());
        }
        Ok(())
    }

    /// Délai de lecture de l'en-tête PROXY.
    pub fn proxy_header_timeout(&self) -> Duration {
        Duration::from_secs(self.limits.proxy_header_timeout_seconds)
    }

    /// Délai de la poignée de main TLS.
    pub fn handshake_timeout(&self) -> Duration {
        Duration::from_secs(self.tls.handshake_timeout_seconds)
    }

    /// Délai de drainage des connexions à l'arrêt.
    pub fn drain(&self) -> Duration {
        Duration::from_secs(self.limits.drain_seconds)
    }
}

/// Nom DNS complet, à deux étiquettes au moins.
fn is_public_name(host: &str) -> bool {
    host.len() <= 253
        && host.split('.').count() >= 2
        && host.split('.').all(|label| {
            !label.is_empty()
                && label.len() <= 63
                && !label.starts_with('-')
                && !label.ends_with('-')
                && label.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
        })
}

/// Règles TLS par protocole (décision G7) : `implicit` pour la soumission, IMAP et POP3 (RFC
/// 8314 : ports 465, 993, 995) ; `starttls` pour tous (ports 25, 587, 143, 110, 4190) ; `none`
/// pour la seule réception SMTP (port 25 : STARTTLS reste facultatif pour l'expéditeur). La
/// version minimale ne se règle que sur une écoute chiffrée.
fn validate_tls_mode(listener: &ListenerConfig) -> Result<(), GroupwareError> {
    let id = &listener.id;
    let protocol = listener.protocol;
    let refused = match listener.tls {
        TlsMode::None => (protocol != MailProtocol::Smtp).then(|| {
            format!(
                "listeners.{id} : protocole « {protocol} » sans TLS refusé (seule la réception smtp peut être en clair)"
            )
        }),
        TlsMode::StartTls => None,
        TlsMode::Implicit => {
            matches!(protocol, MailProtocol::Smtp | MailProtocol::ManageSieve).then(|| {
                format!(
                    "listeners.{id} : TLS implicite non défini pour « {protocol} » (submission, imap et pop3 seulement ; utiliser starttls)"
                )
            })
        }
    };
    if let Some(message) = refused {
        return Err(GroupwareError::Configuration { message });
    }
    if listener.tls == TlsMode::None && listener.tls_min_version.is_some() {
        return Err(GroupwareError::Configuration {
            message: format!("listeners.{id}.tls_min_version : sans effet sur une écoute en clair"),
        });
    }
    Ok(())
}
