#![forbid(unsafe_code)]
#![deny(missing_docs)]
//! `lyxal_connect` : connecteurs vers les services extérieurs (Google, Microsoft, Slack, Stripe,
//! HTTP générique…) — catalogue de connecteurs écrits en SurrealQL, publication à chaud,
//! applications OAuth, connexions par organisation, parcours d'autorisation, renouvellement
//! réservé des jetons, webhooks entrants.
//!
//! Le métier lié aux données vit dans les fonctions SurrealQL `fn::connect_*` (installées par
//! `lyxal_runtime` depuis `manifest.toml`). Un connecteur est un fichier `connectors/<id>.surql`
//! de fonctions SurrealQL pures (`fn::connect_op_<id>_v<majeure>_*`) : une rend ses données,
//! deux par opération construisent la requête et lisent la réponse. Ce crate fournit :
//!
//! * [`ConnectStore`] : un appel typé d'une ligne par fonction publique ;
//! * [`ConnectorChecker`] : le contrôle d'un fichier de connecteur sur liste blanche (le seul
//!   endroit de ces règles : CI, installation, publication) ;
//! * [`DefinitionInstaller`] : installation (hook `install`) et publication à chaud dans une
//!   seule transaction, version et empreinte gardées ;
//! * [`ConnectorRunner`] : appel des fonctions d'un connecteur sous l'accès sans droits
//!   `lyxal_connect_runner`, avec un délai d'instruction, et contrôle de la description de
//!   requête rendue ([`RequestDescription`]) ;
//! * [`ConnectModule`] : le module pour `lyxal_runtime`.
//!
//! Aucun appel HTTP dans cette version : le transport passera par `lyxal_outbound` (PR 3).

// `LyxalSurrealError` (erreur commune de `lyxal_surreal`) est rendue par les fonctions de ce
// crate ; même règle que `lyxal_infra` et `lyxal_storage`.
#![allow(clippy::result_large_err)]

pub mod checker;
pub mod error;
pub mod installer;
pub mod models;
pub mod module;
pub mod request;
pub mod runner;
pub mod schemes;
pub mod store;

pub use checker::{CheckedConnector, ConnectorChecker, Violation};
pub use error::{ConnectError, ConnectResult};
pub use installer::{DefinitionInstaller, InstallOutcome};
pub use module::{ConnectModule, EmbeddedConnector, RELEASE_CONNECTORS, TEST_ECHO};
pub use request::{RequestBody, RequestDescription, RequestRules};
pub use runner::{ConnectorRunner, RunnerKey, RUNNER_ACCESS};
pub use schemes::Schemes;
pub use store::ConnectStore;

/// Identifiant du module (égal à `id` de `manifest.toml`).
pub const MODULE_ID: &str = "lyxal_connect";
