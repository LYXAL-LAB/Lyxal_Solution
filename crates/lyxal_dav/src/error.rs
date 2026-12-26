// SPDX-License-Identifier: AGPL-3.0-only

//! Erreurs de lecture, d'édition et d'écriture : des classes, jamais le contenu.

/// Borne dépassée (champs de [`crate::Limits`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Limit {
    /// Taille du texte.
    InputBytes,
    /// Longueur d'une ligne logique.
    LineBytes,
    /// Nombre de lignes logiques.
    Lines,
    /// Nombre de composants.
    Components,
    /// Imbrication des composants.
    ComponentDepth,
    /// Propriétés d'un composant.
    EntriesPerComponent,
    /// Paramètres d'une propriété.
    ParamsPerEntry,
    /// Valeurs d'une propriété ou d'un paramètre.
    ValuesPerEntry,
    /// Paramètres et valeurs de tout le texte.
    TotalValues,
}

/// Défaut de structure qui empêche la lecture.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum MalformedReason {
    /// Octets qui ne sont pas de l'UTF-8.
    InvalidUtf8,
    /// `END` sans `BEGIN`, ou d'un autre nom que le composant ouvert.
    UnexpectedEnd,
    /// Composant jamais fermé.
    UnterminatedComponent,
    /// Aucun composant dans le `VCALENDAR`.
    NoComponent,
    /// Ligne sans nom de propriété ou sans `:`, là où il en faut un (édition d'un paramètre).
    InvalidLine,
}

/// Erreur de format. Chaque appelant la traduit en ses propres codes (`CALENDAR_*`…).
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum DavFormatError {
    /// Borne dépassée : laquelle, jamais ce qui l'a dépassée.
    #[error("borne dépassée : {limit:?}")]
    TooLarge {
        /// Borne dépassée.
        limit: Limit,
    },
    /// Texte mal formé.
    #[error("texte mal formé à la ligne {line} : {reason:?}")]
    Malformed {
        /// Défaut relevé.
        reason: MalformedReason,
        /// Ligne du texte, comptée depuis 1.
        line: u32,
    },
    /// Le texte n'est pas un `VCALENDAR`.
    #[error("le texte n'est pas un agenda iCalendar")]
    NotCalendar,
    /// Le texte n'est pas fait de cartes, ou n'en contient aucune.
    #[error("le texte n'est pas une carte vCard")]
    NotVcard,
    /// Édition d'une ligne qui n'existe pas dans ce texte.
    #[error("édition hors du texte")]
    EditOutOfRange,
    /// Deux éditions portent sur la même ligne sans pouvoir se cumuler.
    #[error("éditions qui se chevauchent")]
    EditOverlap,
    /// Contenu qu'aucune ligne ne peut porter (caractère de contrôle, nom invalide…).
    #[error("contenu impossible à écrire")]
    Unwritable,
}

impl DavFormatError {
    pub(crate) const fn too_large(limit: Limit) -> Self {
        Self::TooLarge { limit }
    }

    pub(crate) const fn malformed(reason: MalformedReason, line: u32) -> Self {
        Self::Malformed { reason, line }
    }
}
