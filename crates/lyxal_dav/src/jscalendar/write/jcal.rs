// SPDX-License-Identifier: AGPL-3.0-only

//! Lignes et composants que `iCalendar` donne en jCal (RFC 7265).

use super::render::{param, Kind};
use crate::{
    ical::{Entry, Property, Value, ValueType},
    text::{is_token, Caret, ContentLine},
};
use serde_json::Value as Json;

/// Lignes dont le sens a sa propriété JSCalendar : glissées ici, elles échapperaient aux contrôles
/// de l'appelant, ceux des invitations d'abord.
const EVENT: [&str; 34] = [
    "METHOD",
    "UID",
    "DTSTART",
    "DTEND",
    "DURATION",
    "RECURRENCE-ID",
    "RRULE",
    "EXRULE",
    "RDATE",
    "EXDATE",
    "DESCRIPTION",
    "STYLED-DESCRIPTION",
    "LOCATION",
    "GEO",
    "ATTENDEE",
    "ORGANIZER",
    "SUMMARY",
    "COLOR",
    "STATUS",
    "TRANSP",
    "PRIORITY",
    "SEQUENCE",
    "CREATED",
    "DTSTAMP",
    "LAST-MODIFIED",
    "CLASS",
    "CATEGORIES",
    "CONCEPT",
    "RELATED-TO",
    "CONFERENCE",
    "LINK",
    "URL",
    "SHOW-WITHOUT-TIME",
    "JSPROP",
];
const PERSON: [&str; 10] = [
    "CALENDAR-ADDRESS",
    "SUMMARY",
    "DESCRIPTION",
    "STYLED-DESCRIPTION",
    "LINK",
    "URL",
    "ATTENDEE",
    "ORGANIZER",
    "JSID",
    "JSPROP",
];
const PLACE: [&str; 10] = [
    "NAME",
    "LOCATION-TYPE",
    "COORDINATES",
    "GEO",
    "LINK",
    "URL",
    "ATTENDEE",
    "ORGANIZER",
    "JSID",
    "JSPROP",
];
const ALARM: [&str; 5] = ["TRIGGER", "ACKNOWLEDGED", "RELATED-TO", "JSID", "JSPROP"];
/// Composants qui ont leur propriété JSCalendar.
const COMPONENTS: [&str; 7] = [
    "VCALENDAR",
    "VEVENT",
    "VALARM",
    "VLOCATION",
    "PARTICIPANT",
    "VTIMEZONE",
    "VTODO",
];

/// Nom d'une ligne.
pub(super) fn name(line: &Json) -> &str {
    line.get(0).and_then(Json::as_str).unwrap_or_default()
}

/// Cette ligne a-t-elle une propriété JSCalendar ?
pub(super) fn is_reserved(kind: Kind, line: &Json) -> bool {
    let name = name(line);
    let is = |other: &str| name.eq_ignore_ascii_case(other);
    let value = || {
        line.get(3)
            .and_then(Json::as_str)
            .unwrap_or_default()
            .trim()
    };
    match kind {
        Kind::Event => EVENT.iter().any(|one| is(one)) || is("ATTACH") || is("IMAGE"),
        Kind::Person => PERSON.iter().any(|one| is(one)) || is("ATTACH") || is("IMAGE"),
        Kind::Place => PLACE.iter().any(|one| is(one)) || is("ATTACH") || is("IMAGE"),
        Kind::Alarm => {
            let known = ["DISPLAY", "EMAIL"];
            ALARM.iter().any(|one| is(one))
                || (is("ACTION") && known.iter().any(|one| value().eq_ignore_ascii_case(one)))
        }
    }
}

/// Ligne iCalendar d'une ligne jCal ; `None` si elle ne peut pas s'écrire.
pub(super) fn property(line: &Json) -> Option<Entry> {
    let [Json::String(name), Json::Object(params), Json::String(kind), values @ ..] =
        line.as_array()?.as_slice()
    else {
        return None;
    };
    if !is_token(name) || !is_token(kind) {
        return None;
    }
    let property = Property::parse(&name.to_ascii_uppercase());
    let known = ValueType::parse(kind);
    // Un `GEO` écrit ses deux valeurs dans un tableau.
    let values: Vec<&Json> = match (property.separator(), values) {
        (Some(';'), [Json::Array(all)]) => all.iter().collect(),
        (_, values) => values.iter().collect(),
    };
    let mut values = values.into_iter().map(|one| value(known, one));
    let mut entry = Entry::raw(property.clone(), values.next()??);
    for value in values {
        entry = entry.with_value(value?);
    }
    let implied = match known {
        Some(kind) => kind == property.default_type() && !matches!(property, Property::Other(_)),
        None => kind.eq_ignore_ascii_case("unknown"),
    };
    if !implied {
        entry = entry.with_param(crate::text::Param::new("VALUE", kind.to_ascii_uppercase()));
    }
    for (name, value) in params {
        if !is_token(name) {
            return None;
        }
        entry = entry.with_param(param(name, value));
    }
    Some(entry)
}

fn value(kind: Option<ValueType>, value: &Json) -> Option<Value> {
    let text = match value {
        Json::String(text) => text.clone(),
        Json::Number(number) => number.to_string(),
        Json::Bool(flag) => flag.to_string(),
        // Début et fin, ou début et durée.
        Json::Array(ends) if kind == Some(ValueType::Period) => {
            let ends: Vec<&str> = ends.iter().filter_map(Json::as_str).collect();
            ends.join("/")
        }
        Json::Object(parts) if kind == Some(ValueType::Recur) => {
            let parts: Option<Vec<String>> =
                parts.iter().map(|(name, one)| part(name, one)).collect();
            return Some(Value::Recur(parts?.join(";")));
        }
        _ => return None,
    };
    Some(match kind {
        None => Value::Raw(text),
        Some(ValueType::Text | ValueType::Uid) => Value::Text(text),
        Some(ValueType::Date | ValueType::DateTime | ValueType::Period | ValueType::UtcOffset) => {
            // `2026-01-02T03:04:05Z` devient `20260102T030405Z` ; un signe de décalage reste.
            Value::Raw(compact(&text, kind == Some(ValueType::UtcOffset)))
        }
        Some(kind) => Value::read(kind, &text).0,
    })
}

fn compact(text: &str, offset: bool) -> String {
    let kept = |c: &char| *c != ':' && (offset || *c != '-');
    match text.bytes().any(|byte| byte.is_ascii_digit()) {
        true => text.chars().filter(kept).collect(),
        false => text.into(),
    }
}

fn part(name: &str, value: &Json) -> Option<String> {
    let one = |value: &Json| match value {
        Json::String(text) if name == "until" => Some(compact(text, false)),
        Json::String(text) => Some(text.clone()),
        Json::Number(number) => Some(number.to_string()),
        _ => None,
    };
    let text = match value {
        Json::Array(values) => values
            .iter()
            .map(one)
            .collect::<Option<Vec<_>>>()?
            .join(","),
        value => one(value)?,
    };
    is_token(name).then(|| format!("{}={text}", name.to_ascii_uppercase()))
}

/// Lignes d'un composant jCal ; `None` s'il ne peut pas s'écrire, ou si `checked` et qu'il a sa
/// propriété JSCalendar. La profondeur du JSON reçu est bornée.
pub(super) fn component(component: &Json, checked: bool, out: &mut Vec<ContentLine>) -> Option<()> {
    let [Json::String(name), Json::Array(properties), Json::Array(children)] =
        component.as_array()?.as_slice()
    else {
        return None;
    };
    let name = name.to_ascii_uppercase();
    if !is_token(&name) || (checked && COMPONENTS.contains(&name.as_str())) {
        return None;
    }
    out.push(boundary("BEGIN", &name)?);
    for line in properties {
        out.push(property(line)?.to_line().ok()?);
    }
    for child in children {
        self::component(child, checked, out)?;
    }
    out.push(boundary("END", &name)?);
    Some(())
}

pub(super) fn boundary(word: &str, name: &str) -> Option<ContentLine> {
    ContentLine::compose(word, &[], name, Caret::Encoded).ok()
}
