// SPDX-License-Identifier: AGPL-3.0-only

//! Alias des types de SurrealDB.

/// Identifiant d'enregistrement.
pub type ContactsRecordId = lyxal_surreal::RecordId;
/// Horodatage.
pub type ContactsDatetime = lyxal_surreal::Datetime;
/// Octets.
pub type ContactsBytes = surrealdb::types::Bytes;
