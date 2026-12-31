// SPDX-License-Identifier: AGPL-3.0-only

//! Objets d'un agenda.

use super::{
    AccessLevel, CalendarBytes, CalendarDatetime, CalendarPlace, CalendarRecordId, ExpectedEntry,
    OutgoingMessage,
};
use lyxal_surreal::SurrealValue;
use std::fmt;

/// Personne au nom de laquelle la session de l'hôte lit, une fois son droit contrôlé.
#[derive(Debug, Clone, SurrealValue)]
pub struct PersonRef {
    /// Personne.
    pub identity: String,
    /// Organisation.
    pub tenant: String,
}

/// Fiche d'un objet.
#[derive(Clone, SurrealValue)]
pub struct CalendarObject {
    /// Identifiant.
    pub object: CalendarRecordId,
    /// Segment d'adresse.
    pub name: String,
    /// `UID`.
    pub uid: String,
    /// `VEVENT`, `VTODO` ou `VJOURNAL`.
    pub component: String,
    /// Numéro du dernier changement.
    pub seq: i64,
    /// Numéro du `Schedule-Tag` ; absent : pas une réunion du propriétaire de l'agenda.
    pub schedule_seq: Option<i64>,
    /// Octets avant chiffrement.
    pub size: i64,
    /// Rien ne commence avant.
    pub starts_at: CalendarDatetime,
    /// Rien ne finit après.
    pub ends_at: CalendarDatetime,
    /// Répétition.
    pub recurring: bool,
    /// Octets de la version que les invités ont, si ce n'est pas celle-ci ; 0 : ils n'en ont pas.
    pub announced: Option<i64>,
    /// Brouillon.
    pub draft: Option<bool>,
    /// `public`, `private` ou `secret`.
    pub privacy: String,
    /// Création.
    pub created_at: CalendarDatetime,
    /// Dernier changement.
    pub modified_at: CalendarDatetime,
}

/// N'écrit ni l'adresse, ni l'`UID`.
impl fmt::Debug for CalendarObject {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("CalendarObject")
            .field("object", &self.object)
            .field("component", &self.component)
            .field("seq", &self.seq)
            .field("size", &self.size)
            .finish_non_exhaustive()
    }
}

/// Paramètres de `fn::calendar_object_get_many`.
#[derive(Clone, Default, SurrealValue)]
pub struct ObjectGetParams {
    /// Agenda.
    pub calendar: String,
    /// Noms, 1 à 1 000.
    pub names: Vec<String>,
    /// Texte chiffré compris.
    pub content: Option<bool>,
    /// Octets de texte au plus, en tout.
    pub max_bytes: Option<i64>,
    /// Pour la session de l'hôte.
    pub person: Option<PersonRef>,
}

/// Texte chiffré et sa clé.
#[derive(Clone, SurrealValue)]
pub(crate) struct SealedBytes {
    pub(crate) content: CalendarBytes,
    pub(crate) sealed_key: String,
}

/// Objet demandé par son nom.
#[derive(Clone, SurrealValue)]
pub(crate) struct FoundObject {
    pub(crate) object: Option<CalendarObject>,
    pub(crate) content: Option<CalendarBytes>,
    pub(crate) sealed_key: Option<String>,
    /// Version que les invités ont, pour qui écrit.
    pub(crate) announced: Option<SealedBytes>,
    /// Vrai si le texte aurait dépassé `max_bytes` ; dernier de la réponse.
    pub(crate) too_long: Option<bool>,
}

/// Résultat de `fn::calendar_object_get_many`.
#[derive(Clone, SurrealValue)]
pub(crate) struct FoundObjects {
    pub(crate) epoch: String,
    pub(crate) level: AccessLevel,
    /// Adresses du propriétaire, avec les textes que lit quelqu'un qui n'écrit pas.
    pub(crate) addresses: Vec<String>,
    pub(crate) items: Vec<FoundObject>,
}

/// Paramètres de `fn::calendar_object_list`.
#[derive(Clone, Default, SurrealValue)]
pub struct ObjectListParams {
    /// Agenda.
    pub calendar: String,
    /// Dernier nom reçu.
    pub after: Option<String>,
    /// Début de la période.
    pub from: Option<CalendarDatetime>,
    /// Fin de la période.
    pub until: Option<CalendarDatetime>,
    /// Composants voulus.
    pub components: Option<Vec<String>>,
    /// Objets au plus.
    pub limit: Option<i64>,
    /// Pour la session de l'hôte.
    pub person: Option<PersonRef>,
}

/// Page d'objets, triés par nom.
#[derive(Debug, Clone, SurrealValue)]
pub struct ObjectPage {
    /// Époque de l'agenda.
    pub epoch: String,
    /// Niveau de la personne.
    pub level: AccessLevel,
    /// Objets.
    pub items: Vec<CalendarObject>,
    /// Il en reste.
    pub more: bool,
}

/// Paramètres de `fn::calendar_changes`.
#[derive(Clone, Default, SurrealValue)]
pub struct ChangesParams {
    /// Agenda.
    pub calendar: String,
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
pub struct CalendarChange {
    /// Segment d'adresse.
    pub name: String,
    /// Numéro.
    pub seq: i64,
    /// Fiche ; absente : supprimé.
    pub object: Option<CalendarObject>,
}

/// Résultat de `fn::calendar_changes`.
#[derive(Clone, SurrealValue)]
pub struct CalendarChanges {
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
    pub changes: Vec<CalendarChange>,
}

/// Contre-propositions qu'une écriture retire.
#[derive(Clone, SurrealValue)]
pub(crate) struct SettledProposals {
    /// Adresses des invités.
    pub(crate) senders: Vec<String>,
    /// Dates d'origine des occurrences changées ; `None` : toute la réunion.
    pub(crate) instances: Option<Vec<CalendarDatetime>>,
}

/// Lu dans le texte par `CalendarText`, à chaque écriture ; jamais supposé.
#[derive(Clone, SurrealValue)]
pub(crate) struct ObjectFacts {
    /// `public`, `private` ou `secret` : la classe la plus restrictive.
    pub(crate) privacy: String,
    /// Dates d'origine reçues sans leur série.
    pub(crate) instances: Vec<String>,
    /// Début et fin de l'unique occurrence, ou vide.
    pub(crate) exact: Vec<CalendarDatetime>,
    pub(crate) created: Option<CalendarDatetime>,
    pub(crate) updated: Option<CalendarDatetime>,
}

/// Ce qu'une personne pose pour elle seule sur l'événement d'un autre.
#[derive(Clone, SurrealValue)]
pub(crate) struct PersonalValues {
    pub(crate) personal: String,
    /// Numéro lu ; absent : elle n'avait rien.
    pub(crate) expected: Option<i64>,
    pub(crate) size: i64,
    pub(crate) content: CalendarBytes,
    pub(crate) sealed_key: String,
}

/// Paramètres de `fn::calendar_object_put`.
#[derive(Clone, SurrealValue)]
pub(crate) struct ObjectPutParams {
    pub(crate) calendar: CalendarPlace,
    pub(crate) name: String,
    pub(crate) object: String,
    pub(crate) uid: String,
    pub(crate) component: String,
    pub(crate) size: i64,
    pub(crate) starts_at: CalendarDatetime,
    pub(crate) ends_at: CalendarDatetime,
    pub(crate) recurring: bool,
    pub(crate) alarm: bool,
    pub(crate) facts: ObjectFacts,
    pub(crate) content: CalendarBytes,
    pub(crate) sealed_key: String,
    pub(crate) expected: Vec<ExpectedEntry>,
    pub(crate) scheduling: bool,
    pub(crate) messages: Vec<OutgoingMessage>,
    pub(crate) settles: Vec<SettledProposals>,
    /// `held` ou `sent`.
    pub(crate) invitations: Option<String>,
    pub(crate) draft: Option<bool>,
    pub(crate) to_calendar: Option<CalendarPlace>,
    pub(crate) unique_uid: bool,
    pub(crate) values: Option<PersonalValues>,
    pub(crate) person: Option<PersonRef>,
}

/// Objet écrit ou déplacé : son nouvel état.
#[derive(Debug, Clone, SurrealValue)]
pub struct ObjectWritten {
    /// Rien n'était à cette adresse.
    pub created: bool,
    /// Époque de l'agenda.
    pub epoch: String,
    /// Numéro.
    pub seq: i64,
    /// Numéro du `Schedule-Tag`, d'une réunion.
    pub schedule_seq: Option<i64>,
}

/// Paramètres de `fn::calendar_object_delete`.
#[derive(Clone, SurrealValue)]
pub(crate) struct ObjectDeleteParams {
    pub(crate) calendar: CalendarPlace,
    pub(crate) name: String,
    pub(crate) expected: Vec<ExpectedEntry>,
    pub(crate) messages: Vec<OutgoingMessage>,
    pub(crate) person: Option<PersonRef>,
}

/// Objet supprimé.
#[derive(Debug, Clone, SurrealValue)]
pub struct ObjectDeleted {
    /// Identifiant.
    pub object: CalendarRecordId,
}

/// Paramètres de `fn::calendar_object_move`.
#[derive(Clone, SurrealValue)]
pub struct ObjectMoveParams {
    /// Agenda.
    pub calendar: String,
    /// Objet.
    pub name: String,
    /// Agenda d'arrivée.
    pub to_calendar: String,
    /// Nom d'arrivée.
    pub to_name: String,
    /// Remplace ce qui s'y trouve.
    pub overwrite: bool,
    /// États attendus.
    pub expected: Vec<ExpectedEntry>,
}
