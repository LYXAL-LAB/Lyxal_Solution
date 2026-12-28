// SPDX-License-Identifier: AGPL-3.0-only

//! Fuseaux : recherche d'un `TZID` ([`ZoneResolver`]), interprétation des `VTIMEZONE` propres à un
//! fichier, écriture d'un `VTIMEZONE` ([`time_zone_component`]).
//!
//! La base IANA est embarquée avec `jiff` : aucun fichier du système n'est lu, et l'horloge ne
//! l'est jamais.

mod custom;
mod names;
mod resolve;
mod write;
mod zone;

pub use custom::CustomZone;
pub(crate) use resolve::offset_differs;
pub use resolve::{calendar_zone, ZoneMatch, ZoneOrigin, ZoneResolver};
pub use write::time_zone_component;
pub use zone::Zone;
