// SPDX-License-Identifier: AGPL-3.0-only

//! Occurrences d'une fenêtre (écrit pour Lyxal).

use super::{
    cursor::horizon_start,
    moment::{Context, Length, Moment, ZonedMoment},
    series::{self, whole, Edge, Event, Key, Master, Override, Series},
    starts::{contains, RuleStarts},
};
use crate::{
    civil::DAY,
    ical::{
        Calendar, Component, ComponentId, ComponentKind, Period, Property, ResourceKind, Value,
    },
    tz::{Zone, ZoneResolver},
    Budget, Diagnostic, DiagnosticKind,
};
use jiff::Timestamp;
use std::collections::HashSet;

/// Occurrences rendues pour un agenda.
const MAX_OCCURRENCES: usize = 3_000;
/// Travail compté en plus pour une date lue puis exclue, ou placée hors de la fenêtre : elle coûte
/// plus qu'un pas de règle. Une série ordinaire n'en a presque pas.
const DATE_FOR_NOTHING: u64 = 5;

/// Fenêtre de temps, fin exclue.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Window {
    /// Début ; `None` pour remonter jusqu'au début des séries.
    pub start: Option<Timestamp>,
    /// Fin.
    pub end: Timestamp,
}

/// Occurrence d'un événement, d'une tâche ou d'une note.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Occurrence {
    /// Composant qui la décrit : le maître, ou une exception.
    pub component: ComponentId,
    /// Date d'origine dans la série ; `None` si le composant ne se répète pas. Dans une série sans
    /// fuseau, son heure est l'heure écrite, même sautée par le fuseau de l'agenda.
    pub recurrence_id: Option<ZonedMoment>,
    /// Début.
    pub start: ZonedMoment,
    /// Fin.
    pub end: ZonedMoment,
}

/// Occurrences trouvées, triées par début.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Expansion {
    /// Occurrences.
    pub occurrences: Vec<Occurrence>,
    /// Faux si d'autres occurrences peuvent manquer : budget épuisé, plus de 3 000 occurrences, ou
    /// plus de quatre règles.
    pub complete: bool,
    /// Anomalies.
    pub diagnostics: Vec<Diagnostic>,
}

/// Réponse de [`overlaps`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Overlap {
    /// Une occurrence au moins touche la fenêtre.
    Yes,
    /// Aucune.
    No,
    /// Budget épuisé, ou aucune date lisible : une recherche garde l'objet, une disponibilité le
    /// signale.
    Unknown,
}

/// Occurrences de `calendar` dans la fenêtre. Une date sans fuseau est placée dans celui de
/// l'agenda ([`ZoneResolver::default_zone`]).
///
/// Une tâche sans date ne donne aucune occurrence ; voir [`overlaps`].
pub fn expand(
    calendar: &Calendar,
    window: &Window,
    zones: &ZoneResolver<'_>,
    budget: &mut Budget,
) -> Expansion {
    let mut context = Context::new(calendar, zones, budget);
    let series = series::read(&mut context);
    expanded(context, &series, window)
}

/// Disponibilités (`AVAILABLE`, RFC 7953) de `parent` dans la fenêtre : elles se répètent comme un
/// événement.
pub(crate) fn expand_available(
    calendar: &Calendar,
    parent: ComponentId,
    window: &Window,
    zones: &ZoneResolver<'_>,
    budget: &mut Budget,
) -> Expansion {
    let mut context = Context::new(calendar, zones, budget);
    let children = calendar.children(parent);
    let children = children.filter(|(_, one)| *one.kind() == ComponentKind::Available);
    let children = children.map(|(id, one)| (id, one, ResourceKind::Event));
    let series = series::read_among(&mut context, children);
    expanded(context, &series, window)
}

/// Occurrence, et l'heure écrite de sa date d'origine dans la forme de la série.
pub(crate) struct Dated {
    pub occurrence: Occurrence,
    /// `None` si le composant ne se répète pas.
    pub origin: Option<Moment>,
}

/// Comme [`expand`], avec la date d'origine de chacune ; faux s'il peut en manquer.
pub(crate) fn expand_dated(
    calendar: &Calendar,
    window: &Window,
    zones: &ZoneResolver<'_>,
    budget: &mut Budget,
) -> (Vec<Dated>, bool) {
    let mut context = Context::new(calendar, zones, budget);
    let all = series::read(&mut context);
    let mut search = Search::new(window, MAX_OCCURRENCES);
    for series in &all {
        search.series(&mut context, series);
    }
    search.sort();
    let complete = search.complete && !context.budget.is_exhausted();
    (search.dated(&context, &all), complete)
}

/// Occurrences du maître `component` à ces dates d'origine, à l'heure locale de la série, ou en UTC
/// si `utc` ; `None` pour une date qu'elle n'a pas.
pub(crate) fn at_origins(
    calendar: &Calendar,
    component: ComponentId,
    dates: &[i64],
    utc: bool,
    zones: &ZoneResolver<'_>,
    budget: &mut Budget,
) -> Vec<Option<Dated>> {
    let mut context = Context::new(calendar, zones, budget);
    let all = series::read(&mut context);
    let found = all.iter().find_map(|series| {
        let mut masters = series.masters.iter().enumerate();
        let (rank, master) = masters.find(|(_, master)| master.event.id == component)?;
        Some((series, rank, master))
    });
    let Some((series, rank, master)) = found else {
        return dates.iter().map(|_| None).collect();
    };
    // Les exceptions sont celles du premier maître.
    let overrides: &[Override<'_>] = if rank == 0 { &series.overrides } else { &[] };
    let everything = Window {
        start: None,
        end: Timestamp::MAX,
    };
    let one = |date: &i64| {
        let start = &master.event.start;
        let date = if utc {
            context.place_instant(*date, &start.zone).local
        } else {
            *date
        };
        let mut search = Search::new(&everything, MAX_OCCURRENCES);
        search.only = Some(date);
        search.series = 1;
        if search.overrides(&mut context, overrides, Some(start)) {
            search.master(&mut context, master, overrides);
        }
        search.sort();
        let one = std::slice::from_ref(series);
        search.dated(&context, one).into_iter().next()
    };
    dates.iter().map(one).collect()
}

fn expanded<'c>(mut context: Context<'c, '_>, series: &[Series<'c>], window: &Window) -> Expansion {
    let mut search = Search::new(window, MAX_OCCURRENCES);
    for series in series {
        search.series(&mut context, series);
    }
    search.sort();
    let complete = search.complete && !context.budget.is_exhausted();
    if complete {
        for series in series {
            search.note_orphans(&mut context, series);
        }
    }
    Expansion {
        occurrences: search
            .found
            .into_iter()
            .map(|found| found.occurrence)
            .collect(),
        complete,
        diagnostics: context.diagnostics,
    }
}

/// L'agenda a-t-il une occurrence dans la fenêtre (RFC 4791 §9.9) ? Moins coûteux
/// qu'[`expand`] : le calcul s'arrête à la première.
pub fn overlaps(
    calendar: &Calendar,
    window: &Window,
    zones: &ZoneResolver<'_>,
    budget: &mut Budget,
) -> Overlap {
    let mut context = Context::new(calendar, zones, budget);
    let series = series::read(&mut context);
    let mut search = Search::new(window, 1);
    let mut unknown = false;
    for series in &series {
        for (_, component) in &series.undated {
            match search.undated(&mut context, component) {
                Overlap::Yes => return Overlap::Yes,
                Overlap::Unknown => unknown = true,
                Overlap::No => {}
            }
        }
        search.series(&mut context, series);
        if !search.found.is_empty() {
            return Overlap::Yes;
        }
    }
    if unknown || !search.complete || context.budget.is_exhausted() {
        Overlap::Unknown
    } else {
        Overlap::No
    }
}

/// Exceptions sans effet dans la fenêtre : ni leur date, ni celle qu'elles remplacent ne la
/// touchent. Aucune si le budget ne permet plus d'en juger.
pub(crate) fn unaffected(
    calendar: &Calendar,
    window: &Window,
    zones: &ZoneResolver<'_>,
    budget: &mut Budget,
) -> Vec<ComponentId> {
    let mut context = Context::new(calendar, zones, budget);
    let search = Search::new(window, 1);
    let mut found = Vec::new();
    for series in &series::read(&mut context) {
        for exception in &series.overrides {
            let event = &exception.event;
            let origin = &exception.origin;
            let end = context.after(&event.start, event.length, &event.end_zone);
            let replaced = series.masters.first().is_some_and(|master| {
                let end = context.after(origin, master.event.length, &master.event.end_zone);
                search.meets(&master.event, origin, &end)
            });
            let follows = exception.following && (origin.at, false) < search.to;
            if !(replaced || follows || search.meets(event, &event.start, &end)) {
                found.push(event.id);
            }
        }
    }
    if context.budget.is_exhausted() {
        found.clear();
    }
    found
}

/// Occurrence trouvée et ce qui sert à la trier.
struct Found {
    series: usize,
    at: i64,
    /// Date d'origine : instant, ou heure locale d'une série sans fuseau.
    key: i64,
    /// Heure écrite de la date d'origine.
    written: i64,
    occurrence: Occurrence,
}

/// Recherche en cours.
struct Search {
    /// Début ; la plus petite valeur s'il n'y en a pas.
    from: Edge,
    to: Edge,
    limit: usize,
    found: Vec<Found>,
    complete: bool,
    series: usize,
    /// La fenêtre finit avant de commencer.
    empty: bool,
    /// Seule date d'origine cherchée : heure écrite, dans la forme de la série.
    only: Option<i64>,
}

/// Bord d'une fenêtre. `jiff` compte la fraction vers zéro : négative avant 1970.
fn edge(at: Timestamp) -> Edge {
    let fraction = at.subsec_nanosecond();
    (at.as_second() - i64::from(fraction < 0), fraction != 0)
}

/// Décalage et durée qui s'appliquent à partir d'une date d'origine (`RANGE=THISANDFUTURE`).
struct Variant<'s> {
    from: i64,
    shift: i64,
    event: &'s Event,
}

/// Plage d'heures locales à parcourir pour trouver tout ce qui touche la fenêtre.
struct Range {
    lower: i64,
    upper: i64,
}

impl Search {
    fn new(window: &Window, limit: usize) -> Self {
        Self {
            from: window.start.map_or(whole(i64::MIN), edge),
            to: edge(window.end),
            limit,
            found: Vec::new(),
            complete: true,
            series: 0,
            empty: window.start.is_some_and(|start| start >= window.end),
            only: None,
        }
    }

    /// Ajoute les occurrences d'une série ; s'arrête à la limite.
    fn series(&mut self, context: &mut Context<'_, '_>, series: &Series<'_>) {
        if self.empty {
            return;
        }
        self.series += 1;
        let start = series.masters.first().map(|master| &master.event.start);
        if !self.overrides(context, &series.overrides, start) {
            return;
        }
        let mut followers = series.overrides.as_slice();
        for master in &series.masters {
            if !self.master(context, master, followers) {
                return;
            }
            // Deux maîtres de même `UID` : les exceptions sont celles du premier.
            followers = &[];
        }
    }

    /// Ajoute les exceptions d'une série qui commence en `start`. Faux s'il faut s'arrêter.
    fn overrides(
        &mut self,
        context: &mut Context<'_, '_>,
        overrides: &[Override<'_>],
        start: Option<&Moment>,
    ) -> bool {
        for exception in overrides {
            if self.is_other(context, start, &exception.origin) {
                continue;
            }
            let event = &exception.event;
            let end = context.after(&event.start, event.length, &event.end_zone);
            if self.meets(event, &event.start, &end) {
                let key = exception.origin.at;
                if !self.push(
                    context,
                    event,
                    key,
                    Some(&exception.origin),
                    &event.start,
                    &end,
                ) {
                    return false;
                }
            }
        }
        true
    }

    /// Une autre date que celle qui est cherchée ?
    fn is_other(&self, context: &Context<'_, '_>, start: Option<&Moment>, origin: &Moment) -> bool {
        self.only.is_some_and(|only| {
            let date = start.map(|start| series::in_series(context, start, origin));
            date.map_or(origin.local, |date| date.local) != only
        })
    }

    /// Occurrences triées, avec leur date d'origine.
    fn dated(self, context: &Context<'_, '_>, all: &[Series<'_>]) -> Vec<Dated> {
        let found = self.found.into_iter();
        let dated = found.map(|found| {
            let series = found.series.checked_sub(1).and_then(|rank| all.get(rank));
            let masters = series.map_or(&[][..], |series| &series.masters);
            let master = masters
                .iter()
                .find(|master| master.event.id == found.occurrence.component)
                .or(masters.first());
            let origin = found.occurrence.recurrence_id.as_ref().map(|date| {
                let mut origin = Moment::from(date);
                origin.local = found.written;
                match master {
                    Some(master) => series::in_series(context, &master.event.start, &origin),
                    None => origin,
                }
            });
            Dated {
                occurrence: found.occurrence,
                origin,
            }
        });
        dated.collect()
    }

    fn master(
        &mut self,
        context: &mut Context<'_, '_>,
        master: &Master<'_>,
        overrides: &[Override<'_>],
    ) -> bool {
        self.complete &= !master.truncated;
        let start = &master.event.start;
        let variants = variants(context, &master.event, overrides);
        let range = self.range(context, master, &variants);
        let mut skipped = Skipped::new(context, master, overrides);
        let zone = context.effective(&start.zone).clone();
        for rule in &master.excluded_rules {
            let mut starts = RuleStarts::new(
                rule,
                start.local,
                &zone,
                range.lower,
                range.upper,
                context.budget,
            );
            while let Some(local) = starts.next(context.budget) {
                context.budget.spend(DATE_FOR_NOTHING);
                skipped.exact.insert(if start.is_floating() {
                    local
                } else {
                    zone.instant(local)
                });
            }
        }
        // Des exclusions manquent : rien de ce qui suit ne serait sûr.
        if context.budget.is_exhausted() {
            return false;
        }
        for added in &master.added {
            let period = added.period.as_ref();
            if !self.candidate(context, master, &variants, &skipped, &added.start, period) {
                return false;
            }
        }
        if !self.candidate(context, master, &variants, &skipped, start, None) {
            return false;
        }
        for rule in &master.rules {
            let before = self.found.len();
            let mut starts = RuleStarts::new(
                rule,
                start.local,
                &zone,
                range.lower,
                range.upper,
                context.budget,
            );
            while let Some(local) = starts.next(context.budget) {
                let origin = context.place(local, &start.zone, start.date_only);
                // Une limite par règle : après le tri, les premières de l'union sont justes.
                if self.found.len() - before >= self.limit {
                    self.complete = false;
                    break;
                }
                if !self.candidate(context, master, &variants, &skipped, &origin, None) {
                    return false;
                }
            }
        }
        true
    }

    /// Heures locales de la série entre lesquelles un début peut toucher la fenêtre : la durée et
    /// le décalage les plus longs, et deux jours pour les changements d'heure.
    fn range(
        &self,
        context: &Context<'_, '_>,
        master: &Master<'_>,
        variants: &[Variant<'_>],
    ) -> Range {
        if let Some(only) = self.only {
            return Range {
                lower: only,
                upper: only,
            };
        }
        let reach = variants
            .iter()
            .map(|variant| {
                variant
                    .event
                    .length
                    .reach()
                    .saturating_add(variant.shift.saturating_abs())
            })
            .chain(
                master
                    .added
                    .iter()
                    .filter_map(|added| Some(added.period.as_ref()?.0.reach())),
            )
            .fold(master.event.length.reach(), i64::max)
            .saturating_add(2 * DAY);
        let zone = context.effective(&master.event.start.zone);
        Range {
            lower: if self.from.0 == i64::MIN {
                horizon_start()
            } else {
                zone.local(self.from.0).saturating_sub(reach)
            },
            upper: zone.local(self.to.0).saturating_add(reach),
        }
    }

    /// Examine une date de la série. Faux s'il faut s'arrêter.
    fn candidate(
        &mut self,
        context: &mut Context<'_, '_>,
        master: &Master<'_>,
        variants: &[Variant<'_>],
        skipped: &Skipped,
        origin: &Moment,
        period: Option<&(Length, Zone)>,
    ) -> bool {
        if self.is_other(context, Some(&master.event.start), origin) {
            return context.budget.spend(1);
        }
        // Dans une série sans fuseau, une date se désigne par son heure locale, même dite avec un fuseau
        let key = if origin.is_floating() || master.event.start.is_floating() {
            origin.local
        } else {
            origin.at
        };
        if skipped.contains(key, origin) {
            return true;
        }
        let variant = variants
            .iter()
            .rev()
            .find(|variant| variant.from < origin.at);
        let (event, start) = match variant {
            Some(variant) => {
                let target = &variant.event.start;
                let local = local_in(context, origin, target).saturating_add(variant.shift);
                (
                    variant.event,
                    context.place(local, &target.zone, target.date_only),
                )
            }
            None => (&master.event, origin.clone()),
        };
        let (length, end_zone) = match period {
            Some((length, zone)) => (*length, zone),
            None => (event.length, &event.end_zone),
        };
        let end = context.after(&start, length, end_zone);
        if !self.meets(event, &start, &end) {
            return context.budget.spend(DATE_FOR_NOTHING);
        }
        let origin = master.recurring.then_some(origin);
        self.push(context, event, key, origin, &start, &end)
    }

    fn meets(&self, event: &Event, start: &Moment, end: &Moment) -> bool {
        event.shape.meets(start.at, end.at, self.from, self.to)
    }

    fn push(
        &mut self,
        context: &mut Context<'_, '_>,
        event: &Event,
        key: i64,
        origin: Option<&Moment>,
        start: &Moment,
        end: &Moment,
    ) -> bool {
        if !context.budget.take_occurrence() {
            return false;
        }
        self.found.push(Found {
            series: self.series,
            at: start.at,
            key,
            written: origin.map_or(start.local, |origin| origin.local),
            occurrence: Occurrence {
                component: event.id,
                recurrence_id: origin.map(Moment::identity),
                start: start.shown(),
                end: end.shown(),
            },
        });
        // `overlaps` se contente de la première.
        self.limit > 1
    }

    /// Trie par début, retire les doublons d'une date donnée par plusieurs règles, applique la
    /// limite.
    fn sort(&mut self) {
        // Le tri est stable : une date ajoutée avec sa durée, lue avant les règles, l'emporte.
        self.found.sort_by_key(|found| {
            (
                found.at,
                found.series,
                found.occurrence.component,
                found.key,
            )
        });
        self.found.dedup_by_key(|found| {
            (
                found.at,
                found.series,
                found.occurrence.component,
                found.key,
            )
        });
        if self.found.len() > self.limit {
            self.found.truncate(self.limit);
            self.complete = false;
        }
    }

    /// Signale les exceptions rendues dont la date n'est pas dans la série, et un début que ses
    /// règles ne donnent pas.
    fn note_orphans(&self, context: &mut Context<'_, '_>, series: &Series<'_>) {
        let Some(master) = series.masters.first() else {
            return;
        };
        let start = &master.event.start;
        if !master.rules.is_empty()
            && !master
                .rules
                .iter()
                .any(|rule| contains(rule, start.local, context.budget))
        {
            context.note(DiagnosticKind::StartOutsideRule, master.entry);
        }
        if master.unfinished {
            return;
        }
        let shown: HashSet<ComponentId> = self
            .found
            .iter()
            .map(|found| found.occurrence.component)
            .collect();
        let overrides = || {
            series
                .overrides
                .iter()
                .filter(|exception| shown.contains(&exception.event.id))
        };
        let Some(last) = overrides().map(|exception| exception.origin.at).max() else {
            return;
        };
        let known = KnownDates::of(context, master, last);
        for exception in overrides() {
            let found = known.contains(context, master, &exception.origin);
            if context.budget.is_exhausted() {
                return;
            }
            if !found {
                context.note(DiagnosticKind::OrphanOverride, Some(exception.entry));
            }
        }
    }

    /// Composant sans date (RFC 4791 §9.9) : une tâche est toujours trouvée, sauf si elle dit
    /// quand elle a été créée ou finie.
    fn undated(&self, context: &mut Context<'_, '_>, component: &Component) -> Overlap {
        let from_bool = |found| if found { Overlap::Yes } else { Overlap::No };
        let instant = |name| match component.entry(&name)?.values().first()? {
            Value::DateTime(value) => Some(whole(crate::civil::seconds(value.local))),
            _ => None,
        };
        match component.kind() {
            ComponentKind::VTodo => {
                let (from, to) = (self.from, self.to);
                from_bool(
                    match (instant(Property::Completed), instant(Property::Created)) {
                        (Some(completed), Some(created)) => {
                            (from <= created || from <= completed)
                                && (to >= created || to >= completed)
                        }
                        (Some(completed), None) => from <= completed && to >= completed,
                        (None, Some(created)) => to > created,
                        (None, None) => true,
                    },
                )
            }
            ComponentKind::VFreeBusy => {
                let mut found = false;
                for entry in component.entries_named(&Property::Freebusy) {
                    for value in entry.values() {
                        context.budget.spend(1);
                        let Value::Period(period) = value else {
                            continue;
                        };
                        let (start, end) = match **period {
                            Period::Range(start, end) => {
                                (start.local, crate::civil::seconds(end.local))
                            }
                            Period::Lasting(start, duration) => {
                                let at = context.place(
                                    crate::civil::seconds(start.local),
                                    &Zone::Utc,
                                    false,
                                );
                                let end = context.after(&at, Length::signed(&duration), &Zone::Utc);
                                (start.local, end.at)
                            }
                        };
                        found |=
                            self.from < whole(end) && self.to > whole(crate::civil::seconds(start));
                    }
                }
                from_bool(found)
            }
            ComponentKind::VJournal => Overlap::No,
            _ => Overlap::Unknown,
        }
    }
}

/// Dates de la série à ne pas rendre : exclues, ou remplacées par une exception.
struct Skipped<'m> {
    master: &'m HashSet<i64>,
    master_days: &'m HashSet<i64>,
    exact: HashSet<i64>,
    days: HashSet<i64>,
}

impl<'m> Skipped<'m> {
    fn new(context: &Context<'_, '_>, master: &'m Master<'_>, overrides: &[Override<'_>]) -> Self {
        let mut skipped = Self {
            master: &master.excluded,
            master_days: &master.excluded_days,
            exact: HashSet::new(),
            days: HashSet::new(),
        };
        for exception in overrides {
            match series::key(context, &master.event.start, &exception.origin) {
                Key::Exact(at) => skipped.exact.insert(at),
                Key::Day(day) => skipped.days.insert(day),
            };
        }
        skipped
    }

    fn contains(&self, key: i64, origin: &Moment) -> bool {
        let day = origin.local.div_euclid(DAY);
        self.master.contains(&key)
            || self.exact.contains(&key)
            || (!self.master_days.is_empty() && self.master_days.contains(&day))
            || (!self.days.is_empty() && self.days.contains(&day))
    }
}

/// Exceptions `THISANDFUTURE`, dans l'ordre des dates.
fn variants<'s>(
    context: &Context<'_, '_>,
    master: &Event,
    overrides: &'s [Override<'_>],
) -> Vec<Variant<'s>> {
    overrides
        .iter()
        .filter(|exception| exception.following)
        .map(|exception| {
            let start = &exception.event.start;
            let origin = series::in_series(context, &master.start, &exception.origin);
            Variant {
                from: origin.at,
                shift: start.local - local_in(context, &origin, start),
                event: &exception.event,
            }
        })
        .collect()
}

/// Heure locale de `moment` dans le fuseau de `target`.
fn local_in(context: &Context<'_, '_>, moment: &Moment, target: &Moment) -> i64 {
    if moment.is_floating() || target.is_floating() || moment.zone == target.zone {
        moment.local
    } else {
        context.effective(&target.zone).local(moment.at)
    }
}

/// Dates d'une série qui s'obtiennent en une seule lecture : début, dates ajoutées, règles à
/// `COUNT`.
struct KnownDates {
    exact: HashSet<i64>,
    days: HashSet<i64>,
}

impl KnownDates {
    /// Dates jusqu'à l'instant `last`.
    fn of(context: &mut Context<'_, '_>, master: &Master<'_>, last: i64) -> Self {
        let start = &master.event.start;
        let mut known = Self {
            exact: HashSet::new(),
            days: HashSet::new(),
        };
        known.add(context, start, start);
        for added in &master.added {
            known.add(context, start, &added.start);
        }
        let zone = context.effective(&start.zone).clone();
        let upper = zone.local(last).saturating_add(2 * DAY);
        for rule in master.rules.iter().filter(|rule| rule.count.is_some()) {
            let mut starts =
                RuleStarts::new(rule, start.local, &zone, i64::MIN, upper, context.budget);
            while let Some(local) = starts.next(context.budget) {
                let moment = context.place(local, &start.zone, start.date_only);
                known.add(context, start, &moment);
            }
        }
        known
    }

    fn add(&mut self, context: &Context<'_, '_>, start: &Moment, moment: &Moment) {
        if let Key::Exact(at) = series::key(context, start, moment) {
            self.exact.insert(at);
        }
        self.days.insert(moment.local.div_euclid(DAY));
    }

    /// Une exception d'origine `origin` remplace-t-elle une date de la série ? Une règle sans
    /// `COUNT` n'est lue qu'autour de cette date.
    fn contains(
        &self,
        context: &mut Context<'_, '_>,
        master: &Master<'_>,
        origin: &Moment,
    ) -> bool {
        let start = &master.event.start;
        let wanted = series::key(context, start, origin);
        let known = match wanted {
            Key::Exact(at) => self.exact.contains(&at),
            Key::Day(day) => self.days.contains(&day),
        };
        if known {
            return true;
        }
        let zone = context.effective(&start.zone).clone();
        let near = series::in_series(context, start, origin).local;
        for rule in master.rules.iter().filter(|rule| rule.count.is_none()) {
            let (lower, upper) = (near - DAY, near + DAY);
            let mut starts =
                RuleStarts::new(rule, start.local, &zone, lower, upper, context.budget);
            while let Some(local) = starts.next(context.budget) {
                let moment = context.place(local, &start.zone, start.date_only);
                let found = match wanted {
                    Key::Day(day) => moment.local.div_euclid(DAY) == day,
                    exact => series::key(context, start, &moment) == exact,
                };
                if found {
                    return true;
                }
            }
        }
        false
    }
}
