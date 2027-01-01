// SPDX-License-Identifier: AGPL-3.0-only

//! Agendas.

use super::{AccessLevel, CalendarDatetime, CalendarPlace, CalendarRecordId};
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

/// Événements d'un agenda qui occupent sa personne.
#[derive(Debug, Clone, Copy, PartialEq, Eq, SurrealValue)]
#[surreal(untagged, rename_all = "lowercase")]
pub enum Availability {
    /// Tous.
    All,
    /// Les réunions qu'elle a acceptées, même à titre provisoire.
    Attending,
    /// Aucun.
    None,
}

/// Agenda vu par une personne.
#[derive(Clone, SurrealValue)]
pub struct Calendar {
    /// Identifiant.
    pub collection: CalendarRecordId,
    /// Propriétaire (`None` : personne supprimée).
    pub owner: Option<CalendarRecordId>,
    /// Niveau de la personne.
    pub level: AccessLevel,
    /// Segment de son adresse.
    pub calendar: String,
    /// Nom affiché.
    pub name: String,
    /// Description.
    pub description: Option<String>,
    /// Couleur (`#RRGGBB` ou `#RRGGBBAA`).
    pub color: Option<String>,
    /// Rang.
    pub sort_order: Option<i64>,
    /// Ce qui occupe la personne.
    pub availability: Availability,
    /// Montré.
    pub visible: bool,
    /// Fuseau choisi par la personne pour l'agenda d'un autre.
    pub own_timezone: Option<String>,
    /// Rappels allumés par la personne.
    pub reminders: bool,
    /// Propriétés inconnues.
    pub properties: Vec<StoredProperty>,
    /// Composants acceptés.
    pub components: Vec<String>,
    /// Fuseau IANA.
    pub timezone: Option<String>,
    /// Époque des numéros.
    pub epoch: String,
    /// Dernier numéro.
    pub seq: i64,
    /// Objets.
    pub object_count: i64,
    /// Octets avant chiffrement.
    pub total_size: i64,
    /// Création.
    pub created_at: CalendarDatetime,
    /// Dernier changement.
    pub modified_at: CalendarDatetime,
}

/// État lu, qui doit encore valoir dans la transaction de l'écriture.
#[derive(Clone, Default, SurrealValue)]
pub struct ExpectedEntry {
    /// Agenda.
    pub calendar: CalendarPlace,
    /// Objet ; absent : l'agenda lui-même.
    pub name: Option<String>,
    /// Rien à cette adresse.
    pub absent: Option<bool>,
    /// Numéro.
    pub seq: Option<i64>,
    /// Numéro du `Schedule-Tag`, d'une réunion.
    pub schedule_seq: Option<i64>,
    /// Époque.
    pub epoch: Option<String>,
    /// Date de modification.
    pub modified_at: Option<CalendarDatetime>,
}

/// Paramètres de `fn::calendar_home_open`.
#[derive(Debug, Clone, Default, SurrealValue)]
pub struct CalendarHomeParams {
    /// Langue des erreurs.
    pub language: Option<String>,
}

/// Paramètres de `fn::calendar_collection_get`.
#[derive(Clone, SurrealValue)]
pub struct CalendarGetParams {
    /// Agenda.
    pub calendar: String,
}

/// Paramètres de `fn::calendar_collection_create`.
#[derive(Clone, Default, SurrealValue)]
pub struct CalendarCreateParams {
    /// Segment d'adresse.
    pub calendar: String,
    /// Nom affiché ; absent : l'adresse.
    pub name: Option<String>,
    /// Composants acceptés ; absent : tous.
    pub components: Option<Vec<String>>,
    /// Description.
    pub description: Option<String>,
    /// Couleur.
    pub color: Option<String>,
    /// Rang.
    pub sort_order: Option<i64>,
    /// Ce qui occupe la personne.
    pub availability: Option<Availability>,
    /// Montré.
    pub visible: Option<bool>,
    /// Fuseau IANA.
    pub timezone: Option<String>,
    /// Propriétés inconnues.
    pub properties: Option<Vec<StoredProperty>>,
    /// États attendus.
    pub expected: Vec<ExpectedEntry>,
}

/// Paramètres de `fn::calendar_collection_update` ; un champ absent est gardé.
#[derive(Clone, Default, SurrealValue)]
pub struct CalendarUpdateParams {
    /// Adresse de l'agenda, ou bien `id`.
    pub calendar: Option<String>,
    /// Identifiant : aussi un partage ôté de chez soi, ou jamais ouvert.
    pub id: Option<String>,
    /// Agenda d'un autre : faux l'ôte de chez soi.
    pub subscribed: Option<bool>,
    /// Agenda d'un autre : fuseau de la personne.
    pub own_timezone: Option<String>,
    /// Nom affiché.
    pub name: Option<String>,
    /// Description.
    pub description: Option<String>,
    /// Couleur.
    pub color: Option<String>,
    /// Rang.
    pub sort_order: Option<i64>,
    /// Ce qui occupe la personne.
    pub availability: Option<Availability>,
    /// Montré.
    pub visible: Option<bool>,
    /// Fuseau IANA.
    pub timezone: Option<String>,
    /// Propriétés inconnues : la liste entière.
    pub properties: Option<Vec<StoredProperty>>,
    /// Champs effacés.
    pub clear: Vec<String>,
    /// États attendus.
    pub expected: Vec<ExpectedEntry>,
}

/// Paramètres de `fn::calendar_collection_delete`.
#[derive(Clone, SurrealValue)]
pub struct CalendarDeleteParams {
    /// Agenda.
    pub calendar: String,
    /// Refuser s'il lui reste des objets.
    pub if_empty: bool,
    /// États attendus.
    pub expected: Vec<ExpectedEntry>,
}

/// Agenda supprimé.
#[derive(Debug, Clone, SurrealValue)]
pub struct CalendarDeleted {
    /// Identifiant.
    pub collection: CalendarRecordId,
}

/// Paramètres de `fn::calendar_collection_list` (administrateur).
#[derive(Debug, Clone, Default, SurrealValue)]
pub struct CalendarListParams {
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

/// Agenda vu par l'administrateur : ni nom, ni contenu.
#[derive(Debug, Clone, SurrealValue)]
pub struct CalendarSummary {
    /// Identifiant.
    pub id: CalendarRecordId,
    /// Propriétaire ; absent : compte supprimé.
    pub owner: Option<CalendarRecordId>,
    /// Composants acceptés.
    pub components: Vec<String>,
    /// Objets.
    pub object_count: i64,
    /// Octets avant chiffrement.
    pub total_size: i64,
    /// `active` ou `deleting`.
    pub state: String,
    /// Départ du propriétaire.
    pub departed_at: Option<CalendarDatetime>,
    /// Création.
    pub created_at: CalendarDatetime,
    /// Dernier changement.
    pub updated_at: CalendarDatetime,
}

/// Page de `fn::calendar_collection_list`.
#[derive(Debug, Clone, SurrealValue)]
pub struct CalendarPage {
    /// Agendas.
    pub items: Vec<CalendarSummary>,
    /// Il en reste.
    pub more: bool,
}

/// Paramètres de `fn::calendar_collection_transfer`.
#[derive(Debug, Clone, SurrealValue)]
pub struct CalendarTransferParams {
    /// Agenda.
    pub collection: String,
    /// Nouveau propriétaire.
    pub identity: String,
}

/// Agenda transféré.
#[derive(Debug, Clone, SurrealValue)]
pub struct CalendarTransferred {
    /// Agenda.
    pub collection: CalendarRecordId,
    /// Nouveau propriétaire.
    pub owner: CalendarRecordId,
}

/// N'écrit ni nom, ni description, ni propriété.
impl fmt::Debug for Calendar {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Calendar")
            .field("collection", &self.collection)
            .field("seq", &self.seq)
            .field("object_count", &self.object_count)
            .finish_non_exhaustive()
    }
}
