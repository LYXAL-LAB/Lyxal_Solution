// SPDX-License-Identifier: AGPL-3.0-only

//! Images d'une fiche nommées par un identifiant (`blobId`) plutôt qu'écrites dans le JSON.

use super::current;
use crate::{
    json::{base64, is_id, Blob, Blobs},
    vcard::{Binary, Value, Vcard},
};
use lyxal_crypto::blake3_hex;
use std::{collections::HashMap, fmt};

/// Une image plus grosse ne tient pas dans une fiche de 1 Mio, en base64.
pub const MAX_PHOTO_BYTES: usize = 768 * 1024;
/// Longueur d'une empreinte BLAKE3 en hexadécimal.
const HASH: usize = 64;
/// Marques lues dans l'en-tête d'un HEIC ou d'un AVIF.
const BRANDS: usize = 32;

/// Image d'une fiche : l'empreinte de ses octets, et la fiche. L'image remplacée, l'identifiant ne
/// désigne plus rien.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct PhotoId {
    card: String,
    hash: String,
}

impl PhotoId {
    /// Lit un identifiant ; `None` s'il n'est pas de cette forme.
    pub fn parse(text: &str) -> Option<Self> {
        let (hash, card) = text.split_at_checked(HASH)?;
        let card = card.strip_prefix('-')?;
        let is_hash = hash
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte));
        (is_hash && is_id(card) && is_id(text)).then(|| Self {
            card: card.to_string(),
            hash: hash.to_string(),
        })
    }

    /// Fiche.
    pub fn card(&self) -> &str {
        &self.card
    }
}

impl fmt::Display for PhotoId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}-{}", self.hash, self.card)
    }
}

/// Image refusée.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum PhotoError {
    /// Ni JPEG, ni PNG, ni GIF, ni WebP, ni HEIC, ni AVIF.
    #[error("pas une image connue")]
    NotImage,
    /// Au-delà de [`MAX_PHOTO_BYTES`].
    #[error("image trop grosse")]
    TooLarge,
}

/// Images d'une fiche, et celles qu'un client y met. Un contenu qui n'est pas une image connue garde
/// son adresse `data:`.
#[derive(Clone)]
pub struct CardPhotos {
    card: String,
    images: HashMap<String, Blob>,
}

/// N'écrit ni image, ni identifiant.
impl fmt::Debug for CardPhotos {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("CardPhotos")
            .field("images", &self.images.len())
            .finish_non_exhaustive()
    }
}

impl CardPhotos {
    /// Fiche `id`, dont voici le texte ; `None` pour une fiche neuve.
    pub fn new(id: &str, card: Option<&Vcard>) -> Self {
        let mut photos = Self {
            card: id.to_string(),
            images: HashMap::new(),
        };
        // Lignes que la vue lira : passer en 4.0 peut montrer d'autres images. Une carte qui n'y passe
        // pas n'a pas de vue.
        let read = card.and_then(|card| current(card).ok()?.upgrade().ok());
        for entry in read.iter().flat_map(|read| read.card.entries()) {
            if let Value::Binary(binary) = entry.value() {
                let image = image(binary);
                let id = image.as_ref().and_then(|one| photos.id(&one.content, None));
                photos.images.extend(id.zip(image));
            }
        }
        photos
    }

    /// Contenu qu'un client peut mettre dans la fiche sous l'identifiant `id` : un fichier qu'il a
    /// téléversé, ou l'image d'une autre fiche.
    pub fn offer(&mut self, id: &str, content: Vec<u8>) -> Result<(), PhotoError> {
        if content.len() > MAX_PHOTO_BYTES {
            return Err(PhotoError::TooLarge);
        }
        let media_type = image_type(&content).ok_or(PhotoError::NotImage)?;
        let blob = Blob {
            content,
            media_type: Some(media_type.to_string()),
        };
        self.images.insert(id.to_string(), blob);
        Ok(())
    }
}

impl Blobs for CardPhotos {
    fn id(&self, content: &[u8], _media_type: Option<&str>) -> Option<String> {
        image_type(content)?;
        let id = PhotoId {
            card: self.card.clone(),
            hash: blake3_hex(content),
        };
        Some(id.to_string())
    }

    fn recognize(&self, content: &[u8]) -> Option<&'static str> {
        image_type(content)
    }

    fn content(&self, id: &str) -> Option<Blob> {
        self.images.get(id).cloned()
    }
}

fn image(binary: &Binary) -> Option<Blob> {
    let content = base64::decode(binary.base64())?;
    let media_type = image_type(&content)?.to_string();
    Some(Blob {
        content,
        media_type: Some(media_type),
    })
}

/// Type d'une image, à ses premiers octets : celui que le texte ou le client annonce n'est pas cru.
pub fn image_type(content: &[u8]) -> Option<&'static str> {
    let starts = |magic: &[u8]| content.starts_with(magic);
    if starts(b"\xff\xd8\xff") {
        return Some("image/jpeg");
    }
    if starts(b"\x89PNG\r\n\x1a\n") {
        return Some("image/png");
    }
    if starts(b"GIF87a") || starts(b"GIF89a") {
        return Some("image/gif");
    }
    if starts(b"RIFF") && content.get(8..12) == Some(b"WEBP") {
        return Some("image/webp");
    }
    // ISO/IEC 14496-12 §4.3 : taille, `ftyp`, marque, version, puis marques compatibles
    let size = u32::from_be_bytes(*content.first_chunk()?);
    let header = content.get(..usize::try_from(size).ok()?)?;
    if header.get(4..8) != Some(b"ftyp") {
        return None;
    }
    let brand = header.get(8..).and_then(|rest| rest.first_chunk::<4>());
    let others = header
        .get(16..)
        .unwrap_or_default()
        .as_chunks::<4>()
        .0
        .iter();
    brand
        .into_iter()
        .chain(others)
        .take(BRANDS)
        .find_map(|brand| match brand {
            b"avif" => Some("image/avif"),
            b"heic" | b"heix" | b"heim" | b"heis" => Some("image/heic"),
            _ => None,
        })
}
