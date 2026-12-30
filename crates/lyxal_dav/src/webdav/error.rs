// SPDX-License-Identifier: AGPL-3.0-only

//! Refus d'une requête : des classes, jamais le contenu.

use super::DavCondition;
use crate::xml::XmlError;

/// Requête refusée. L'appelant choisit la réponse HTTP.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum DavRequestError {
    /// Corps qui n'est pas un document XML admis : `400`.
    #[error(transparent)]
    Xml(#[from] XmlError),
    /// XML bien formé, mais pas la requête attendue : `400`.
    #[error("requête WebDAV mal formée à la ligne {line}")]
    Grammar {
        /// Ligne du document, comptée depuis 1.
        line: u32,
    },
    /// Borne dépassée.
    #[error("requête WebDAV trop grande : {0:?}")]
    TooLarge(DavLimit),
    /// En-tête illisible, ou répété alors qu'il est unique : `400`.
    #[error("en-tête illisible : {0:?}")]
    Header(DavHeader),
    /// `MKCOL` dont le corps n'est pas annoncé comme du XML : `415` (RFC 4918 §9.3).
    #[error("corps d'un type non pris en charge")]
    MediaType,
    /// Demande lisible, mais refusée par la norme : `403` et cette condition.
    #[error("demande refusée : {0:?}")]
    Condition(DavCondition),
    /// `Destination` sur un autre serveur : `502` (RFC 4918 §9.8.5).
    #[error("destination sur un autre serveur")]
    OtherServer,
}

impl From<DavCondition> for DavRequestError {
    fn from(condition: DavCondition) -> Self {
        Self::Condition(condition)
    }
}

/// Borne dépassée (champs de [`super::DavLimits`], et une borne fixe).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum DavLimit {
    /// Propriétés nommées par la requête.
    Properties,
    /// Adresses d'une lecture groupée : `number-of-matches-within-limits`.
    Addresses,
    /// Imbrication de `expand-property`.
    Expansion,
    /// Conditions de l'en-tête `If` (64).
    Conditions,
}

/// En-tête refusé.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum DavHeader {
    /// `Depth`.
    Depth,
    /// `Destination`.
    Destination,
    /// `Overwrite`.
    Overwrite,
    /// `If`.
    If,
    /// `If-Match`.
    IfMatch,
    /// `If-None-Match`.
    IfNoneMatch,
    /// `If-Schedule-Tag-Match`.
    IfScheduleTagMatch,
    /// `Schedule-Reply`.
    ScheduleReply,
}
