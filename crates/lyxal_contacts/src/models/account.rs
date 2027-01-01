// SPDX-License-Identifier: AGPL-3.0-only

//! Comptes d'une personne et leurs changements, par identifiant.

use super::{AccessLevel, ContactsRecordId, PersonRef};
use lyxal_surreal::SurrealValue;
use std::fmt;

/// Paramètres de `fn::contacts_account_list`.
#[derive(Debug, Clone, Default, SurrealValue)]
pub struct AccountListParams {
    /// Pour la session de l'hôte.
    pub person: Option<PersonRef>,
}

/// Compte : les carnets d'un même propriétaire que la personne lit.
#[derive(Clone, SurrealValue)]
pub struct Account {
    /// Propriétaire (`None` : personne supprimée).
    pub owner: Option<ContactsRecordId>,
    /// Son nom affiché ; rendu à la session de l'hôte seulement.
    pub name: Option<String>,
    /// Carnets, par date de création.
    pub books: Vec<AccountBook>,
}

/// N'écrit pas le nom.
impl fmt::Debug for Account {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Account")
            .field("owner", &self.owner)
            .field("books", &self.books)
            .finish_non_exhaustive()
    }
}

/// Carnet d'un compte.
#[derive(Clone, SurrealValue)]
pub struct AccountBook {
    /// Identifiant.
    pub id: ContactsRecordId,
    /// Segment de son adresse ; absent : partage jamais ouvert.
    pub book: Option<String>,
    /// Nom affiché.
    pub name: String,
    /// Rang d'affichage.
    pub sort_order: i64,
    /// Faux : ôté de chez soi.
    pub subscribed: bool,
    /// Carnet par défaut de la personne.
    pub default: bool,
    /// Niveau de la personne.
    pub level: AccessLevel,
    /// Époque des numéros.
    pub epoch: String,
    /// Dernier numéro.
    pub seq: i64,
    /// Numéro sous lequel des suppressions sont oubliées.
    pub floor: i64,
    /// Contacts.
    pub card_count: i64,
    /// Empreinte de la description, que rend [`BookDetails`].
    pub details: String,
}

/// Paramètres de `fn::contacts_account_details`.
#[derive(Debug, Clone, SurrealValue)]
pub struct AccountDetailsParams {
    /// Carnets, 50 au plus.
    pub books: Vec<ContactsRecordId>,
    /// Pour la session de l'hôte.
    pub person: Option<PersonRef>,
}

/// Ce qu'un carnet a de long, lu à la demande. `Debug` ne l'écrit pas.
#[derive(Clone, SurrealValue)]
pub struct BookDetails {
    /// Carnet.
    pub id: ContactsRecordId,
    /// Description.
    pub description: Option<String>,
}

impl fmt::Debug for BookDetails {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("BookDetails")
            .field("id", &self.id)
            .finish_non_exhaustive()
    }
}

/// N'écrit ni le nom, ni l'adresse.
impl fmt::Debug for AccountBook {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AccountBook")
            .field("id", &self.id)
            .field("level", &self.level)
            .field("seq", &self.seq)
            .field("floor", &self.floor)
            .finish_non_exhaustive()
    }
}

/// Numéro atteint par un carnet, à une époque.
#[derive(Debug, Clone, PartialEq, Eq, SurrealValue)]
pub struct BookSeq {
    /// Carnet.
    pub id: ContactsRecordId,
    /// Époque.
    pub epoch: String,
    /// Numéro.
    pub seq: i64,
}

impl From<&AccountBook> for BookSeq {
    fn from(book: &AccountBook) -> Self {
        Self {
            id: book.id.clone(),
            epoch: book.epoch.clone(),
            seq: book.seq,
        }
    }
}

/// Compte d'une écriture, et l'état où il doit encore être : `CONTACTS_STATE_CHANGED` sinon.
#[derive(Debug, Clone, Default, SurrealValue)]
pub struct AccountSeen {
    /// Propriétaire ; absent : personne supprimée.
    pub owner: Option<String>,
    /// État exigé des contacts : tous les carnets du compte.
    pub cards: Option<Vec<BookSeq>>,
    /// État exigé des carnets.
    pub books: Option<Vec<AccountBook>>,
}

/// Carnets d'un compte autour d'une écriture, lus dans sa transaction.
#[derive(Debug, Clone, SurrealValue)]
pub(crate) struct AccountStep {
    pub(crate) before: Vec<AccountBook>,
    pub(crate) after: Vec<AccountBook>,
}

/// Résultat de l'écriture d'un carnet dont le compte est nommé.
#[derive(Clone, SurrealValue)]
pub(crate) struct BooksWritten {
    /// Description du carnet créé ou modifié.
    pub(crate) description: Option<String>,
    pub(crate) account: AccountStep,
}

/// Ce qu'un client a reçu d'un carnet.
#[derive(Debug, Clone, SurrealValue)]
pub struct BookMark {
    /// Carnet.
    pub id: ContactsRecordId,
    /// Numéro reçu.
    pub since: i64,
    /// Numéro au début de la suite de pages ; égal à `since` hors d'une suite, 0 pour un carnet neuf.
    pub base: i64,
}

/// Paramètres de `fn::contacts_account_changes`.
#[derive(Debug, Clone, Default, SurrealValue)]
pub struct AccountChangesParams {
    /// Carnets déjà reçus, 1 000 au plus.
    pub books: Vec<BookMark>,
    /// Carnets dont rien n'a été reçu. Avec `books` : tous ceux du compte.
    pub initial: Vec<ContactsRecordId>,
    /// Lignes lues au plus : 1 à 5 000, 500 par défaut.
    pub limit: Option<i64>,
    /// Pour la session de l'hôte.
    pub person: Option<PersonRef>,
}

/// Numéro atteint dans un carnet.
#[derive(Debug, Clone, SurrealValue)]
pub struct BookReached {
    /// Carnet.
    pub id: ContactsRecordId,
    /// Prochain `since`.
    pub seq: i64,
}

/// Changements d'un compte.
#[derive(Debug, Clone, SurrealValue)]
pub struct AccountChanges {
    /// Contacts arrivés dans le compte.
    pub created: Vec<ContactsRecordId>,
    /// Contacts modifiés, renommés ou déplacés dans le compte.
    pub updated: Vec<ContactsRecordId>,
    /// Contacts supprimés ou sortis du compte.
    pub destroyed: Vec<ContactsRecordId>,
    /// Carnets qui ont avancé.
    pub reached: Vec<BookReached>,
    /// Il en reste : rappeler avec les mêmes `base`.
    pub more: bool,
}
