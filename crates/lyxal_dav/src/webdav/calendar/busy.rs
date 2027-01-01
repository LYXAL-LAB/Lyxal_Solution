// SPDX-License-Identifier: AGPL-3.0-only

//! Temps occupé d'un agenda (`free-busy-query`, RFC 4791 §7.10) ou d'une personne (RFC 6638 §5) :
//! des périodes, jamais un titre.
//! Écrit pour Lyxal.

use super::availability::{Hours, Line};
use crate::{
    ical::{
        parse_calendar, write_calendar, Component, ComponentDraft, ComponentKind, DateTime, Entry,
        Period, Property, Status, Value, PRODID,
    },
    recur::{expand, Window},
    text::Param,
    tz::{Zone, ZoneResolver},
    Address, Budget, DavFormatError, Diagnostic, DiagnosticKind, Limits,
};
use jiff::{tz::Offset, Timestamp};

/// Périodes d'une réponse au plus, avant fusion.
const MAX_PERIODS: usize = 20_000;

/// Temps occupé d'une fenêtre, objet après objet.
pub(in crate::webdav) struct BusyTimes {
    start: Timestamp,
    window: Window,
    zone: Zone,
    budget: Budget,
    sure: Vec<(Timestamp, Timestamp)>,
    tentative: Vec<(Timestamp, Timestamp)>,
    /// Événements sans date lisible.
    undated: usize,
    /// Adresses de la personne : sa réponse à une invitation compte.
    person: Vec<Address>,
    /// Seules comptent les réunions auxquelles elle participe.
    attending: bool,
    /// Hors des heures de travail.
    away: Line,
}

/// Réponse à une question posée à la boîte de départ.
pub(in crate::webdav) struct BusyAnswer<'a> {
    pub(in crate::webdav) uid: &'a str,
    pub(in crate::webdav) organizer: &'a str,
    pub(in crate::webdav) guest: &'a str,
}

/// Ce qui empêche une réponse entière.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::webdav) enum BusyError {
    /// Trop de calcul ou de périodes.
    TooMuch,
    /// Texte illisible.
    Unreadable,
}

impl BusyTimes {
    /// `zone` : fuseau des heures flottantes.
    pub(in crate::webdav) fn new((start, end): (Timestamp, Timestamp), zone: Zone) -> Self {
        Self {
            start,
            window: Window {
                start: Some(start),
                end,
            },
            zone,
            budget: Budget::default(),
            sure: Vec::new(),
            tentative: Vec::new(),
            undated: 0,
            person: Vec::new(),
            attending: false,
            away: Line::new((start, end)),
        }
    }

    /// Reprend ce qui reste d'un budget.
    pub(in crate::webdav) fn with_budget(self, budget: Budget) -> Self {
        Self { budget, ..self }
    }

    /// Temps de la personne qui a ces adresses : une invitation refusée ne l'occupe pas, une
    /// invitation sans réponse l'occupe peut-être.
    pub(in crate::webdav) fn of(self, person: Vec<Address>) -> Self {
        Self { person, ..self }
    }

    /// Pour les objets suivants : fuseau des heures flottantes, et s'il faut n'y compter que les
    /// réunions auxquelles la personne participe.
    pub(in crate::webdav) fn place(&mut self, zone: Zone, attending: bool) {
        self.zone = zone;
        self.attending = attending;
    }

    pub(in crate::webdav) fn budget(&self) -> &Budget {
        &self.budget
    }

    /// Ajoute ce qu'un objet occupe. Un résultat incomplet est refusé : il ferait croire libre un
    /// temps qui ne l'est pas.
    pub(in crate::webdav) fn add(&mut self, text: &str) -> Result<(), BusyError> {
        let calendar = parse_calendar(text.as_bytes(), &Limits::default())
            .map_err(|_| BusyError::Unreadable)?
            .value;
        let zones = ZoneResolver::for_calendar(&calendar, &self.zone);
        let found = expand(&calendar, &self.window, &zones, &mut self.budget);
        if !found.complete {
            return Err(BusyError::TooMuch);
        }
        let undated = |one: &&Diagnostic| one.kind == DiagnosticKind::MissingStart;
        self.undated += found.diagnostics.iter().filter(undated).count();
        for one in found.occurrences {
            let start = one.start.timestamp.max(self.start);
            let end = one.end.timestamp.min(self.window.end);
            let component = calendar.component(one.component);
            let component = component.filter(|one| !self.attending || attends(one, &self.person));
            let times = match component.and_then(|one| occupies(one, &self.person)) {
                Some(Occupied::Surely) => &mut self.sure,
                Some(Occupied::Maybe) => &mut self.tentative,
                None => continue,
            };
            if start < end {
                times.push((start, end));
            }
        }
        if self.sure.len() + self.tentative.len() > MAX_PERIODS {
            return Err(BusyError::TooMuch);
        }
        Ok(())
    }

    /// Ajoute les heures de travail de la personne : le reste du temps, elle n'est pas disponible.
    /// Un événement l'emporte sur elles.
    pub(in crate::webdav) fn hours(&mut self, text: &str) -> Result<(), BusyError> {
        let hours = Hours::read(text).ok_or(BusyError::Unreadable)?;
        let away = hours.away((self.start, self.window.end), &mut self.budget);
        self.away = away.ok_or(BusyError::TooMuch)?;
        Ok(())
    }

    /// Réponse : un `VFREEBUSY` (`COMMENT` compte les événements qu'aucune date ne place), périodes triées, celles d'une même sorte qui se touchent réunies.
    pub(in crate::webdav) fn finish(
        self,
        now: Timestamp,
        answer: Option<BusyAnswer<'_>>,
    ) -> Result<String, DavFormatError> {
        let mut away = self.away;
        let mut all = Vec::new();
        for (times, kind) in [(self.sure, "BUSY"), (self.tentative, "BUSY-TENTATIVE")] {
            for one in merged(times) {
                away.paint(one, None);
                all.push((one, kind));
            }
        }
        all.extend(away.periods());
        all.sort_unstable();
        let date = |name, at| Entry::new(name, Value::DateTime(utc(at)));
        let uid = match &answer {
            Some(answer) => answer.uid.to_string(),
            None => format!("{}-{}", self.start.as_second(), now.as_nanosecond()),
        };
        let mut busy = ComponentDraft::new(ComponentKind::VFreeBusy);
        busy.entries = vec![
            Entry::new(Property::Uid, Value::Text(uid)),
            date(Property::Dtstamp, now),
            date(Property::Dtstart, self.start),
            date(Property::Dtend, self.window.end),
        ];
        let mut calendar = ComponentDraft::calendar(PRODID);
        if let Some(answer) = answer {
            let reply = Value::Text("REPLY".to_string());
            calendar.entries.push(Entry::new(Property::Method, reply));
            for (name, address) in [
                (Property::Organizer, answer.organizer),
                (Property::Attendee, answer.guest),
            ] {
                let address = Value::Uri(address.to_string());
                busy.entries.push(Entry::new(name, address));
            }
        }
        if self.undated > 0 {
            let note = format!(
                "Événements sans date lisible, non comptés : {}",
                self.undated
            );
            busy.entries
                .push(Entry::new(Property::Comment, Value::Text(note)));
        }
        busy.entries
            .extend(all.into_iter().map(|((start, end), kind)| {
                let period = Period::Range(utc(start), utc(end));
                Entry::new(Property::Freebusy, Value::Period(Box::new(period)))
                    .with_param(Param::new("FBTYPE", kind))
            }));
        calendar.children.push(busy);
        write_calendar(&calendar, &Limits::default())
    }
}

/// Comment un événement prend le temps d'une personne.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Occupied {
    /// Sûrement.
    Surely,
    /// Peut-être : événement provisoire, ou réponse provisoire ou attendue.
    Maybe,
}

/// Temps que cet événement prend à `person` (ses adresses) ; `None` s'il est annulé, transparent ou
/// refusé par elle. L'exception d'une série parle pour elle-même.
pub fn occupies(component: &Component, person: &[Address]) -> Option<Occupied> {
    let is = |name: &Property, value: &str| {
        let text = component.text(name);
        text.is_some_and(|text| text.trim().eq_ignore_ascii_case(value))
    };
    if *component.kind() != ComponentKind::VEvent || is(&Property::Transp, "TRANSPARENT") {
        return None;
    }
    // Celui qui invite est occupé, quoi que dise sa propre ligne
    let mine = |entry: &&Entry| {
        let address = entry.address();
        address.is_some_and(|address| person.contains(&address))
    };
    let organizer = component.entry(&Property::Organizer);
    let mut guests = component.entries_named(&Property::Attendee);
    let guest = match organizer {
        Some(organizer) if !mine(&organizer) => guests.find(mine),
        _ => None,
    };
    let answer = |guest: &Entry| {
        guest
            .param("PARTSTAT")
            .unwrap_or("NEEDS-ACTION")
            .to_string()
    };
    let answer = guest.map(answer).unwrap_or_default();
    let answered = |value: &str| answer.eq_ignore_ascii_case(value);
    if answered("DECLINED") || answered("DELEGATED") {
        return None;
    }
    let unsure = answered("TENTATIVE") || answered("NEEDS-ACTION");
    let status = component.text(&Property::Status);
    match status.and_then(|text| Status::parse(text.trim())) {
        Some(Status::Cancelled) => None,
        Some(Status::Tentative) => Some(Occupied::Maybe),
        _ if unsure => Some(Occupied::Maybe),
        _ => Some(Occupied::Surely),
    }
}

/// Une ligne `ATTENDEE` de `person` dit oui, ou peut-être.
fn attends(component: &Component, person: &[Address]) -> bool {
    component.entries_named(&Property::Attendee).any(|entry| {
        let mine = entry.address().is_some_and(|one| person.contains(&one));
        let answer = entry.param("PARTSTAT").unwrap_or_default();
        let yes = ["ACCEPTED", "TENTATIVE"];
        mine && yes.iter().any(|one| answer.eq_ignore_ascii_case(one))
    })
}

fn merged(mut times: Vec<(Timestamp, Timestamp)>) -> impl Iterator<Item = (Timestamp, Timestamp)> {
    times.sort_unstable();
    let mut kept: Vec<(Timestamp, Timestamp)> = Vec::with_capacity(times.len());
    for (start, end) in times {
        match kept.last_mut() {
            Some(last) if start <= last.1 => last.1 = last.1.max(end),
            _ => kept.push((start, end)),
        }
    }
    kept.into_iter()
}

fn utc(at: Timestamp) -> DateTime {
    DateTime {
        local: Offset::UTC.to_datetime(at),
        utc: true,
    }
}
