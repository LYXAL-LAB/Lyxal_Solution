// SPDX-License-Identifier: AGPL-3.0-only

//! Lignes et composants sans équivalent JSCalendar, en forme jCal (RFC 7265 §3.3 à §3.6).

use crate::{
    ical::{
        Calendar, Component, ComponentId, DateTime, Duration, Entry, Period, Property, Value,
        ValueType,
    },
    json::jcal_params,
    text::is_token,
};
use jiff::civil::Date;
use serde_json::{json, Map, Value as Json};

/// Ligne en jCal ; `None` si son nom est contraire à la norme.
pub(super) fn property(entry: &Entry) -> Option<Json> {
    let name = entry.name();
    let kind = match entry.param("VALUE").map(str::trim) {
        Some(kind) if is_token(kind) => kind.to_ascii_lowercase(),
        _ if matches!(name, Property::Other(_)) => "unknown".into(),
        _ => name.default_type().as_str().to_ascii_lowercase(),
    };
    is_token(name.as_str()).then_some(())?;
    let others = entry.params().iter().filter(|param| !param.is("VALUE"));
    let mut line = vec![
        name.as_str().to_ascii_lowercase().into(),
        jcal_params(others).into(),
        kind.as_str().into(),
    ];
    let values = entry.values().iter().map(|one| value(&kind, one));
    if name.separator() == Some(';') && values.len() > 1 {
        line.push(values.collect());
    } else {
        line.extend(values);
    }
    Some(line.into())
}

/// Composant entier. La lecture borne sa profondeur.
pub(super) fn component(calendar: &Calendar, id: ComponentId, component: &Component) -> Json {
    let properties: Vec<Json> = component.entries().iter().filter_map(property).collect();
    let children = calendar.children(id);
    let children: Vec<Json> = children
        .map(|(id, one)| self::component(calendar, id, one))
        .collect();
    json!([
        component.kind().as_str().to_ascii_lowercase(),
        properties,
        children
    ])
}

/// Valeur ; illisible, elle reste telle qu'écrite.
fn value(kind: &str, value: &Value) -> Json {
    match value {
        // Type inconnu : la valeur telle qu'écrite, échappement compris (§5).
        Value::Text(_) if kind == "unknown" => {
            let mut raw = String::new();
            match value.write(&mut raw, None) {
                Ok(()) => raw.into(),
                Err(_) => Json::Null,
            }
        }
        Value::Text(text) | Value::Uri(text) | Value::Base64(text) | Value::Raw(text) => {
            text.as_str().into()
        }
        Value::Recur(text) => recur(text).unwrap_or_else(|| text.as_str().into()),
        Value::Date(value) => date(*value).into(),
        Value::DateTime(value) => date_time(value).into(),
        Value::Duration(value) => duration(value).into(),
        Value::Period(period) => match **period {
            Period::Range(from, to) => json!([date_time(&from), date_time(&to)]),
            Period::Lasting(from, length) => json!([date_time(&from), duration(&length)]),
        },
        Value::UtcOffset(seconds) => offset(*seconds).into(),
        Value::Integer(number) => (*number).into(),
        // Un nombre entier s'écrit sans décimale.
        Value::Float(number) if kind == "float" && number.fract() == 0.0 && number.abs() < 1e15 => {
            #[allow(clippy::cast_possible_truncation, reason = "entier de moins de 2^53")]
            let whole = *number as i64;
            whole.into()
        }
        Value::Float(number) => (*number).into(),
        Value::Boolean(flag) => (*flag).into(),
    }
}

fn date(value: Date) -> String {
    format!(
        "{:04}-{:02}-{:02}",
        value.year(),
        value.month(),
        value.day()
    )
}

fn date_time(value: &DateTime) -> String {
    let (day, time) = (value.local.date(), value.local.time());
    format!(
        "{}T{:02}:{:02}:{:02}{}",
        date(day),
        time.hour(),
        time.minute(),
        time.second(),
        if value.utc { "Z" } else { "" }
    )
}

fn duration(value: &Duration) -> String {
    super::dates::nominal_text(value)
}

fn offset(seconds: i32) -> String {
    let (sign, seconds) = (if seconds < 0 { '-' } else { '+' }, seconds.unsigned_abs());
    let text = format!("{sign}{:02}:{:02}", seconds / 3_600, seconds / 60 % 60);
    match seconds % 60 {
        0 => text,
        rest => format!("{text}:{rest:02}"),
    }
}

/// Règle en objet (RFC 7265 §3.6.10) ; `None` si une partie n'a pas de valeur ou se répète.
fn recur(text: &str) -> Option<Json> {
    let mut parts = Map::new();
    for part in text.trim_ascii().split(';').filter(|part| !part.is_empty()) {
        let (name, value) = part.split_once('=')?;
        let name = name.trim_ascii().to_ascii_lowercase();
        let one = |text: &str| match name.as_str() {
            "until" => match Value::read(ValueType::DateTime, text).0 {
                Value::Date(value) => date(value).into(),
                Value::DateTime(value) => date_time(&value).into(),
                _ => Json::from(text),
            },
            _ => text.parse::<i64>().map_or_else(|_| text.into(), Json::from),
        };
        let mut values: Vec<Json> = value
            .split(',')
            .map(|text| one(text.trim_ascii()))
            .collect();
        let value = if values.len() == 1 {
            values.remove(0)
        } else {
            values.into()
        };
        if parts.insert(name, value).is_some() {
            return None;
        }
    }
    Some(parts.into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{ical::parse_calendar, Limits};

    #[test]
    fn every_type_has_its_form() {
        let text = [
            "BEGIN:VCALENDAR",
            "BEGIN:VEVENT",
            "X-A;X-B=1,2:brut\\, gardé",
            "X-C;VALUE=TEXT:lu\\, décodé",
            "X-D;VALUE=INTEGER:3",
            "X-E;VALUE=X-F:a;b",
            "RESOURCES;LANGUAGE=fr:un,deux",
            "GEO:45.5;-93",
            "REQUEST-STATUS:2.0;Succès",
            "EXDATE;TZID=Europe/Paris:20260102T030405,20260103T030405",
            "DTEND;VALUE=DATE:20260102",
            "COMPLETED:20260102T030405Z",
            "FREEBUSY:20260102T030405Z/PT1H,20260102T030405Z/20260103T030405Z",
            "RRULE:FREQ=YEARLY;BYDAY=1MO,TU;INTERVAL=2;UNTIL=20260102",
            "EXRULE:faux",
            "SEQUENCE:zéro",
            "TZOFFSETTO:-013015",
            "END:VEVENT",
            "END:VCALENDAR",
            "",
        ]
        .join("\r\n");
        let calendar = parse_calendar(text.as_bytes(), &Limits::default())
            .unwrap()
            .value;
        let (id, event) = calendar.top_level().next().unwrap();
        assert_eq!(
            component(&calendar, id, event),
            json!(["vevent", [
                ["x-a", {"x-b": ["1", "2"]}, "unknown", "brut\\, gardé"],
                ["x-c", {}, "text", "lu, décodé"],
                ["x-d", {}, "integer", 3],
                ["x-e", {}, "x-f", "a;b"],
                ["resources", {"language": "fr"}, "text", "un", "deux"],
                ["geo", {}, "float", [45.5, -93]],
                ["request-status", {}, "text", ["2.0", "Succès"]],
                ["exdate", {"tzid": "Europe/Paris"}, "date-time",
                    "2026-01-02T03:04:05", "2026-01-03T03:04:05"],
                ["dtend", {}, "date", "2026-01-02"],
                ["completed", {}, "date-time", "2026-01-02T03:04:05Z"],
                ["freebusy", {}, "period", ["2026-01-02T03:04:05Z", "PT1H"],
                    ["2026-01-02T03:04:05Z", "2026-01-03T03:04:05Z"]],
                ["rrule", {}, "recur",
                    {"freq": "YEARLY", "byday": ["1MO", "TU"], "interval": 2, "until": "2026-01-02"}],
                ["exrule", {}, "recur", "faux"],
                ["sequence", {}, "integer", "zéro"],
                ["tzoffsetto", {}, "utc-offset", "-01:30:15"]
            ], []])
        );
    }
}
