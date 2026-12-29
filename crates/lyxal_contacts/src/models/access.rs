// SPDX-License-Identifier: AGPL-3.0-only

//! Partages.

use super::{ContactsDatetime, ContactsRecordId};
use lyxal_surreal::SurrealValue;

/// Niveau d'une personne sur un carnet, du plus faible au plus fort.
#[derive(Debug, Clone, Copy, PartialEq, Eq, SurrealValue)]
#[surreal(untagged, rename_all = "lowercase")]
pub enum AccessLevel {
    /// Lire.
    Read,
    /// Écrire.
    Write,
    /// Écrire et partager.
    Manage,
    /// Propriétaire : rendu seulement, jamais donné.
    Owner,
}

impl AccessLevel {
    /// Écrit dans le carnet.
    pub fn writes(self) -> bool {
        matches!(self, Self::Write | Self::Manage | Self::Owner)
    }
}

/// Partage d'un carnet.
#[derive(Debug, Clone, SurrealValue)]
pub struct Access {
    /// Personne, rôle ou organisation.
    pub grantee: ContactsRecordId,
    /// Niveau.
    pub level: AccessLevel,
    /// Nom proposé au bénéficiaire.
    pub name: String,
    /// Personne qui a partagé.
    pub granted_by: Option<ContactsRecordId>,
    /// Création.
    pub created_at: ContactsDatetime,
    /// Dernier changement.
    pub updated_at: ContactsDatetime,
}

/// Paramètres de `fn::contacts_access_grant`.
#[derive(Debug, Clone, SurrealValue)]
pub struct AccessGrantParams {
    /// Adresse du carnet chez la personne qui partage.
    pub book: String,
    /// `auth_identity`, `auth_role` ou `auth_organization`.
    pub grantee: String,
    /// Niveau donné.
    pub level: AccessLevel,
    /// Nom proposé ; celui du carnet par défaut.
    pub name: Option<String>,
}

/// Résultat de `fn::contacts_access_grant`.
#[derive(Debug, Clone, SurrealValue)]
pub struct AccessGranted {
    /// Nouveau partage.
    pub created: bool,
    /// Partage.
    pub access: Access,
}

/// Paramètres de `fn::contacts_access_revoke`.
#[derive(Debug, Clone, SurrealValue)]
pub struct AccessRevokeParams {
    /// Adresse du carnet.
    pub book: String,
    /// Bénéficiaire.
    pub grantee: String,
}

/// Résultat de `fn::contacts_access_revoke`.
#[derive(Debug, Clone, SurrealValue)]
pub struct AccessRevoked {
    /// Faux s'il n'y avait rien à retirer.
    pub removed: bool,
}

/// Paramètres de `fn::contacts_access_list`.
#[derive(Debug, Clone, SurrealValue)]
pub struct AccessListParams {
    /// Adresse du carnet.
    pub book: String,
}

/// Paramètres de `fn::contacts_shared_list`.
#[derive(Debug, Clone, Default, SurrealValue)]
pub struct SharedListParams {
    /// Langue des erreurs.
    pub language: Option<String>,
}

/// Carnet qu'un autre partage avec la personne.
#[derive(Debug, Clone, SurrealValue)]
pub struct SharedBook {
    /// Carnet.
    pub id: ContactsRecordId,
    /// Niveau.
    pub level: AccessLevel,
    /// Propriétaire (`None` : personne supprimée).
    pub owner: Option<ContactsRecordId>,
    /// Son adresse chez la personne, une fois ouvert.
    pub book: Option<String>,
    /// Nom.
    pub name: String,
    /// Ôté de chez elle.
    pub hidden: bool,
}

/// Paramètres de `fn::contacts_shared_set`.
#[derive(Debug, Clone, SurrealValue)]
pub struct SharedSetParams {
    /// Carnet.
    pub id: String,
    /// Ôter de chez soi, ou remontrer.
    pub hidden: bool,
}

/// Résultat de `fn::contacts_shared_set`.
#[derive(Debug, Clone, SurrealValue)]
pub struct SharedSet {
    /// Carnet.
    pub id: ContactsRecordId,
    /// État.
    pub hidden: bool,
}
