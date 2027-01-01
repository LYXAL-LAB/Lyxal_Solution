// SPDX-License-Identifier: AGPL-3.0-only

//! JSCalendar et iCalendar (sous-lot 20f).

#[path = "../common/mod.rs"]
mod common;
mod corpus;
mod dates;
mod draft33;
mod elements;
mod extensions;
mod occurrence;
mod random;
mod write;

use common::{calendar, event, paris};
use lyxal_dav::{
    ical::{self, Calendar, Property},
    jscalendar::{EventObject, EventView, FixedDates},
    json::{apply_patch, ConvertError, JsonLimit, JsonLimits, ReadOptions},
    recur::{expand, Window},
    tz::ZoneResolver,
    Budget, DiagnosticKind,
};
use serde_json::{json, Map, Value};
use std::collections::BTreeSet;

type Object = Map<String, Value>;

fn read(calendar: &Calendar) -> Result<(EventView<'_>, Vec<DiagnosticKind>), ConvertError> {
    let zones = ZoneResolver::for_calendar(calendar, &paris());
    let read = EventView::read(
        calendar,
        &zones,
        &mut Budget::default(),
        &ReadOptions::default(),
    )?;
    let kinds = read.diagnostics.iter().map(|one| one.kind).collect();
    Ok((read.value, kinds))
}

fn view(calendar: &Calendar) -> EventView<'_> {
    read(calendar).unwrap().0
}

/// Seul objet d'un agenda.
fn single(calendar: &Calendar) -> EventObject {
    let view = view(calendar);
    assert_eq!(view.objects().len(), 1);
    view.objects()[0].clone()
}

/// Ce que ces lignes disent d'un événement, sans ce que tout événement dit.
fn said(lines: &str) -> Value {
    let mut object = single(&event(lines)).object().clone();
    for name in ["@type", "version", "uid", "prodId", "updated"] {
        assert!(object.remove(name).is_some(), "{name}");
    }
    object.into()
}

/// `iCalendar` d'un composant.
fn kept(name: &str, rest: Value) -> Value {
    let mut kept = rest;
    kept["@type"] = json!("ICalComponent");
    kept["name"] = json!(name);
    kept
}

/// Origine d'une propriété.
fn from(name: &str) -> Value {
    json!({"@type": "ICalProperty", "name": name})
}

/// Occurrences que disent les objets, développées depuis un texte neuf écrit ici d'après eux.
fn rebuilt(view: &EventView) -> Calendar {
    // Deux événements du même `UID` ne partagent pas leurs exceptions : seul le premier en a.
    let mut seen: Vec<Value> = Vec::new();
    let mut events = Vec::new();
    for one in view.objects() {
        let mut object = one.object().clone();
        if !object.contains_key("recurrenceId") {
            let uid = object["uid"].clone();
            let rank = seen.iter().filter(|one| **one == uid).count();
            if rank > 0 {
                object["uid"] = format!("{}-{rank}", uid.as_str().unwrap()).into();
            }
            seen.push(uid);
        }
        events.extend(write(&object));
    }
    match events.is_empty() {
        true => calendar("BEGIN:VTODO\nEND:VTODO"),
        false => calendar(&events.join("\n")),
    }
}

/// Une exception sans date d'origine lisible n'a pas d'occurrence, mais son objet a un début.
fn has_lost_exception(calendar: &Calendar) -> bool {
    calendar.top_level().any(|(_, component)| {
        let origin = component.entry(&Property::RecurrenceId);
        origin.is_some_and(|entry| {
            !matches!(
                entry.values().first(),
                Some(ical::Value::Date(_) | ical::Value::DateTime(_))
            )
        })
    })
}

/// Sans `UID`, chaque événement en reçoit un tiré de ses lignes ; `recur` les prend pour une seule
/// série. Un dépôt les refuse et un import les sépare : le cas n'arrive pas en service.
fn has_nameless_events(calendar: &Calendar) -> bool {
    let nameless = calendar.top_level().filter(|(_, component)| {
        let uid = component.text(&Property::Uid);
        uid.is_none_or(|uid| uid.trim().is_empty())
    });
    nameless.count() > 1
}

fn write(object: &Object) -> Vec<String> {
    let Some(_) = object.get("start") else {
        return Vec::new();
    };
    let mut lines = body(object);
    if let Some(rule) = object.get("recurrenceRule") {
        lines.push(rrule(rule));
    }
    let zone = object.get("timeZone").and_then(Value::as_str);
    let all_day = is_all_day(object);
    let mut exceptions = Vec::new();
    let mut base = object.clone();
    base.remove("recurrenceRule");
    let overrides = base.remove("recurrenceOverrides").unwrap_or_default();
    for (id, patch) in overrides.as_object().into_iter().flatten() {
        let patch = patch.as_object().unwrap();
        if patch.contains_key("excluded") {
            lines.push(date("EXDATE", id, zone, all_day));
        } else if patch.is_empty() {
            lines.push(date("RDATE", id, zone, all_day));
        } else {
            let mut one = base.clone();
            one.insert("start".into(), id.as_str().into());
            apply_patch(&mut one, patch, &JsonLimits::default()).unwrap();
            let mut lines = body(&one);
            lines.push(date("RECURRENCE-ID", id, zone, all_day));
            exceptions.push(wrap(&lines));
        }
    }
    if let Some(id) = object.get("recurrenceId").and_then(Value::as_str) {
        let zone = object.get("recurrenceIdTimeZone").and_then(Value::as_str);
        // Rien ne dit d'une exception seule si sa série est sans heure.
        lines.push(date("RECURRENCE-ID", id, zone, false));
    }
    exceptions.insert(0, wrap(&lines));
    exceptions
}

/// Jour entier ; un affichage sans l'heure n'en fait pas une date sans heure.
fn is_all_day(object: &Object) -> bool {
    let has_times = object.get("recurrenceRule").is_some_and(|rule| {
        let times = ["byHour", "byMinute", "bySecond"];
        times.iter().any(|name| rule.get(name).is_some()) || rule["frequency"] == "hourly"
    });
    let dates = object.get("recurrenceOverrides").and_then(Value::as_object);
    let mut dates = dates.into_iter().flatten();
    object.get("showWithoutTime") == Some(&json!(true))
        && object.get("timeZone").is_none()
        && !has_times
        && dates.all(|(date, _)| date.ends_with("T00:00:00"))
        && object["start"].as_str().unwrap().ends_with("T00:00:00")
}

fn wrap(lines: &[String]) -> String {
    format!("BEGIN:VEVENT\n{}\nEND:VEVENT", lines.join("\n"))
}

fn body(object: &Object) -> Vec<String> {
    let zone = object.get("timeZone").and_then(Value::as_str);
    let start = object["start"].as_str().unwrap();
    let all_day = is_all_day(object);
    let uid = object["uid"]
        .as_str()
        .unwrap()
        .replace(['\n', '\\', ';', ','], "_");
    let mut lines = vec![format!("UID:{uid}"), date("DTSTART", start, zone, all_day)];
    let duration = object.get("duration").and_then(Value::as_str);
    lines.push(format!("DURATION:{}", duration.unwrap_or("PT0S")));
    lines
}

fn date(name: &str, local: &str, zone: Option<&str>, all_day: bool) -> String {
    let compact = local.replace(['-', ':'], "");
    match zone {
        _ if all_day => format!("{name};VALUE=DATE:{}", &compact[..8]),
        Some("Etc/UTC") => format!("{name}:{compact}Z"),
        Some(zone) => format!("{name};TZID={zone}:{compact}"),
        None => format!("{name}:{compact}"),
    }
}

fn rrule(rule: &Value) -> String {
    let mut parts = Vec::new();
    for (name, part) in [
        ("frequency", "FREQ"),
        ("interval", "INTERVAL"),
        ("count", "COUNT"),
        ("until", "UNTIL"),
        ("firstDayOfWeek", "WKST"),
        ("byMonth", "BYMONTH"),
        ("byMonthDay", "BYMONTHDAY"),
        ("byYearDay", "BYYEARDAY"),
        ("byWeekNo", "BYWEEKNO"),
        ("byHour", "BYHOUR"),
        ("byMinute", "BYMINUTE"),
        ("bySecond", "BYSECOND"),
        ("bySetPosition", "BYSETPOS"),
        ("byDay", "BYDAY"),
        ("skip", "SKIP"),
    ] {
        let one = |value: &Value| match value {
            Value::String(text) if name == "until" => text.replace(['-', ':'], ""),
            Value::String(text) => text.to_uppercase(),
            Value::Object(day) => {
                let rank = day
                    .get("nthOfPeriod")
                    .map(Value::to_string)
                    .unwrap_or_default();
                rank + &day["day"].as_str().unwrap().to_uppercase()
            }
            other => other.to_string(),
        };
        match rule.get(name) {
            Some(Value::Array(values)) => {
                let values: Vec<String> = values.iter().map(one).collect();
                parts.push(format!("{part}={}", values.join(",")));
            }
            Some(value) => parts.push(format!("{part}={}", one(value))),
            None => {}
        }
    }
    if rule.get("skip").is_some() {
        parts.push("RSCALE=GREGORIAN".into());
    }
    format!("RRULE:{}", parts.join(";"))
}

/// Débuts et fins trouvés dans une fenêtre ; `None` si le calcul est incomplet.
fn occurrences(calendar: &Calendar, window: &Window) -> Option<BTreeSet<(String, String)>> {
    let zones = ZoneResolver::for_calendar(calendar, &paris());
    let found = expand(calendar, window, &zones, &mut Budget::new(200_000, 3_000));
    found.complete.then(|| {
        let events = found.occurrences.iter().filter(|one| {
            let component = calendar.component(one.component).unwrap();
            *component.kind() == lyxal_dav::ical::ComponentKind::VEvent
        });
        events
            .map(|one| {
                (
                    one.start.timestamp.to_string(),
                    one.end.timestamp.to_string(),
                )
            })
            .collect()
    })
}

/// Ce qui doit tenir pour tout agenda, si bizarre soit-il ; vrai si ses dates ont été comparées.
fn check(calendar: &Calendar) -> bool {
    let text = calendar.source().as_str();
    let (view, _) = match read(calendar) {
        Ok(read) => read,
        Err(ConvertError::TooLarge { .. }) => return false,
        Err(error) => panic!("{error:?}\n{text}"),
    };
    for one in view.objects() {
        let public = serde_json::to_string(&one.public_object()).unwrap();
        assert!(!public.contains("ICalComponent"), "{public}\n{text}");
        // Chaque patch s'applique à l'occurrence qu'il change.
        let mut base = one.object().clone();
        base.remove("recurrenceRule");
        let overrides = base.remove("recurrenceOverrides").unwrap_or_default();
        for (id, patch) in overrides.as_object().into_iter().flatten() {
            let mut patched = base.clone();
            patched.insert("start".into(), id.as_str().into());
            let patch = patch.as_object().unwrap();
            apply_patch(&mut patched, patch, &JsonLimits::default())
                .unwrap_or_else(|error| panic!("{error:?} : {patch:#?}\n{text}"));
        }
    }
    let window = common::window("1990-01-01T00:00:00Z", "2032-01-01T00:00:00Z");
    write::titles(calendar, &view);
    write::copies(calendar, &view, &window);
    occurrence::all(calendar, &view, &window);
    let fixed = view.objects().iter().any(|one| one.fixed_dates().is_some());
    if fixed || has_lost_exception(calendar) || has_nameless_events(calendar) {
        return false;
    }
    let rebuilt = rebuilt(&view);
    let (Some(before), Some(after)) = (
        occurrences(calendar, &window),
        occurrences(&rebuilt, &window),
    ) else {
        return false;
    };
    assert_eq!(
        before,
        after,
        "\n{text}\n{}\n{view:#?}",
        rebuilt.source().as_str()
    );
    true
}
