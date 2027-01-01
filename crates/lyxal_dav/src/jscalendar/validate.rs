// SPDX-License-Identifier: AGPL-3.0-only

//! Types des objets JSCalendar 2.0. Une propriété inconnue est permise.

use crate::json::{types, Kind, Object, Type};
use serde_json::Value;

types! {
    /// Événement.
    EVENT = "Event" ["uid"] {
        "version": Kind::Text, "uid": Kind::Text, "relatedTo": Kind::Named(&RELATION),
        "prodId": Kind::Text, "created": Kind::Matches(is_utc), "updated": Kind::Matches(is_utc),
        "sequence": Kind::Number, "method": Kind::Text, "title": Kind::Text,
        "description": Kind::Text, "descriptionContentType": Kind::Text,
        "showWithoutTime": Kind::Flag, "locations": Kind::Map(&LOCATION),
        "mainLocationId": Kind::Text, "virtualLocations": Kind::Map(&VIRTUAL_LOCATION),
        "links": Kind::Map(&LINK), "locale": Kind::Text, "keywords": Kind::Set,
        "categories": Kind::Set, "color": Kind::Text, "recurrenceId": Kind::Matches(is_local),
        "recurrenceIdTimeZone": Kind::Text, "recurrenceRule": Kind::Is(&RULE),
        "recurrenceOverrides": Kind::Patches(&EVENT, is_overrides), "priority": Kind::Between(i64::MIN, i64::MAX),
        "freeBusyStatus": Kind::Text, "privacy": Kind::Text,
        "organizerCalendarAddress": Kind::Text, "sentBy": Kind::Text,
        "participants": Kind::Map(&PARTICIPANT), "alerts": Kind::Map(&ALERT),
        "start": Kind::Matches(is_local), "timeZone": Kind::Text,
        "duration": Kind::Matches(is_duration), "endTimeZone": Kind::Text, "status": Kind::Text,
        "iCalendar": Kind::Is(&COMPONENT),
    }
    RELATION = "Relation" [] { "relation": Kind::Set }
    /// Lieu.
    LOCATION = "Location" [] {
        "name": Kind::Text, "locationTypes": Kind::Set, "coordinates": Kind::Text,
        "links": Kind::Map(&LINK), "iCalendar": Kind::Is(&COMPONENT),
    }
    VIRTUAL_LOCATION = "VirtualLocation" ["uri"] {
        "name": Kind::Text, "uri": Kind::Text, "features": Kind::Set,
    }
    /// `blobId` remplace `href` pour un contenu rangé ailleurs (JMAP).
    LINK = "Link" [] {
        "href": Kind::Text, "blobId": Kind::Text, "contentType": Kind::Text, "size": Kind::Number,
        "rel": Kind::Text, "display": Kind::Set, "title": Kind::Text,
    }
    /// Participant.
    PARTICIPANT = "Participant" [] {
        "name": Kind::Text, "email": Kind::Text, "description": Kind::Text,
        "descriptionContentType": Kind::Text, "calendarAddress": Kind::Text, "kind": Kind::Text,
        "role": Kind::Text, "isOwner": Kind::Flag, "participationStatus": Kind::Text,
        "expectReply": Kind::Flag, "sentBy": Kind::Text, "delegatedTo": Kind::Set,
        "delegatedFrom": Kind::Set, "memberOf": Kind::Set, "links": Kind::Map(&LINK),
        "iCalendar": Kind::Is(&COMPONENT),
    }
    /// Alarme.
    ALERT = "Alert" ["trigger"] {
        "trigger": Kind::OneOf(trigger_type), "acknowledged": Kind::Matches(is_utc),
        "relatedTo": Kind::Named(&RELATION), "action": Kind::Text, "iCalendar": Kind::Is(&COMPONENT),
    }
    OFFSET = "OffsetTrigger" ["offset"] {
        "offset": Kind::Matches(is_signed_duration), "relativeTo": Kind::Matches(is_edge),
    }
    ABSOLUTE = "AbsoluteTrigger" ["when"] { "when": Kind::Matches(is_utc) }
    RULE = "RecurrenceRule" ["frequency"] {
        "frequency": Kind::Matches(is_frequency), "interval": Kind::Between(1, i64::MAX),
        "rscale": Kind::Text, "skip": Kind::Matches(is_skip), "firstDayOfWeek": Kind::Matches(is_day),
        "byDay": Kind::List(&DAY), "byMonthDay": Kind::Array, "byMonth": Kind::Array,
        "byYearDay": Kind::Array, "byWeekNo": Kind::Array, "byHour": Kind::Array,
        "byMinute": Kind::Array, "bySecond": Kind::Array, "bySetPosition": Kind::Array,
        "count": Kind::Between(1, i64::MAX), "until": Kind::Matches(is_local),
    }
    DAY = "NDay" ["day"] {
        "day": Kind::Matches(is_day), "nthOfPeriod": Kind::Between(-366, 366),
    }
    COMPONENT = "ICalComponent" ["name"] {
        "name": Kind::Text, "properties": Kind::Array, "components": Kind::Array,
        "convertedProperties": Kind::Named(&PROPERTY),
    }
    PROPERTY = "ICalProperty" ["name"] {
        "name": Kind::Text, "valueType": Kind::Text, "parameters": Kind::Object,
    }
}

fn is_edge(text: &str) -> bool {
    matches!(text, "start" | "end")
}

fn is_skip(text: &str) -> bool {
    matches!(text, "omit" | "backward" | "forward")
}

fn is_day(text: &str) -> bool {
    super::rule::DAYS.contains(&text)
}

fn is_frequency(text: &str) -> bool {
    super::rule::FREQUENCIES.contains(&text)
}

/// `LocalDateTime` : `2026-01-31T10:00:00`, sans fraction.
pub(super) fn is_local(text: &str) -> bool {
    let shape = text.len() == 19
        && text.bytes().enumerate().all(|(place, byte)| match place {
            4 | 7 => byte == b'-',
            10 => byte == b'T',
            13 | 16 => byte == b':',
            _ => byte.is_ascii_digit(),
        });
    shape && text.parse::<jiff::civil::DateTime>().is_ok()
}

pub(super) fn is_utc(text: &str) -> bool {
    text.strip_suffix('Z').is_some_and(is_local)
}

fn is_signed_duration(text: &str) -> bool {
    is_duration(text.strip_prefix(['-', '+']).unwrap_or(text))
}

/// `Duration` (§1.5.6) : semaines, jours, puis heures, minutes et secondes sans trou.
fn is_duration(text: &str) -> bool {
    let Some(text) = text.strip_prefix('P') else {
        return false;
    };
    let (date, time) = match text.split_once('T') {
        Some((date, time)) => (date, Some(time)),
        None => (text, None),
    };
    let date = units(date);
    let time = time.map(units);
    matches!(date.as_deref(), Some("" | "W" | "D" | "WD"))
        && match time {
            None => date.as_deref() != Some(""),
            Some(time) => matches!(time.as_deref(), Some("H" | "HM" | "HMS" | "M" | "MS" | "S")),
        }
}

/// Lettres d'une suite de nombres suivis d'une lettre.
fn units(text: &str) -> Option<String> {
    let mut letters = String::new();
    let mut digits = 0;
    for c in text.chars() {
        if c.is_ascii_digit() {
            digits += 1;
        } else {
            letters.push((digits > 0).then_some(c)?);
            digits = 0;
        }
    }
    (digits == 0).then_some(letters)
}

/// Un déclencheur sans type est un décalage ; d'un autre type, il est permis et ne sonne pas.
fn trigger_type(value: &Value) -> Option<&'static Type> {
    match value.get("@type") {
        None => Some(&OFFSET),
        Some(kind) if kind == OFFSET.name => Some(&OFFSET),
        Some(kind) if kind == ABSOLUTE.name => Some(&ABSOLUTE),
        Some(_) => None,
    }
}

fn is_overrides(value: &Value) -> bool {
    let patches = value.as_object();
    let is_patch = |(id, patch): (&String, &Value)| {
        let excluded = patch.get("excluded").is_none_or(|excluded| {
            *excluded == Value::Bool(true)
                && patch.as_object().is_some_and(|patch| patch.len() == 1)
        });
        is_local(id) && patch.is_object() && excluded
    };
    patches.is_some_and(|patches: &Object| patches.iter().all(is_patch))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn durations_follow_the_grammar() {
        for text in ["PT0S", "P1W", "P1W2DT3H4M5S", "PT1H0M5S", "P1DT5M"] {
            assert!(is_duration(text), "{text}");
        }
        for text in [
            "", "P", "PT", "P1DT", "PT1H5S", "P1D2W", "P1Y", "PT1.5S", "-PT1S", "PTH", "PT5",
        ] {
            assert!(!is_duration(text), "{text}");
        }
        assert!(is_signed_duration("-PT1S") && is_signed_duration("+PT1S"));
        assert!(!is_signed_duration("--PT1S"));
    }

    #[test]
    fn dates_have_one_form() {
        assert!(is_local("2024-02-29T23:59:59") && is_utc("2024-02-29T23:59:59Z"));
        for text in [
            "2023-02-29T00:00:00",
            "2024-02-29",
            "2024-02-29T00:00:00.5",
            "2024-02-29T00:00:00Z",
            "éé24-02-29T00:00:0",
        ] {
            assert!(!is_local(text), "{text}");
        }
    }
}
