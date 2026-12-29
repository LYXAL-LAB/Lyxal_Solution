// SPDX-License-Identifier: AGPL-3.0-only

//! Paramètres et résultats des fonctions SurrealQL. Une structure qui porte un nom, un `UID` ou un
//! texte ne les écrit pas dans `Debug`.

mod access;
mod collection;
mod object;
mod settings;
mod types;

pub use access::{
    Access, AccessGrantParams, AccessGranted, AccessLevel, AccessListParams, AccessRevokeParams,
    AccessRevoked, SharedCalendar, SharedListParams, SharedSet, SharedSetParams,
};
pub use collection::{
    Calendar, CalendarCreateParams, CalendarDeleteParams, CalendarDeleted, CalendarGetParams,
    CalendarHomeParams, CalendarListParams, CalendarPage, CalendarSummary, CalendarTransferParams,
    CalendarTransferred, CalendarUpdateParams, ExpectedEntry, StoredProperty,
};
pub use object::{
    CalendarChange, CalendarChanges, CalendarObject, ChangesParams, ObjectDeleteParams,
    ObjectDeleted, ObjectGetParams, ObjectListParams, ObjectMoveParams, ObjectPage, ObjectWritten,
    PersonRef,
};
pub(crate) use object::{FoundObject, FoundObjects, ObjectPutParams};
pub use settings::{
    CalendarLimits, CalendarSettings, PurgeParams, PurgeStep, SettingsGetParams, SettingsSetParams,
    SyncResetParams,
};
pub use types::{CalendarBytes, CalendarDatetime, CalendarRecordId};
