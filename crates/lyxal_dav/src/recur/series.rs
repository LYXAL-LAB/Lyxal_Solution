// SPDX-License-Identifier: AGPL-3.0-only

//! Lecture d'une série : maître, règles, dates ajoutées ou retirées, exceptions (écrit pour
//! Lyxal).

use super::{
    moment::{Context, Length, Moment},
    rule::{Rule, RuleError},
};
use crate::{
    civil::DAY,
    ical::{Component, ComponentId, Entry, Period, Property, ResourceKind, Value},
    tz::Zone,
    DiagnosticKind,
};
use std::collections::{HashMap, HashSet};

/// Règles d'un composant.
const MAX_RULES: usize = 4;

/// Bord d'une fenêtre : sa seconde, et vrai s'il la dépasse d'une fraction. Les dates d'un agenda
/// sont en secondes entières.
pub(super) type Edge = (i64, bool);

/// Instant d'une date d'agenda, comparable à un bord.
pub(super) fn whole(at: i64) -> Edge {
    (at, false)
}

/// Comparaison d'une occurrence avec une fenêtre (RFC 4791 §9.9).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Shape {
    /// Événement ou note.
    Span,
    /// Tâche avec un début et une échéance.
    TodoDue,
    /// Tâche avec un début et une durée.
    TodoLasting,
    /// Tâche avec une échéance seule.
    DueOnly,
    /// Disponibilités.
    FreeBusy,
}

impl Shape {
    /// L'occurrence touche-t-elle la fenêtre `[from, to)` ?
    pub(super) fn meets(self, start: i64, end: i64, from: Edge, to: Edge) -> bool {
        let (start, end) = (whole(start), whole(end));
        match self {
            Self::Span if end > start => end > from && start < to,
            Self::Span => start >= from && start < to,
            Self::TodoDue => (from < end || from <= start) && (to > start || to >= end),
            Self::TodoLasting => from <= end && (to > start || to >= end),
            Self::DueOnly => from < end && to >= end,
            Self::FreeBusy => from <= end && to > start,
        }
    }
}

/// Événement, tâche ou note placé dans le temps.
#[derive(Debug, Clone)]
pub(crate) struct Event {
    pub id: ComponentId,
    pub start: Moment,
    pub length: Length,
    /// Fuseau dans lequel la fin est rendue.
    pub end_zone: Zone,
    pub shape: Shape,
}

/// Date qui désigne une occurrence.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Key {
    /// Instant ; heure locale si la série est en dates sans heure ou en heures flottantes.
    Exact(i64),
    /// Toutes les occurrences d'un jour local.
    Day(i64),
}

/// Exception.
#[derive(Debug, Clone)]
pub(crate) struct Override<'c> {
    pub origin: Moment,
    pub entry: &'c Entry,
    pub event: Event,
    /// `RANGE=THISANDFUTURE`.
    pub following: bool,
}

/// Date ajoutée, et sa durée propre.
#[derive(Debug, Clone)]
pub(crate) struct Added {
    pub start: Moment,
    pub period: Option<(Length, Zone)>,
}

/// Maître d'une série.
#[derive(Debug, Clone)]
pub(crate) struct Master<'c> {
    pub event: Event,
    pub entry: Option<&'c Entry>,
    pub rules: Vec<Rule>,
    pub excluded_rules: Vec<Rule>,
    pub added: Vec<Added>,
    pub excluded: HashSet<i64>,
    pub excluded_days: HashSet<i64>,
    /// `RRULE`, `EXRULE`, `RDATE` ou `EXDATE`, même illisible.
    pub recurring: bool,
    /// Des règles n'ont pas été développées : la suite de la série est inconnue.
    pub unfinished: bool,
    /// Plus de règles que permis : ce qui est rendu est incomplet.
    pub truncated: bool,
}

/// Composants d'un même `UID`.
#[derive(Debug, Clone, Default)]
pub(crate) struct Series<'c> {
    pub masters: Vec<Master<'c>>,
    pub overrides: Vec<Override<'c>>,
    /// Composants sans date lisible.
    pub undated: Vec<(ComponentId, &'c Component)>,
}

/// Séries d'un agenda, dans l'ordre du texte. Les exceptions sont lues avant toute règle.
pub(super) fn read<'c>(context: &mut Context<'c, '_>) -> Vec<Series<'c>> {
    let components = context.calendar.top_level();
    let kind =
        |(id, one): (ComponentId, &'c Component)| Some((id, one, ResourceKind::of(one.kind())?));
    read_among(context, components.filter_map(kind))
}

/// Séries de ces composants.
pub(crate) fn read_among<'c>(
    context: &mut Context<'c, '_>,
    components: impl Iterator<Item = (ComponentId, &'c Component, ResourceKind)>,
) -> Vec<Series<'c>> {
    let mut by_uid: HashMap<Option<&str>, usize> = HashMap::new();
    let mut series: Vec<Series<'c>> = Vec::new();
    let mut late = Vec::new();
    for (id, component, kind) in components {
        context.budget.spend(4);
        let uid = component.text(&Property::Uid);
        let index = *by_uid.entry(uid).or_insert(series.len());
        if index == series.len() {
            series.push(Series::default());
        }
        let Some(group) = series.get_mut(index) else {
            continue;
        };
        if component.entry(&Property::RecurrenceId).is_some() {
            late.push((index, id, component, kind));
        } else {
            match read_master(context, id, component, kind) {
                Some(master) => group.masters.push(master),
                None => group.undated.push((id, component)),
            }
        }
    }
    for (index, id, component, kind) in late {
        let Some(group) = series.get_mut(index) else {
            continue;
        };
        match read_override(context, id, component, kind, group.masters.first()) {
            Some(exception) => group.overrides.push(exception),
            None => group.undated.push((id, component)),
        }
    }
    for group in &mut series {
        group.overrides.sort_by_key(|exception| exception.origin.at);
    }
    series
}

fn read_override<'c>(
    context: &mut Context<'c, '_>,
    id: ComponentId,
    component: &'c Component,
    kind: ResourceKind,
    master: Option<&Master<'c>>,
) -> Option<Override<'c>> {
    let entry = component.entry(&Property::RecurrenceId)?;
    let mut origin = context.moment(entry, entry.values().first()?)?;
    // Une date sans fuseau se lit dans celui de la série.
    if let Some(start) = master.map(|master| &master.event.start) {
        if origin.is_floating() && !origin.date_only && !start.is_floating() {
            origin = context.place(origin.local, &start.zone, false);
        }
    }
    let event = read_event(context, id, component, kind, Some(&origin))?;
    let following = entry
        .param("RANGE")
        .is_some_and(|range| range.trim().eq_ignore_ascii_case("THISANDFUTURE"));
    Some(Override {
        origin,
        entry,
        event,
        following,
    })
}

fn read_master<'c>(
    context: &mut Context<'c, '_>,
    id: ComponentId,
    component: &'c Component,
    kind: ResourceKind,
) -> Option<Master<'c>> {
    let event = read_event(context, id, component, kind, None)?;
    let mut master = Master {
        event,
        entry: component
            .entry(&Property::Dtstart)
            .or_else(|| component.entry(&Property::Due)),
        rules: Vec::new(),
        excluded_rules: Vec::new(),
        added: Vec::new(),
        excluded: HashSet::new(),
        excluded_days: HashSet::new(),
        recurring: false,
        unfinished: false,
        truncated: false,
    };
    for entry in component.entries() {
        match entry.name() {
            Property::Rrule | Property::Exrule => read_rule(context, &mut master, entry),
            Property::Rdate => {
                master.recurring = true;
                for value in entry.values() {
                    context.budget.spend(1);
                    let added = read_added(context, &master.event.start, entry, value);
                    master.added.extend(added);
                }
            }
            Property::Exdate => {
                master.recurring = true;
                for value in entry.values() {
                    context.budget.spend(1);
                    let Some(moment) = context.moment(entry, value) else {
                        continue;
                    };
                    match key(context, &master.event.start, &moment) {
                        Key::Exact(at) => master.excluded.insert(at),
                        Key::Day(day) => master.excluded_days.insert(day),
                    };
                }
            }
            _ => {}
        }
    }
    Some(master)
}

fn read_rule<'c>(context: &mut Context<'c, '_>, master: &mut Master<'c>, entry: &'c Entry) {
    master.recurring = true;
    let excluded = *entry.name() == Property::Exrule;
    if excluded {
        context.note(DiagnosticKind::ExRulePresent, Some(entry));
    }
    let Some(Value::Recur(text)) = entry.values().first() else {
        context.note(DiagnosticKind::InvalidRule, Some(entry));
        return;
    };
    let rule = match Rule::parse(text) {
        Ok((rule, strict)) => {
            if !strict {
                context.note(DiagnosticKind::UnusualRule, Some(entry));
            }
            let start = &master.event.start;
            // Une date sans heure ne se répète pas plus souvent que chaque jour.
            match rule.for_start(start.date_only, start.is_floating(), context.doubt()) {
                Some(rule) => rule,
                None => {
                    context.note(DiagnosticKind::InvalidRule, Some(entry));
                    return;
                }
            }
        }
        Err(RuleError::Invalid) => {
            context.note(DiagnosticKind::InvalidRule, Some(entry));
            return;
        }
        Err(RuleError::UnsupportedScale) => {
            context.note(DiagnosticKind::UnsupportedScale, Some(entry));
            master.unfinished |= !excluded;
            return;
        }
    };
    let rules = if excluded {
        &mut master.excluded_rules
    } else {
        &mut master.rules
    };
    if rules.len() < MAX_RULES {
        rules.push(rule);
    } else {
        master.unfinished = true;
        master.truncated = true;
    }
    if !excluded && master.rules.len() == 2 {
        context.note(DiagnosticKind::MultipleRules, Some(entry));
    }
}

pub(crate) fn read_added<'c>(
    context: &mut Context<'c, '_>,
    start: &Moment,
    entry: &'c Entry,
    value: &Value,
) -> Option<Added> {
    let (moment, period) = match value {
        Value::Period(period) => match **period {
            Period::Range(from, to) => {
                let from = context.date_time(entry, &from);
                let to = context.date_time(entry, &to);
                let length = Length::Exact((to.at - from.at).max(0));
                (from, Some((length, to.zone)))
            }
            Period::Lasting(from, duration) => {
                let from = context.date_time(entry, &from);
                let length = positive(Length::signed(&duration));
                let zone = from.zone.clone();
                (from, Some((length, zone)))
            }
        },
        other => (context.moment(entry, other)?, None),
    };
    // Une date ajoutée a la forme du début : une date seule prend son heure, et l'inverse.
    let moment = if moment.date_only && !start.date_only {
        let local = moment.local + start.local.rem_euclid(DAY);
        context.place(local, &start.zone, false)
    } else if start.date_only && !moment.date_only {
        context.place(moment.local.div_euclid(DAY) * DAY, &Zone::Floating, true)
    } else if moment.is_floating() && !start.is_floating() {
        context.place(moment.local, &start.zone, false)
    } else {
        moment
    };
    Some(Added {
        start: moment,
        period,
    })
}

/// Date d'une occurrence, comparable à celles de la série qui commence en `start`.
pub(super) fn key(context: &Context<'_, '_>, start: &Moment, moment: &Moment) -> Key {
    let day = moment.local.div_euclid(DAY);
    if start.date_only {
        Key::Exact(day * DAY)
    } else if moment.date_only {
        Key::Day(day)
    } else if start.is_floating() {
        Key::Exact(moment.local)
    } else if moment.is_floating() {
        Key::Exact(context.place(moment.local, &start.zone, false).at)
    } else {
        Key::Exact(moment.at)
    }
}

/// Date d'origine d'une exception, dans la forme et le fuseau de la série.
pub(crate) fn in_series(context: &Context<'_, '_>, start: &Moment, origin: &Moment) -> Moment {
    let day = origin.local.div_euclid(DAY) * DAY;
    if start.date_only {
        context.place(day, &Zone::Floating, true)
    } else if origin.date_only {
        context.place(day + start.local.rem_euclid(DAY), &start.zone, false)
    } else if start.is_floating() || origin.is_floating() || origin.zone == start.zone {
        context.place(origin.local, &start.zone, false)
    } else {
        context.place_instant(origin.at, &start.zone)
    }
}

/// Lit le début, la durée et la fin. `origin` est la date d'origine d'une exception, qui
/// remplace un début absent.
pub(crate) fn read_event<'c>(
    context: &mut Context<'c, '_>,
    id: ComponentId,
    component: &'c Component,
    kind: ResourceKind,
    origin: Option<&Moment>,
) -> Option<Event> {
    let mut first = |name: Property| {
        let entry = component
            .entries()
            .iter()
            .find(|entry| *entry.name() == name)?;
        Some((entry, context.moment(entry, entry.values().first()?)?))
    };
    let start = first(Property::Dtstart);
    let end = match kind {
        ResourceKind::Event | ResourceKind::FreeBusy => first(Property::Dtend),
        ResourceKind::Todo => first(Property::Due),
        ResourceKind::Journal => None,
    };
    let duration =
        component
            .entry(&Property::Duration)
            .and_then(|entry| match entry.values().first()? {
                Value::Duration(duration) => Some((entry, *duration)),
                _ => None,
            });
    let start = match (start, &end, origin) {
        (Some((entry, start)), ..) => {
            context.check_zone(entry, &start);
            start
        }
        // Une tâche peut n'avoir qu'une échéance.
        (None, Some((_, due)), _) if kind == ResourceKind::Todo => {
            return Some(Event {
                id,
                start: due.clone(),
                length: Length::ZERO,
                end_zone: due.zone.clone(),
                shape: Shape::DueOnly,
            })
        }
        (None, _, Some(origin)) => origin.clone(),
        (None, ..) => {
            if kind == ResourceKind::Event {
                let entry = component.entry(&Property::Dtstart);
                let entry = entry.or_else(|| component.entry(&Property::Uid));
                context.note(DiagnosticKind::MissingStart, entry);
            }
            return None;
        }
    };
    let shape = match (kind, &end, &duration) {
        (ResourceKind::Todo, Some(_), _) => Shape::TodoDue,
        (ResourceKind::Todo, None, Some(_)) => Shape::TodoLasting,
        (ResourceKind::FreeBusy, ..) => Shape::FreeBusy,
        _ => Shape::Span,
    };
    let (length, end_zone) = match (end, duration) {
        (Some((entry, end)), _) => {
            read_end(context, &start, entry, end, kind != ResourceKind::Todo)
        }
        (None, Some((entry, duration))) => {
            let length = Length::signed(&duration);
            if length.is_negative() {
                context.note(DiagnosticKind::EndBeforeStart, Some(entry));
            }
            (positive(length), start.zone.clone())
        }
        (None, None) if start.date_only && kind != ResourceKind::Todo => {
            (Length::Exact(DAY), Zone::Floating)
        }
        (None, None) => (Length::ZERO, start.zone.clone()),
    };
    Some(Event {
        id,
        start,
        length,
        end_zone,
        shape,
    })
}

fn read_end<'c>(
    context: &mut Context<'c, '_>,
    start: &Moment,
    entry: &'c Entry,
    end: Moment,
    whole_day: bool,
) -> (Length, Zone) {
    let zone = if start.is_floating() || end.is_floating() {
        start.zone.clone()
    } else {
        end.zone.clone()
    };
    let seconds = if start.is_floating() {
        end.local - start.local
    } else if end.is_floating() {
        // Fin sans fuseau, ou date seule : lue dans le fuseau du début.
        context.place(end.local, &start.zone, false).at - start.at
    } else {
        end.at - start.at
    };
    let seconds = if start.date_only {
        // Une journée entière ne finit pas au milieu d'un jour.
        seconds
            .div_euclid(DAY)
            .saturating_add(i64::from(seconds.rem_euclid(DAY) > 0))
            * DAY
    } else {
        seconds
    };
    // Une journée écrite avec la même date pour fin dure un jour.
    let same_day = whole_day && start.date_only && seconds == 0;
    if seconds < 0 || same_day {
        context.note(DiagnosticKind::EndBeforeStart, Some(entry));
    }
    let seconds = if same_day { DAY } else { seconds.max(0) };
    (Length::Exact(seconds), zone)
}

fn positive(length: Length) -> Length {
    if length.is_negative() {
        Length::ZERO
    } else {
        length
    }
}
