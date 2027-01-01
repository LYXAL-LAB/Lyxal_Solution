// SPDX-License-Identifier: AGPL-3.0-only

//! Adresses `.ics` secrètes.

use super::{BusyText, CalendarDatetime, CalendarRecordId, PersonRef};
use lyxal_surreal::SurrealValue;

/// Ce qu'une adresse montre.
#[derive(Debug, Clone, Copy, PartialEq, Eq, SurrealValue)]
#[surreal(untagged, rename_all = "lowercase")]
pub enum FeedLevel {
    /// Occupé ou libre.
    Busy,
    /// Titre, dates, lieu, description, statut.
    Details,
}

/// Paramètres de `fn::calendar_feed_create`.
#[derive(Clone, SurrealValue)]
pub(crate) struct FeedCreateParams {
    pub(crate) calendar: String,
    pub(crate) label: String,
    pub(crate) level: String,
    /// Empreinte du jeton.
    pub(crate) digest: String,
    pub(crate) expires_at: Option<CalendarDatetime>,
    pub(crate) person: PersonRef,
}

/// Adresse créée.
#[derive(Debug, Clone, SurrealValue)]
pub struct FeedCreated {
    /// Adresse.
    pub feed: CalendarRecordId,
    /// À quoi elle sert.
    pub label: String,
    /// Ce qu'elle montre.
    pub level: FeedLevel,
    /// Fin choisie.
    pub expires_at: Option<CalendarDatetime>,
}

/// Paramètres de `fn::calendar_feed_list`.
#[derive(Debug, Clone, SurrealValue)]
pub struct FeedListParams {
    /// Agenda.
    pub calendar: String,
}

/// Adresse en cours, vue par qui partage l'agenda.
#[derive(Debug, Clone, SurrealValue)]
pub struct Feed {
    /// Adresse.
    pub feed: CalendarRecordId,
    /// À quoi elle sert.
    pub label: String,
    /// Ce qu'elle montre.
    pub level: FeedLevel,
    /// Fin choisie.
    pub expires_at: Option<CalendarDatetime>,
    /// Jour de la dernière lecture.
    pub last_read_on: Option<CalendarDatetime>,
    /// Création.
    pub created_at: CalendarDatetime,
}

/// Résultat de `fn::calendar_feed_list`.
#[derive(Debug, Clone, SurrealValue)]
pub struct Feeds {
    /// De la plus ancienne à la plus récente.
    pub items: Vec<Feed>,
}

/// Paramètres de `fn::calendar_feed_revoke`.
#[derive(Debug, Clone, SurrealValue)]
pub struct FeedRevokeParams {
    /// Adresse.
    pub feed: String,
}

/// Résultat de `fn::calendar_feed_revoke`.
#[derive(Debug, Clone, SurrealValue)]
pub struct FeedRevoked {
    /// Toujours vrai.
    pub revoked: bool,
}

/// Paramètres de `fn::calendar_feed_audit`.
#[derive(Debug, Clone, SurrealValue)]
pub struct FeedAuditParams {
    /// Organisation.
    pub tenant: String,
    /// Adresses au plus.
    pub limit: i64,
    /// Dernière vue.
    pub after: Option<String>,
}

/// Adresse en cours, vue par l'administrateur.
#[derive(Debug, Clone, SurrealValue)]
pub struct FeedAudited {
    /// Adresse.
    pub feed: CalendarRecordId,
    /// Agenda.
    pub collection: CalendarRecordId,
    /// Son propriétaire.
    pub owner: Option<CalendarRecordId>,
    /// Qui l'a créée.
    pub created_by: CalendarRecordId,
    /// Ce qu'elle montre.
    pub level: FeedLevel,
    /// Fin choisie.
    pub expires_at: Option<CalendarDatetime>,
    /// Jour de la dernière lecture.
    pub last_read_on: Option<CalendarDatetime>,
    /// Création.
    pub created_at: CalendarDatetime,
}

/// Résultat de `fn::calendar_feed_audit`.
#[derive(Debug, Clone, SurrealValue)]
pub struct FeedPage {
    /// Adresses.
    pub items: Vec<FeedAudited>,
    /// Suite ; absente à la fin.
    pub after: Option<CalendarRecordId>,
}

/// Paramètres de `fn::calendar_feed_open`.
#[derive(Clone, SurrealValue)]
pub(crate) struct FeedOpenParams {
    pub(crate) digest: String,
}

/// Adresse ouverte.
#[derive(Clone, SurrealValue)]
pub(crate) struct FeedOpened {
    pub(crate) feed: CalendarRecordId,
    pub(crate) tenant: CalendarRecordId,
    pub(crate) level: FeedLevel,
    /// Nom de l'agenda, au niveau `details` seulement.
    pub(crate) name: Option<String>,
    pub(crate) epoch: String,
    pub(crate) seq: i64,
    /// La fenêtre en dépend.
    pub(crate) day: CalendarDatetime,
}

/// Paramètres de `fn::calendar_feed_window`.
#[derive(Clone, SurrealValue)]
pub(crate) struct FeedWindowParams {
    pub(crate) feed: String,
    pub(crate) limit: i64,
}

/// Événements à montrer.
#[derive(Clone, SurrealValue)]
pub(crate) struct FeedWindow {
    pub(crate) objects: Vec<CalendarRecordId>,
    /// Adresses électroniques du propriétaire.
    pub(crate) addresses: Vec<String>,
    /// Il en manque.
    pub(crate) more: bool,
}

/// Paramètres de `fn::calendar_feed_texts`.
#[derive(Clone, SurrealValue)]
pub(crate) struct FeedTextsParams {
    pub(crate) feed: String,
    pub(crate) objects: Vec<String>,
    pub(crate) max_bytes: i64,
}

/// Page de textes chiffrés.
#[derive(Clone, SurrealValue)]
pub(crate) struct FeedTexts {
    pub(crate) items: Vec<BusyText>,
    /// Objets de tête traités.
    pub(crate) taken: i64,
}
