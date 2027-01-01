//! Journal de l'hôte (`tracing`), texte ou JSON, filtré par `observability.log_filter`.

use crate::{config::ObservabilityConfig, HostError};
use tracing_subscriber::{
    filter::{filter_fn, LevelFilter},
    layer::SubscriberExt,
    util::SubscriberInitExt,
    EnvFilter,
};

/// Bibliothèques qui écrivent, sous `info`, le nom des services joints.
const TELL_HOSTS: [&str; 5] = ["h2", "hyper_rustls", "hyper_util", "reqwest", "rustls"];

/// Vrai pour un module de [`TELL_HOSTS`].
fn tells_hosts(target: &str) -> bool {
    target
        .split("::")
        .next()
        .is_some_and(|library| TELL_HOSTS.contains(&library))
}

pub fn init(config: &ObservabilityConfig) -> Result<(), HostError> {
    let filter =
        EnvFilter::try_new(&config.log_filter).map_err(|error| HostError::Configuration {
            message: error.to_string(),
        })?;

    // Couche à part : aucune directive de `log_filter`, même précise, ne lève ce plafond
    let capped =
        filter_fn(|event| *event.level() <= LevelFilter::INFO || !tells_hosts(event.target()));
    let registry = tracing_subscriber::registry().with(filter).with(capped);

    if config.json_logs {
        registry
            .with(
                tracing_subscriber::fmt::layer()
                    .json()
                    .with_target(config.include_target)
                    .with_thread_ids(config.include_thread_ids),
            )
            .try_init()
            .map_err(|error| HostError::Telemetry {
                message: error.to_string(),
            })?;
    } else {
        registry
            .with(
                tracing_subscriber::fmt::layer()
                    .with_target(config.include_target)
                    .with_thread_ids(config.include_thread_ids),
            )
            .try_init()
            .map_err(|error| HostError::Telemetry {
                message: error.to_string(),
            })?;
    }
    Ok(())
}
