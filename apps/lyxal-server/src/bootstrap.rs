use crate::{config::AppConfig, context::AppContext, error::ServerError, http, runtime};
use lyxal_host::{
    database,
    health::{HealthRegistry, HealthState},
    metrics::Metrics,
    shutdown, telemetry,
};
use std::{sync::Arc, time::Duration};

pub async fn run() -> anyhow::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match crate::cli::parse(&args)? {
        crate::cli::Command::Serve => run_inner().await.map_err(anyhow::Error::new),
        command => crate::cli::execute(command)
            .await
            .map_err(anyhow::Error::new),
    }
}

async fn run_inner() -> Result<(), ServerError> {
    let config = Arc::new(AppConfig::load()?);
    telemetry::init(&config.observability)?;

    tracing::info!(
        application = %config.application.name,
        version = %config.application.version,
        environment = %config.application.environment,
        instance_id = %config.application.instance_id,
        "démarrage de Lyxal OS"
    );

    let health = HealthRegistry::default();
    health.set("server", HealthState::Starting, None).await;
    health.set("database", HealthState::Starting, None).await;

    let database = match database::connect_database(&config.database).await {
        Ok(database) => {
            health.set("database", HealthState::Healthy, None).await;
            database
        }
        Err(error) => {
            health
                .set("database", HealthState::Unhealthy, Some(error.to_string()))
                .await;
            return Err(error.into());
        }
    };

    let metrics = Metrics::default();
    let started = runtime::start(&config, &database).await?;
    let runtime = started.runtime.clone();

    // Dernière écriture des compteurs de lyxal_connect, après le drainage des requêtes HTTP
    let usage_final_flush = started.connect.usage_final_flush(&database);

    let context = AppContext::new(
        config.clone(),
        database,
        health.clone(),
        metrics,
        runtime.clone(),
        started.auth,
        started.storage,
    )
    .with_secrets(started.secrets)
    .with_scheduler(started.scheduler)
    .with_notification(started.notification)
    .with_infra(started.infra)
    .with_connect(started.connect);
    let router = http::build_router(context)?;

    let address = config.bind_address();
    let listener = lyxal_host::http::bind(&address).await?;
    health.set("server", HealthState::Healthy, None).await;

    tracing::info!(address = %config.bind_address(), "serveur HTTP prêt");

    let shutdown_runtime = runtime.clone();
    let shutdown_health = health.clone();
    let graceful_seconds = config.server.graceful_shutdown_seconds;

    // Délai d'écriture par connexion : un client qui ne lit plus sa réponse est déconnecté
    lyxal_host::http::serve(
        listener,
        router,
        Duration::from_secs(config.http.transfer_idle_timeout_seconds),
        Duration::from_secs(graceful_seconds),
        async move {
            if let Err(error) = shutdown::signal().await {
                tracing::error!(%error, "erreur lors de l'attente du signal d'arrêt");
            }
            shutdown_health
                .set("server", HealthState::Stopping, None)
                .await;
            if let Err(error) = shutdown_runtime.stop_all().await {
                tracing::error!(%error, "arrêt des modules incomplet");
            }
        },
    )
    .await;
    // Requêtes drainées : appels comptés après l'arrêt des modules (worker compris) écrits
    usage_final_flush.run().await;

    tracing::info!(
        graceful_shutdown_seconds = graceful_seconds,
        "Lyxal OS arrêté"
    );
    Ok(())
}
