// SPDX-License-Identifier: AGPL-3.0-only

//! iCalendar (RFC 5545 et ses extensions 6868, 7986, 7953, 9073, 9074, 9253).
//!
//! * [`parse_calendar`] et [`parse_calendar_import`] lisent ; le texte reçu reste dans
//!   [`Calendar::source`] ;
//! * [`Calendar::apply`] change les lignes désignées par des [`crate::text::Edit`] ;
//! * [`check_resource`] applique les règles d'une ressource CalDAV, [`split_by_uid`] découpe un
//!   agenda lu, [`CalendarFile`] un fichier avant de le lire, [`CalendarProjection`] rend ce que la base doit ranger ;
//! * [`write_calendar`] n'écrit que ce que le serveur crée lui-même.
//!
//! Une règle de récurrence est ici un texte ([`Value::Recur`]) : [`crate::recur`] l'interprète.

mod address;
mod file;
mod merge;
mod model;
mod names;
mod parse;
mod projection;
mod resource;
mod split;
mod value;
mod write;

pub use file::CalendarFile;
pub use merge::CalendarMerge;
pub(crate) use merge::PRODID;
pub use model::{Calendar, Component, ComponentId, Entry};
pub use names::{Classification, ComponentKind, Property, Status, ValueType};
pub use parse::{parse_calendar, parse_calendar_import};
pub(crate) use projection::classification;
pub use projection::CalendarProjection;
pub use resource::{check_resource, ResourceError, ResourceKind};
pub use split::{split_by_uid, UidGroup};
pub use value::{DateTime, Duration, Period, Value};
pub use write::{write_calendar, ComponentDraft};
