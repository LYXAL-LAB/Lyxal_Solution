// SPDX-License-Identifier: AGPL-3.0-only

//! Règles communes aux conversions JSContact et JSCalendar (écrit pour Lyxal) : bornes, erreurs,
//! contenus joints, `PatchObject` (RFC 9553 §1.4.3).

pub(crate) mod base64;
mod blob;
mod error;
mod limits;
mod normal;
mod options;
mod params;
mod patch;
mod shape;

pub use blob::{Blob, Blobs, NoBlobs};
pub use error::{ConvertError, Rejected};
pub use limits::{JsonLimit, JsonLimits};
pub use options::{ReadOptions, WriteOptions};
pub use patch::apply_patch;

pub(crate) use blob::{read_content, write_content};
pub(crate) use limits::{check_received, check_rendered, widened};
pub(crate) use normal::{clean, is_empty, is_unknown};
pub(crate) use params::jcal_params;
pub(crate) use patch::{escape_token, find, first_token, parse_pointer, set};
pub(crate) use shape::{types, Kind, Shape, Type};

use lyxal_crypto::blake3_hex;
use serde_json::{Map, Value};

/// Objet JSON.
pub(crate) type Object = Map<String, Value>;

/// Identifiant d'un élément (`Id`, RFC 9553 §1.4.1).
pub(crate) fn is_id(text: &str) -> bool {
    (1..=255).contains(&text.len())
        && text
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'))
}

/// Clé stable d'un élément qui n'en porte pas : 16 caractères de l'empreinte de son nom et de sa
/// valeur.
pub(crate) fn derived_id(name: &str, value: &str) -> String {
    let mut hash = blake3_hex(format!("{name}\0{value}").as_bytes());
    hash.truncate(16);
    hash
}

/// `UID` stable d'un texte qui n'en a pas : un UUID version 8 (RFC 9562 §5.8) tiré de lui.
pub(crate) fn derived_uid(text: &str) -> String {
    let hash = blake3_hex(text.as_bytes());
    let part = |from: usize, to: usize| hash.get(from..to).unwrap_or_default();
    format!(
        "urn:uuid:{}-{}-8{}-8{}-{}",
        part(0, 8),
        part(8, 12),
        part(12, 15),
        part(15, 18),
        part(18, 30)
    )
}
