// SPDX-License-Identifier: AGPL-3.0-only

//! Identifiants : la clé d'une fiche, et pour l'une de ses dates `<clé>_20250305T090000`, sa date
//! d'origine. Rien n'en est rangé.

use super::unreadable;
use crate::models::{CalendarRecordId, EventRef};
use lyxal_dav::jscalendar::RecurrenceKey;
use lyxal_jmap::{error::MethodError, types::Id};
use surrealdb::types::RecordIdKey;

/// Clé d'une fiche, d'un agenda ou d'une personne.
pub(super) fn key(record: &CalendarRecordId) -> Result<Id, MethodError> {
    let id = match &record.key {
        RecordIdKey::String(key) => Id::new(key.as_str()),
        _ => None,
    };
    id.ok_or_else(|| unreadable("clé"))
}

/// Événement, ou l'une de ses dates.
pub(super) fn event_id(
    object: &CalendarRecordId,
    instance: Option<RecurrenceKey>,
) -> Result<Id, MethodError> {
    let object = key(object)?;
    match instance {
        None => Ok(object),
        Some(instance) => {
            let id = Id::new(format!("{object}_{instance}"));
            id.ok_or_else(|| unreadable("clé"))
        }
    }
}

pub(super) fn changed_id(event: &EventRef) -> Result<Id, MethodError> {
    let instance = event.instance.as_ref().map(|instance| instance.parse());
    let instance = instance.transpose().map_err(|_| unreadable("date"))?;
    event_id(&event.id, instance)
}

/// Fiche et date que nomme un identifiant ; `None` : il ne peut être à nous.
pub(super) fn named(id: &Id) -> Option<(CalendarRecordId, Option<RecurrenceKey>)> {
    let (object, instance) = match id.as_str().split_once('_') {
        Some((object, instance)) => (object, Some(instance.parse().ok()?)),
        None => (id.as_str(), None),
    };
    let object = (!object.is_empty()).then(|| CalendarRecordId::new("calendar_object", object));
    Some((object?, instance))
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;

    #[test]
    fn an_identifier_names_an_event_or_one_of_its_dates() {
        for text in ["o1", "o1_20250305T090000"] {
            let (object, instance) = named(&Id::new(text).unwrap()).unwrap();
            assert_eq!(event_id(&object, instance).unwrap().as_str(), text);
        }
        for wrong in [
            "_20250305T090000",
            "o1_",
            "o1_x",
            "o1_20250305",
            "o1_20250230T090000",
            "o1_20250305T090000_20250305T090000",
        ] {
            assert!(named(&Id::new(wrong).unwrap()).is_none(), "{wrong}");
        }
    }
}
