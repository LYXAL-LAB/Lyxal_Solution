// SPDX-License-Identifier: AGPL-3.0-only

//! Grammaire de WebDAV : en-têtes, corps des requêtes et réponses `207` (RFC 4918, 3253, 3744, 5689,
//! 6578, 8144, 9110 pour les `ETag`).
//!
//! Une requête devient un type, une réponse devient du texte.
//!
//! * [`DavHeaders::read`] : `Depth`, `Destination`, `Overwrite`, `If`, `If-Match`,
//!   `If-None-Match`, `If-Schedule-Tag-Match`, `Prefer` et `Brief` d'une requête, en une fois ;
//! * [`parse_propfind`], [`parse_proppatch`], [`parse_mkcol`], [`parse_report`] : corps des
//!   requêtes. Éléments et attributs inconnus ignorés, ordre libre (RFC 4918 §17) ; élément
//!   obligatoire absent, répété ou en trop : refus ;
//! * [`Multistatus`] : réponse `207` écrite au fur et à mesure, retirée par morceaux ;
//! * [`ResourcePath`] : adresse décodée, comparée segment par segment ;
//! * [`DavEngine`] : exécute une requête sur un magasin ([`DavStore`]). Les agendas et les contacts
//!   n'écrivent que ce magasin.
//!
//! Les filtres de CalDAV et de CardDAV arrivent avec leurs lots (16 et 19).

mod addressbook;
mod calendar;
mod condition;
mod date;
mod engine;
mod error;
mod etag;
mod grammar;
mod headers;
mod path;
mod report;
mod request;
mod response;
mod stored;

pub use addressbook::{AddressbookQuery, CardData, CardFilter};
pub use calendar::{
    occupies, valid_availability, CalendarData, CalendarFilter, CalendarQuery, CalendarScope,
    Occupied, TimeRange, MAX_AVAILABILITY,
};
pub use condition::{IfHeader, IfState};
pub use engine::{
    BusyCalendar, BusyPage, BusyPerson, Collection, Content, ContentRead, DavBody, DavCall,
    DavContext, DavEngine, DavFailure, DavKind, DavListing, DavMemory, DavMethod, DavProperty,
    DavReply, DavResource, DavStore, ExpectedState, MemberPage, NewCollection, Object, Privilege,
    PropertyRefusal, PropertyValue, Proposed, Relocation, RelocationMode, ResourceState, Rights,
    Stored, SyncChange, SyncPage, WriteRefusal, METHODS,
};
pub use error::{DavHeader, DavLimit, DavRequestError};
pub use etag::{ETag, ETagCondition, ETagOutcome};
pub use grammar::{DavLimits, PropertyDetail, RequestedProperty};
pub use headers::{DavHeaders, Depth, Prefer, ReturnPreference};
pub use path::{PathError, ResourcePath};
pub use report::{
    parse_report, ExpandedProperty, Multiget, PrincipalMatch, PrincipalSearch, PropertySearch,
    Report, SyncCollection, SyncLevel,
};
pub use request::{
    parse_mkcalendar, parse_mkcol, parse_propfind, parse_proppatch, PropertyChange, PropertyQuery,
};
pub use response::{
    property_statuses, CardCondition, DavCondition, DavStatus, Multistatus, PropertyStatuses,
    ResponseWriter,
};
pub use stored::{read_stored_name, read_stored_value, stored_name, stored_value, StoreToken};
