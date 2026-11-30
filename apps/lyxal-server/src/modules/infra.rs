//! Module `lyxal_infra` (pilotage de l'hébergeur par API) : implémentation `LyxalModule`
//! (planifications de `infra.tick`, `infra.inventory` et `infra.purge` créées à l'installation),
//! handlers des tâches `infra.zone_reconcile`, `infra.tick` et `infra.inventory` (adresses IP,
//! serveurs, blocage SMTP, nom inverse) inscrits au planificateur, sonde de santé et mesures.
//! Les planifications sont aussi recréées si elles manquent à chaque démarrage
//! ([`ensure_schedules`]) : sur une base partagée, la release de `lyxal_infra` peut avoir été
//! installée d'abord par `lyxal-groupware`, qui n'en a que les fichiers SurrealQL (contrat public
//! appelé par le courrier) et dont le hook d'installation n'écrit rien.
//!
//! Les clés d'hébergeur sont lues dans `lyxal_secrets` par la session système, `lyxal_infra`
//! annoncé comme consommateur : sans clé maîtresse du coffre-fort
//! (`LYXAL__SECRETS__MASTER_KEY`), rien n'est appelé chez l'hébergeur, les handlers rendent
//! `{ skipped: "master_key_missing" }` et la sonde est « dégradé ». Le DNS des serveurs faisant
//! autorité (et le DNS inverse) est interrogé par `hickory-resolver` ; section `[infra]`
//! facultative : résolveurs récursifs (`dns_servers`, défaut : ceux du système) et délai d'une
//! question (`dns_timeout_seconds`). Aucune route HTTP (décision I24) : l'administration passe par les
//! fonctions SurrealQL `fn::infra_*`.

use crate::config::AppConfig;
use crate::error::ServerError;
use crate::modules::scheduler::SchedulerHost;
use crate::modules::secrets::SecretsHost;
use lyxal_host::database::Database;
use lyxal_infra::provider::Endpoints;
use lyxal_infra::provider::ProviderRegistry;
use lyxal_infra::verify::{DnsProbe, DnsSettings, HickoryProbe, Verifier};
use lyxal_infra::{
    InfraHealthCheck, InfraMetrics, InfraModule, InfraStore, Reconciler, SECRETS_CONSUMER,
};
use lyxal_outbound::HttpSettings;
use lyxal_runtime::{LyxalModule, LyxalRuntime};
use lyxal_scheduler::SchedulerStore;
use std::sync::Arc;
use std::time::Duration;
use surrealdb::engine::any::Any;
use surrealdb::Surreal;

pub const MODULE_ID: &str = lyxal_infra::MODULE_ID;

/// Module sur la session système de l'hôte (planifications créées à l'installation).
pub fn module(client: &Surreal<Any>) -> Arc<dyn LyxalModule> {
    Arc::new(InfraModule::new(client.clone()))
}

/// Planifications de `infra.tick`, `infra.inventory` et `infra.purge` créées si elles manquent
/// (rejouable),
/// après l'installation des modules, à chaque démarrage : le hook d'installation de
/// [`InfraModule`] ne s'exécute qu'une fois par release, par le premier hôte qui l'installe, et
/// `lyxal-groupware` porte `lyxal_infra` par un `ManifestModule` sans planification.
pub async fn ensure_schedules(
    database: &Database,
    scheduler: &SchedulerHost,
) -> Result<(), ServerError> {
    let client = scheduler.client(SchedulerStore::new(database.clone()));
    let created = lyxal_infra::ensure_schedules(&client)
        .await
        .map_err(|error| ServerError::ModuleInstall {
            module: MODULE_ID.to_string(),
            message: format!("planifications : {}", error.code()),
        })?;
    if created > 0 {
        tracing::info!(created, "planifications de lyxal_infra créées");
    }
    Ok(())
}

/// Ce que l'hôte garde de `lyxal_infra` : la passe de réconciliation (session système) et ses
/// mesures (document `/metrics`).
#[derive(Clone)]
pub struct InfraHost {
    pub reconciler: Reconciler,
    pub metrics: InfraMetrics,
}

fn configuration_error(message: impl std::fmt::Display) -> ServerError {
    ServerError::Configuration {
        message: format!("infra : {message}"),
    }
}

/// Handlers, sonde et mesures, sur l'API de production de l'hébergeur et le résolveur réglé par
/// la section `[infra]`.
pub fn register_services(
    runtime: &LyxalRuntime,
    database: &Database,
    config: &AppConfig,
    secrets: &SecretsHost,
    scheduler: &SchedulerHost,
) -> Result<InfraHost, ServerError> {
    let probe = HickoryProbe::new(&DnsSettings {
        servers: config.infra.dns_servers.clone(),
        timeout: Duration::from_secs(config.infra.dns_timeout_seconds),
    })
    .map_err(|error| {
        configuration_error(format!(
            "{error} (régler infra.dns_servers si le système n'a pas de résolveur)"
        ))
    })?;
    let endpoints = Endpoints::production().map_err(configuration_error)?;
    register_services_with(
        runtime,
        database,
        secrets,
        scheduler,
        endpoints,
        Arc::new(probe),
    )
}

/// Comme [`register_services`], sur les adresses `endpoints` et les questions DNS `probe` (les
/// essais de l'hôte y passent le faux fournisseur et des réponses fixées).
pub fn register_services_with(
    runtime: &LyxalRuntime,
    database: &Database,
    secrets: &SecretsHost,
    scheduler: &SchedulerHost,
    endpoints: Endpoints,
    probe: Arc<dyn DnsProbe>,
) -> Result<InfraHost, ServerError> {
    let metrics = InfraMetrics::new();
    let store = InfraStore::new(database.clone());
    let providers = ProviderRegistry::new(endpoints, HttpSettings::default(), metrics.clone())
        .map_err(configuration_error)?;
    let credentials = secrets.has_master_key();
    if !credentials {
        tracing::warn!(
            "pilotage de l'hébergeur désactivé : clé maîtresse du coffre-fort absente (LYXAL__SECRETS__MASTER_KEY), aucune clé d'hébergeur n'est lue"
        );
    }
    let reconciler = Reconciler::new(
        store.clone(),
        credentials.then(|| secrets.client(SECRETS_CONSUMER)),
        providers,
        Verifier::new(probe),
        metrics.clone(),
    );
    let client = scheduler.client(SchedulerStore::new(database.clone()));
    let mut registry = scheduler.handlers();
    for handler in lyxal_infra::tasks::handlers(reconciler.clone(), client) {
        let task = handler.task().to_string();
        registry
            .register(handler)
            .map_err(|error| ServerError::ModuleInstall {
                module: MODULE_ID.to_string(),
                message: format!("tâche {task} : {}", error.code()),
            })?;
    }
    runtime
        .health_registry()
        .register_check(Arc::new(InfraHealthCheck::new(store, credentials)))?;
    Ok(InfraHost {
        reconciler,
        metrics,
    })
}
