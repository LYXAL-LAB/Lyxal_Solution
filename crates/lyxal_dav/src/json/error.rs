// SPDX-License-Identifier: AGPL-3.0-only

//! Erreurs de conversion : des classes, jamais le contenu.

use super::JsonLimit;
use crate::DavFormatError;
use std::fmt;

/// Propriété refusée. `Debug` ne l'écrit pas : un client peut mettre n'importe quoi dans un nom.
#[derive(Clone, PartialEq, Eq)]
pub struct Rejected(Box<str>);

/// Taille d'un nom reçu que l'erreur répète.
const MAX_NAME_CHARS: usize = 128;

impl Rejected {
    pub(crate) fn new(property: &str) -> Self {
        let name: String = property.chars().take(MAX_NAME_CHARS).collect();
        Self(name.into())
    }

    /// Nom de premier niveau (`phones`), pour `invalidProperties` de JMAP ; 128 caractères au plus.
    pub fn property(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for Rejected {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Rejected")
    }
}

/// Conversion refusée. Chaque appelant la traduit en ses propres codes.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum ConvertError {
    /// Le texte ne se lit pas, ou l'édition ne s'y applique pas.
    #[error(transparent)]
    Format(#[from] DavFormatError),
    /// Borne du JSON dépassée.
    #[error("borne du JSON dépassée : {limit:?}")]
    TooLarge {
        /// Borne dépassée.
        limit: JsonLimit,
    },
    /// Type, valeur ou identifiant contraire à la norme.
    #[error("propriété invalide")]
    Invalid(Rejected),
    /// Valeur juste, que le texte ne sait pas porter.
    #[error("propriété impossible à écrire dans le texte")]
    Unwritable(Rejected),
    /// Contenu joint inconnu du magasin.
    #[error("contenu joint inconnu")]
    UnknownBlob(Rejected),
}

impl ConvertError {
    pub(crate) fn invalid(property: &str) -> Self {
        Self::Invalid(Rejected::new(property))
    }

    pub(crate) fn unwritable(property: &str) -> Self {
        Self::Unwritable(Rejected::new(property))
    }

    pub(crate) fn unknown_blob(property: &str) -> Self {
        Self::UnknownBlob(Rejected::new(property))
    }
}
