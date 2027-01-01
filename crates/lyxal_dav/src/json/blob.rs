// SPDX-License-Identifier: AGPL-3.0-only

//! Contenus joints : photos d'une carte, pièces jointes d'un événement.

use super::base64;
use crate::vcard::Binary;
use std::fmt;

/// Contenu rendu par le magasin. `Debug` n'écrit que sa taille.
#[derive(Clone, PartialEq, Eq)]
pub struct Blob {
    /// Octets.
    pub content: Vec<u8>,
    /// Type (`image/jpeg`), s'il est connu.
    pub media_type: Option<String>,
}

impl fmt::Debug for Blob {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Blob")
            .field("bytes", &self.content.len())
            .finish()
    }
}

/// Contenus nommés par un identifiant (`blobId` de JMAP) plutôt qu'écrits dans le JSON.
pub trait Blobs {
    /// Identifiant d'un contenu lu dans le texte, toujours le même pour les mêmes octets ; `None`
    /// pour le garder en adresse `data:`.
    fn id(&self, content: &[u8], media_type: Option<&str>) -> Option<String>;

    /// Type reconnu à ces octets : il l'emporte sur celui que le texte ou un client annonce.
    fn recognize(&self, _content: &[u8]) -> Option<&'static str> {
        None
    }

    /// Contenu d'un identifiant donné par un client ; `None` s'il est inconnu.
    fn content(&self, id: &str) -> Option<Blob>;
}

/// Aucun magasin : les contenus restent des adresses `data:`.
#[derive(Debug, Clone, Copy, Default)]
pub struct NoBlobs;

impl Blobs for NoBlobs {
    fn id(&self, _content: &[u8], _media_type: Option<&str>) -> Option<String> {
        None
    }

    fn content(&self, _id: &str) -> Option<Blob> {
        None
    }
}

/// Identifiant d'un fichier inclus dans le texte, et son type.
pub(crate) fn read_content(blobs: &dyn Blobs, binary: &Binary) -> Option<(String, Option<String>)> {
    let content = base64::decode(binary.base64())?;
    let id = blobs.id(&content, binary.media_type())?;
    let media_type = blobs.recognize(&content).or(binary.media_type());
    Some((id, media_type.map(str::to_string)))
}

/// Fichier à inclure dans le texte ; `media_type` l'emporte sur celui du magasin, sauf reconnu.
pub(crate) fn write_content(
    blobs: &dyn Blobs,
    id: &str,
    media_type: Option<&str>,
) -> Option<Binary> {
    let blob = blobs.content(id)?;
    let media_type = blobs.recognize(&blob.content).or(media_type);
    let media_type = media_type.or(blob.media_type.as_deref());
    Binary::new(media_type, &base64::encode(&blob.content))
}
