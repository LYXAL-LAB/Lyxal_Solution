// SPDX-License-Identifier: AGPL-3.0-only

//! Adresse d'une ressource (RFC 4918 §8.3, RFC 3986 ; écrit pour Lyxal).

use crate::percent;
use std::fmt;

const MAX_BYTES: usize = 4 * 1024;
const MAX_SEGMENTS: usize = 16;

/// Chemin d'une ressource : segments décodés, et la barre finale d'une collection.
///
/// `Display` écrit l'adresse d'un `DAV:href`, toujours en chemin absolu ; `Debug` n'écrit rien des
/// segments.
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct ResourcePath {
    segments: Vec<String>,
    collection: bool,
}

/// Adresse refusée.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum PathError {
    /// Adresse illisible, trop longue, relative, avec une requête (`?`) ou un fragment (`#`), ou
    /// dont un segment est vide, `.`, `..`, ou contient `/` ou un caractère de contrôle.
    #[error("adresse illisible")]
    Invalid,
    /// Adresse d'un autre serveur.
    #[error("adresse d'un autre serveur")]
    OtherServer,
}

impl fmt::Debug for ResourcePath {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "ResourcePath({} segments)", self.segments.len())
    }
}

impl fmt::Display for ResourcePath {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for segment in &self.segments {
            f.write_str("/")?;
            percent::encode_segment(f, segment)?;
        }
        if self.collection || self.segments.is_empty() {
            f.write_str("/")?;
        }
        Ok(())
    }
}

impl ResourcePath {
    /// Chemin absolu, tel que reçu (`/dav/a%20b/`).
    pub fn parse(path: &str) -> Result<Self, PathError> {
        let rest = path.strip_prefix('/').ok_or(PathError::Invalid)?;
        if path.len() > MAX_BYTES || path.contains(['?', '#']) {
            return Err(PathError::Invalid);
        }
        let (rest, collection) = match rest.strip_suffix('/') {
            Some(rest) => (rest, true),
            None => (rest, rest.is_empty()),
        };
        // « // » n'est pas la racine : un segment vide.
        let segments: Vec<_> = if rest.is_empty() && path.len() == 1 {
            Vec::new()
        } else {
            rest.split('/')
                .take(MAX_SEGMENTS + 1)
                .map(decode_segment)
                .collect::<Option<_>>()
                .ok_or(PathError::Invalid)?
        };
        if segments.len() > MAX_SEGMENTS {
            return Err(PathError::Invalid);
        }
        let path = Self {
            segments,
            collection,
        };
        path.bounded().ok_or(PathError::Invalid)
    }

    /// Borne aussi l'adresse écrite, où `%XX` tient plus de place qu'à la réception : une adresse
    /// rendue au client se relit toujours.
    fn bounded(self) -> Option<Self> {
        struct Room(usize);
        impl fmt::Write for Room {
            fn write_str(&mut self, text: &str) -> fmt::Result {
                self.0 = self.0.checked_sub(text.len()).ok_or(fmt::Error)?;
                Ok(())
            }
        }
        let written = fmt::write(&mut Room(MAX_BYTES), format_args!("{self}"));
        written.is_ok().then_some(self)
    }

    /// Adresse écrite par le client dans un `DAV:href` ou un en-tête : chemin absolu, ou adresse
    /// `http` ou `https` complète de ce serveur (`authority` : son nom, et son port s'il n'est pas
    /// celui par défaut).
    pub fn resolve(address: &str, authority: &str) -> Result<Self, PathError> {
        let address = address.trim_matches([' ', '\t', '\r', '\n']);
        if address.starts_with('/') && !address.starts_with("//") {
            return Self::parse(address);
        }
        let (scheme, rest) = address.split_once("://").ok_or(PathError::Invalid)?;
        let port = if scheme.eq_ignore_ascii_case("https") {
            ":443"
        } else if scheme.eq_ignore_ascii_case("http") {
            ":80"
        } else {
            return Err(PathError::Invalid);
        };
        let end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
        let (host, path) = rest.split_at_checked(end).ok_or(PathError::Invalid)?;
        let name = |authority| str::strip_suffix(authority, port).unwrap_or(authority);
        if !name(host).eq_ignore_ascii_case(name(authority)) {
            return Err(PathError::OtherServer);
        }
        Self::parse(if path.is_empty() { "/" } else { path })
    }

    /// Collection dont voici les segments, écrits tels quels ; `None` si une adresse ne peut pas les
    /// porter (nombre et caractères : mêmes règles que pour une adresse reçue).
    pub fn collection<'s>(segments: impl IntoIterator<Item = &'s str>) -> Option<Self> {
        let segments: Vec<String> = segments.into_iter().map(str::to_string).collect();
        (segments.len() <= MAX_SEGMENTS && segments.iter().all(|segment| valid_segment(segment)))
            .then_some(Self {
                segments,
                collection: true,
            })
            .and_then(Self::bounded)
    }

    /// Membre `name` de cette collection, avec les mêmes règles ; `collection` : écrit avec sa barre
    /// finale.
    pub fn member(&self, name: &str, collection: bool) -> Option<Self> {
        let mut segments = self.segments.clone();
        segments.push(name.to_string());
        (segments.len() <= MAX_SEGMENTS && valid_segment(name))
            .then_some(Self {
                segments,
                collection,
            })
            .and_then(Self::bounded)
    }

    /// Même ressource que `other`, ou placée sous elle. La barre finale ne compte pas.
    pub fn is_within(&self, other: &Self) -> bool {
        self.segments.starts_with(&other.segments)
    }

    /// Même ressource : la barre finale ne compte pas (RFC 4918 §5.2).
    pub fn is_same(&self, other: &Self) -> bool {
        self.segments == other.segments
    }

    /// Segments décodés.
    pub fn segments(&self) -> impl ExactSizeIterator<Item = &str> {
        self.segments.iter().map(String::as_str)
    }

    /// Se termine par `/`.
    pub fn is_collection(&self) -> bool {
        self.collection
    }
}

/// `None` pour un segment vide, `.`, `..`, mal codé, ou qui cache un `/` ou un caractère de contrôle.
fn decode_segment(segment: &str) -> Option<String> {
    let (text, well_formed) = percent::decode(segment)?;
    (well_formed && valid_segment(&text)).then_some(text)
}

fn valid_segment(segment: &str) -> bool {
    !matches!(segment, "" | "." | "..") && !segment.contains(|c: char| c == '/' || c.is_control())
}
