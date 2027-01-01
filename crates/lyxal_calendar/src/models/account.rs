// SPDX-License-Identifier: AGPL-3.0-only

//! Comptes d'une personne et leurs changements, par identifiant.

use super::{
    AccessLevel, Availability, CalendarBytes, CalendarDatetime, CalendarObject, CalendarRecordId,
    PersonRef, PersonalValues, SealedBytes, StoredProperty,
};
use lyxal_surreal::SurrealValue;
use std::fmt;

/// Paramètres de `fn::calendar_account_list`.
#[derive(Debug, Clone, Default, SurrealValue)]
pub struct AccountListParams {
    /// Pour la session de l'hôte.
    pub person: Option<PersonRef>,
}

/// Compte : les agendas d'un même propriétaire que la personne lit.
#[derive(Clone, SurrealValue)]
pub struct Account {
    /// Propriétaire (`None` : personne supprimée).
    pub owner: Option<CalendarRecordId>,
    /// Son nom affiché ; rendu à la session de l'hôte seulement.
    pub name: Option<String>,
    /// Dernier numéro des valeurs personnelles de la personne.
    pub personal_seq: i64,
    /// Agendas qui acceptent des événements, par date de création.
    pub calendars: Vec<AccountCalendar>,
}

/// N'écrit pas le nom.
impl fmt::Debug for Account {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Account")
            .field("owner", &self.owner)
            .field("calendars", &self.calendars)
            .finish_non_exhaustive()
    }
}

/// Agenda d'un compte.
#[derive(Clone, SurrealValue)]
pub struct AccountCalendar {
    /// Identifiant.
    pub id: CalendarRecordId,
    /// Segment de son adresse ; absent : partage jamais ouvert.
    pub calendar: Option<String>,
    /// Nom affiché.
    pub name: String,
    /// Couleur (`#RRGGBB` ou `#RRGGBBAA`).
    pub color: Option<String>,
    /// Rang d'affichage.
    pub sort_order: Option<i64>,
    /// Faux : ôté de chez soi.
    pub subscribed: bool,
    /// Agenda qui reçoit les invitations de la personne.
    pub default: bool,
    /// Montré.
    pub visible: bool,
    /// Fuseau IANA de la personne, sinon de l'agenda.
    pub timezone: Option<String>,
    /// Ce qui l'occupe ; rien dans l'agenda d'un autre.
    pub availability: Availability,
    /// Empreinte de ce que rend [`CalendarDetails`].
    pub details: String,
    /// Niveau de la personne.
    pub level: AccessLevel,
    /// Époque des numéros.
    pub epoch: String,
    /// Dernier numéro.
    pub seq: i64,
    /// Numéro sous lequel des suppressions sont oubliées.
    pub floor: i64,
}

/// Paramètres de `fn::calendar_account_details`.
#[derive(Debug, Clone, SurrealValue)]
pub struct AccountDetailsParams {
    /// Agendas, 50 au plus.
    pub calendars: Vec<CalendarRecordId>,
    /// Pour la session de l'hôte.
    pub person: Option<PersonRef>,
}

/// Ce qu'un agenda a de long, lu à la demande. `Debug` ne l'écrit pas.
#[derive(Clone, SurrealValue)]
pub struct CalendarDetails {
    /// Agenda.
    pub id: CalendarRecordId,
    /// Description.
    pub description: Option<String>,
    /// Alarmes par défaut, telles que reçues.
    pub alarms: Vec<StoredProperty>,
}

impl fmt::Debug for CalendarDetails {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("CalendarDetails")
            .field("id", &self.id)
            .finish_non_exhaustive()
    }
}

/// N'écrit ni le nom, ni l'adresse.
impl fmt::Debug for AccountCalendar {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AccountCalendar")
            .field("id", &self.id)
            .field("level", &self.level)
            .field("seq", &self.seq)
            .field("floor", &self.floor)
            .finish_non_exhaustive()
    }
}

/// Ce qu'un client a reçu d'un agenda.
#[derive(Debug, Clone, SurrealValue)]
pub struct CalendarMark {
    /// Agenda.
    pub id: CalendarRecordId,
    /// Numéro reçu.
    pub since: i64,
    /// Numéro au début de la suite de pages ; égal à `since` hors d'une suite, 0 pour un agenda neuf.
    pub base: i64,
}

/// Paramètres de `fn::calendar_account_changes`.
#[derive(Debug, Clone, Default, SurrealValue)]
pub struct AccountChangesParams {
    /// Agendas déjà reçus, 1 000 au plus.
    pub calendars: Vec<CalendarMark>,
    /// Agendas dont rien n'a été reçu. Avec `calendars` : tous ceux du compte.
    pub initial: Vec<CalendarRecordId>,
    /// Numéro reçu des valeurs personnelles ; absent : non demandées.
    pub personal: Option<i64>,
    /// Lignes lues au plus : 1 à 5 000, 500 par défaut.
    pub limit: Option<i64>,
    /// Pour la session de l'hôte.
    pub person: Option<PersonRef>,
}

/// Numéro atteint dans un agenda.
#[derive(Debug, Clone, SurrealValue)]
pub struct CalendarReached {
    /// Agenda.
    pub id: CalendarRecordId,
    /// Prochain `since`.
    pub seq: i64,
}

/// Événement JMAP.
#[derive(Debug, Clone, PartialEq, Eq, Hash, SurrealValue)]
pub struct EventRef {
    /// Fiche.
    pub id: CalendarRecordId,
    /// Date d'origine, si elle a été reçue sans sa série (`20250305T090000`).
    pub instance: Option<String>,
}

/// Changements d'un compte.
#[derive(Debug, Clone, SurrealValue)]
pub struct AccountChanges {
    /// Événements arrivés dans le compte.
    pub created: Vec<EventRef>,
    /// Événements modifiés, renommés ou déplacés dans le compte.
    pub updated: Vec<EventRef>,
    /// Événements supprimés, sortis du compte ou devenus autre chose.
    pub destroyed: Vec<EventRef>,
    /// Agendas qui ont avancé.
    pub reached: Vec<CalendarReached>,
    /// Numéro atteint des valeurs personnelles.
    pub personal: i64,
    /// Il en reste : rappeler avec les mêmes `base`.
    pub more: bool,
}

/// Reprise d'un parcours.
#[derive(Debug, Clone, SurrealValue)]
pub struct ScanMark {
    /// Agenda.
    pub calendar: CalendarRecordId,
    /// Numéro déjà rendu.
    pub seq: i64,
}

/// Paramètres de `fn::calendar_object_scan`.
#[derive(Clone, Default, SurrealValue)]
pub struct ObjectScanParams {
    /// Agendas, 1 à 1 000.
    pub calendars: Vec<CalendarRecordId>,
    /// Début de la période.
    pub from: Option<CalendarDatetime>,
    /// Fin de la période.
    pub until: Option<CalendarDatetime>,
    /// Seulement ceux qui portent cet `UID`.
    pub uid: Option<String>,
    /// `next` de la page d'avant.
    pub after: Option<ScanMark>,
    /// Événements au plus : 5 000, valeur par défaut.
    pub limit: Option<i64>,
    /// Octets en clair d'une page au plus : 2 Mio, valeur par défaut.
    pub max_bytes: Option<i64>,
    /// Pour la session de l'hôte.
    pub person: Option<PersonRef>,
}

/// Événement sans son texte.
#[derive(Clone, SurrealValue)]
pub struct EventRow {
    /// Identifiant.
    pub id: CalendarRecordId,
    /// Agenda.
    pub collection: CalendarRecordId,
    /// `UID`.
    pub uid: String,
    /// Rien ne commence avant.
    pub starts_at: CalendarDatetime,
    /// Rien ne finit après.
    pub ends_at: CalendarDatetime,
    /// Répétition.
    pub recurring: bool,
    /// Début et fin exacts ; absent : le texte seul les dit.
    pub exact: Option<Vec<CalendarDatetime>>,
    /// Dates reçues sans leur série.
    pub instances: Option<Vec<String>>,
    /// `public`, `private` ou `secret`.
    pub privacy: String,
    /// Création dite par le texte.
    pub event_created: Option<CalendarDatetime>,
    /// Modification dite par le texte.
    pub event_updated: Option<CalendarDatetime>,
    /// Octets avant chiffrement.
    pub size: i64,
    /// Numéro du dernier changement.
    pub seq: i64,
}

/// N'écrit pas l'`UID`.
impl fmt::Debug for EventRow {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("EventRow")
            .field("id", &self.id)
            .field("seq", &self.seq)
            .field("size", &self.size)
            .finish_non_exhaustive()
    }
}

/// Page de `fn::calendar_object_scan`.
#[derive(Debug, Clone, SurrealValue)]
pub struct EventPage {
    /// Événements.
    pub items: Vec<EventRow>,
    /// Suite ; absente : fini.
    pub next: Option<ScanMark>,
}

/// Paramètres de `fn::calendar_object_find`.
#[derive(Clone, SurrealValue)]
pub(crate) struct EventFindParams {
    /// Objets, 1 à 500.
    pub(crate) objects: Vec<CalendarRecordId>,
    /// Texte chiffré compris.
    pub(crate) content: bool,
    /// Octets de texte au plus, en tout.
    pub(crate) max_bytes: Option<i64>,
    pub(crate) person: Option<PersonRef>,
}

/// Agenda d'un objet trouvé.
#[derive(Clone, SurrealValue)]
pub(crate) struct FoundCalendar {
    pub(crate) id: CalendarRecordId,
    pub(crate) level: AccessLevel,
    /// Adresses du propriétaire, avec les textes d'un agenda d'autrui.
    pub(crate) addresses: Vec<String>,
}

/// Valeurs personnelles rangées.
#[derive(Clone, SurrealValue)]
pub(crate) struct FoundPersonal {
    pub(crate) id: CalendarRecordId,
    pub(crate) seq: i64,
    pub(crate) content: CalendarBytes,
    pub(crate) sealed_key: String,
}

/// Paramètres de `fn::calendar_personal_set`.
#[derive(Clone, SurrealValue)]
pub(crate) struct PersonalSetParams {
    pub(crate) object: String,
    pub(crate) values: PersonalValues,
    pub(crate) person: Option<PersonRef>,
}

/// Valeurs personnelles écrites.
#[derive(Debug, Clone, SurrealValue)]
pub(crate) struct PersonalWritten {
    pub(crate) seq: i64,
}

/// Objet demandé par son identifiant ; sans agenda : inconnu, interdit ou secret.
#[derive(Clone, SurrealValue)]
pub(crate) struct FoundEvent {
    pub(crate) collection: Option<CalendarRecordId>,
    pub(crate) object: Option<CalendarObject>,
    pub(crate) content: Option<CalendarBytes>,
    pub(crate) sealed_key: Option<String>,
    /// Version que les invités ont, pour qui écrit.
    pub(crate) announced: Option<SealedBytes>,
    /// Ce que la personne a posé sur l'événement d'un autre.
    pub(crate) personal: Option<FoundPersonal>,
    /// Vrai si le texte aurait dépassé `max_bytes` ; dernier de la réponse.
    pub(crate) too_long: Option<bool>,
}

/// Résultat de `fn::calendar_object_find`.
#[derive(Clone, SurrealValue)]
pub(crate) struct FoundEvents {
    pub(crate) calendars: Vec<FoundCalendar>,
    pub(crate) items: Vec<FoundEvent>,
}
