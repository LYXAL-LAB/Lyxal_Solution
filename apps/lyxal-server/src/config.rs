use crate::error::ServerError;
use lyxal_host::config::{
    load_layered, DatabaseConfig, ObservabilityConfig, RuntimeTimeouts, SecretPassword,
};
use lyxal_host::net::IpNetwork;
use lyxal_host::services::{validate_storage, CryptoConfig, SecretsConfig, StorageConfig};
use serde::Deserialize;
use std::{net::IpAddr, path::Path};

/// Préfixe des variables d'environnement de l'hôte (`LYXAL__*`).
pub const ENV_PREFIX: &str = "LYXAL";

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AppConfig {
    pub application: ApplicationConfig,
    pub server: ServerConfig,
    pub database: DatabaseConfig,
    pub runtime: RuntimeTimeouts,
    pub observability: ObservabilityConfig,
    pub cors: CorsConfig,
    #[serde(default)]
    pub crypto: CryptoConfig,
    #[serde(default)]
    pub notification: NotificationConfig,
    #[serde(default)]
    pub auth: AuthConfig,
    #[serde(default)]
    pub http: HttpConfig,
    /// Supports des fichiers et antivirus, section commune aux hôtes (`lyxal_host::services`).
    #[serde(default)]
    pub storage: StorageConfig,
    /// Clé maîtresse du coffre-fort, distincte de la clé applicative partagée (section commune
    /// aux hôtes, `lyxal_host::services`).
    #[serde(default)]
    pub secrets: SecretsConfig,
    #[serde(default)]
    pub scheduler: SchedulerConfig,
    #[serde(default)]
    pub infra: InfraConfig,
    #[serde(default)]
    pub connect: ConnectConfig,
}

/// Connecteurs vers les services extérieurs (`lyxal_connect`), section facultative.
///
/// * `public_base_url` (`LYXAL__CONNECT__PUBLIC_BASE_URL`) : adresse publique de la **console**
///   (réponse Q5 du plan), en HTTPS, sans chemin : l'adresse de retour OAuth inscrite chez chaque
///   fournisseur est `<public_base_url>/api/v1/connect/oauth/callback`. Sans elle, les parcours
///   d'autorisation sont refusés (`SERVER_CONFIGURATION_INVALID`).
/// * `runner_key` (`LYXAL__CONNECT__RUNNER_KEY`, variable d'environnement seulement) : clé de
///   l'accès sans droits `lyxal_connect_runner` qui exécute les fonctions des connecteurs
///   (32 caractères `A-Z a-z 0-9 _ -`, la même pour tous les nœuds) ; l'accès est défini au
///   démarrage. Sans elle, l'accès n'est pas défini (avertissement au démarrage) : aucune
///   fonction de connecteur ne peut être exécutée (aucun abonnement de webhook n'est créé ni
///   renouvelé chez un fournisseur).
/// * `webhook_rate_per_ip` (600 par défaut, 0 : sans plafond) et `webhook_rate_per_address`
///   (1 200 par défaut) : webhooks reçus par minute et par nœud, par adresse IP de l'expéditeur
///   et par point d'arrivée ; au-delà, `429` (le fournisseur réessaie). Les adresses des points
///   d'arrivée sont `<public_base_url>/api/v1/connect/webhooks/<clé>` : sans `public_base_url`,
///   aucun point d'arrivée n'est créé (`SERVER_CONFIGURATION_INVALID`), ceux qui existent
///   restent servis.
/// * `packages` (`LYXAL__CONNECT__PACKAGES`, identifiants séparés par des virgules) : **réservé
///   aux essais** ; catalogue réduit à ces connecteurs de la release. Absent : tous. Un
///   identifiant inconnu est refusé au démarrage ; la sonde du module dit « catalogue réduit ».
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ConnectConfig {
    #[serde(default)]
    pub public_base_url: Option<String>,
    #[serde(default)]
    pub runner_key: Option<SecretPassword>,
    #[serde(default = "default_webhook_rate_per_ip")]
    pub webhook_rate_per_ip: u32,
    #[serde(default = "default_webhook_rate_per_address")]
    pub webhook_rate_per_address: u32,
    #[serde(default)]
    pub packages: Option<Vec<String>>,
}

impl ConnectConfig {
    /// Connecteurs de la release portés par cet hôte (`packages`, ou tous).
    pub fn release_packages(&self) -> Result<Vec<lyxal_connect::EmbeddedPackage>, ServerError> {
        lyxal_connect::release_packages(self.packages.as_deref()).map_err(|unknown| {
            ServerError::Configuration {
                message: format!("connect.packages : connecteur inconnu ({unknown})"),
            }
        })
    }
}

fn default_webhook_rate_per_ip() -> u32 {
    lyxal_connect::RateLimits::default().per_ip
}

fn default_webhook_rate_per_address() -> u32 {
    lyxal_connect::RateLimits::default().per_address
}

impl Default for ConnectConfig {
    fn default() -> Self {
        Self {
            public_base_url: None,
            runner_key: None,
            webhook_rate_per_ip: default_webhook_rate_per_ip(),
            webhook_rate_per_address: default_webhook_rate_per_address(),
            packages: None,
        }
    }
}

/// Clés secrètes de la configuration, lues seulement dans l'environnement : celles communes aux
/// hôtes (`lyxal_host::services::SECRET_KEYS`) et la clé de l'accès des connecteurs.
const SERVER_SECRET_KEYS: &[&str] = &[
    "storage.s3.*.secret_access_key",
    "secrets.master_key",
    "secrets.previous_master_key",
    "connect.runner_key",
];

/// Pilotage de l'hébergeur (`lyxal_infra`), section facultative : résolveurs récursifs qui
/// trouvent les adresses des serveurs faisant autorité et le rattachement des zones
/// (`dns_servers`, adresses IP, port 53 ; vide par défaut : ceux du système,
/// `LYXAL__INFRA__DNS_SERVERS`) et délai d'une question DNS (`dns_timeout_seconds`, 1 à 30,
/// 5 par défaut). Aucun secret : les clés d'hébergeur sont dans `lyxal_secrets`.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InfraConfig {
    #[serde(default)]
    pub dns_servers: Vec<IpAddr>,
    #[serde(default = "default_dns_timeout")]
    pub dns_timeout_seconds: u64,
}

fn default_dns_timeout() -> u64 {
    5
}

impl Default for InfraConfig {
    fn default() -> Self {
        Self {
            dns_servers: Vec::new(),
            dns_timeout_seconds: default_dns_timeout(),
        }
    }
}

/// Délai des transferts HTTP (section `[http]`) : délai d'inactivité d'un envoi ou d'un
/// téléchargement de fichier, et délai d'écriture de toute connexion HTTP (client qui ne lit
/// plus sa réponse), en secondes (5 à 600, 60 par défaut ;
/// `LYXAL__HTTP__TRANSFER_IDLE_TIMEOUT_SECONDS`).
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HttpConfig {
    #[serde(default = "default_transfer_idle_timeout")]
    pub transfer_idle_timeout_seconds: u64,
}

impl Default for HttpConfig {
    fn default() -> Self {
        Self {
            transfer_idle_timeout_seconds: default_transfer_idle_timeout(),
        }
    }
}

fn default_transfer_idle_timeout() -> u64 {
    60
}

/// Authentification (`lyxal_auth`) : adresse publique de l'interface, pour les liens des messages
/// (récupération, vérification, installation). Les routes `/auth/*` demandent aussi la clé
/// applicative ; sans l'une ou l'autre, elles répondent `SERVER_AUTH_DISABLED`.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AuthConfig {
    #[serde(default)]
    pub public_url: Option<String>,
    /// Identifiant de partie de confiance des passkeys (domaine) ; défaut : hôte de `public_url`.
    #[serde(default)]
    pub passkey_rp_id: Option<String>,
}

/// Planificateur (`lyxal_scheduler`) : places de chaque exécuteur de file sur ce nœud (W3),
/// `LYXAL__SCHEDULER__WORKERS`, 4 par défaut, de 1 à 64. La concurrence globale de la file et
/// celle de chaque organisation restent tenues par la base.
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

/// Notifications sortantes. Les fournisseurs d'envoi sont des intégrations de `lyxal_notification`
/// (identifiants dans `lyxal_secrets`), plus un réglage de l'hôte. `public_url`
/// (`LYXAL__NOTIFICATION__PUBLIC_URL`) : adresse publique de l'hôte, qui active les liens de
/// désabonnement en un clic (avec la clé applicative) ; sans elle, aucun e-mail ne porte de lien
/// ni d'en-tête `List-Unsubscribe`.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NotificationConfig {
    #[serde(default)]
    pub public_url: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ApplicationConfig {
    pub name: String,
    pub environment: String,
    pub instance_id: String,
    pub version: String,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ServerConfig {
    pub host: IpAddr,
    pub port: u16,
    pub request_timeout_seconds: u64,
    pub graceful_shutdown_seconds: u64,
    pub max_concurrency: usize,
    pub body_limit_bytes: usize,
    /// Proxys inverses de confiance (adresses ou réseaux `adresse/préfixe`) : l'adresse du
    /// client n'est lue dans `X-Forwarded-For` que pour une connexion venant de l'un d'eux. Vide
    /// par défaut : adresse de la connexion.
    #[serde(default)]
    pub trusted_proxies: Vec<IpNetwork>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CorsConfig {
    pub enabled: bool,
    pub allow_credentials: bool,
    pub allowed_origins: Vec<String>,
    pub allowed_methods: Vec<String>,
    pub allowed_headers: Vec<String>,
}

impl AppConfig {
    pub fn load() -> Result<Self, ServerError> {
        Self::load_from("config")
    }

    pub fn load_from(directory: impl AsRef<Path>) -> Result<Self, ServerError> {
        Self::load_with_environment(directory, None)
    }

    /// Charge la configuration (`<directory>/default.toml`, `<directory>/<LYXAL_ENV>.toml`, puis
    /// variables `LYXAL__*`) ; `variables` remplace les variables d'environnement du processus
    /// (tests). La clé secrète d'un support S3 et les clés maîtresses du coffre-fort ne se lisent
    /// que dans l'environnement : présentes dans un fichier, elles arrêtent le démarrage.
    pub fn load_with_environment(
        directory: impl AsRef<Path>,
        variables: Option<config::Map<String, String>>,
    ) -> Result<Self, ServerError> {
        let value: Self = load_layered(
            directory.as_ref(),
            ENV_PREFIX,
            SERVER_SECRET_KEYS,
            // Seules ces clés sont des listes ; les autres restent des chaînes
            &[
                "server.trusted_proxies",
                "cors.allowed_origins",
                "cors.allowed_methods",
                "cors.allowed_headers",
                "infra.dns_servers",
                "connect.packages",
            ],
            variables,
        )?;
        value.validate()?;
        Ok(value)
    }

    pub fn validate(&self) -> Result<(), ServerError> {
        if self.application.name.trim().is_empty() {
            return Err(ServerError::Configuration {
                message: "application.name ne peut pas être vide".into(),
            });
        }
        if self.database.endpoint.trim().is_empty() {
            return Err(ServerError::Configuration {
                message: "database.endpoint ne peut pas être vide".into(),
            });
        }
        if self.database.namespace.trim().is_empty() || self.database.database.trim().is_empty() {
            return Err(ServerError::Configuration {
                message: "namespace et database sont obligatoires".into(),
            });
        }
        validate_storage(&self.storage)?;
        if !(5..=600).contains(&self.http.transfer_idle_timeout_seconds) {
            return Err(ServerError::Configuration {
                message: "http.transfer_idle_timeout_seconds doit être compris entre 5 et 600"
                    .into(),
            });
        }
        if !(1..=lyxal_scheduler::MAX_WORKERS).contains(&self.scheduler.workers) {
            return Err(ServerError::Configuration {
                message: format!(
                    "scheduler.workers doit être compris entre 1 et {}",
                    lyxal_scheduler::MAX_WORKERS
                ),
            });
        }
        if !(1..=30).contains(&self.infra.dns_timeout_seconds) {
            return Err(ServerError::Configuration {
                message: "infra.dns_timeout_seconds doit être compris entre 1 et 30".into(),
            });
        }
        if self.infra.dns_servers.len() > 8 {
            return Err(ServerError::Configuration {
                message: "infra.dns_servers : 8 adresses au plus".into(),
            });
        }
        if let Some(url) = &self.connect.public_base_url {
            validate_public_base_url(url)?;
        }
        self.connect.release_packages()?;
        if self.server.max_concurrency == 0 {
            return Err(ServerError::Configuration {
                message: "server.max_concurrency doit être supérieur à zéro".into(),
            });
        }
        Ok(())
    }

    pub fn bind_address(&self) -> String {
        format!("{}:{}", self.server.host, self.server.port)
    }
}

/// Adresse publique de la console (`connect.public_base_url`) : HTTPS (HTTP seulement sur la
/// boucle locale, essais), un hôte, ni chemin, ni paramètre, ni identifiants.
fn validate_public_base_url(url: &str) -> Result<(), ServerError> {
    let invalid = |reason: &str| ServerError::Configuration {
        message: format!("connect.public_base_url : {reason}"),
    };
    let parsed = lyxal_outbound::Url::parse(url).map_err(|_| invalid("adresse illisible"))?;
    let local = matches!(parsed.host_str(), Some("127.0.0.1" | "localhost" | "[::1]"));
    if parsed.scheme() != "https" && !(parsed.scheme() == "http" && local) {
        return Err(invalid("HTTPS seulement"));
    }
    if parsed.host_str().is_none_or(str::is_empty)
        || !parsed.username().is_empty()
        || parsed.password().is_some()
        || parsed.query().is_some()
        || parsed.fragment().is_some()
        || !matches!(parsed.path(), "" | "/")
    {
        return Err(invalid("un hôte seul, sans chemin ni paramètre"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn server_secret_keys_extend_the_common_ones() {
        for key in lyxal_host::services::SECRET_KEYS {
            assert!(SERVER_SECRET_KEYS.contains(key), "{key}");
        }
        assert!(validate_public_base_url("https://console.lyxal.fr").is_ok());
        assert!(validate_public_base_url("http://127.0.0.1:8080").is_ok());
        assert!(validate_public_base_url("http://console.lyxal.fr").is_err());
        assert!(validate_public_base_url("https://console.lyxal.fr/app").is_err());
        assert!(validate_public_base_url("https://a:b@console.lyxal.fr").is_err());
    }
}
