// SPDX-License-Identifier: AGPL-3.0-only

//! Alias des types de SurrealDB, et ce qui désigne un agenda.

use lyxal_surreal::SurrealValue;

/// Identifiant d'enregistrement.
pub type CalendarRecordId = lyxal_surreal::RecordId;
/// Horodatage.
pub type CalendarDatetime = lyxal_surreal::Datetime;
/// Octets.
pub type CalendarBytes = surrealdb::types::Bytes;

/// Agenda désigné par son adresse chez la personne, ou par son identifiant.
#[derive(Clone, PartialEq, Eq, SurrealValue)]
#[surreal(untagged)]
pub enum CalendarPlace {
    /// Identifiant.
    Id(CalendarRecordId),
    /// Segment d'adresse.
    Key(String),
}

impl Default for CalendarPlace {
    fn default() -> Self {
        Self::Key(String::new())
    }
}

impl From<&str> for CalendarPlace {
    fn from(key: &str) -> Self {
        Self::Key(key.to_string())
    }
}
