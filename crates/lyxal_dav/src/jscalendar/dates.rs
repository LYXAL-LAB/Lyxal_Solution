// SPDX-License-Identifier: AGPL-3.0-only

//! Dates, fuseaux et durées dits en JSCalendar.

use crate::{
    civil,
    ical::{Duration, Entry, Value},
    recur::moment::{Context, Moment},
    tz::Zone,
};
use std::fmt::Write as _;

pub(super) const UTC: &str = "Etc/UTC";

/// Date à dire : heure locale et fuseau.
pub(super) struct Shown {
    pub local: String,
    /// `None` : heure flottante.
    pub zone: Option<String>,
    /// Faux si le fuseau n'a pas de nom IANA : l'instant est alors dit en UTC.
    pub named: bool,
}

/// Date à dire ; `unknown` si son `TZID` ne nomme aucun fuseau connu.
pub(super) fn show(moment: &Moment, unknown: bool) -> Shown {
    if moment.is_floating() && !unknown {
        return Shown {
            local: local_text(moment.local),
            zone: None,
            named: true,
        };
    }
    match zone_name(&moment.zone).filter(|_| !unknown) {
        Some(zone) => Shown {
            local: local_text(moment.local),
            zone: Some(zone),
            named: true,
        },
        None => Shown {
            local: local_text(moment.at),
            zone: Some(UTC.into()),
            named: false,
        },
    }
}

/// Le fuseau de cette date, déjà lue, est-il inconnu ?
pub(super) fn is_unknown(context: &Context<'_, '_>, entry: &Entry) -> bool {
    let local = matches!(entry.values().first(), Some(Value::DateTime(value)) if !value.utc);
    local && context.is_unknown_zone(entry)
}

/// Nom IANA d'un fuseau.
pub(super) fn zone_name(zone: &Zone) -> Option<String> {
    match zone {
        Zone::Utc => Some(UTC.into()),
        Zone::Iana(zone) => zone.iana_name().map(str::to_string),
        // `Etc/GMT-2` est en avance de deux heures sur UTC.
        Zone::Fixed(offset) => {
            let hours = i64::from(offset.seconds()) / civil::HOUR;
            let whole = i64::from(offset.seconds()) % civil::HOUR == 0;
            (whole && (-12..=14).contains(&hours)).then(|| match hours {
                0 => UTC.into(),
                hours => format!("Etc/GMT{:+}", -hours),
            })
        }
        Zone::Floating | Zone::Custom(_) => None,
    }
}

/// `LocalDateTime`.
pub(super) fn local_text(seconds: i64) -> String {
    let date = civil::date_time(seconds);
    format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}",
        date.year().max(0),
        date.month(),
        date.day(),
        date.hour(),
        date.minute(),
        date.second()
    )
}

/// `UTCDateTime`.
pub(super) fn utc_text(seconds: i64) -> String {
    local_text(seconds) + "Z"
}

/// Durée en temps écoulé.
pub(super) fn exact_text(seconds: i64) -> String {
    let mut text = String::from("P");
    write_time(&mut text, seconds / 3_600, seconds / 60 % 60, seconds % 60);
    text
}

/// Durée telle qu'écrite, dans la forme de JSCalendar ; un signe pour un retard ou une avance.
pub(super) fn nominal_text(value: &Duration) -> String {
    let mut text = String::from(if value.negative { "-P" } else { "P" });
    let empty = text.len();
    for (count, unit) in [(value.weeks, 'W'), (value.days, 'D')] {
        if count > 0 {
            let _ = write!(text, "{count}{unit}");
        }
    }
    let (hours, minutes, seconds) = (value.hours, value.minutes, value.seconds);
    if text.len() == empty || hours + minutes.min(1) + seconds.min(1) > 0 {
        write_time(&mut text, hours.into(), minutes.into(), seconds.into());
    }
    text
}

/// Heures, minutes et secondes, sans trou : `PT1H0M30S`.
fn write_time(text: &mut String, hours: i64, minutes: i64, seconds: i64) {
    text.push('T');
    if hours > 0 {
        let _ = write!(text, "{hours}H");
    }
    if minutes > 0 || (hours > 0 && seconds > 0) {
        let _ = write!(text, "{minutes}M");
    }
    if seconds > 0 || (hours == 0 && minutes == 0) {
        let _ = write!(text, "{seconds}S");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn durations_have_no_gap() {
        for (seconds, text) in [
            (0, "PT0S"),
            (3_600, "PT1H"),
            (3_630, "PT1H0M30S"),
            (90, "PT1M30S"),
            (97_200, "PT27H"),
        ] {
            assert_eq!(exact_text(seconds), text);
        }
        let nominal = |negative, weeks, days, hours, minutes, seconds| {
            nominal_text(&Duration {
                negative,
                weeks,
                days,
                hours,
                minutes,
                seconds,
            })
        };
        assert_eq!(nominal(true, 0, 0, 0, 15, 0), "-PT15M");
        assert_eq!(nominal(false, 1, 2, 0, 0, 0), "P1W2D");
        assert_eq!(nominal(false, 0, 1, 1, 0, 5), "P1DT1H0M5S");
        assert_eq!(nominal(false, 0, 0, 0, 0, 0), "PT0S");
    }

    #[test]
    fn fixed_offsets_have_a_name_when_they_are_whole_hours() {
        let fixed = |minutes: i32| {
            zone_name(&Zone::Fixed(
                jiff::tz::Offset::from_seconds(minutes * 60).unwrap(),
            ))
        };
        assert_eq!(fixed(120).as_deref(), Some("Etc/GMT-2"));
        assert_eq!(fixed(-300).as_deref(), Some("Etc/GMT+5"));
        assert_eq!(fixed(0).as_deref(), Some(UTC));
        assert_eq!(fixed(330), None);
        assert_eq!(fixed(15 * 60), None);
        for name in ["Etc/GMT-14", "Etc/GMT+12"] {
            assert!(Zone::iana(name).is_some());
        }
    }
}
