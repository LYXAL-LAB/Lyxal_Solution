// SPDX-License-Identifier: AGPL-3.0-only

//! Contacts d'un carnet.

use super::{
    AccessLevel, AccountSeen, BookPlace, BookSeq, ContactsBytes, ContactsDatetime,
    ContactsRecordId, ExpectedEntry,
};
use crate::text::CardText;
use lyxal_secrets::SealedText;
use lyxal_surreal::{SurrealValue, ToSql};
use std::fmt;

/// Personne au nom de laquelle la session de l'hôte lit, une fois son droit contrôlé.
#[derive(Debug, Clone, SurrealValue)]
pub struct PersonRef {
    /// Personne.
    pub identity: String,
    /// Organisation.
    pub tenant: String,
}

/// Fiche d'un contact.
#[derive(Clone, SurrealValue)]
pub struct Card {
    /// Identifiant.
    pub id: ContactsRecordId,
    /// Segment d'adresse.
    pub name: String,
    /// `UID`.
    pub uid: String,
    /// `individual`, `group`, `org`, `location`, `device` ou `application`.
    pub kind: String,
    /// Nom affiché, ou vide.
    pub display_name: String,
    /// Organisation.
    pub organization: Option<String>,
    /// Adresses électroniques.
    pub emails: Vec<String>,
    /// Numéro du dernier changement.
    pub seq: i64,
    /// Octets avant chiffrement.
    pub size: i64,
    /// Création.
    pub created_at: ContactsDatetime,
    /// Dernier changement.
    pub modified_at: ContactsDatetime,
}

/// N'écrit ni l'adresse, ni l'`UID`, ni une valeur de la fiche.
impl fmt::Debug for Card {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Card")
            .field("id", &self.id)
            .field("kind", &self.kind)
            .field("seq", &self.seq)
            .field("size", &self.size)
            .finish_non_exhaustive()
    }
}

/// Paramètres de `fn::contacts_card_get_many`.
#[derive(Clone, Default, SurrealValue)]
pub struct CardGetParams {
    /// Carnet.
    pub book: String,
    /// Noms, 1 à 1 000.
    pub names: Vec<String>,
    /// Texte chiffré compris.
    pub content: Option<bool>,
    /// Octets de texte au plus, en tout.
    pub max_bytes: Option<i64>,
    /// Pour la session de l'hôte.
    pub person: Option<PersonRef>,
}

/// Contact demandé par son nom.
#[derive(Clone, SurrealValue)]
pub(crate) struct FoundCard {
    pub(crate) card: Option<Card>,
    pub(crate) content: Option<ContactsBytes>,
    pub(crate) sealed_key: Option<String>,
    /// Vrai si le texte aurait dépassé `max_bytes` ; dernier de la réponse.
    pub(crate) too_long: Option<bool>,
}

/// Résultat de `fn::contacts_card_get_many`.
#[derive(Clone, SurrealValue)]
pub(crate) struct FoundCards {
    pub(crate) epoch: String,
    pub(crate) level: AccessLevel,
    pub(crate) items: Vec<FoundCard>,
}

/// Paramètres de `fn::contacts_card_find`.
#[derive(Clone, SurrealValue)]
pub(crate) struct CardFindParams {
    /// 1 à 500.
    pub(crate) cards: Vec<ContactsRecordId>,
    pub(crate) content: Option<bool>,
    /// Octets de texte au plus, en tout.
    pub(crate) max_bytes: Option<i64>,
    pub(crate) person: Option<PersonRef>,
}

/// Résultat de `fn::contacts_card_find` : autant de places que de fiches demandées, jusqu'à la
/// première trop longue, dans l'ordre demandé.
#[derive(Clone, SurrealValue)]
pub(crate) struct CardTexts {
    pub(crate) items: Vec<PlacedCard>,
}

/// Contact demandé par son identifiant ; sans `book`, inconnu ou interdit.
#[derive(Clone, SurrealValue)]
pub(crate) struct PlacedCard {
    pub(crate) book: Option<ContactsRecordId>,
    pub(crate) card: Option<Card>,
    pub(crate) content: Option<ContactsBytes>,
    pub(crate) sealed_key: Option<String>,
    /// Vrai si le texte aurait dépassé `max_bytes` ; dernier de la réponse.
    pub(crate) too_long: Option<bool>,
}

/// Paramètres de `fn::contacts_card_scan`.
#[derive(Clone, SurrealValue)]
pub(crate) struct CardScanParams {
    /// 1 à 1 000.
    pub(crate) books: Vec<ContactsRecordId>,
    pub(crate) uid: Option<String>,
    pub(crate) after: Option<ScanPlace>,
    pub(crate) limit: Option<i64>,
    /// Octets en clair d'une page ; 2 Mio par défaut et au plus.
    pub(crate) max_bytes: Option<i64>,
    pub(crate) person: Option<PersonRef>,
}

/// Où reprend une page.
#[derive(Clone, SurrealValue)]
pub(crate) struct ScanPlace {
    pub(crate) book: ContactsRecordId,
    pub(crate) seq: i64,
}

/// Résultat de `fn::contacts_card_scan`.
#[derive(Clone, SurrealValue)]
pub(crate) struct CardScan {
    pub(crate) items: Vec<LightCard>,
    pub(crate) next: Option<ScanPlace>,
}

/// Ce qui est en clair d'une fiche. Sans son `seq`, propre à son carnet : d'une fiche lue deux fois,
/// la dernière lecture vaut.
#[derive(Clone, SurrealValue)]
pub(crate) struct LightCard {
    pub(crate) id: ContactsRecordId,
    pub(crate) book: ContactsRecordId,
    pub(crate) uid: String,
    pub(crate) kind: String,
    pub(crate) display_name: String,
    pub(crate) given: Option<String>,
    pub(crate) surname: Option<String>,
    pub(crate) organization: Option<String>,
    pub(crate) emails: Vec<String>,
    pub(crate) members: Vec<String>,
    /// Dates que la fiche dit.
    pub(crate) created: Option<ContactsDatetime>,
    pub(crate) updated: Option<ContactsDatetime>,
    pub(crate) size: i64,
}

/// Paramètres de `fn::contacts_card_list`.
#[derive(Clone, Default, SurrealValue)]
pub struct CardListParams {
    /// Carnet.
    pub book: String,
    /// Dernier nom reçu.
    pub after: Option<String>,
    /// Contacts au plus.
    pub limit: Option<i64>,
    /// Pour la session de l'hôte.
    pub person: Option<PersonRef>,
}

/// Page de contacts, triés par nom.
#[derive(Debug, Clone, SurrealValue)]
pub struct CardPage {
    /// Époque du carnet.
    pub epoch: String,
    /// Niveau de la personne.
    pub level: AccessLevel,
    /// Contacts.
    pub items: Vec<Card>,
    /// Il en reste.
    pub more: bool,
}

/// Paramètres de `fn::contacts_changes`.
#[derive(Clone, Default, SurrealValue)]
pub struct ChangesParams {
    /// Carnet.
    pub book: String,
    /// Époque du jeton.
    pub epoch: Option<String>,
    /// Numéro déjà reçu.
    pub since: Option<i64>,
    /// Borne haute de la première page.
    pub until: Option<i64>,
    /// Première synchronisation : présents seulement.
    pub initial: Option<bool>,
    /// Changements au plus.
    pub limit: Option<i64>,
    /// Pour la session de l'hôte.
    pub person: Option<PersonRef>,
}

/// Changement.
#[derive(Clone, SurrealValue)]
pub struct BookChange {
    /// Segment d'adresse.
    pub name: String,
    /// Numéro.
    pub seq: i64,
    /// Fiche ; absente : supprimé.
    pub card: Option<Card>,
}

/// Résultat de `fn::contacts_changes`.
#[derive(Clone, SurrealValue)]
pub struct BookChanges {
    /// Époque.
    pub epoch: String,
    /// Niveau de la personne.
    pub level: AccessLevel,
    /// Numéro atteint.
    pub seq: i64,
    /// Borne haute, à redonner aux pages suivantes.
    pub until: i64,
    /// Il en reste.
    pub more: bool,
    /// Changements, triés par numéro.
    pub changes: Vec<BookChange>,
}

/// Paramètres de `fn::contacts_card_put`.
#[derive(Clone, SurrealValue)]
pub(crate) struct CardPutParams {
    pub(crate) book: BookPlace,
    pub(crate) name: String,
    pub(crate) card: String,
    pub(crate) uid: String,
    pub(crate) kind: String,
    pub(crate) display_name: String,
    pub(crate) given: Option<String>,
    pub(crate) surname: Option<String>,
    pub(crate) card_created: Option<ContactsDatetime>,
    pub(crate) card_updated: Option<ContactsDatetime>,
    pub(crate) organization: Option<String>,
    pub(crate) emails: Vec<String>,
    pub(crate) members: Vec<String>,
    pub(crate) size: i64,
    pub(crate) content: ContactsBytes,
    pub(crate) sealed_key: String,
    /// La déplace aussi dans ce carnet.
    pub(crate) to_book: Option<BookPlace>,
    /// Un seul `UID` dans les carnets de ce propriétaire que la personne lit.
    pub(crate) unique_uid: Option<bool>,
    pub(crate) expected: Vec<ExpectedEntry>,
    pub(crate) account: Option<AccountSeen>,
}

impl CardPutParams {
    /// Range `text` sous `name` dans `book`.
    pub(crate) fn new(
        book: impl Into<BookPlace>,
        name: String,
        card: &ContactsRecordId,
        text: CardText,
        sealed: SealedText,
    ) -> Self {
        Self {
            book: book.into(),
            name,
            card: card.to_sql(),
            uid: text.uid,
            kind: text.kind.to_string(),
            display_name: text.display_name,
            given: text.given,
            surname: text.surname,
            card_created: text.created,
            card_updated: text.updated,
            organization: text.organization,
            emails: text.emails,
            members: text.members,
            size: i64::try_from(text.text.len()).unwrap_or(i64::MAX),
            content: sealed.content.into(),
            sealed_key: sealed.sealed_key,
            to_book: None,
            unique_uid: None,
            expected: Vec::new(),
            account: None,
        }
    }
}

/// Contact déplacé : son nouvel état.
#[derive(Debug, Clone, SurrealValue)]
pub struct CardWritten {
    /// Rien n'était à cette adresse.
    pub created: bool,
    /// Époque du carnet.
    pub epoch: String,
    /// Numéro.
    pub seq: i64,
}

/// Résultat de `fn::contacts_card_put`.
#[derive(Debug, Clone, SurrealValue)]
pub(crate) struct CardStored {
    pub(crate) created: bool,
    pub(crate) epoch: String,
    pub(crate) seq: i64,
    /// Carnets touchés, chacun avancé d'un numéro.
    pub(crate) books: Vec<BookSeq>,
}

/// Paramètres de `fn::contacts_card_delete`.
#[derive(Clone, SurrealValue)]
pub struct CardDeleteParams {
    /// Carnet.
    pub book: BookPlace,
    /// Contact.
    pub name: String,
    /// États attendus.
    pub expected: Vec<ExpectedEntry>,
    /// Compte, et son état exigé.
    pub account: Option<AccountSeen>,
}

/// Contact supprimé.
#[derive(Debug, Clone, SurrealValue)]
pub struct CardDeleted {
    /// Identifiant.
    pub card: ContactsRecordId,
    /// Son carnet, avancé d'un numéro.
    pub books: Vec<BookSeq>,
}

/// Paramètres de `fn::contacts_card_move`.
#[derive(Clone, SurrealValue)]
pub struct CardMoveParams {
    /// Carnet.
    pub book: String,
    /// Contact.
    pub name: String,
    /// Carnet d'arrivée.
    pub to_book: String,
    /// Nom d'arrivée.
    pub to_name: String,
    /// Remplace ce qui s'y trouve.
    pub overwrite: bool,
    /// États attendus.
    pub expected: Vec<ExpectedEntry>,
}

/// Paramètres de `fn::contacts_complete`.
#[derive(Clone, SurrealValue)]
pub struct CompleteParams {
    /// Débuts de mots, 2 à 100 caractères.
    pub search: String,
    /// Propositions au plus : 1 à 50, 10 par défaut.
    pub limit: Option<i64>,
    /// Au nom de cette personne (session système), annuaire de l'organisation compris.
    pub person: Option<PersonRef>,
}

/// Membre d'un groupe proposé.
#[derive(Clone, SurrealValue)]
pub struct SuggestedMember {
    /// Nom affiché.
    pub display_name: String,
    /// Première adresse électronique.
    pub email: String,
}

/// Destinataire proposé.
#[derive(Clone, SurrealValue)]
pub struct Suggestion {
    /// `contact`, ou `directory` : personne de l'organisation.
    pub source: String,
    /// `individual`, `group`, `org`, `location`, `device` ou `application`.
    pub kind: String,
    /// Nom affiché.
    pub display_name: String,
    /// Organisation d'un contact.
    pub organization: Option<String>,
    /// Adresses électroniques.
    pub emails: Vec<String>,
    /// Contact.
    pub card: Option<ContactsRecordId>,
    /// Groupe : ses membres qui ont une adresse, 500 au plus.
    pub members: Option<Vec<SuggestedMember>>,
    /// Groupe : il a d'autres membres.
    pub more: Option<bool>,
}
