// SPDX-License-Identifier: AGPL-3.0-only

//! Invitations. Ces types portent des adresses et des textes chiffrés : aucun n'a
//! `Debug`.

use super::{
    AccessLevel, CalendarBytes, CalendarDatetime, CalendarPlace, CalendarRecordId, ObjectFacts,
    PersonRef,
};
use lyxal_surreal::SurrealValue;

/// Paramètres de `fn::calendar_schedule_context`.
#[derive(Clone, SurrealValue)]
pub(crate) struct ScheduleContextParams {
    pub(crate) person: PersonRef,
    pub(crate) calendar: Option<CalendarPlace>,
}

/// Au nom de qui un agenda invite.
#[derive(Clone, SurrealValue)]
pub(crate) struct ScheduleContext {
    pub(crate) addresses: Vec<String>,
    pub(crate) timezone: Option<String>,
    /// Niveau de la personne dans cet agenda.
    pub(crate) level: Option<AccessLevel>,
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
    /// Collègue.
    pub(crate) recipient: Option<String>,
    /// Sinon, empreinte d'un invité d'ailleurs.
    pub(crate) guest: Option<String>,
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
    /// Courrier : au nom de qui il part.
    pub(crate) author: Option<CalendarRecordId>,
    /// Reçu par courrier.
    pub(crate) by_mail: bool,
    /// Courrier : langue du texte.
    pub(crate) locale: Option<String>,
    pub(crate) method: String,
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

/// Objet écrit par le worker.
#[derive(Clone, SurrealValue)]
pub(crate) struct ScheduleWrite {
    pub(crate) collection: String,
    pub(crate) seq: Option<i64>,
    /// Rien que des réponses d'invités : le `Schedule-Tag` reste.
    pub(crate) answers: bool,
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
}

/// Paramètres de `fn::calendar_schedule_apply`.
#[derive(Clone, SurrealValue)]
pub(crate) struct ScheduleApplyParams {
    pub(crate) message: String,
    pub(crate) lease: String,
    pub(crate) write: Option<ScheduleWrite>,
    pub(crate) proposal: Option<ProposalTarget>,
}

/// Réunion que vise une contre-proposition.
#[derive(Clone, SurrealValue)]
pub(crate) struct ProposalTarget {
    pub(crate) object: String,
    pub(crate) seq: i64,
    /// Date d'origine de l'occurrence ; `None` : la réunion entière.
    pub(crate) instance: Option<CalendarDatetime>,
}

/// Paramètres de `fn::calendar_proposal_open`.
#[derive(Clone, SurrealValue)]
pub(crate) struct ProposalOpenParams {
    pub(crate) person: PersonRef,
    pub(crate) uid: String,
}

/// Réunion d'une personne, pour en proposer une autre date ou refuser d'en changer.
#[derive(Clone, SurrealValue)]
pub(crate) struct ProposalMeeting {
    pub(crate) addresses: Vec<String>,
    pub(crate) timezone: Option<String>,
    pub(crate) found: TargetObject,
}

/// Paramètres de `fn::calendar_proposal_send`.
#[derive(Clone, SurrealValue)]
pub(crate) struct ProposalSendParams {
    pub(crate) person: PersonRef,
    pub(crate) object: String,
    pub(crate) seq: i64,
    pub(crate) message: OutgoingMessage,
    /// Refus : adresse de l'invité.
    pub(crate) declined: Option<String>,
    pub(crate) instance: Option<CalendarDatetime>,
}

/// Résultat de `fn::calendar_proposal_send`.
#[derive(Clone, SurrealValue)]
pub(crate) struct ProposalSent {
    pub(crate) queued: bool,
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
    /// Courrier : `SCHEDULE-STATUS` d'un abandon.
    pub(crate) status: Option<String>,
}

/// Résultat de `fn::calendar_message_fail`.
#[derive(Clone, SurrealValue)]
pub(crate) struct MessageFailed {
    pub(crate) retry: bool,
}

/// Paramètres de `fn::calendar_message_sent`.
#[derive(Clone, SurrealValue)]
pub(crate) struct MessageSentParams {
    pub(crate) message: String,
    pub(crate) lease: String,
}

/// Résultat de `fn::calendar_message_sent`.
#[derive(Clone, SurrealValue)]
pub(crate) struct MessageSent {
    pub(crate) sent: bool,
}

/// Paramètres de `fn::calendar_message_outcome`.
#[derive(Clone, SurrealValue)]
pub(crate) struct MessageOutcomeParams {
    pub(crate) message: String,
    pub(crate) status: String,
    pub(crate) reason: String,
}

/// Résultat de `fn::calendar_message_outcome`.
#[derive(Clone, SurrealValue)]
pub(crate) struct MessageOutcome {
    pub(crate) noted: bool,
}

/// Paramètres de `fn::calendar_mail_receive`.
#[derive(Clone, SurrealValue)]
pub(crate) struct MailReceiveParams {
    pub(crate) account: String,
    pub(crate) uid: String,
    pub(crate) message: ReceivedMessage,
}

/// Message d'agenda reçu par courrier, chiffré.
#[derive(Clone, SurrealValue)]
pub(crate) struct ReceivedMessage {
    pub(crate) message: String,
    pub(crate) method: String,
    pub(crate) sender: String,
    pub(crate) size: i64,
    pub(crate) content: CalendarBytes,
    pub(crate) sealed_key: String,
}

/// Résultat de `fn::calendar_mail_receive`.
#[derive(Clone, SurrealValue)]
pub(crate) struct MailReceived {
    pub(crate) outcome: String,
}

/// Paramètres de `fn::calendar_status_open`.
#[derive(Clone, SurrealValue)]
pub(crate) struct StatusOpenParams {
    pub(crate) limit: i64,
}

/// Réunion où noter des échecs.
#[derive(Clone, SurrealValue)]
pub(crate) struct FailedMeeting {
    pub(crate) object: CalendarRecordId,
    pub(crate) tenant: CalendarRecordId,
    pub(crate) collection: CalendarRecordId,
    pub(crate) seq: i64,
    pub(crate) content: CalendarBytes,
    pub(crate) sealed_key: String,
    pub(crate) messages: Vec<FailedMessage>,
}

/// Courrier non parvenu.
#[derive(Clone, SurrealValue)]
pub(crate) struct FailedMessage {
    pub(crate) message: CalendarRecordId,
    pub(crate) guest: String,
    pub(crate) method: String,
    pub(crate) status: String,
}

/// Paramètres de `fn::calendar_status_apply`.
#[derive(Clone, SurrealValue)]
pub(crate) struct StatusApplyParams {
    pub(crate) messages: Vec<String>,
    pub(crate) write: Option<ScheduleWrite>,
}

/// Résultat de `fn::calendar_status_apply`.
#[derive(Clone, SurrealValue)]
pub(crate) struct StatusApplied {
    pub(crate) stored: bool,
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

/// Paramètres de `fn::calendar_inbox_settings`.
#[derive(Clone, SurrealValue)]
pub(crate) struct InboxSettingsParams {
    pub(crate) content: bool,
}

/// Réglages de la boîte d'arrivée.
#[derive(Clone, SurrealValue)]
pub(crate) struct InboxSettings {
    pub(crate) inbox: Option<CalendarRecordId>,
    /// Agenda qui reçoit les invitations.
    pub(crate) calendar: Option<String>,
    pub(crate) availability: Option<InboxHours>,
}

/// Heures de travail chiffrées.
#[derive(Clone, SurrealValue)]
pub(crate) struct InboxHours {
    pub(crate) content: CalendarBytes,
    pub(crate) sealed_key: String,
}

/// Paramètres de `fn::calendar_inbox_settings_set`.
#[derive(Clone, Default, SurrealValue)]
pub(crate) struct InboxSettingsSetParams {
    pub(crate) calendar: Option<String>,
    pub(crate) availability: Option<InboxHoursDraft>,
    pub(crate) clear: Vec<String>,
}

/// Heures de travail à ranger ; `inbox` : la fiche à laquelle la clé du texte est liée.
#[derive(Clone, SurrealValue)]
pub(crate) struct InboxHoursDraft {
    pub(crate) inbox: String,
    pub(crate) size: i64,
    pub(crate) content: CalendarBytes,
    pub(crate) sealed_key: String,
}

/// Résultat de `fn::calendar_inbox_settings_set`.
#[derive(Clone, SurrealValue)]
pub(crate) struct InboxSettingsWritten {
    pub(crate) inbox: Option<CalendarRecordId>,
}

/// Paramètres de `fn::calendar_busy_people`.
#[derive(Clone, SurrealValue)]
pub(crate) struct BusyPeopleParams {
    pub(crate) person: PersonRef,
    pub(crate) addresses: Vec<String>,
}

/// Collègues qui se laissent interroger.
#[derive(Clone, SurrealValue)]
pub(crate) struct BusyPeople {
    pub(crate) addresses: Vec<Colleague>,
    pub(crate) people: Vec<BusyColleague>,
}

/// L'un d'eux et ses agendas qui comptent.
#[derive(Clone, SurrealValue)]
pub(crate) struct BusyColleague {
    pub(crate) identity: CalendarRecordId,
    pub(crate) addresses: Vec<String>,
    pub(crate) calendars: Vec<BusyAgenda>,
    /// Fiche de ses heures de travail.
    pub(crate) availability: Option<CalendarRecordId>,
}

/// Agenda d'un collègue.
#[derive(Clone, SurrealValue)]
pub(crate) struct BusyAgenda {
    pub(crate) calendar: CalendarRecordId,
    pub(crate) timezone: Option<String>,
    /// N'y comptent que les réunions acceptées, même à titre provisoire.
    pub(crate) attending: bool,
}

/// Paramètres de `fn::calendar_busy_availability`.
#[derive(Clone, SurrealValue)]
pub(crate) struct BusyAvailabilityParams {
    pub(crate) availability: String,
}

/// Heures de travail chiffrées ; vide : retirées depuis.
#[derive(Clone, SurrealValue)]
pub(crate) struct BusyAvailability {
    pub(crate) inbox: Option<CalendarRecordId>,
    pub(crate) content: Option<CalendarBytes>,
    pub(crate) sealed_key: Option<String>,
}

/// Paramètres de `fn::calendar_busy_texts`.
#[derive(Clone, SurrealValue)]
pub(crate) struct BusyTextsParams {
    pub(crate) calendar: String,
    pub(crate) from: CalendarDatetime,
    pub(crate) until: CalendarDatetime,
    pub(crate) after: Option<String>,
    pub(crate) max_bytes: i64,
}

/// Page de textes chiffrés.
#[derive(Clone, SurrealValue)]
pub(crate) struct BusyTexts {
    pub(crate) items: Vec<BusyText>,
    pub(crate) next: Option<String>,
}

/// Texte chiffré d'un événement.
#[derive(Clone, SurrealValue)]
pub(crate) struct BusyText {
    pub(crate) object: CalendarRecordId,
    pub(crate) content: CalendarBytes,
    pub(crate) sealed_key: String,
}
