// SPDX-License-Identifier: AGPL-3.0-only

//! Rappels. Un texte chiffré ou un secret n'est pas écrit par `Debug`.

use super::{AccessLevel, CalendarBytes, CalendarDatetime, CalendarRecordId};
use lyxal_surreal::SurrealValue;
use surrealdb::types::Uuid;

/// Paramètres de `fn::calendar_reminders_set`.
#[derive(Debug, Clone, SurrealValue)]
pub struct RemindersSetParams {
    /// Segment d'adresse de l'agenda.
    pub calendar: String,
    /// Allumer ou éteindre.
    pub enabled: bool,
}

/// Rappels d'un agenda, pour une personne.
#[derive(Debug, Clone, PartialEq, Eq, SurrealValue)]
pub struct RemindersSet {
    /// Segment d'adresse de l'agenda.
    pub calendar: String,
    /// Allumés.
    pub enabled: bool,
}

/// Paramètres de `fn::calendar_alarm_claim`.
#[derive(Clone, SurrealValue)]
pub(crate) struct AlarmClaimParams {
    pub(crate) limit: i64,
    pub(crate) lease_seconds: i64,
}

/// Objets réservés.
#[derive(Clone, SurrealValue)]
pub(crate) struct ClaimedAlarms {
    pub(crate) items: Vec<ClaimedAlarm>,
    /// Lignes vues, endormies comprises.
    pub(crate) waiting: i64,
    pub(crate) next_at: Option<CalendarDatetime>,
}

/// Objet dont une alarme sonne.
#[derive(Clone, SurrealValue)]
pub(crate) struct ClaimedAlarm {
    pub(crate) object: CalendarRecordId,
    pub(crate) tenant: CalendarRecordId,
    pub(crate) generation: i64,
    /// Les alarmes d'avant sont traitées.
    pub(crate) since: CalendarDatetime,
    pub(crate) content: CalendarBytes,
    pub(crate) sealed_key: String,
    pub(crate) timezone: Option<String>,
    /// Celles du propriétaire de l'agenda.
    pub(crate) addresses: Vec<String>,
    pub(crate) people: Vec<RemindedPerson>,
    /// Dernière personne lue, s'il peut en rester.
    pub(crate) more: Option<CalendarRecordId>,
    /// Examen commencé par un nœud arrêté : refait à cet instant.
    pub(crate) pass_at: Option<CalendarDatetime>,
}

/// Paramètres de `fn::calendar_alarm_page`.
#[derive(Clone, SurrealValue)]
pub(crate) struct AlarmPageParams {
    pub(crate) object: String,
    pub(crate) generation: i64,
    pub(crate) served: String,
}

/// Personnes suivantes.
#[derive(Clone, SurrealValue)]
pub(crate) struct AlarmPage {
    pub(crate) people: Vec<RemindedPerson>,
    pub(crate) more: Option<CalendarRecordId>,
}

/// Personne à prévenir.
#[derive(Clone, SurrealValue)]
pub(crate) struct RemindedPerson {
    pub(crate) identity: CalendarRecordId,
    pub(crate) level: AccessLevel,
}

/// Rappel d'une personne.
#[derive(Clone, SurrealValue)]
pub(crate) struct FiredAlarm {
    /// Identifiant de l'événement : le secret y est lié.
    pub(crate) event_id: Uuid,
    pub(crate) identity: String,
    pub(crate) private: bool,
    pub(crate) alarm_id: String,
    pub(crate) occurrence: Option<CalendarDatetime>,
    pub(crate) trigger_at: CalendarDatetime,
    pub(crate) starts_at: Option<CalendarDatetime>,
    pub(crate) all_day: bool,
    pub(crate) timezone: Option<String>,
    pub(crate) expires_at: CalendarDatetime,
    pub(crate) secret: String,
}

/// Paramètres de `fn::calendar_alarm_commit`.
#[derive(Clone, SurrealValue)]
pub(crate) struct AlarmCommitParams {
    pub(crate) object: String,
    pub(crate) generation: i64,
    /// Absent : d'autres personnes suivent.
    pub(crate) until: Option<CalendarDatetime>,
    /// Dernière personne servie, et instant de l'examen : pour qui le reprendrait.
    pub(crate) served: Option<String>,
    pub(crate) pass_at: Option<CalendarDatetime>,
    pub(crate) next_at: Option<CalendarDatetime>,
    pub(crate) fired: Vec<FiredAlarm>,
}

/// Rappels publiés, ou non.
#[derive(Debug, Clone, Default, PartialEq, Eq, SurrealValue)]
pub(crate) struct AlarmCommitted {
    pub(crate) published: i64,
    /// Bornes de la personne dépassées.
    pub(crate) limited: i64,
    /// Droit retiré.
    pub(crate) dropped: i64,
}

/// Paramètres de `fn::calendar_alarm_fail`.
#[derive(Clone, SurrealValue)]
pub(crate) struct AlarmFailParams {
    pub(crate) object: String,
    pub(crate) generation: i64,
}

/// Échec noté.
#[derive(Debug, Clone, SurrealValue)]
pub(crate) struct AlarmFailed {
    pub(crate) attempts: i64,
}
