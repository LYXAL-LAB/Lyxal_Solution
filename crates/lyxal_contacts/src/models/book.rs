// SPDX-License-Identifier: AGPL-3.0-only

//! Carnets.

use super::{AccessLevel, AccountSeen, ContactsDatetime, ContactsRecordId};
use lyxal_surreal::SurrealValue;
use std::fmt;

/// Propriété WebDAV inconnue, gardée telle quelle.
#[derive(Clone, PartialEq, Eq, SurrealValue)]
pub struct StoredProperty {
    /// `{espace de noms}nom`.
    pub name: String,
    /// Élément XML.
    pub value: String,
}

/// Carnet vu par une personne.
#[derive(Clone, SurrealValue)]
pub struct Book {
    /// Identifiant.
    pub id: ContactsRecordId,
    /// Propriétaire (`None` : personne supprimée).
    pub owner: Option<ContactsRecordId>,
    /// Niveau de la personne.
    pub level: AccessLevel,
    /// Segment de son adresse.
    pub book: String,
    /// Nom affiché.
    pub name: String,
    /// Description.
    pub description: Option<String>,
    /// Propriétés inconnues.
    pub properties: Vec<StoredProperty>,
    /// Époque des numéros.
    pub epoch: String,
    /// Dernier numéro.
    pub seq: i64,
    /// Contacts.
    pub card_count: i64,
    /// Octets avant chiffrement.
    pub total_size: i64,
    /// Création.
    pub created_at: ContactsDatetime,
    /// Dernier changement.
    pub modified_at: ContactsDatetime,
}

/// Carnet nommé par une personne.
#[derive(Clone, SurrealValue)]
#[surreal(untagged)]
pub enum BookPlace {
    /// Segment de son adresse chez elle.
    Address(String),
    /// Identifiant : partage ôté de chez elle ou jamais ouvert compris.
    Id(ContactsRecordId),
}

/// Aucun carnet : adresse vide, toujours refusée.
impl Default for BookPlace {
    fn default() -> Self {
        Self::Address(String::new())
    }
}

impl From<&str> for BookPlace {
    fn from(address: &str) -> Self {
        Self::Address(address.to_string())
    }
}

impl From<ContactsRecordId> for BookPlace {
    fn from(id: ContactsRecordId) -> Self {
        Self::Id(id)
    }
}

/// État lu, qui doit encore valoir dans la transaction de l'écriture.
#[derive(Clone, Default, SurrealValue)]
pub struct ExpectedEntry {
    /// Carnet.
    pub book: BookPlace,
    /// Contact ; absent : le carnet lui-même.
    pub name: Option<String>,
    /// Rien à cette adresse.
    pub absent: Option<bool>,
    /// Numéro.
    pub seq: Option<i64>,
    /// Époque.
    pub epoch: Option<String>,
    /// Date de modification.
    pub modified_at: Option<ContactsDatetime>,
}

/// Paramètres de `fn::contacts_home_open`.
#[derive(Debug, Clone, Default, SurrealValue)]
pub struct ContactsHomeParams {
    /// Langue des erreurs.
    pub language: Option<String>,
}

/// Paramètres de `fn::contacts_book_get`.
#[derive(Clone, SurrealValue)]
pub struct BookGetParams {
    /// Carnet.
    pub book: String,
}

/// Paramètres de `fn::contacts_book_create`.
#[derive(Clone, Default, SurrealValue)]
pub struct BookCreateParams {
    /// Segment d'adresse.
    pub book: String,
    /// Nom affiché ; absent : l'adresse.
    pub name: Option<String>,
    /// Description.
    pub description: Option<String>,
    /// Propriétés inconnues.
    pub properties: Option<Vec<StoredProperty>>,
    /// Rang d'affichage.
    pub sort_order: Option<i64>,
    /// États attendus.
    pub expected: Vec<ExpectedEntry>,
    /// Compte, et son état exigé.
    pub account: Option<AccountSeen>,
}

/// Paramètres de `fn::contacts_book_update` ; un champ absent est gardé.
#[derive(Clone, Default, SurrealValue)]
pub struct BookUpdateParams {
    /// Carnet.
    pub book: BookPlace,
    /// Nom affiché.
    pub name: Option<String>,
    /// Description.
    pub description: Option<String>,
    /// Propriétés inconnues : la liste entière.
    pub properties: Option<Vec<StoredProperty>>,
    /// Rang d'affichage.
    pub sort_order: Option<i64>,
    /// Faux : ôte de chez soi un carnet partagé.
    pub subscribed: Option<bool>,
    /// Champs effacés.
    pub clear: Vec<String>,
    /// États attendus.
    pub expected: Vec<ExpectedEntry>,
    /// Compte, et son état exigé.
    pub account: Option<AccountSeen>,
}

/// Paramètres de `fn::contacts_home_property_set` ; sans `value` ni `book`, propriété ôtée partout.
#[derive(Clone, SurrealValue)]
pub struct HomePropertyParams {
    /// Nom, espace de noms entre accolades.
    pub name: String,
    /// Élément XML.
    pub value: Option<String>,
    /// Carnet qui la garde.
    pub book: Option<String>,
}

/// Résultat de `fn::contacts_home_property_set`.
#[derive(Debug, Clone, SurrealValue)]
pub struct HomePropertySet {
    /// Carnets modifiés.
    pub changed: i64,
}

/// Paramètres de `fn::contacts_book_delete`.
#[derive(Clone, Default, SurrealValue)]
pub struct BookDeleteParams {
    /// Carnet.
    pub book: BookPlace,
    /// Refuser s'il a encore des contacts.
    pub if_empty: Option<bool>,
    /// États attendus.
    pub expected: Vec<ExpectedEntry>,
    /// Compte, et son état exigé ; un carnet partagé est alors refusé, pas ôté de chez soi.
    pub account: Option<AccountSeen>,
}

/// Paramètres de `fn::contacts_book_default_set`.
#[derive(Clone, SurrealValue)]
pub(crate) struct BookDefaultParams {
    pub(crate) book: BookPlace,
    pub(crate) account: Option<AccountSeen>,
}

/// Carnet supprimé.
#[derive(Debug, Clone, SurrealValue)]
pub struct BookDeleted {
    /// Identifiant.
    pub book: ContactsRecordId,
}

/// Paramètres de `fn::contacts_book_list` (administrateur).
#[derive(Debug, Clone, Default, SurrealValue)]
pub struct BookListParams {
    /// Organisation.
    pub tenant: String,
    /// Propriétaire.
    pub identity: Option<String>,
    /// Seulement ceux d'une personne partie.
    pub departed: Option<bool>,
    /// Lignes au plus.
    pub limit: Option<i64>,
    /// Lignes passées.
    pub start: Option<i64>,
}

/// Carnet vu par l'administrateur : ni nom, ni contenu.
#[derive(Debug, Clone, SurrealValue)]
pub struct BookSummary {
    /// Identifiant.
    pub id: ContactsRecordId,
    /// Propriétaire ; absent : compte supprimé.
    pub owner: Option<ContactsRecordId>,
    /// Contacts.
    pub card_count: i64,
    /// Octets avant chiffrement.
    pub total_size: i64,
    /// `active` ou `deleting`.
    pub state: String,
    /// Départ du propriétaire.
    pub departed_at: Option<ContactsDatetime>,
    /// Création.
    pub created_at: ContactsDatetime,
    /// Dernier changement.
    pub updated_at: ContactsDatetime,
}

/// Page de `fn::contacts_book_list`.
#[derive(Debug, Clone, SurrealValue)]
pub struct BookPage {
    /// Carnets.
    pub items: Vec<BookSummary>,
    /// Il en reste.
    pub more: bool,
}

/// Paramètres de `fn::contacts_book_transfer`.
#[derive(Debug, Clone, SurrealValue)]
pub struct BookTransferParams {
    /// Carnet.
    pub book: String,
    /// Nouveau propriétaire.
    pub identity: String,
}

/// Carnet transféré.
#[derive(Debug, Clone, SurrealValue)]
pub struct BookTransferred {
    /// Carnet.
    pub book: ContactsRecordId,
    /// Nouveau propriétaire.
    pub owner: ContactsRecordId,
}

/// N'écrit ni nom, ni description, ni propriété.
impl fmt::Debug for Book {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Book")
            .field("id", &self.id)
            .field("seq", &self.seq)
            .field("card_count", &self.card_count)
            .finish_non_exhaustive()
    }
}
