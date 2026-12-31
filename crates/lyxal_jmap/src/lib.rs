// SPDX-License-Identifier: AGPL-3.0-only

//! Cœur de JMAP (RFC 8620), neutre : aucun type du courrier n'y figure.

pub mod error;
pub mod fields;
pub mod filter;
pub mod json;
pub mod method;
pub mod patch;
pub mod pointer;
pub mod push;
pub mod request;
pub mod session;
pub mod types;
pub mod websocket;

/// Profondeur maximale d'une valeur JSON : corps d'une requête, résultat d'une référence.
pub const MAX_JSON_DEPTH: usize = 32;
