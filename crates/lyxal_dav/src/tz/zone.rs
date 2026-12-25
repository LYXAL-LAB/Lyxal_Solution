// SPDX-License-Identifier: AGPL-3.0-only

//! Fuseau d'une date (écrit pour Lyxal).

use super::custom::CustomZone;
use crate::civil;
use jiff::tz::{Offset, TimeZone, TimeZoneDatabase};
use std::sync::LazyLock;

/// Base IANA embarquée. Nommée ici plutôt que `jiff::tz::db()`, qui lirait les fichiers du système
/// si un autre crate de l'hôte en activait la fonctionnalité.
static DATABASE: LazyLock<TimeZoneDatabase> = LazyLock::new(TimeZoneDatabase::bundled);

/// Fuseau d'une date.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Zone {
    /// UTC.
    Utc,
    /// Heure flottante : la même heure d'horloge partout.
    Floating,
    /// Décalage fixe.
    Fixed(Offset),
    /// Fuseau de la base IANA.
    Iana(TimeZone),
    /// Fuseau défini par le fichier.
    Custom(CustomZone),
}

impl Zone {
    /// Fuseau de la base IANA, alias compris, sans casse.
    pub fn iana(name: &str) -> Option<Self> {
        // `jiff` donne un fuseau à des noms qui n'en sont pas (« Etc/Unknown »).
        let zone = DATABASE.get(name).ok().filter(|zone| !zone.is_unknown())?;
        Some(if zone == TimeZone::UTC {
            Self::Utc
        } else {
            Self::Iana(zone)
        })
    }

    /// Instant d'une heure locale, en secondes. Heure double : la première ; heure sautée : le
    /// décalage d'avant le changement (RFC 5545 §3.3.5). Une heure flottante est lue en UTC :
    /// l'appelant la remplace par le fuseau du lecteur.
    pub(crate) fn instant(&self, local: i64) -> i64 {
        match self {
            Self::Utc | Self::Floating => local,
            Self::Fixed(offset) => local - i64::from(offset.seconds()),
            Self::Iana(zone) => {
                let ambiguous = zone.to_ambiguous_timestamp(civil::date_time(local));
                let offset = match ambiguous.offset() {
                    jiff::tz::AmbiguousOffset::Unambiguous { offset } => offset,
                    jiff::tz::AmbiguousOffset::Gap { before, .. }
                    | jiff::tz::AmbiguousOffset::Fold { before, .. } => before,
                };
                local - i64::from(offset.seconds())
            }
            Self::Custom(zone) => zone.instant(local),
        }
    }

    /// Heure locale d'un instant, en secondes.
    pub(crate) fn local(&self, instant: i64) -> i64 {
        instant
            + match self {
                Self::Utc | Self::Floating => 0,
                Self::Fixed(offset) => i64::from(offset.seconds()),
                Self::Iana(zone) => i64::from(zone.to_offset(civil::timestamp(instant)).seconds()),
                Self::Custom(zone) => zone.offset_at(instant),
            }
    }
}
