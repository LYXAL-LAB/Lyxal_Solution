// SPDX-License-Identifier: AGPL-3.0-only

//! Limites et maintenance.

use super::CalendarRecordId;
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
    /// Temps occupé visible des collègues, sans partage.
    pub freebusy_open: bool,
    /// Les membres peuvent allumer les rappels.
    pub reminders_allowed: bool,
    /// Ce que laissent sortir les adresses `.ics` : `none`, `busy` ou `details`.
    pub feed_level: String,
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
    /// Temps occupé visible des collègues, sans partage.
    pub freebusy_open: Option<bool>,
    /// Les membres peuvent allumer les rappels.
    pub reminders_allowed: Option<bool>,
    /// Ce que laissent sortir les adresses `.ics` : `none`, `busy` ou `details`.
    pub feed_level: Option<String>,
    /// Limites remises par défaut.
    pub clear: Vec<String>,
}

/// Paramètres de `fn::calendar_purge`.
#[derive(Debug, Clone, Default, SurrealValue)]
pub struct PurgeParams {
    /// Étape de la maintenance.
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
