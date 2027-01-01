// SPDX-License-Identifier: AGPL-3.0-only

//! Agendas de Lyxal OS (README du module).
//!
//! Les règles (droits, numéros, limites, suppressions) sont en SurrealQL ; ce crate lit et écrit
//! l'iCalendar, chiffre les textes et répond au moteur DAV de `lyxal_dav` ([`CalendarDav`]).
//!
//! **Deux sessions** : la personne ouvre son agenda et écrit sous la sienne ; les lectures
//! d'objets passent par celle de l'hôte, après ce contrôle, car la base relit sinon les droits de
//! chaque objet.

// Erreurs du SDK dans les signatures : même choix que les autres stores (Clippy 1.98).
#![allow(clippy::result_large_err)]

mod dav;
mod error;
pub mod event;
mod feed;
mod import;
pub mod jmap;
mod maintenance;
pub mod models;
mod module;
mod object;
mod privacy;
mod reminder;
mod schedule;
pub mod search;
mod store;
mod view;
mod writer;

use lyxal_secrets::{FileKeys, SealedTexts};

pub use dav::{CalendarDav, CalendarPerson};
pub use error::CalendarError;
pub use feed::{CalendarFeeds, FeedRequest, FeedText, NewFeed, OpenFeed};
pub use import::{CalendarImports, ImportJob, ImportReport, MAX_IMPORT_BYTES};
pub use maintenance::{CalendarMaintenance, MaintenanceReport};
pub use module::CalendarModule;
pub use reminder::CalendarReminderWorker;
pub use schedule::{
    CalendarScheduleWorker, InvitationMail, MailOutcomeConsumer, ReceivedMailConsumer,
    ScheduleSignal, MAIL_OUTCOME_HANDLER, MAIL_RECEIVED_HANDLER, MAIL_RECEIVED_SUBSCRIPTION,
    MAIL_SUBSCRIPTIONS,
};
pub use store::CalendarStore;

/// Identifiant du module.
pub const MODULE_ID: &str = "lyxal_calendar";

/// Textes chiffrés des agendas, sur les clés « fichiers » du coffre-fort.
pub fn sealed_texts(keys: &FileKeys) -> SealedTexts {
    SealedTexts::new(keys, MODULE_ID, "object")
}
