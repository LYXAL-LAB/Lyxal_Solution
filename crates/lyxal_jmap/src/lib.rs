// SPDX-License-Identifier: AGPL-3.0-only

//! Cœur de JMAP (RFC 8620), commun au courrier, aux agendas et aux contacts : aucun de leurs types
//! n'y figure.
//!
//! * syntaxe, sans base, réseau ni horloge : requêtes, références, arguments communs, trames
//!   WebSocket (RFC 8887), clé VAPID (RFC 9749) ;
//! * [`memory`] : budget de mémoire du nœud, commun à tous ses protocoles ;
//! * `service` et `subscription` (fonctionnalité `server`) : registre des services, exécution des
//!   requêtes, et méthodes des abonnements aux notifications ;
//! * `state` (fonctionnalité `server`) : états d'un compte à plusieurs collections.

pub mod error;
pub mod fields;
pub mod filter;
pub mod json;
pub mod memory;
pub mod method;
pub mod patch;
pub mod pointer;
pub mod push;
pub mod request;
#[cfg(feature = "server")]
pub mod service;
pub mod session;
#[cfg(feature = "server")]
pub mod state;
#[cfg(feature = "server")]
pub mod subscription;
pub mod types;
pub mod websocket;

/// Profondeur maximale d'une valeur JSON : corps d'une requête, résultat d'une référence.
pub const MAX_JSON_DEPTH: usize = 32;
