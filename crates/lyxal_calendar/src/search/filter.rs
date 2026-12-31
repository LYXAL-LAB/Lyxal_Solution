// SPDX-License-Identifier: AGPL-3.0-only

//! Conditions d'une recherche, jugées sur ce qui est en clair ou sur le texte ouvert.

use crate::{
    models::{CalendarRecordId, EventRow},
    object::timestamp,
};
use jiff::Timestamp;
use lyxal_dav::{
    json::Object,
    query::{fold, Filter, Words},
};
use serde_json::Value;
use std::fmt;

/// Filtre d'une recherche.
pub type EventFilter = Filter<EventCondition>;

/// Condition d'une recherche (§5.11.1 de `draft-ietf-jmap-calendars`).
#[derive(Clone)]
pub enum EventCondition {
    /// Dans cet agenda.
    Calendar(CalendarRecordId),
    /// Finit après cet instant.
    After(Timestamp),
    /// Commence avant cet instant.
    Before(Timestamp),
    /// Cet `uid` exactement.
    Uid(String),
    /// Mots cherchés.
    Matches(EventField, Words),
}

/// N'écrit pas ce qui est cherché.
impl fmt::Debug for EventCondition {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Calendar(_) => "Calendar",
            Self::After(_) => "After",
            Self::Before(_) => "Before",
            Self::Uid(_) => "Uid",
            Self::Matches(field, _) => return write!(f, "Matches({field:?})"),
        })
    }
}

/// Où des mots sont cherchés.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EventField {
    /// Tout ce que l'événement dit à une personne.
    Any,
    /// Titre.
    Title,
    /// Description.
    Description,
    /// Nom d'un lieu.
    Location,
    /// Nom ou adresse d'un organisateur (`isOwner`).
    Owner,
    /// Nom ou adresse d'un participant.
    Participant,
}

/// Début et fin.
pub(super) type Dates = (Timestamp, Timestamp);

/// Dates exactes d'un événement, connues sans son texte.
pub(super) fn exact(row: &EventRow) -> Option<Dates> {
    match row.exact.as_deref()? {
        [start, end] => Some((timestamp(start)?, timestamp(end)?)),
        _ => None,
    }
}

impl EventCondition {
    /// Réponse sans ouvrir le texte ; `None` si lui seul peut trancher.
    pub(super) fn judge(&self, row: &EventRow) -> Option<bool> {
        match self {
            Self::Calendar(calendar) => Some(row.collection == *calendar),
            Self::Uid(uid) => Some(row.uid == *uid),
            Self::After(_) | Self::Before(_) => match exact(row) {
                Some(dates) => self.dated(dates),
                // Des bornes trop larges ne disent que non
                None => {
                    let bounds = (timestamp(&row.starts_at)?, timestamp(&row.ends_at)?);
                    self.dated(bounds).filter(|found| !found)
                }
            },
            Self::Matches(_, words) => words.is_empty().then_some(true),
        }
    }

    /// Réponse d'une condition de date.
    pub(super) fn dated(&self, (start, end): Dates) -> Option<bool> {
        match self {
            Self::After(at) => Some(end > *at),
            Self::Before(at) => Some(start < *at),
            _ => None,
        }
    }
}

/// Textes d'un champ, pliés.
pub(super) fn texts(field: EventField, object: &Object) -> Vec<String> {
    let mut found = Texts(Vec::new());
    match field {
        EventField::Title => found.text(object, "title"),
        EventField::Description => found.text(object, "description"),
        EventField::Location => found.each(object, "locations", &["name"]),
        EventField::Owner => found.people(object, true),
        EventField::Participant => found.people(object, false),
        EventField::Any => {
            found.text(object, "title");
            found.text(object, "description");
            for places in ["locations", "virtualLocations"] {
                found.each(object, places, &["name", "description"]);
            }
            found.each(object, "links", &["title"]);
            found.people(object, false);
            for words in ["keywords", "categories"] {
                let words = object.get(words).and_then(Value::as_object);
                let words = words.into_iter().flat_map(|words| words.keys());
                found.0.extend(words.map(|word| fold(word)));
            }
        }
    }
    found.0
}

struct Texts(Vec<String>);

impl Texts {
    fn text(&mut self, object: &Object, name: &str) {
        self.0
            .extend(object.get(name).and_then(Value::as_str).map(fold));
    }

    fn each(&mut self, object: &Object, collection: &str, names: &[&str]) {
        for one in elements(object, collection) {
            for name in names {
                self.text(one, name);
            }
        }
    }

    fn people(&mut self, object: &Object, owners: bool) {
        for one in elements(object, "participants") {
            if owners && one.get("isOwner") != Some(&Value::Bool(true)) {
                continue;
            }
            for name in ["name", "email"] {
                self.text(one, name);
            }
            let uri = one.get("calendarAddress").and_then(Value::as_str);
            let address = uri.map(|uri| fold(uri.strip_prefix("mailto:").unwrap_or(uri)));
            self.0.extend(address);
        }
    }
}

fn elements<'o>(object: &'o Object, collection: &str) -> impl Iterator<Item = &'o Object> {
    let elements = object.get(collection).and_then(Value::as_object);
    let elements = elements.into_iter().flat_map(|all| all.values());
    elements.filter_map(Value::as_object)
}
