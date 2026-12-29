// SPDX-License-Identifier: AGPL-3.0-only

//! Partages.

use super::{CalendarDatetime, CalendarRecordId};
use lyxal_surreal::SurrealValue;

/// Niveau d'une personne sur un agenda, du plus faible au plus fort.
#[derive(Debug, Clone, Copy, PartialEq, Eq, SurrealValue)]
#[surreal(untagged, rename_all = "lowercase")]
pub enum AccessLevel {
    /// Occupé ou libre.
    FreeBusy,
    /// Lire ; les événements privés sont masqués.
    Read,
    /// Lire, et répondre pour soi.
    Respond,
    /// Écrire.
    Write,
    /// Écrire et partager.
    Manage,
    /// Propriétaire : rendu seulement, jamais donné.
    Owner,
}

impl AccessLevel {
    /// Écrit dans l'agenda, et en lit donc tout.
    pub fn writes(self) -> bool {
        matches!(self, Self::Write | Self::Manage | Self::Owner)
    }
}

/// Partage d'un agenda.
#[derive(Debug, Clone, SurrealValue)]
pub struct Access {
    /// Personne, rôle ou organisation.
    pub grantee: CalendarRecordId,
    /// Niveau.
    pub level: AccessLevel,
    /// Nom proposé au bénéficiaire.
    pub name: String,
    /// Personne qui a partagé.
    pub granted_by: Option<CalendarRecordId>,
    /// Création.
    pub created_at: CalendarDatetime,
    /// Dernier changement.
    pub updated_at: CalendarDatetime,
}

/// Paramètres de `fn::calendar_access_grant`.
#[derive(Debug, Clone, SurrealValue)]
pub struct AccessGrantParams {
    /// Adresse de l'agenda chez la personne qui partage.
    pub calendar: String,
    /// `auth_identity`, `auth_role` ou `auth_organization`.
    pub grantee: String,
    /// Niveau donné.
    pub level: AccessLevel,
    /// Nom proposé ; celui de l'agenda par défaut.
    pub name: Option<String>,
}

/// Résultat de `fn::calendar_access_grant`.
#[derive(Debug, Clone, SurrealValue)]
pub struct AccessGranted {
    /// Nouveau partage.
    pub created: bool,
    /// Partage.
    pub access: Access,
}

/// Paramètres de `fn::calendar_access_revoke`.
#[derive(Debug, Clone, SurrealValue)]
pub struct AccessRevokeParams {
    /// Adresse de l'agenda.
    pub calendar: String,
    /// Bénéficiaire.
    pub grantee: String,
}

/// Résultat de `fn::calendar_access_revoke`.
#[derive(Debug, Clone, SurrealValue)]
pub struct AccessRevoked {
    /// Faux s'il n'y avait rien à retirer.
    pub removed: bool,
}

/// Paramètres de `fn::calendar_access_list`.
#[derive(Debug, Clone, SurrealValue)]
pub struct AccessListParams {
    /// Adresse de l'agenda.
    pub calendar: String,
}

/// Paramètres de `fn::calendar_shared_list`.
#[derive(Debug, Clone, Default, SurrealValue)]
pub struct SharedListParams {
    /// Langue des erreurs.
    pub language: Option<String>,
}

/// Agenda qu'un autre partage avec la personne.
#[derive(Debug, Clone, SurrealValue)]
pub struct SharedCalendar {
    /// Agenda.
    pub collection: CalendarRecordId,
    /// Niveau.
    pub level: AccessLevel,
    /// Propriétaire, dès le niveau `read`.
    pub owner: Option<CalendarRecordId>,
    /// Son adresse chez la personne, une fois ouvert.
    pub calendar: Option<String>,
    /// Nom.
    pub name: String,
    /// Ôté de chez elle.
    pub hidden: bool,
}

/// Paramètres de `fn::calendar_shared_set`.
#[derive(Debug, Clone, SurrealValue)]
pub struct SharedSetParams {
    /// Agenda.
    pub collection: String,
    /// Ôter de chez soi, ou remontrer.
    pub hidden: bool,
}

/// Résultat de `fn::calendar_shared_set`.
#[derive(Debug, Clone, SurrealValue)]
pub struct SharedSet {
    /// Agenda.
    pub collection: CalendarRecordId,
    /// État.
    pub hidden: bool,
}
