// SPDX-License-Identifier: AGPL-3.0-only

//! Réglages d'une conversion.

use super::{Blobs, JsonLimits, NoBlobs};

/// Réglages d'une lecture.
#[derive(Clone, Copy)]
pub struct ReadOptions<'a> {
    /// `uid` d'une carte ou d'un événement qui n'en a pas ; `None` pour une valeur tirée du texte.
    pub fallback_uid: Option<&'a str>,
    /// Magasin des contenus joints.
    pub blobs: &'a dyn Blobs,
    /// Bornes du JSON.
    pub limits: &'a JsonLimits,
}

/// Réglages d'une création.
#[derive(Clone, Copy)]
pub struct WriteOptions<'a> {
    /// Magasin des contenus joints.
    pub blobs: &'a dyn Blobs,
    /// Bornes du JSON.
    pub limits: &'a JsonLimits,
}

impl Default for ReadOptions<'_> {
    fn default() -> Self {
        Self {
            fallback_uid: None,
            blobs: &NoBlobs,
            limits: JsonLimits::shared(),
        }
    }
}

impl Default for WriteOptions<'_> {
    fn default() -> Self {
        Self {
            blobs: &NoBlobs,
            limits: JsonLimits::shared(),
        }
    }
}
