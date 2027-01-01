// SPDX-License-Identifier: AGPL-3.0-only

//! Dates et règle d'un événement, écrites en iCalendar.

use super::{
    elements::{duration, text},
    render::Result,
};
use crate::{
    civil::{self, DAY},
    ical::{DateTime, Entry, Property, Value},
    jscalendar::rule::{DAYS, FREQUENCIES},
    json::{ConvertError, Object},
    recur::moment::Length,
    text::Param,
    tz::Zone,
};
use serde_json::Value as Json;

/// Propriétés JSCalendar qui font les dates d'une occurrence.
pub(super) const DATES: [&str; 5] = [
    "start",
    "duration",
    "timeZone",
    "endTimeZone",
    "showWithoutTime",
];

/// Heure locale, en secondes.
pub(in crate::jscalendar) fn local(text: &str) -> Option<i64> {
    let local: jiff::civil::DateTime = text.parse().ok()?;
    Some(civil::seconds(local))
}

fn is_midnight(local: i64) -> bool {
    local.rem_euclid(DAY) == 0
}

/// Jours et secondes d'une durée.
pub(in crate::jscalendar) fn length(text: &str) -> Option<(i64, i64)> {
    match duration(text)? {
        Value::Duration(value) => match Length::signed(&value) {
            Length::Nominal { days, seconds } => Some((days, seconds)),
            Length::Exact(seconds) => Some((0, seconds)),
        },
        _ => None,
    }
}

/// Forme d'une date.
#[derive(Clone, PartialEq)]
pub(super) struct Form {
    /// Jour sans heure.
    pub date: bool,
    /// `None` : heure flottante, ou UTC.
    pub tzid: Option<String>,
    pub zone: Zone,
}

impl Form {
    /// Forme des dates écrites avec une ligne existante.
    pub fn of_line(entry: &Entry, zone: Zone) -> Self {
        Self {
            date: matches!(entry.values().first(), Some(Value::Date(_))),
            tzid: entry.param("TZID").map(str::to_string),
            zone,
        }
    }

    pub fn value(&self, local: i64) -> Value {
        let local = civil::date_time(local);
        if self.date {
            Value::Date(local.date())
        } else {
            let utc = self.zone == Zone::Utc && self.tzid.is_none();
            Value::DateTime(DateTime { local, utc })
        }
    }

    pub fn entry(&self, property: Property, local: i64) -> Entry {
        let entry = Entry::new(property, self.value(local));
        match &self.tzid {
            Some(tzid) if !self.date => entry.with_param(Param::new("TZID", tzid.as_str())),
            _ => entry,
        }
    }
}

/// Fuseau de ce nom ; `kept` : `TZID` qui le dit déjà.
pub(super) fn zone(name: &str, kept: Option<&str>, property: &str) -> Result<Form> {
    // `Etc/UTC` s'écrit en `Z`.
    let zone = match name.trim().eq_ignore_ascii_case("Etc/UTC") {
        true => Some(Zone::Utc),
        false => Zone::iana(name),
    };
    let zone = zone.ok_or_else(|| ConvertError::unwritable(property))?;
    let tzid = match (&zone, kept) {
        (_, Some(kept)) => Some(kept.to_string()),
        (Zone::Iana(zone), None) => zone.iana_name().map(str::to_string),
        _ => None,
    };
    Ok(Form {
        date: false,
        tzid,
        zone,
    })
}

/// Forme de l'événement : jour entier s'il n'a ni fuseau ni heure et si `may_be_date`.
pub(super) fn form(object: &Object, kept: Option<&str>, may_be_date: bool) -> Result<Form> {
    let mut form = match text(object, "timeZone") {
        Some(name) => zone(name, kept, "timeZone")?,
        None => Form {
            date: false,
            tzid: None,
            zone: Zone::Floating,
        },
    };
    let days = text(object, "duration").is_none_or(|text| {
        let length = length(text);
        length.is_some_and(|(_, seconds)| seconds == 0)
    });
    let start = text(object, "start").and_then(local);
    form.date = may_be_date
        && object.get("showWithoutTime") == Some(&Json::Bool(true))
        && form.zone == Zone::Floating
        && !object.contains_key("endTimeZone")
        && days
        && start.is_some_and(is_midnight);
    Ok(form)
}

/// Fin écrite aujourd'hui.
#[derive(Default)]
pub(super) struct End<'e> {
    /// `DTEND` ou `DURATION`.
    pub property: Option<Property>,
    /// `TZID` à garder.
    pub tzid: Option<&'e str>,
}

/// Fin de l'occurrence, en secondes : instant, ou heure locale si elle est flottante.
fn end(object: &Object, zone: &Zone) -> Option<i64> {
    let start = text(object, "start").and_then(local)?;
    let (days, seconds) = length(text(object, "duration").unwrap_or("PT0S"))?;
    let clock = zone
        .local(zone.instant(start))
        .checked_add(days.checked_mul(DAY)?)?;
    zone.instant(clock).checked_add(seconds)
}

/// `DTEND` ou `DURATION`.
pub(super) fn end_line(object: &Object, form: &Form, old: &End<'_>) -> Result<Option<Entry>> {
    let end_zone = text(object, "endTimeZone");
    let refused = || ConvertError::unwritable("duration");
    let written = text(object, "duration").unwrap_or("P0D");
    let (days, seconds) = length(written).ok_or_else(refused)?;
    if (days, seconds) == (0, 0) {
        if end_zone.is_some() {
            return Err(ConvertError::unwritable("endTimeZone"));
        }
        // Sans fin écrite, un jour entier dure un jour.
        let value = duration("P0D").filter(|_| form.date || object.contains_key("duration"));
        return Ok(value.map(|value| Entry::new(Property::Duration, value)));
    }
    let last = end(object, &form.zone).ok_or_else(refused)?;
    if let Some(name) = end_zone {
        let other = zone(name, old.tzid, "endTimeZone")?;
        let local = other.zone.local(last);
        return if other.zone.instant(local) == last {
            Ok(Some(other.entry(Property::Dtend, local)))
        } else {
            Err(ConvertError::unwritable("endTimeZone"))
        };
    }
    let local = form.zone.local(last);
    let exact = form.date || days == 0;
    // Une heure qui a lieu deux fois ne désigne que la première.
    let dated =
        old.property != Some(Property::Duration) && exact && form.zone.instant(local) == last;
    if dated {
        return Ok(Some(form.entry(Property::Dtend, local)));
    }
    let value = duration(written).ok_or_else(refused)?;
    Ok(Some(Entry::new(Property::Duration, value)))
}

/// Une règle qui ne donne que des jours entiers.
pub(super) fn has_whole_days(rule: &Object) -> bool {
    let times = ["byHour", "byMinute", "bySecond"];
    let daily = ["yearly", "monthly", "weekly", "daily"];
    !times.iter().any(|name| rule.contains_key(*name))
        && text(rule, "frequency").is_some_and(|text| daily.contains(&text))
}

pub(super) const RULE: &str = "recurrenceRule";

/// `RRULE` d'une règle qui commence à cette heure locale.
pub(super) fn rule(rule: &Object, start: i64, form: &Form) -> Result<Entry> {
    // Une heure de fin sautée au printemps est aussi l'instant d'une heure plus tardive, qui
    // n'est plus de la série.
    if let Some(last) = text(rule, "until").and_then(local) {
        let is_skipped = form.zone.local(form.zone.instant(last)) != last;
        let is_before = has_whole_days(rule) && start.rem_euclid(DAY) <= last.rem_euclid(DAY);
        if is_skipped && !is_before {
            return Err(ConvertError::unwritable(RULE));
        }
    }
    let text = rule_text(rule, form).ok_or_else(|| ConvertError::unwritable(RULE))?;
    Ok(Entry::new(Property::Rrule, Value::Recur(text)))
}

fn rule_text(rule: &Object, form: &Form) -> Option<String> {
    let frequency = text(rule, "frequency").filter(|text| FREQUENCIES.contains(text))?;
    let mut parts = vec![format!("FREQ={}", frequency.to_ascii_uppercase())];
    for (name, value) in rule {
        let part = match name.as_str() {
            "@type" | "frequency" => continue,
            "rscale" => {
                value
                    .as_str()?
                    .eq_ignore_ascii_case("gregorian")
                    .then_some(())?;
                continue;
            }
            "skip" => match value.as_str()? {
                "omit" => continue,
                skip => format!("RSCALE=GREGORIAN;SKIP={}", skip.to_ascii_uppercase()),
            },
            "interval" => format!("INTERVAL={}", value.as_u64()?),
            "count" => format!("COUNT={}", value.as_u64()?),
            "until" => {
                let last = local(value.as_str()?)?;
                let mut text = String::new();
                let value = match form.zone {
                    Zone::Floating => form.value(last),
                    _ => Value::DateTime(DateTime {
                        local: civil::date_time(form.zone.instant(last)),
                        utc: true,
                    }),
                };
                value.write(&mut text, None).ok()?;
                format!("UNTIL={text}")
            }
            "firstDayOfWeek" => format!("WKST={}", day(value)?),
            "byDay" => {
                let days = value.as_array()?.iter();
                let days: Option<Vec<String>> = days
                    .map(|one| {
                        let rank = match one.get("nthOfPeriod") {
                            Some(rank) => rank.as_i64()?.to_string(),
                            None => String::new(),
                        };
                        Some(rank + &day(one.get("day")?)?)
                    })
                    .collect();
                format!("BYDAY={}", days?.join(","))
            }
            "byMonth" => {
                // Les mois bissextiles (`5L`) sont ceux d'autres calendriers.
                let months = value.as_array()?.iter();
                let months: Option<Vec<String>> = months
                    .map(|month| Some(month.as_str()?.parse::<u8>().ok()?.to_string()))
                    .collect();
                format!("BYMONTH={}", months?.join(","))
            }
            name => {
                let part = match name {
                    "byMonthDay" => "BYMONTHDAY",
                    "byYearDay" => "BYYEARDAY",
                    "byWeekNo" => "BYWEEKNO",
                    "byHour" => "BYHOUR",
                    "byMinute" => "BYMINUTE",
                    "bySecond" => "BYSECOND",
                    "bySetPosition" => "BYSETPOS",
                    _ => return None,
                };
                let numbers = value.as_array()?.iter();
                let numbers: Option<Vec<String>> =
                    numbers.map(|one| Some(one.as_i64()?.to_string())).collect();
                format!("{part}={}", numbers?.join(","))
            }
        };
        if !part.ends_with('=') {
            parts.push(part);
        }
    }
    Some(parts.join(";"))
}

fn day(value: &Json) -> Option<String> {
    let day = value.as_str().filter(|day| DAYS.contains(day))?;
    Some(day.to_ascii_uppercase())
}

pub(super) fn floating() -> Form {
    Form {
        date: false,
        tzid: None,
        zone: Zone::Floating,
    }
}
