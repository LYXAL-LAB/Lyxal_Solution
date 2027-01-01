// SPDX-License-Identifier: AGPL-3.0-only

//! Comptes d'une personne et leurs changements, par identifiant.

use super::{AccessLevel, CalendarRecordId, PersonRef};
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
    /// Agendas, par date de création.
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
    /// Description.
    pub description: Option<String>,
    /// Rang d'affichage.
    pub sort_order: Option<i64>,
    /// Faux : ôté de chez soi.
    pub subscribed: bool,
    /// Agenda qui reçoit les invitations de la personne.
    pub default: bool,
    /// Niveau de la personne.
    pub level: AccessLevel,
    /// Époque des numéros.
    pub epoch: String,
    /// Dernier numéro.
    pub seq: i64,
    /// Numéro sous lequel des suppressions sont oubliées.
    pub floor: i64,
    /// Objets.
    pub object_count: i64,
}

/// N'écrit ni le nom, ni l'adresse, ni la description.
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

/// Changements d'un compte.
#[derive(Debug, Clone, SurrealValue)]
pub struct AccountChanges {
    /// Événements arrivés dans le compte.
    pub created: Vec<CalendarRecordId>,
    /// Événements modifiés, renommés ou déplacés dans le compte.
    pub updated: Vec<CalendarRecordId>,
    /// Événements supprimés, sortis du compte ou devenus autre chose.
    pub destroyed: Vec<CalendarRecordId>,
    /// Agendas qui ont avancé.
    pub reached: Vec<CalendarReached>,
    /// Il en reste : rappeler avec les mêmes `base`.
    pub more: bool,
}
