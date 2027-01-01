// SPDX-License-Identifier: AGPL-3.0-only

//! Répétitions d'un événement, d'une tâche ou d'une note : occurrences d'une fenêtre
//! ([`expand`]), présence dans une fenêtre ([`overlaps`]), alarmes ([`expand_alarms`]), bornes
//! d'une série ([`series_bounds`]).
//!
//! Une série ancienne n'est pas lue depuis son début : on calcule l'intervalle qui précède la
//! fenêtre, et l'on part de là. Seul `COUNT` oblige à compter depuis le début.
//!
//! Tout calcul prend sur un [`crate::Budget`] commun à la requête. Épuisé, le résultat dit qu'il
//! est incomplet : aucun calcul ne se tait.

mod alarms;
mod bounds;
pub(crate) mod cursor;
mod expand;
pub(crate) mod moment;
pub(crate) mod rule;
pub(crate) mod series;
pub(crate) mod starts;

pub use alarms::{expand_alarms, Alarm, AlarmExpansion};
pub use bounds::{series_bounds, ExactDates, SeriesBounds};
pub use expand::{expand, overlaps, Expansion, Occurrence, Overlap, Window};
pub use moment::ZonedMoment;

pub(crate) use bounds::{outline, Outline};
pub(crate) use expand::{at_origins, expand_available, expand_dated, unaffected};
pub(crate) use moment::{covered, lasting, placed};
