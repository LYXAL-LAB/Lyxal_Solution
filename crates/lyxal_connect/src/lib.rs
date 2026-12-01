#![forbid(unsafe_code)]
#![deny(missing_docs)]
//! `lyxal_connect` : connecteurs vers les services extérieurs (Google, Microsoft, Slack, Stripe,
//! HTTP générique…) — catalogue de connecteurs écrits en SurrealQL, publication à chaud,
//! applications OAuth, connexions par organisation, parcours d'autorisation, renouvellement
//! réservé des jetons, webhooks entrants, déclencheurs par interrogation.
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
//! * [`ConnectClient`] : exécution d'une opération (préparation, fonctions du connecteur,
//!   transport par `lyxal_outbound`, classes traduites en codes `CONNECT_*`, pagination par
//!   `next`), essai d'une connexion et opération « qui suis-je » ; [`Catalog`] : profils
//!   d'exécution et recherche dans le catalogue ;
//! * [`ConnectorRunner`] : appel des fonctions d'un connecteur sous l'accès sans droits
//!   `lyxal_connect_runner`, avec un délai d'instruction, et contrôle de la description de
//!   requête rendue ([`RequestDescription`]) ;
//! * [`OAuthFlow`] : parcours d'autorisation OAuth (PKCE S256, témoin de navigateur, échange du
//!   code par `lyxal_outbound`, jetons rangés dans `lyxal_secrets` en `managed_token`) ;
//! * [`TokenSource`] : jetons d'accès (cache par nœud, renouvellement réservé à génération) ;
//! * [`Connections`] : connexions par clé, Basic ou Bearer (valeur rangée dans `lyxal_secrets`),
//!   révocation chez le fournisseur au mieux, suppression et destruction du secret ;
//! * [`WebhookReceiver`] : réception des webhooks (débit, adresse opaque, poignées de main,
//!   vérification par le schéma nommé du déclencheur, boîte d'arrivée dédoublonnée) ;
//!   [`Webhooks`] : création et suppression des points d'arrivée (secret de signature dans
//!   `lyxal_secrets`, détruit aussitôt), abonnements chez les fournisseurs
//!   ([`subscriptions`] : canal Google, abonnement Microsoft Graph, point d'arrivée Stripe) ;
//! * [`Triggers`] et [`PollHandler`] : déclencheurs par interrogation (abonnements, tâche
//!   `connect.poll` : réservation à génération, opération de liste par [`ConnectClient`], page
//!   par page, nouveautés rangées dans la boîte d'arrivée et signalées) ;
//! * [`tasks`] : tâches `connect.refresh` et `connect.webhook_renew` (handlers) et
//!   planifications ;
//! * [`ConnectHealthCheck`] : sonde (résumé, mode strict de la base) ;
//! * [`ConnectModule`] : le module pour `lyxal_runtime`.
//!
//! Tout appel HTTP sortant passe par `lyxal_outbound` : adresses fixes des points OAuth,
//! destinations déclarées par les données d'un connecteur, ou choisie (connecteur HTTP générique,
//! contrôle SSRF complet).

// `LyxalSurrealError` (erreur commune de `lyxal_surreal`) est rendue par les fonctions de ce
// crate ; même règle que `lyxal_infra` et `lyxal_storage`.
#![allow(clippy::result_large_err)]

pub mod catalog;
pub mod checker;
pub mod client;
pub mod connections;
mod credentials;
pub mod encoder;
pub mod endpoints;
pub mod error;
pub mod health;
pub mod installer;
pub mod models;
pub mod module;
pub mod oauth;
pub mod polling;
pub mod request;
pub mod runner;
pub mod schemes;
pub mod store;
pub mod subscriptions;
pub mod tasks;
pub mod tokens;
pub mod webhook;
pub mod webhooks;

pub use catalog::{Catalog, Profile, RateLevel, RateSpec};
pub use checker::{CheckedConnector, ConnectorChecker, Violation};
pub use client::{
    Account, CallTimings, ClientParts, ConnectClient, DefinitionRef, ExecuteError, ExecuteOutput,
    ExecuteRequest, TestOutcome, MAX_PAGES,
};
pub use connections::Connections;
pub use credentials::StaticCredentials;
pub use endpoints::Endpoints;
pub use error::{ConnectError, ConnectResult};
pub use health::{declared_tables, ConnectHealthCheck};
pub use installer::{DefinitionInstaller, InstallOutcome};
pub use module::{
    ConnectModule, EmbeddedConnector, GOOGLE, HTTP, MICROSOFT, RELEASE_CONNECTORS, SLACK, STRIPE,
    TEST_ECHO, WEBHOOK,
};
pub use oauth::{
    CallbackOutcome, CallbackRequest, OAuthFlow, StartRequest, Started, CALLBACK_PATH,
};
pub use polling::{PollCounts, PollHandler, Triggers, PAGES_PER_PASS, POLL_TASK};
pub use request::{RequestBody, RequestDescription, RequestRules};
pub use runner::{ConnectorRunner, RunnerKey, RUNNER_ACCESS};
pub use schemes::Schemes;
pub use store::ConnectStore;
pub use tasks::{RefreshHandler, WebhookRenewHandler};
pub use tokens::{AccessToken, RefreshOutcome, TokenSettings, TokenSource};
pub use webhook::{
    Incoming, Opened, RateLimits, Reply, WebhookCounts, WebhookReceiver, WebhookStats, WEBHOOK_PATH,
};
pub use webhooks::{WebhookCreatedOutcome, WebhookRequest, Webhooks};

/// Consommateur annoncé à `lyxal_secrets` (fiches des secrets des connexions et des applications).
pub const SECRETS_CONSUMER: &str = MODULE_ID;

/// Identifiant du module (égal à `id` de `manifest.toml`).
pub const MODULE_ID: &str = "lyxal_connect";
