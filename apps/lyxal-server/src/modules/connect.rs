//! Module `lyxal_connect` (connecteurs vers les services extérieurs) : implémentation
//! `LyxalModule` (paquets des connecteurs annoncés et planifications des tâches créées par le hook
//! d'installation ; paquets enregistrés ensuite par la tâche `connect.catalog_install`), client sortant du module
//! (`lyxal_outbound`), parcours d'autorisation OAuth (routes `/api/v1/connect/oauth/*`), source
//! des jetons et handler de la tâche `connect.refresh` inscrit au planificateur, exécution des
//! opérations (`ConnectClient` : essai et activation des connexions par clé, « qui suis-je »
//! des autorisations OAuth), connexions par clé, essai, révocation et suppression (routes
//! `/api/v1/connect/connections*` ; la suppression supprime d'abord les abonnements de ses points
//! d'arrivée chez le fournisseur), installation des paquets à l'activation, publication à chaud
//! d'un paquet (`/api/v1/connect/definitions`), handler de `connect.catalog_install`,
//! déclencheurs par interrogation (`/api/v1/connect/triggers*`,
//! handler de la tâche `connect.poll` inscrit au planificateur, première passe lancée tout de
//! suite), sonde de santé, mesures du nœud (section `connect` du document `/metrics`) et worker
//! `lyxal_connect:connect.usage_flush` (compteurs par organisation écrits chaque minute, et à
//! l'arrêt) ; dernière écriture du cumul par l'hôte après le drainage des requêtes HTTP
//! ([`UsageFinalFlush`]).
//!
//! Les jetons et secrets des connexions sont lus et écrits dans `lyxal_secrets` par la session
//! système, `lyxal_connect` annoncé comme consommateur : sans clé maîtresse du coffre-fort, aucun
//! parcours n'aboutit (`CONNECT_SECRET_UNAVAILABLE`). Section `[connect]` : `public_base_url`
//! (domaine de la console, exigé pour les parcours OAuth) et `runner_key` (clé de l'accès sans
//! droits des fonctions de connecteurs, `LYXAL__CONNECT__RUNNER_KEY`, définie au démarrage ;
//! sans elle, aucune opération n'est exécutée : les connexions par clé restent en attente, et
//! le compte d'une autorisation OAuth n'est lu que dans la réponse du point de jeton).

use crate::config::{AppConfig, ConnectConfig};
use crate::error::ServerError;
use crate::modules::scheduler::SchedulerHost;
use crate::modules::secrets::SecretsHost;
use lyxal_connect::{
    CatalogInstallHandler, ClientParts, ConnectClient, ConnectHealthCheck, ConnectMetrics,
    ConnectModule, ConnectStore, Connections, ConnectorRunner, DefinitionInstaller, Endpoints,
    OAuthFlow, PollHandler, PurgeHandler, RateLimits, RefreshHandler, RunnerKey, TokenSettings,
    TokenSource, Triggers, UsageLedger, UsageWorker, WebhookReceiver, WebhookRenewHandler,
    Webhooks, SECRETS_CONSUMER,
};
use lyxal_host::database::Database;
use lyxal_outbound::{HttpSettings, OutboundClient};
use lyxal_runtime::{LyxalModule, LyxalRuntime};
use lyxal_scheduler::{SchedulerClient, SchedulerStore};
use lyxal_secrets::SecretsStore;
use std::sync::Arc;
use surrealdb::engine::any::Any;
use surrealdb::Surreal;

pub const MODULE_ID: &str = lyxal_connect::MODULE_ID;

/// `User-Agent` des appels sortants du module.
const USER_AGENT: &str = "lyxal-connect";

/// Module sur la session système de l'hôte (paquets embarqués annoncés et planifications
/// créées par le hook d'installation) ; catalogue réduit par `connect.packages` (essais).
pub fn module(
    client: &Surreal<Any>,
    config: &ConnectConfig,
) -> Result<Arc<dyn LyxalModule>, ServerError> {
    let module = ConnectModule::new(client.clone());
    Ok(Arc::new(if config.packages.is_some() {
        tracing::warn!(
            "connecteurs : connect.packages réduit le catalogue, réglage réservé aux essais"
        );
        module.with_packages(&config.release_packages()?)
    } else {
        module
    }))
}

/// Ce que l'hôte garde de `lyxal_connect` pour ses routes.
#[derive(Clone)]
pub struct ConnectHost {
    /// Parcours d'autorisation ; absent sans `connect.public_base_url`.
    pub oauth: Option<OAuthFlow>,
    /// Connexions par clé, révocation, suppression.
    pub connections: Connections,
    /// Jetons d'accès des connexions OAuth (renouvellement réservé).
    pub tokens: TokenSource,
    /// Exécution des opérations (essais, « qui suis-je », modules appelants) ; absente sans
    /// `connect.runner_key`.
    pub client: Option<Arc<ConnectClient>>,
    /// Installation des paquets à l'activation et publication à chaud (session système,
    /// connexion fixe).
    pub installer: DefinitionInstaller,
    /// Création et suppression des points d'arrivée des webhooks, abonnements chez les
    /// fournisseurs.
    pub webhooks: Webhooks,
    /// Réception des webhooks (route sans session), compteurs partagés avec la sonde.
    pub receiver: Arc<WebhookReceiver>,
    /// Abonnements d'interrogation (première passe lancée tout de suite par le planificateur).
    pub triggers: Triggers,
    /// Mesures du nœud (document `/metrics`) et cumul des compteurs par organisation.
    pub metrics: ConnectMetrics,
    /// Clé de l'accès des fonctions de connecteurs, définie au démarrage.
    runner_key: Option<Arc<RunnerKey>>,
}

/// Dernière écriture des compteurs d'utilisation du nœud, faite par l'hôte une fois les
/// requêtes HTTP drainées : `stop_all` (donc la dernière écriture du worker) a lieu dès le
/// signal d'arrêt, avant la fin des requêtes en cours, qui peuvent encore appeler des
/// opérations.
pub struct UsageFinalFlush {
    ledger: UsageLedger,
    store: ConnectStore,
}

impl ConnectHost {
    /// Dernière écriture du cumul, sur la session système `database` (à prendre avant que le
    /// contexte HTTP ne garde l'hôte).
    pub fn usage_final_flush(&self, database: &Database) -> UsageFinalFlush {
        UsageFinalFlush {
            ledger: self.metrics.ledger().clone(),
            store: ConnectStore::new(database.clone()),
        }
    }
}

impl UsageFinalFlush {
    /// Écrit ce qui reste du cumul ; un échec est journalisé (le processus s'arrête).
    pub async fn run(self) {
        if self.ledger.pending() == 0 {
            return;
        }
        match self.ledger.flush(&self.store).await {
            Ok(report) => tracing::info!(
                batches = report.batches,
                written = report.written,
                "compteurs d'utilisation écrits après le drainage"
            ),
            Err(error) => tracing::error!(
                code = %error.code(),
                pending = self.ledger.pending(),
                "compteurs d'utilisation perdus à l'arrêt"
            ),
        }
    }
}

fn configuration_error(message: impl std::fmt::Display) -> ServerError {
    ServerError::Configuration {
        message: format!("connect : {message}"),
    }
}

/// Client sortant, coffre-fort, parcours OAuth, source des jetons, handler de
/// `connect.refresh` et sonde, sur les adresses déclarées par les connecteurs (production).
pub fn register_services(
    runtime: &LyxalRuntime,
    database: &Database,
    config: &AppConfig,
    secrets: &SecretsHost,
    scheduler: &SchedulerHost,
) -> Result<ConnectHost, ServerError> {
    let http = OutboundClient::new(USER_AGENT, HttpSettings::default())
        .map_err(|error| configuration_error(error.detail))?;
    register_services_with(
        runtime,
        database,
        config,
        secrets,
        scheduler,
        Arc::new(http),
        Endpoints::production(),
    )
}

/// Comme [`register_services`], sur le client sortant `http` et les adresses `endpoints` (les
/// essais de l'hôte y passent un faux serveur d'autorisation sur la boucle locale).
pub fn register_services_with(
    runtime: &LyxalRuntime,
    database: &Database,
    config: &AppConfig,
    secrets: &SecretsHost,
    scheduler: &SchedulerHost,
    http: Arc<OutboundClient>,
    endpoints: Endpoints,
) -> Result<ConnectHost, ServerError> {
    let host = host_with(
        database,
        config,
        secrets,
        http,
        endpoints,
        runtime.node_id().as_ref(),
    )?;
    let mut registry = scheduler.handlers();
    registry
        .register(Arc::new(RefreshHandler::new(host.tokens.clone())))
        .map_err(|error| ServerError::ModuleInstall {
            module: MODULE_ID.to_string(),
            message: format!("tâche connect.refresh : {}", error.code()),
        })?;
    registry
        .register(Arc::new(WebhookRenewHandler::new(
            host.webhooks.clone(),
            ConnectStore::new(database.clone()),
        )))
        .map_err(|error| ServerError::ModuleInstall {
            module: MODULE_ID.to_string(),
            message: format!("tâche connect.webhook_renew : {}", error.code()),
        })?;
    registry
        .register(Arc::new(PurgeHandler::new(
            host.webhooks.clone(),
            host.connections.clone(),
            ConnectStore::new(database.clone()),
            runtime.node_id().as_ref(),
        )))
        .map_err(|error| ServerError::ModuleInstall {
            module: MODULE_ID.to_string(),
            message: format!("tâche connect.purge : {}", error.code()),
        })?;
    registry
        .register(Arc::new(CatalogInstallHandler::new(host.installer.clone())))
        .map_err(|error| ServerError::ModuleInstall {
            module: MODULE_ID.to_string(),
            message: format!("tâche connect.catalog_install : {}", error.code()),
        })?;
    // Interrogation : seulement avec l'exécution des opérations (clé de l'exécutant) ; sans
    // elle, les abonnements attendent et la sonde les signale en retard
    if let Some(client) = &host.client {
        registry
            .register(Arc::new(PollHandler::new(
                client.clone(),
                ConnectStore::new(database.clone()),
                runtime.node_id().as_ref(),
            )))
            .map_err(|error| ServerError::ModuleInstall {
                module: MODULE_ID.to_string(),
                message: format!("tâche connect.poll : {}", error.code()),
            })?;
    }
    // Compteurs par organisation : cumul du nœud écrit chaque minute, et à l'arrêt propre
    runtime.register_worker(Arc::new(UsageWorker::new(
        ConnectStore::new(database.clone()),
        &host.metrics,
    )?))?;
    runtime.health_registry().register_check(Arc::new(
        ConnectHealthCheck::new(
            ConnectStore::new(database.clone()),
            database.fixed().clone(),
        )
        .with_webhook_stats(host.receiver.stats().clone()),
    ))?;
    Ok(host)
}

/// Services de `lyxal_connect` sans inscription au runtime ni au planificateur (parcours OAuth,
/// connexions, jetons du nœud `node`, exécution des opérations, publication) : ce que reçoivent
/// les routes de l'hôte.
pub fn host_with(
    database: &Database,
    config: &AppConfig,
    secrets: &SecretsHost,
    http: Arc<OutboundClient>,
    endpoints: Endpoints,
    node: &str,
) -> Result<ConnectHost, ServerError> {
    let system = ConnectStore::new(database.clone());
    let vault = secrets.client(SECRETS_CONSUMER);
    let metrics = ConnectMetrics::new();
    if !secrets.has_master_key() {
        tracing::warn!(
            "connecteurs : clé maîtresse du coffre-fort absente (LYXAL__SECRETS__MASTER_KEY), aucun jeton ni secret de connexion n'est lu ni écrit"
        );
    }
    let tokens = TokenSource::new(
        system.clone(),
        vault.clone(),
        http.clone(),
        endpoints.clone(),
        node,
        TokenSettings::default(),
    )
    .with_metrics(metrics.clone());
    let runner_key = match &config.connect.runner_key {
        Some(key) => Some(Arc::new(RunnerKey::from_secret(key.to_secret()?).map_err(
            |_| configuration_error("runner_key : 32 caractères A-Z a-z 0-9 _ -"),
        )?)),
        None => {
            tracing::warn!(
                "connecteurs : LYXAL__CONNECT__RUNNER_KEY absent, l'accès des fonctions de connecteurs n'est pas défini : aucune opération n'est exécutée"
            );
            None
        }
    };
    // Exécutant ouvert au premier appel : l'accès est défini après l'installation des modules
    let client = match &runner_key {
        Some(key) => Some(Arc::new(
            ConnectClient::lazy(
                ClientParts {
                    system: system.clone(),
                    system_client: database.fixed().clone(),
                    tokens: tokens.clone(),
                    secrets: vault.clone(),
                    http: http.clone(),
                    endpoints: endpoints.clone(),
                },
                key.duplicate()
                    .map_err(|_| configuration_error("runner_key illisible"))?,
                lyxal_connect::runner::DEFAULT_TIMEOUT,
            )
            .with_metrics(metrics.clone()),
        )),
        None => None,
    };
    let oauth = match &config.connect.public_base_url {
        Some(public) => {
            let flow = OAuthFlow::new(
                system.clone(),
                vault.clone(),
                http.clone(),
                endpoints.clone(),
                public,
            );
            Some(match &client {
                Some(client) => flow.with_client(client.clone()),
                None => flow,
            })
        }
        None => {
            tracing::warn!(
                "connecteurs : connect.public_base_url absent, les parcours d'autorisation OAuth sont refusés"
            );
            None
        }
    };
    let receiver = Arc::new(WebhookReceiver::new(
        system.clone(),
        vault.clone(),
        RateLimits {
            per_ip: config.connect.webhook_rate_per_ip,
            per_address: config.connect.webhook_rate_per_address,
        },
        metrics.webhook_stats().clone(),
    ));
    let webhooks = Webhooks::new(
        system.clone(),
        SecretsStore::new(database.clone()),
        vault.clone(),
        client.clone(),
        config.connect.public_base_url.clone(),
    )
    .with_receiver(receiver.clone());
    // Suppression d'une connexion : abonnements de ses points d'arrivée supprimés chez le
    // fournisseur avant la révocation du jeton (décision du CTO)
    let connections = Connections::new(
        system,
        SecretsStore::new(database.clone()),
        vault,
        http,
        endpoints,
    )
    .with_webhooks(webhooks.clone());
    // Déconnexion au mieux d'une connexion `session` : son jeton vit dans l'exécutant du nœud
    let connections = match &client {
        Some(client) => connections.with_client(client.clone()),
        None => connections,
    };
    // Première passe lancée tout de suite seulement si ce nœud exécute les passes
    let triggers = Triggers::new(
        client
            .as_ref()
            .map(|_| SchedulerClient::new(SchedulerStore::new(database.clone()))),
    );
    Ok(ConnectHost {
        oauth,
        connections,
        tokens,
        client,
        installer: DefinitionInstaller::new(database.fixed().clone())
            .with_embedded(&config.connect.release_packages()?),
        webhooks,
        receiver,
        triggers,
        metrics,
        runner_key,
    })
}

/// Définit l'accès sans droits `lyxal_connect_runner` avec la clé de la configuration
/// (rejouable), après l'installation des modules.
pub async fn install_runner_access(
    database: &Database,
    connect: &ConnectHost,
) -> Result<(), ServerError> {
    let Some(key) = &connect.runner_key else {
        return Ok(());
    };
    ConnectorRunner::install_access(database.fixed(), key)
        .await
        .map_err(|error| ServerError::ModuleInstall {
            module: MODULE_ID.to_string(),
            message: format!("accès des connecteurs : {}", error.code()),
        })
}
