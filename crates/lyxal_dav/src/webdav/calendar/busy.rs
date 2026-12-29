// SPDX-License-Identifier: AGPL-3.0-only

//! Temps occupé d'un agenda (`free-busy-query`, RFC 4791 §7.10) : des périodes, jamais un titre.
//! Écrit pour Lyxal.

use crate::{
    ical::{
        parse_calendar, write_calendar, Component, ComponentDraft, ComponentKind, DateTime, Entry,
        Period, Property, Status, Value, PRODID,
    },
    recur::{expand, Window},
    text::Param,
    tz::{Zone, ZoneResolver},
    Budget, DavFormatError, Diagnostic, DiagnosticKind, Limits,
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
        }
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
            let times = match component.and_then(certain) {
                Some(true) => &mut self.sure,
                Some(false) => &mut self.tentative,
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

    /// Réponse : un `VFREEBUSY` (`COMMENT` compte les événements qu'aucune date ne place), périodes triées, celles d'une même sorte qui se touchent réunies.
    pub(in crate::webdav) fn finish(self, now: Timestamp) -> Result<String, DavFormatError> {
        let mut all: Vec<_> = merged(self.sure).map(|one| (one, true)).collect();
        all.extend(merged(self.tentative).map(|one| (one, false)));
        all.sort_unstable();
        let date = |name, at| Entry::new(name, Value::DateTime(utc(at)));
        let uid = format!("{}-{}", self.start.as_second(), now.as_nanosecond());
        let mut busy = ComponentDraft::new(ComponentKind::VFreeBusy);
        busy.entries = vec![
            Entry::new(Property::Uid, Value::Text(uid)),
            date(Property::Dtstamp, now),
            date(Property::Dtstart, self.start),
            date(Property::Dtend, self.window.end),
        ];
        if self.undated > 0 {
            let note = format!(
                "Événements sans date lisible, non comptés : {}",
                self.undated
            );
            busy.entries
                .push(Entry::new(Property::Comment, Value::Text(note)));
        }
        busy.entries
            .extend(all.into_iter().map(|((start, end), sure)| {
                let kind = if sure { "BUSY" } else { "BUSY-TENTATIVE" };
                let period = Period::Range(utc(start), utc(end));
                Entry::new(Property::Freebusy, Value::Period(Box::new(period)))
                    .with_param(Param::new("FBTYPE", kind))
            }));
        let mut calendar = ComponentDraft::calendar(PRODID);
        calendar.children.push(busy);
        write_calendar(&calendar, &Limits::default())
    }
}

/// Occupe sûrement (`true`) ou peut-être ; `None` : n'occupe pas. L'exception d'une série parle
/// pour elle-même.
fn certain(component: &Component) -> Option<bool> {
    let is = |name: &Property, value: &str| {
        let text = component.text(name);
        text.is_some_and(|text| text.trim().eq_ignore_ascii_case(value))
    };
    if *component.kind() != ComponentKind::VEvent || is(&Property::Transp, "TRANSPARENT") {
        return None;
    }
    let status = component.text(&Property::Status);
    match status.and_then(|text| Status::parse(text.trim())) {
        Some(Status::Cancelled) => None,
        Some(Status::Tentative) => Some(false),
        _ => Some(true),
    }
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
