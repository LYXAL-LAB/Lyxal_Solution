// SPDX-License-Identifier: AGPL-3.0-only

//! Bornes du JSON reçu et rendu.

use super::{ConvertError, Object};
use serde_json::Value;

const MIB: usize = 1024 * 1024;

/// Bornes d'une conversion.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JsonLimits {
    /// Imbrication.
    pub max_depth: usize,
    /// Valeurs, à tous les niveaux.
    pub max_nodes: usize,
    /// Octets des textes et des clés reçus.
    pub max_received_bytes: usize,
    /// Octets des textes et des clés rendus.
    pub max_rendered_bytes: usize,
    /// Chemins d'un patch.
    pub max_patch_paths: usize,
    /// Longueur d'un chemin.
    pub max_path_bytes: usize,
    /// Lignes `JSPROP` lues.
    pub max_extensions: usize,
}

static DEFAULT: JsonLimits = JsonLimits {
    max_depth: 32,
    max_nodes: 200_000,
    max_received_bytes: MIB,
    max_rendered_bytes: 8 * MIB,
    max_patch_paths: 5_000,
    max_path_bytes: 1024,
    max_extensions: 1_000,
};

impl JsonLimits {
    /// Bornes par défaut.
    pub(crate) fn shared() -> &'static Self {
        &DEFAULT
    }
}

impl Default for JsonLimits {
    fn default() -> Self {
        DEFAULT.clone()
    }
}

/// Borne dépassée (champs de [`JsonLimits`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum JsonLimit {
    /// Imbrication.
    Depth,
    /// Nombre de valeurs.
    Nodes,
    /// Octets des textes et des clés.
    Bytes,
    /// Chemins d'un patch.
    PatchPaths,
    /// Travail permis à la requête ([`crate::Budget`]).
    Work,
}

/// Contrôle un objet reçu, sans récursion : à faire avant toute fonction récursive.
pub(crate) fn check_received(object: &Object, limits: &JsonLimits) -> Result<(), ConvertError> {
    check(object, limits, limits.max_received_bytes)
}

/// Contrôle un objet à rendre.
pub(crate) fn check_rendered(object: &Object, limits: &JsonLimits) -> Result<(), ConvertError> {
    check(object, limits, limits.max_rendered_bytes)
}

fn check(object: &Object, limits: &JsonLimits, max_bytes: usize) -> Result<(), ConvertError> {
    let too_large = |limit| Err(ConvertError::TooLarge { limit });
    let (mut nodes, mut bytes) = (0usize, 0usize);
    let mut pending: Vec<(&Value, usize)> = Vec::new();
    for (key, value) in object {
        bytes += key.len();
        pending.push((value, 2));
    }
    while let Some((value, depth)) = pending.pop() {
        nodes += 1;
        match value {
            Value::String(text) => bytes += text.len(),
            Value::Array(items) => {
                pending.extend(items.iter().map(|item| (item, depth + 1)));
            }
            Value::Object(fields) => {
                for (key, value) in fields {
                    bytes += key.len();
                    pending.push((value, depth + 1));
                }
            }
            Value::Null | Value::Bool(_) | Value::Number(_) => {}
        }
        if depth > limits.max_depth {
            return too_large(JsonLimit::Depth);
        }
        if nodes + pending.len() > limits.max_nodes {
            return too_large(JsonLimit::Nodes);
        }
        if bytes > max_bytes {
            return too_large(JsonLimit::Bytes);
        }
    }
    Ok(())
}

/// Un objet lu peut dire plus que ce qu'un client a le droit d'envoyer de neuf : il ne bloque
/// pas sa propre modification.
pub(crate) fn widened(limits: &JsonLimits, read: &Object) -> JsonLimits {
    let size: usize = read
        .iter()
        .map(|(name, value)| name.len() + bytes(value))
        .sum();
    JsonLimits {
        max_received_bytes: limits
            .max_received_bytes
            .max(size + limits.max_received_bytes),
        ..limits.clone()
    }
}

/// Octets des textes et des clés ; l'imbrication d'un objet lu est bornée.
fn bytes(value: &Value) -> usize {
    match value {
        Value::String(text) => text.len(),
        Value::Array(items) => items.iter().map(bytes).sum(),
        Value::Object(fields) => fields
            .iter()
            .map(|(name, value)| name.len() + bytes(value))
            .sum(),
        Value::Null | Value::Bool(_) | Value::Number(_) => 0,
    }
}
