// SPDX-License-Identifier: AGPL-3.0-only

//! Limites et maintenance.

use super::{CalendarDatetime, CalendarRecordId};
use lyxal_surreal::SurrealValue;

/// Limites effectives.
#[derive(Debug, Clone, SurrealValue)]
pub struct CalendarLimits {
    /// Octets d'un objet.
    pub max_object_bytes: i64,
    /// Objets d'un agenda.
    pub max_objects: i64,
    /// Agendas d'une personne.
    pub max_calendars: i64,
    /// Octets d'une personne.
    pub quota_bytes: i64,
    /// Jours de conservation des suppressions.
    pub tombstone_retention_days: i64,
    /// Jours de conservation des agendas d'une personne partie.
    pub departed_retention_days: i64,
}

/// Résultat des fonctions de réglage.
#[derive(Debug, Clone, SurrealValue)]
pub struct CalendarSettings {
    /// Limites qui s'appliquent.
    pub effective: CalendarLimits,
}

/// Paramètres de `fn::calendar_settings_get`.
#[derive(Debug, Clone, Default, SurrealValue)]
pub struct SettingsGetParams {
    /// Organisation ; absente : installation.
    pub tenant: Option<String>,
}

/// Paramètres de `fn::calendar_settings_set` ; un champ absent est gardé.
#[derive(Debug, Clone, Default, SurrealValue)]
pub struct SettingsSetParams {
    /// Organisation ; absente : installation.
    pub tenant: Option<String>,
    /// Octets d'un objet.
    pub max_object_bytes: Option<i64>,
    /// Objets d'un agenda.
    pub max_objects: Option<i64>,
    /// Agendas d'une personne.
    pub max_calendars: Option<i64>,
    /// Octets d'une personne.
    pub quota_bytes: Option<i64>,
    /// Installation seulement.
    pub tombstone_retention_days: Option<i64>,
    /// Installation seulement.
    pub departed_retention_days: Option<i64>,
    /// Limites remises par défaut.
    pub clear: Vec<String>,
}

/// Paramètres de `fn::calendar_purge`.
#[derive(Debug, Clone, Default, SurrealValue)]
pub struct PurgeParams {
    /// `deleting`, `tombstones` ou `departed`.
    pub step: String,
    /// Dernier agenda vu.
    pub after: Option<String>,
    /// Lignes au plus.
    pub limit: i64,
}

/// Paramètres de `fn::calendar_sync_reset`.
#[derive(Debug, Clone, Default, SurrealValue)]
pub struct SyncResetParams {
    /// Dernier agenda vu.
    pub after: Option<String>,
    /// Agendas au plus.
    pub limit: i64,
}

/// Une étape faite.
#[derive(Debug, Clone, SurrealValue)]
pub struct PurgeStep {
    /// Lignes traitées.
    pub done: i64,
    /// Dernier agenda vu.
    pub after: Option<CalendarRecordId>,
    /// Il en reste.
    pub more: bool,
}

/// Paramètres de `fn::calendar_key_reseal_list`.
#[derive(Debug, Clone, SurrealValue)]
pub(crate) struct KeyResealListParams {
    pub(crate) tenant: String,
    pub(crate) key_id: String,
    pub(crate) retired_at: CalendarDatetime,
    pub(crate) after: Option<String>,
    pub(crate) limit: i64,
}

/// Texte scellé par une clé retirée. `Debug` absent : enveloppe.
#[derive(Clone, SurrealValue)]
pub(crate) struct KeyResealItem {
    pub(crate) object: CalendarRecordId,
    pub(crate) sealed_key: String,
}

/// Résultat de `fn::calendar_key_reseal_list`.
#[derive(Clone, SurrealValue)]
pub(crate) struct KeyResealList {
    pub(crate) items: Vec<KeyResealItem>,
    pub(crate) waiting: bool,
}

/// Paramètres de `fn::calendar_key_reseal`.
#[derive(Clone, SurrealValue)]
pub(crate) struct KeyResealParams {
    pub(crate) object: String,
    pub(crate) expected: String,
    pub(crate) sealed_key: String,
}

/// Résultat de `fn::calendar_key_reseal`.
#[derive(Debug, Clone, SurrealValue)]
pub(crate) struct KeyResealed {
    pub(crate) resealed: bool,
}
