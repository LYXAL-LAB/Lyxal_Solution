// SPDX-License-Identifier: AGPL-3.0-only

//! Ce que le texte d'un courrier dit d'une invitation, tiré de son iCalendar.

use super::parsed;
use jiff::{civil::DateTime, tz::TimeZone, Timestamp, ToSpan};
use lyxal_dav::{
    ical::{Calendar, Component, Property},
    recur::{expand, Window, ZonedMoment},
    tz::{Zone, ZoneResolver},
    Address, Budget,
};

/// Dates écrites au plus.
const MAX_DATES: usize = 10;
/// Description, en caractères.
const MAX_DESCRIPTION: usize = 4_000;
/// Titre, lieu et nom, en caractères.
const MAX_LINE: usize = 250;

/// Réponse de l'auteur d'un `REPLY`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Answer {
    Accepted,
    Tentative,
    Declined,
    /// Autre, ou pas la même à toutes les dates.
    Mixed,
}

/// Fuseau à écrire près d'une date.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Moment {
    /// Heure locale, comme si elle était en UTC.
    pub(super) shown: Timestamp,
    pub(super) date_only: bool,
    /// `None` : date sans heure, ou heure flottante.
    pub(super) zone: Option<String>,
}

#[derive(Debug, PartialEq, Eq)]
pub(super) struct Notice {
    pub(super) title: Option<String>,
    pub(super) place: Option<String>,
    pub(super) description: Option<String>,
    /// Nom de qui écrit, ou son adresse.
    pub(super) person: String,
    pub(super) dates: Vec<(Moment, Moment)>,
    /// Il y a d'autres dates.
    pub(super) more: bool,
    pub(super) answer: Answer,
}

/// Lit le message `text` envoyé par `sender`. Calcul des dates : hors de la boucle asynchrone.
pub(super) fn read(text: &[u8], sender: &Address, now: Timestamp) -> Option<Notice> {
    let calendar = parsed(text)?;
    let components = || calendar.top_level().map(|(_, component)| component);
    // La série d'abord, plutôt qu'une de ses exceptions
    let main = components().find(|one| one.entry(&Property::RecurrenceId).is_none());
    let main = main.or_else(|| components().next())?;
    let line = |name| main.text(&name).and_then(|text| one_line(text, MAX_LINE));
    let (dates, more) = dates(&calendar, now);
    // Sans description, le mot de qui répond ou propose une autre date
    let description = main.text(&Property::Description);
    let description = description.or_else(|| main.text(&Property::Comment));
    let description = description.map(str::trim);
    Some(Notice {
        title: line(Property::Summary),
        place: line(Property::Location),
        description: description
            .filter(|text| !text.is_empty())
            .map(|text| shortened(text, MAX_DESCRIPTION)),
        person: name(main, sender).unwrap_or_else(|| sender.as_str().to_string()),
        dates,
        more,
        answer: answer(&calendar, sender),
    })
}

/// Nom que `component` donne à `person`, organisateur ou invité.
fn name(component: &Component, person: &Address) -> Option<String> {
    let entries = component.entries().iter();
    let mut own = entries
        .filter(|one| matches!(one.name(), Property::Organizer | Property::Attendee))
        .filter(|one| one.address().as_ref() == Some(person));
    own.find_map(|one| one_line(one.param("CN")?, MAX_LINE))
}

fn answer(calendar: &Calendar, sender: &Address) -> Answer {
    let mut found = None;
    let components = calendar.top_level();
    let entries = components.flat_map(|(_, one)| one.entries_named(&Property::Attendee));
    for entry in entries.filter(|one| one.address().as_ref() == Some(sender)) {
        let status = entry.param("PARTSTAT").map(str::to_ascii_uppercase);
        let answer = match status.as_deref() {
            Some("ACCEPTED") => Answer::Accepted,
            Some("TENTATIVE") => Answer::Tentative,
            Some("DECLINED") => Answer::Declined,
            _ => Answer::Mixed,
        };
        if *found.get_or_insert(answer) != answer {
            return Answer::Mixed;
        }
    }
    found.unwrap_or(Answer::Mixed)
}

/// Dates à venir, ou passées s'il n'y en a plus ; et s'il y en a d'autres.
fn dates(calendar: &Calendar, now: Timestamp) -> (Vec<(Moment, Moment)>, bool) {
    let zones = ZoneResolver::for_calendar(calendar, &Zone::Utc);
    let from = |start| {
        let end = Timestamp::MAX;
        expand(
            calendar,
            &Window { start, end },
            &zones,
            &mut Budget::default(),
        )
    };
    let mut found = from(Some(now));
    if found.occurrences.is_empty() {
        found = from(None);
    }
    let more = !found.complete || found.occurrences.len() > MAX_DATES;
    let some = found.occurrences.iter().take(MAX_DATES);
    let dates = some
        .filter_map(|one| Some((moment(&one.start)?, moment(&last(&one.start, &one.end))?)))
        .collect();
    (dates, more)
}

/// Dernier jour d'une journée entière : `DTEND` est le lendemain (RFC 5545 §3.6.1).
fn last(start: &ZonedMoment, end: &ZonedMoment) -> ZonedMoment {
    let mut end = end.clone();
    if end.date_only && end.local > start.local {
        end.local = end.local.saturating_sub(1.day());
    }
    end
}

fn moment(at: &ZonedMoment) -> Option<Moment> {
    let shown = as_utc(at.local)?;
    let zone = match &at.zone {
        _ if at.date_only => None,
        Zone::Floating => None,
        Zone::Utc => Some("UTC".to_string()),
        Zone::Iana(zone) if zone.iana_name().is_some() => zone.iana_name().map(str::to_string),
        // Un fuseau du fichier n'a pas de nom sûr : son décalage ce jour-là
        _ => Some(offset(shown.as_second() - at.timestamp.as_second())),
    };
    Some(Moment {
        shown,
        date_only: at.date_only,
        zone,
    })
}

fn as_utc(local: DateTime) -> Option<Timestamp> {
    Some(local.to_zoned(TimeZone::UTC).ok()?.timestamp())
}

fn offset(seconds: i64) -> String {
    let (sign, minutes) = match seconds < 0 {
        true => ('-', -seconds / 60),
        false => ('+', seconds / 60),
    };
    format!("UTC{sign}{:02}:{:02}", minutes / 60, minutes % 60)
}

/// Texte d'une ligne : ni saut de ligne, ni autre caractère de contrôle. `None` s'il est vide.
fn one_line(text: &str, max: usize) -> Option<String> {
    let words = text.split(|c: char| c.is_whitespace() || c.is_control());
    let words: Vec<_> = words.filter(|word| !word.is_empty()).collect();
    (!words.is_empty()).then(|| shortened(&words.join(" "), max))
}

fn shortened(text: &str, max: usize) -> String {
    match text.char_indices().nth(max) {
        Some((end, _)) => format!("{}…", text[..end].trim_end()),
        None => text.to_string(),
    }
}
