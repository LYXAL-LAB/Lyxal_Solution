use crate::config::AppConfig;
use crate::modules::auth::AuthHost;
use crate::modules::connect::ConnectHost;
use crate::modules::infra::InfraHost;
use crate::modules::notification::NotificationHost;
use crate::modules::scheduler::SchedulerHost;
use crate::modules::secrets::SecretsHost;
use lyxal_host::{database::Database, health::HealthRegistry, metrics::Metrics};
use lyxal_runtime::LyxalRuntime;
use lyxal_secrets::FileKeys;
use lyxal_storage::{Backends, ContentScanner};
use std::sync::Arc;

#[derive(Clone)]
pub struct AppContext {
    pub config: Arc<AppConfig>,
    pub database: Database,
    pub health: HealthRegistry,
    pub metrics: Metrics,
    pub runtime: Arc<LyxalRuntime>,
    /// Service de connexion (routes `/auth/*`).
    pub auth: Option<Arc<AuthHost>>,
    /// Supports et antivirus des fichiers (routes `/storage/*`).
    pub storage: StorageHost,
    /// Coffre-fort des secrets (routes `/secrets/*`), absent si le module n'est pas hébergé.
    pub secrets: Option<SecretsHost>,
    /// Planificateur (routes `/scheduler/*`), absent si le module n'est pas hébergé.
    pub scheduler: Option<SchedulerHost>,
    /// Notifications (routes `/notification/*`), absent si le module n'est pas hébergé.
    pub notification: Option<NotificationHost>,
    /// Pilotage de l'hébergeur (mesures du document `/metrics`), absent si le module n'est pas
    /// hébergé.
    pub infra: Option<InfraHost>,
    /// Connecteurs (routes `/connect/*`), absent si le module n'est pas hébergé.
    pub connect: Option<ConnectHost>,
}

/// Ce que les routes des fichiers reçoivent de l'hôte : les supports configurés, l'antivirus qui
/// analyse tout fichier envoyé s'il y en a un, et les clés de fichiers du coffre-fort, qui ne
/// servent qu'aux buckets chiffrés.
#[derive(Clone, Default)]
pub struct StorageHost {
    pub backends: Arc<Backends>,
    pub scanner: Option<Arc<dyn ContentScanner>>,
    pub file_keys: Option<FileKeys>,
}

impl AppContext {
    pub fn new(
        config: Arc<AppConfig>,
        database: Database,
        health: HealthRegistry,
        metrics: Metrics,
        runtime: Arc<LyxalRuntime>,
        auth: Option<Arc<AuthHost>>,
        storage: StorageHost,
    ) -> Self {
        Self {
            config,
            database,
            health,
            metrics,
            runtime,
            auth,
            storage,
            secrets: None,
            scheduler: None,
            notification: None,
            infra: None,
            connect: None,
        }
    }

    /// Contexte avec le coffre-fort des secrets (routes `/secrets/*`).
    pub fn with_secrets(mut self, secrets: SecretsHost) -> Self {
        self.secrets = Some(secrets);
        self
    }

    /// Contexte avec le planificateur (routes `/scheduler/*`).
    pub fn with_scheduler(mut self, scheduler: SchedulerHost) -> Self {
        self.scheduler = Some(scheduler);
        self
    }

    /// Contexte avec le pilotage de l'hébergeur (mesures du document `/metrics`).
    pub fn with_infra(mut self, infra: InfraHost) -> Self {
        self.infra = Some(infra);
        self
    }

    /// Contexte avec les connecteurs (routes `/connect/*`).
    pub fn with_connect(mut self, connect: ConnectHost) -> Self {
        self.connect = Some(connect);
        self
    }

    /// Contexte avec les notifications (routes `/notification/*`).
    pub fn with_notification(mut self, notification: NotificationHost) -> Self {
        self.notification = Some(notification);
        self
    }
}
