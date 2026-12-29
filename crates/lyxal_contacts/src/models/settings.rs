// SPDX-License-Identifier: AGPL-3.0-only

//! Limites et maintenance.

use super::ContactsRecordId;
use lyxal_surreal::SurrealValue;

/// Limites effectives.
#[derive(Debug, Clone, SurrealValue)]
pub struct ContactsLimits {
    /// Octets d'un contact.
    pub max_card_bytes: i64,
    /// Contacts d'un carnet.
    pub max_cards: i64,
    /// Carnets d'une personne.
    pub max_books: i64,
    /// Octets d'une personne.
    pub quota_bytes: i64,
    /// Jours de conservation des suppressions.
    pub tombstone_retention_days: i64,
    /// Jours de conservation des carnets d'une personne partie.
    pub departed_retention_days: i64,
    /// La complétion propose les personnes de l'organisation.
    pub directory: bool,
}

/// Résultat des fonctions de réglage.
#[derive(Debug, Clone, SurrealValue)]
pub struct ContactsSettings {
    /// Limites qui s'appliquent.
    pub effective: ContactsLimits,
}

/// Paramètres de `fn::contacts_settings_get`.
#[derive(Debug, Clone, Default, SurrealValue)]
pub struct SettingsGetParams {
    /// Organisation ; absente : installation.
    pub tenant: Option<String>,
}

/// Paramètres de `fn::contacts_settings_set` ; un champ absent est gardé.
#[derive(Debug, Clone, Default, SurrealValue)]
pub struct SettingsSetParams {
    /// Organisation ; absente : installation.
    pub tenant: Option<String>,
    /// Octets d'un contact.
    pub max_card_bytes: Option<i64>,
    /// Contacts d'un carnet.
    pub max_cards: Option<i64>,
    /// Carnets d'une personne.
    pub max_books: Option<i64>,
    /// Octets d'une personne.
    pub quota_bytes: Option<i64>,
    /// Installation seulement.
    pub tombstone_retention_days: Option<i64>,
    /// Installation seulement.
    pub departed_retention_days: Option<i64>,
    /// Organisation seulement : ouvre son annuaire à la complétion.
    pub directory: Option<bool>,
    /// Limites remises par défaut.
    pub clear: Vec<String>,
}

/// Paramètres de `fn::contacts_purge`.
#[derive(Debug, Clone, Default, SurrealValue)]
pub struct PurgeParams {
    /// `deleting`, `tombstones` ou `departed`.
    pub step: String,
    /// Dernier carnet vu.
    pub after: Option<String>,
    /// Lignes au plus.
    pub limit: i64,
}

/// Paramètres de `fn::contacts_sync_reset`.
#[derive(Debug, Clone, Default, SurrealValue)]
pub struct SyncResetParams {
    /// Dernier carnet vu.
    pub after: Option<String>,
    /// Carnets au plus.
    pub limit: i64,
}

/// Une étape faite.
#[derive(Debug, Clone, SurrealValue)]
pub struct PurgeStep {
    /// Lignes traitées.
    pub done: i64,
    /// Dernier carnet vu.
    pub after: Option<ContactsRecordId>,
    /// Il en reste.
    pub more: bool,
}
