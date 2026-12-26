// SPDX-License-Identifier: AGPL-3.0-only

//! Outils des essais de fuseaux et de récurrences.
#![allow(dead_code, reason = "chaque fichier d'essai emploie les siens")]

use jiff::{civil, tz::TimeZoneDatabase, Timestamp};
use lyxal_dav::{
    ical::{parse_calendar, Calendar},
    recur::{expand, Expansion, Window, ZonedMoment},
    tz::{Zone, ZoneResolver},
    Budget, DiagnosticKind, Limits,
};

/// Agenda fait de ces composants ; les lignes sont séparées par `\n`.
pub fn calendar(body: &str) -> Calendar {
    let text = format!(
        "BEGIN:VCALENDAR\nVERSION:2.0\nPRODID:-//Lyxal//Essai//FR\n{}\nEND:VCALENDAR\n",
        body.trim()
    )
    .replace('\n', "\r\n");
    parse_calendar(text.as_bytes(), &Limits::default())
        .unwrap()
        .value
}

/// Agenda d'un seul événement.
pub fn event(lines: &str) -> Calendar {
    calendar(&format!(
        "BEGIN:VEVENT\nUID:1\nDTSTAMP:20260101T000000Z\n{}\nEND:VEVENT",
        lines.trim()
    ))
}

pub fn paris() -> Zone {
    Zone::iana("Europe/Paris").unwrap()
}

/// Instant écrit `2026-01-31T10:00:00Z`.
pub fn at(text: &str) -> Timestamp {
    text.parse().unwrap()
}

/// Fenêtre de deux instants ; un début vide remonte au début des séries.
pub fn window(start: &str, end: &str) -> Window {
    Window {
        start: (!start.is_empty()).then(|| at(start)),
        end: at(end),
    }
}

/// Développe avec Paris pour fuseau d'agenda et un budget de requête.
pub fn expanded(calendar: &Calendar, window: &Window) -> Expansion {
    let zones = ZoneResolver::for_calendar(calendar, &paris());
    expand(calendar, window, &zones, &mut Budget::default())
}

/// Débuts locaux trouvés dans la fenêtre.
pub fn starts(calendar: &Calendar, window: &Window) -> Vec<String> {
    let expansion = expanded(calendar, window);
    assert!(expansion.complete);
    let shown = |occurrence: &lyxal_dav::recur::Occurrence| show(&occurrence.start);
    expansion.occurrences.iter().map(shown).collect()
}

/// `2026-01-31` ou `2026-01-31T10:00`.
pub fn show(moment: &ZonedMoment) -> String {
    let format = if moment.date_only {
        "%Y-%m-%d"
    } else {
        "%Y-%m-%dT%H:%M"
    };
    moment.local.strftime(format).to_string()
}

pub fn kinds(expansion: &Expansion) -> Vec<DiagnosticKind> {
    expansion.diagnostics.iter().map(|d| d.kind).collect()
}

/// Décalage de la base embarquée, en secondes.
pub fn iana_offset(name: &str, at: Timestamp) -> i32 {
    let zone = TimeZoneDatabase::bundled().get(name).unwrap();
    zone.to_offset(at).seconds()
}

pub fn midnight(date: civil::Date) -> civil::DateTime {
    date.to_datetime(civil::Time::midnight())
}
