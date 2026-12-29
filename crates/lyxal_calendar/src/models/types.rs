// SPDX-License-Identifier: AGPL-3.0-only

//! Alias des types de SurrealDB.

/// Identifiant d'enregistrement.
pub type CalendarRecordId = lyxal_surreal::RecordId;
/// Horodatage.
pub type CalendarDatetime = lyxal_surreal::Datetime;
/// Octets.
pub type CalendarBytes = surrealdb::types::Bytes;
