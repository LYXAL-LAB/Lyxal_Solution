#![forbid(unsafe_code)]
#![deny(missing_docs)]
//! `lyxal_infra` : pilotage de l'hébergeur par API (Scaleway en premier) — comptes, zones DNS,
//! état désiré déclaré par les modules, réconciliation sans jamais toucher ce qu'un humain a
//! créé, journal chaîné, vérification de la publication, DNS inverse (PTR) et inventaire des
//! adresses IP et des serveurs (lecture seule, blocage SMTP).
//!
//! Les règles vivent dans les fonctions SurrealQL `fn::infra_*` (installées par `lyxal_runtime`
//! depuis `manifest.toml`) ; ce crate fournit leurs appels typés ([`InfraStore`]) et leurs
//! contrats ([`models`]), le dialogue avec l'hébergeur ([`provider`] : client HTTP à adresses
//! fixes, adaptateur Scaleway), la passe de réconciliation ([`Reconciler`]), la passe
//! d'inventaire ([`inventory`]), la vérification sur les serveurs faisant autorité et du DNS
//! inverse ([`verify`]), les handlers des tâches du planificateur
//! ([`tasks`]), le module pour `lyxal_runtime` et sa sonde ([`InfraModule`],
//! [`InfraHealthCheck`]) et les mesures ([`InfraMetrics`]).

// `LyxalSurrealError` (erreur commune de `lyxal_surreal`) est rendue par les fonctions de ce
// crate ; même règle que `lyxal_storage` : réduire cette erreur serait un changement de contrat.
#![allow(clippy::result_large_err)]

pub mod error;
pub mod inventory;
pub mod metrics;
pub mod models;
pub mod module;
pub mod provider;
pub mod reconcile;
pub mod store;
pub mod tasks;
pub mod verify;

pub use error::{InfraError, InfraResult};
pub use inventory::InventoryReport;
pub use metrics::{InfraMetrics, InfraMetricsSnapshot};
pub use module::{ensure_schedules, InfraHealthCheck, InfraModule};
pub use reconcile::{PassReport, Reconciler, SkipReason, SECRETS_CONSUMER};
pub use store::InfraStore;

/// Identifiant du module (égal à `id` de `manifest.toml`).
pub const MODULE_ID: &str = "lyxal_infra";
