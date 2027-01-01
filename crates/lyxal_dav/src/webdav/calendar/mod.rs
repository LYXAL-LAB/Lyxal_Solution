// SPDX-License-Identifier: AGPL-3.0-only

//! Recherche dans un agenda et texte rendu (RFC 4791 §7.8, §9.6 et §9.7) : lecture de la requête,
//! filtre jugé sur le texte d'un objet, `calendar-data`.
//!
//! Tout est synchrone et prend sur le [`crate::Budget`] de la requête. Épuisé, une recherche garde
//! l'objet et une expansion est refusée : rien ne manque en silence.

mod availability;
mod busy;
mod data;
mod filter;
mod query;
mod question;

pub use availability::{valid_availability, MAX_AVAILABILITY};
pub use busy::{occupies, Occupied};
pub(super) use busy::{BusyAnswer, BusyError, BusyTimes};
pub(super) use data::Rendered;
pub(super) use query::closed_period;
pub use query::{CalendarData, CalendarFilter, CalendarQuery, CalendarScope, TimeRange};
pub(super) use question::{BusyQuestion, Posted};
