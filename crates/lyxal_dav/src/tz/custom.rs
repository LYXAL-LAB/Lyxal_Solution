// SPDX-License-Identifier: AGPL-3.0-only

//! `VTIMEZONE` interprété (RFC 5545 §3.6.5), écrit pour Lyxal.

use crate::{
    civil::DAY,
    ical::{Calendar, Component, ComponentId, ComponentKind, Property, Value},
    recur::{
        cursor::{horizon_end, horizon_start},
        rule::Rule,
        starts::{last_start, RuleStarts},
    },
    tz::Zone,
    Budget,
};
use jiff::tz::Offset;
use std::sync::Arc;

/// Changements d'heure d'un fuseau.
const MAX_TRANSITIONS: usize = 4_096;
/// Observances d'un fuseau : la base IANA n'en demande jamais plus de quelques dizaines.
const MAX_OBSERVANCES: usize = 512;

/// Fuseau défini par un fichier : ses changements d'heure de 1900 à 2200.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CustomZone(Arc<Table>);

#[derive(Debug, PartialEq, Eq)]
struct Table {
    /// Décalage avant le premier changement.
    first: i64,
    /// Instant du changement et décalage qui le suit, triés.
    changes: Vec<(i64, i64)>,
}

/// `STANDARD` ou `DAYLIGHT`.
struct Observance {
    start: i64,
    from: i64,
    to: i64,
    rules: Vec<Rule>,
    dates: Vec<i64>,
}

impl CustomZone {
    /// Interprète un `VTIMEZONE` ; `None` s'il ne définit rien, a trop de changements, ou si le
    /// budget est épuisé.
    pub(super) fn read(calendar: &Calendar, id: ComponentId, budget: &mut Budget) -> Option<Self> {
        let mut changes: Vec<(i64, i64, i64)> = Vec::new();
        for observance in observances(calendar, id, budget)? {
            let mut add = |local: i64| {
                changes.push((local - observance.from, observance.from, observance.to));
                // Marge : les doublons d'une date et d'une règle sont retirés ensuite.
                changes.len() <= 2 * MAX_TRANSITIONS
            };
            if !add(observance.start) || !observance.dates.iter().all(|date| add(*date)) {
                return None;
            }
            let zone = observance.zone();
            for rule in &observance.rules {
                let mut starts = RuleStarts::new(
                    rule,
                    observance.start,
                    &zone,
                    horizon_start(),
                    horizon_end(),
                    budget,
                );
                while let Some(local) = starts.next(budget) {
                    if !add(local) {
                        return None;
                    }
                }
            }
        }
        changes.sort_by_key(|(at, ..)| *at);
        // Avant 1900, seul le dernier changement compte.
        let skipped = changes.partition_point(|(at, ..)| *at < horizon_start());
        changes.drain(..skipped.saturating_sub(1));
        changes.dedup_by_key(|(at, ..)| *at);
        let first = changes.first()?.1;
        if changes.len() > MAX_TRANSITIONS || budget.is_exhausted() {
            return None;
        }
        let changes = changes.into_iter().map(|(at, _, to)| (at, to)).collect();
        Some(Self(Arc::new(Table { first, changes })))
    }

    /// Décalage du changement de rang `count - 1`.
    fn offset_after(&self, count: usize) -> i64 {
        count
            .checked_sub(1)
            .and_then(|index| self.0.changes.get(index))
            .map_or(self.0.first, |(_, to)| *to)
    }

    pub(super) fn offset_at(&self, instant: i64) -> i64 {
        let changes = &self.0.changes;
        self.offset_after(changes.partition_point(|(at, _)| *at <= instant))
    }

    pub(super) fn instant(&self, local: i64) -> i64 {
        // Au plus deux décalages sont possibles : ceux d'avant et d'après le changement proche.
        let before = self.offset_at(local - DAY);
        let after = self.offset_at(local + DAY);
        let early = local - before;
        let late = local - after;
        if self.offset_at(early) == before {
            early
        } else if self.offset_at(late) == after {
            late
        } else {
            // Heure sautée : décalage d'avant le changement.
            early
        }
    }
}

impl Observance {
    /// Les dates d'une observance se lisent avec le décalage qui la précède.
    fn zone(&self) -> Zone {
        i32::try_from(self.from)
            .ok()
            .and_then(|seconds| Offset::from_seconds(seconds).ok())
            .map_or(Zone::Utc, Zone::Fixed)
    }
}

fn observances(
    calendar: &Calendar,
    id: ComponentId,
    budget: &mut Budget,
) -> Option<Vec<Observance>> {
    let mut found = Vec::new();
    for (_, component) in calendar.children(id) {
        if !matches!(
            component.kind(),
            ComponentKind::Standard | ComponentKind::Daylight
        ) {
            continue;
        }
        if found.len() == MAX_OBSERVANCES || !budget.spend(4) {
            return None;
        }
        found.extend(observance(component, budget));
    }
    Some(found)
}

fn observance(component: &Component, budget: &mut Budget) -> Option<Observance> {
    let offset = |name| match component.entry(&name)?.values().first()? {
        Value::UtcOffset(seconds) => Some(i64::from(*seconds)),
        _ => None,
    };
    let to = offset(Property::Tzoffsetto)?;
    let start = local(component.entry(&Property::Dtstart)?.values().first()?)?;
    let mut observance = Observance {
        start,
        from: offset(Property::Tzoffsetfrom).unwrap_or(to),
        to,
        rules: Vec::new(),
        dates: Vec::new(),
    };
    for entry in component.entries() {
        match entry.name() {
            Property::Rrule => {
                if let Some(Value::Recur(text)) = entry.values().first() {
                    observance
                        .rules
                        .extend(Rule::parse(text).ok().map(|(rule, _)| rule));
                }
            }
            Property::Rdate => {
                for value in entry.values() {
                    budget.spend(1);
                    observance.dates.extend(local(value));
                }
            }
            _ => {}
        }
    }
    Some(observance)
}

/// Heure locale d'une observance.
fn local(value: &Value) -> Option<i64> {
    match value {
        Value::DateTime(value) => Some(crate::civil::seconds(value.local)),
        Value::Date(date) => Some(crate::civil::seconds(
            date.to_datetime(jiff::civil::Time::midnight()),
        )),
        _ => None,
    }
}

/// Décalage que donne un `VTIMEZONE` à une heure locale, sans calculer toute sa table.
pub(super) fn offset_at_local(
    calendar: &Calendar,
    id: ComponentId,
    at: i64,
    budget: &mut Budget,
) -> Option<i64> {
    let mut latest: Option<(i64, i64)> = None;
    let mut earliest: Option<(i64, i64)> = None;
    for observance in observances(calendar, id, budget)? {
        let zone = observance.zone();
        let onset = std::iter::once(observance.start)
            .chain(observance.dates.iter().copied())
            .filter(|onset| *onset <= at)
            .chain(
                observance
                    .rules
                    .iter()
                    .filter_map(|rule| last_start(rule, observance.start, &zone, at, budget)),
            )
            .max();
        if let Some(onset) = onset {
            let onset = onset - observance.from;
            if latest.is_none_or(|(other, _)| other <= onset) {
                latest = Some((onset, observance.to));
            }
        }
        if earliest.is_none_or(|(other, _)| observance.start < other) {
            earliest = Some((observance.start, observance.from));
        }
    }
    latest.or(earliest).map(|(_, offset)| offset)
}
