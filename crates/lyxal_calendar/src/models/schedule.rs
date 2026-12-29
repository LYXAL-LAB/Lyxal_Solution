// SPDX-License-Identifier: AGPL-3.0-only

//! Invitations entre collègues. Ces types portent des adresses et des textes chiffrés : aucun n'a
//! `Debug`.

use super::{CalendarBytes, CalendarDatetime, CalendarRecordId, PersonRef};
use lyxal_surreal::SurrealValue;

/// Paramètres de `fn::calendar_schedule_context`.
#[derive(Clone, SurrealValue)]
pub(crate) struct ScheduleContextParams {
    pub(crate) person: PersonRef,
    pub(crate) calendar: Option<String>,
}

/// Au nom de qui un agenda invite.
#[derive(Clone, SurrealValue)]
pub(crate) struct ScheduleContext {
    pub(crate) addresses: Vec<String>,
    pub(crate) timezone: Option<String>,
}

/// Paramètres de `fn::calendar_schedule_people`.
#[derive(Clone, SurrealValue)]
pub(crate) struct SchedulePeopleParams {
    pub(crate) tenant: String,
    pub(crate) addresses: Vec<String>,
}

/// Collègue à qui est une adresse.
#[derive(Clone, SurrealValue)]
pub(crate) struct Colleague {
    pub(crate) address: String,
    pub(crate) identity: CalendarRecordId,
}

/// Message rangé avec l'écriture d'un objet.
#[derive(Clone, SurrealValue)]
pub(crate) struct OutgoingMessage {
    pub(crate) message: String,
    pub(crate) recipient: String,
    pub(crate) method: String,
    pub(crate) sender: String,
    pub(crate) size: i64,
    pub(crate) content: CalendarBytes,
    pub(crate) sealed_key: String,
}

/// Paramètres de `fn::calendar_message_claim`.
#[derive(Clone, SurrealValue)]
pub(crate) struct MessageClaimParams {
    pub(crate) limit: i64,
    pub(crate) lease_seconds: i64,
}

/// Message réservé.
#[derive(Clone, SurrealValue)]
pub(crate) struct ClaimedMessage {
    pub(crate) message: CalendarRecordId,
    pub(crate) tenant: CalendarRecordId,
    pub(crate) sender: String,
    pub(crate) content: CalendarBytes,
    pub(crate) sealed_key: String,
    pub(crate) lease: String,
}

/// Paramètres de `fn::calendar_schedule_open`.
#[derive(Clone, SurrealValue)]
pub(crate) struct ScheduleOpenParams {
    pub(crate) message: String,
    pub(crate) uid: String,
    pub(crate) component: String,
}

/// Où appliquer un message.
#[derive(Clone, SurrealValue)]
pub(crate) struct ScheduleTarget {
    pub(crate) addresses: Vec<String>,
    pub(crate) collection: Option<CalendarRecordId>,
    pub(crate) timezone: Option<String>,
    pub(crate) found: Option<TargetObject>,
}

/// Objet de même `UID` chez le destinataire.
#[derive(Clone, SurrealValue)]
pub(crate) struct TargetObject {
    pub(crate) object: CalendarRecordId,
    pub(crate) seq: i64,
    pub(crate) content: CalendarBytes,
    pub(crate) sealed_key: String,
}

/// Objet écrit par un message.
#[derive(Clone, SurrealValue)]
pub(crate) struct ScheduleWrite {
    pub(crate) collection: String,
    pub(crate) seq: Option<i64>,
    pub(crate) object: String,
    pub(crate) uid: String,
    pub(crate) component: String,
    pub(crate) size: i64,
    pub(crate) starts_at: CalendarDatetime,
    pub(crate) ends_at: CalendarDatetime,
    pub(crate) recurring: bool,
    pub(crate) content: CalendarBytes,
    pub(crate) sealed_key: String,
}

/// Paramètres de `fn::calendar_schedule_apply`.
#[derive(Clone, SurrealValue)]
pub(crate) struct ScheduleApplyParams {
    pub(crate) message: String,
    pub(crate) lease: String,
    pub(crate) write: Option<ScheduleWrite>,
}

/// Résultat de `fn::calendar_schedule_apply`.
#[derive(Clone, SurrealValue)]
pub(crate) struct ScheduleApplied {
    pub(crate) stored: bool,
}

/// Paramètres de `fn::calendar_message_fail`.
#[derive(Clone, SurrealValue)]
pub(crate) struct MessageFailParams {
    pub(crate) message: String,
    pub(crate) lease: String,
    pub(crate) reason: String,
    pub(crate) retry: bool,
}

/// Résultat de `fn::calendar_message_fail`.
#[derive(Clone, SurrealValue)]
pub(crate) struct MessageFailed {
    pub(crate) retry: bool,
}

/// Paramètres de `fn::calendar_inbox_list`.
#[derive(Clone, Default, SurrealValue)]
pub struct InboxListParams {
    /// Dernier nom reçu.
    pub after: Option<String>,
    /// Messages au plus.
    pub limit: Option<i64>,
    /// Pour la session de l'hôte.
    pub person: Option<PersonRef>,
}

/// Message de la boîte d'arrivée.
#[derive(Clone, SurrealValue)]
pub struct InboxEntry {
    /// Segment d'adresse.
    pub name: String,
    /// Taille du texte en clair, en octets.
    pub size: i64,
    /// `REQUEST`, `REPLY` ou `CANCEL`.
    pub method: String,
    /// Arrivée.
    pub created_at: CalendarDatetime,
}

/// Page de la boîte d'arrivée, triée par nom.
#[derive(Clone, SurrealValue)]
pub struct InboxPage {
    /// Messages.
    pub items: Vec<InboxEntry>,
    /// Il en reste.
    pub more: bool,
}

/// Paramètres de `fn::calendar_inbox_get`.
#[derive(Clone, SurrealValue)]
pub(crate) struct InboxGetParams {
    pub(crate) names: Vec<String>,
    pub(crate) max_bytes: i64,
    pub(crate) person: Option<PersonRef>,
}

/// Message de la boîte d'arrivée ; son texte chiffré, s'il tient dans `max_bytes`.
#[derive(Clone, SurrealValue)]
pub(crate) struct InboxMessage {
    pub(crate) message: CalendarRecordId,
    pub(crate) name: String,
    pub(crate) size: i64,
    pub(crate) method: String,
    pub(crate) created_at: CalendarDatetime,
    pub(crate) content: Option<CalendarBytes>,
    pub(crate) sealed_key: Option<String>,
}

/// Paramètres de `fn::calendar_inbox_delete`.
#[derive(Clone, SurrealValue)]
pub struct InboxDeleteParams {
    /// Segment d'adresse.
    pub name: String,
}

/// Résultat de `fn::calendar_inbox_delete`.
#[derive(Debug, Clone, SurrealValue)]
pub struct InboxDeleted {
    /// Toujours vrai : un message absent est un refus.
    pub deleted: bool,
}
