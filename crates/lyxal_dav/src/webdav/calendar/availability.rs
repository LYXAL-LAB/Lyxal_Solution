// SPDX-License-Identifier: AGPL-3.0-only

//! Heures de travail d'une personne (`VAVAILABILITY`, RFC 7953).
//! Écrit pour Lyxal.

use super::query::MAX_EXPANSION;
use crate::{
    ical::{
        parse_calendar, Calendar, Component, ComponentId, ComponentKind, Entry, Property, Value,
    },
    recur::{expand_available, lasting, placed, Window},
    tz::{Zone, ZoneOrigin, ZoneResolver},
    Budget, DiagnosticKind, Limits,
};
use jiff::Timestamp;
use std::collections::BTreeMap;

/// Octets au plus du texte des heures de travail.
pub const MAX_AVAILABILITY: usize = 64 * 1024;
/// `VAVAILABILITY` d'un texte au plus.
const MAX_COMPONENTS: usize = 64;

/// Une période de temps.
type Span = (Timestamp, Timestamp);

/// Ce qu'est le temps où la personne n'est pas disponible, du moins fort au plus fort (RFC 7953 §4).
const KINDS: [&str; 3] = ["BUSY-TENTATIVE", "BUSY-UNAVAILABLE", "BUSY"];

/// Temps d'une fenêtre, découpé là où il change : chaque borne ouvre une période, `None` pour un
/// temps libre.
pub(super) struct Line {
    end: Timestamp,
    cuts: BTreeMap<Timestamp, Option<&'static str>>,
}

impl Line {
    pub(super) fn new((start, end): Span) -> Self {
        Self {
            end,
            cuts: BTreeMap::from([(start, None)]),
        }
    }

    /// Recouvre une période. Chaque appel ajoute deux bornes au plus et n'en retire que d'anciennes :
    /// le coût reste proportionnel au nombre d'appels.
    pub(super) fn paint(&mut self, (start, end): Span, kind: Option<&'static str>) {
        let first = self.cuts.first_key_value().map(|(at, _)| *at);
        let start = first.map_or(start, |first| start.max(first));
        let end = end.min(self.end);
        if start >= end {
            return;
        }
        let after = self
            .cuts
            .range(..=end)
            .next_back()
            .and_then(|(_, kind)| *kind);
        while let Some((&at, _)) = self.cuts.range(start..end).next() {
            self.cuts.remove(&at);
        }
        self.cuts.insert(start, kind);
        if end < self.end {
            self.cuts.insert(end, after);
        }
    }

    /// Périodes occupées, celles d'une même sorte qui se touchent réunies.
    pub(super) fn periods(self) -> Vec<(Span, &'static str)> {
        let ends = self.cuts.keys().skip(1).copied().chain([self.end]);
        let mut found: Vec<(Span, &'static str)> = Vec::new();
        for ((&start, kind), end) in self.cuts.iter().zip(ends) {
            let Some(kind) = *kind else { continue };
            match found.last_mut() {
                Some(((_, last), same)) if *last == start && *same == kind => *last = end,
                _ => found.push(((start, end), kind)),
            }
        }
        found
    }
}

/// Texte lu.
pub(super) struct Hours {
    calendar: Calendar,
}

impl Hours {
    /// `None` si ce n'est pas un texte d'heures de travail.
    pub(super) fn read(text: &str) -> Option<Self> {
        if text.len() > MAX_AVAILABILITY {
            return None;
        }
        let calendar = parse_calendar(text.as_bytes(), &Limits::default());
        let calendar = calendar.ok()?.value;
        let hours = calendar.top_level().filter(|(_, one)| {
            // Rien d'autre que des heures et leurs fuseaux
            *one.kind() != ComponentKind::VTimeZone
        });
        let mut count = 0;
        for (_, one) in hours {
            if *one.kind() != ComponentKind::VAvailability {
                return None;
            }
            count += 1;
        }
        let one = calendar.roots().len() == 1;
        (one && (1..=MAX_COMPONENTS).contains(&count)).then_some(Self { calendar })
    }

    fn components(&self) -> impl Iterator<Item = (ComponentId, &Component)> {
        let all = self.calendar.top_level();
        all.filter(|(_, one)| *one.kind() == ComponentKind::VAvailability)
    }

    /// Temps où la personne n'est pas disponible ; `None` si le calcul est incomplet.
    ///
    /// Une priorité recouvre les plus basses. À priorité égale, un temps n'est libre que si tous le
    /// disent.
    pub(super) fn away(&self, period: Span, budget: &mut Budget) -> Option<Line> {
        let zones = ZoneResolver::for_calendar(&self.calendar, &Zone::Utc);
        let mut levels: BTreeMap<i64, Vec<(Span, Line)>> = BTreeMap::new();
        for (id, component) in self.components() {
            let Some(span) = self.span(component, period, &zones, budget)? else {
                continue;
            };
            let mut own = Line::new(span);
            own.paint(span, Some(kind(component)));
            let window = Window {
                start: Some(span.0),
                end: span.1,
            };
            let found = expand_available(&self.calendar, id, &window, &zones, budget);
            if !found.complete {
                return None;
            }
            for one in found.occurrences {
                own.paint((one.start.timestamp, one.end.timestamp), None);
            }
            levels
                .entry(level(component))
                .or_default()
                .push((span, own));
        }
        let mut line = Line::new(period);
        for (_, same) in levels.into_iter().rev() {
            let mut busy = Vec::new();
            for (span, own) in same {
                line.paint(span, None);
                busy.extend(own.periods());
            }
            busy.sort_by_key(|(_, kind)| KINDS.iter().position(|one| one == kind));
            for (span, kind) in busy {
                line.paint(span, Some(kind));
            }
        }
        Some(line)
    }

    /// Partie de `period` que décrit un composant ; `Some(None)` : aucune.
    fn span(
        &self,
        component: &Component,
        period: Span,
        zones: &ZoneResolver<'_>,
        budget: &mut Budget,
    ) -> Option<Option<Span>> {
        let calendar = &self.calendar;
        let mut date = |entry: &Entry| {
            let found = placed(calendar, entry, zones, budget);
            found.first().map(|date| date.timestamp)
        };
        let begin = component.entry(&Property::Dtstart);
        let start = match begin {
            Some(entry) => date(entry)?.max(period.0),
            None => period.0,
        };
        let duration = component.entry(&Property::Duration);
        let end = match (component.entry(&Property::Dtend), begin, duration) {
            (Some(entry), ..) => date(entry)?,
            (None, _, None) => period.1,
            (None, begin, Some(length)) => match length.values().first()? {
                Value::Duration(length) => lasting(calendar, begin?, length, zones, budget)?,
                _ => return None,
            },
        };
        let end = end.min(period.1);
        Some((start < end).then_some((start, end)))
    }

    fn zones_known(&self, zones: &ZoneResolver<'_>, budget: &mut Budget) -> bool {
        self.components().all(|(id, _)| {
            let entries = self.calendar.subtree(id).flat_map(Component::entries);
            let mut named = entries.filter_map(|entry| entry.param("TZID"));
            named.all(|name| zones.resolve(name, budget).origin != ZoneOrigin::Default)
        })
    }

    /// Chaque date a son heure et son fuseau, chaque composant ses propriétés obligatoires.
    fn is_exact(&self) -> bool {
        let has = |component: &Component, names: &[Property]| {
            names.iter().all(|name| component.entry(name).is_some())
        };
        self.components().all(|(id, hours)| {
            let available = self.calendar.children(id).map(|(_, one)| one);
            let mut available = available.filter(|one| *one.kind() == ComponentKind::Available);
            exact(hours)
                && has(hours, &[Property::Uid, Property::Dtstamp])
                && available.all(|one| {
                    let ends = [Property::Dtend, Property::Duration];
                    exact(one)
                        && has(one, &[Property::Uid, Property::Dtstart, Property::Dtstamp])
                        && ends.iter().any(|end| one.entry(end).is_some())
                })
        })
    }
}

fn exact(component: &Component) -> bool {
    component.entries().iter().all(|entry| match entry.name() {
        Property::Dtstart | Property::Dtend | Property::RecurrenceId | Property::Exdate => {
            let placed = |value: &Value| match value {
                Value::DateTime(date) => date.utc || entry.param("TZID").is_some(),
                _ => false,
            };
            !entry.values().is_empty() && entry.values().iter().all(placed)
        }
        Property::Duration => matches!(
            entry.values().first(),
            Some(Value::Duration(length)) if !length.negative
        ),
        _ => true,
    })
}

/// Une sorte inconnue occupe pleinement.
fn kind(component: &Component) -> &'static str {
    let Some(written) = component.text(&Property::Busytype) else {
        return "BUSY-UNAVAILABLE";
    };
    let mut known = KINDS.into_iter();
    let known = known.find(|kind| kind.eq_ignore_ascii_case(written.trim()));
    known.unwrap_or("BUSY")
}

/// Rang d'une priorité : 1 est la plus haute, 9 la plus basse, 0 et l'absence plus bas encore.
fn level(component: &Component) -> i64 {
    let entry = component.entry(&Property::Priority);
    match entry.and_then(|entry| entry.values().first()) {
        Some(Value::Integer(priority @ 1..=9)) => *priority,
        _ => 10,
    }
}

/// `text` dit des heures de travail (RFC 7953 §7.2.4) que Lyxal sait calculer sur une année à partir
/// de `now`.
pub fn valid_availability(text: &str, now: Timestamp) -> bool {
    let Some(hours) = Hours::read(text).filter(Hours::is_exact) else {
        return false;
    };
    let Ok(end) = now.checked_add(MAX_EXPANSION) else {
        return false;
    };
    let zones = ZoneResolver::for_calendar(&hours.calendar, &Zone::Utc);
    let mut budget = Budget::default();
    // Un fuseau inconnu décalerait toutes les heures
    if !hours.zones_known(&zones, &mut budget) {
        return false;
    }
    let window = Window {
        start: Some(now),
        end,
    };
    let known = hours.components().all(|(id, _)| {
        let found = expand_available(&hours.calendar, id, &window, &zones, &mut budget);
        let mut notes = found.diagnostics.iter();
        !notes.any(|one| {
            matches!(
                one.kind,
                DiagnosticKind::MissingStart
                    | DiagnosticKind::EndBeforeStart
                    | DiagnosticKind::InvalidRule
            )
        })
    });
    known && hours.away((now, end), &mut Budget::default()).is_some()
}
