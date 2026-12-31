// SPDX-License-Identifier: AGPL-3.0-only

//! Lecture d'une série et de ses exceptions.

use super::{
    dates::{self, is_unknown, nominal_text},
    draft::{text, Draft},
    event::{self, length_text, when, zone_said},
    kept::{add, path, Kept},
    overrides::patch,
    rule,
    trace::SeriesTrace,
    EventObject, FixedDates,
};
use crate::{
    civil,
    ical::{
        Calendar, Classification, Component, ComponentId, ComponentKind, Entry, Period, Property,
        ResourceKind, Value,
    },
    json::{derived_uid, Object, ReadOptions},
    recur::{
        moment::{Context, Length, Moment},
        rule::{Frequency, Rule},
        series::{self, in_series, read_added, read_event, Event, Master, Override, Series},
    },
    tz::{Zone, ZoneResolver},
    Budget, DiagnosticKind, Parsed,
};
use serde_json::{json, Value as Json};

const OVERRIDES: &str = "recurrenceOverrides";

/// Ce que partage la lecture des événements d'un agenda.
pub(super) struct Reader<'c, 'z> {
    pub context: Context<'c, 'z>,
    pub options: &'z ReadOptions<'z>,
}

impl<'c> Reader<'c, '_> {
    /// Garde une ligne sans équivalent.
    pub fn keep(&mut self, draft: &mut Draft, entry: &'c Entry) {
        if !draft.kept.line(entry) {
            self.context
                .note(DiagnosticKind::UnconvertedProperty, Some(entry));
        }
    }

    /// Confidentialité d'un `CLASS` ; `None` si elle est inconnue.
    pub fn classification(&self, entry: &Entry) -> Option<Classification> {
        Classification::parse(text(entry)?.trim())
    }

    /// Confidentialité la plus restrictive de ces composants (§2.3.4) ; `None` s'ils n'en disent
    /// rien.
    fn privacy(&self, ids: impl Iterator<Item = ComponentId>) -> Option<&'static str> {
        let components = ids.filter_map(|id| self.context.calendar.component(id));
        let entries = components.flat_map(|one| one.entries_named(&Property::Class));
        // Une valeur inconnue vaut « privé » (RFC 5545 §3.8.1.3).
        let classes = entries.map(|entry| {
            self.classification(entry)
                .unwrap_or(Classification::Private)
        });
        classes.max().map(|class| match class {
            Classification::Public => "public",
            Classification::Private => "private",
            Classification::Confidential => "secret",
        })
    }

    fn uid(&self, component: &Component) -> String {
        let uid = component.text(&Property::Uid);
        match uid
            .filter(|uid| !uid.trim().is_empty())
            .or(self.options.fallback_uid)
        {
            Some(uid) => uid.into(),
            None => derived_uid(self.context.calendar.raw(component)),
        }
    }

    /// Événement sans sa répétition.
    fn draft(&mut self, id: ComponentId, component: &'c Component, privacy: Option<&str>) -> Draft {
        let uid = self.uid(component);
        let mut draft = event::read(self, id, component, uid);
        if let Some(privacy) = privacy {
            draft.put("privacy", privacy);
        }
        draft
    }

    fn component(&self, id: ComponentId) -> Option<&'c Component> {
        self.context.calendar.component(id)
    }
}

/// Événements d'un agenda, dans l'ordre du texte.
pub(super) fn read<'c>(
    calendar: &'c Calendar,
    zones: &ZoneResolver<'c>,
    budget: &mut Budget,
    options: &ReadOptions<'_>,
) -> Parsed<Vec<EventObject>> {
    let mut reader = Reader {
        context: Context::new(calendar, zones, budget),
        options,
    };
    let events = calendar.top_level();
    let events = events.filter(|(_, one)| *one.kind() == ComponentKind::VEvent);
    let events = events.map(|(id, one)| (id, one, ResourceKind::Event));
    let all = series::read_among(&mut reader.context, events);
    let mut objects = Vec::new();
    for series in &all {
        read_series(&mut reader, series, &mut objects);
    }
    objects.sort_by_key(|(id, _)| *id);
    let mut diagnostics = reader.context.diagnostics;
    diagnostics.sort_by_key(|one| one.line);
    Parsed {
        value: objects.into_iter().map(|(_, object)| object).collect(),
        diagnostics,
    }
}

fn read_series<'c>(
    reader: &mut Reader<'c, '_>,
    series: &Series<'c>,
    objects: &mut Vec<(ComponentId, EventObject)>,
) {
    let masters = series.masters.iter().map(|master| master.event.id);
    let overrides = series.overrides.iter().map(|one| one.event.id);
    let undated = series.undated.iter().map(|(id, _)| *id);
    let all: Vec<ComponentId> = masters.chain(overrides).chain(undated).collect();
    let privacy = reader.privacy(all.iter().copied());
    let known = objects.len();
    let first = series
        .masters
        .first()
        .and_then(|master| reader.component(master.event.id));
    // Sans règle ni date ajoutée, une exception n'a pas de série : elle est un objet à elle seule.
    let repeats = first.is_some_and(|component| {
        [Property::Rrule, Property::Rdate]
            .iter()
            .any(|name| component.entry(name).is_some())
    });
    let is_exception = |component: &Component| component.entry(&Property::RecurrenceId).is_some();
    let (lost, alone): (Vec<_>, Vec<_>) = series
        .undated
        .iter()
        .partition(|(_, component)| repeats && is_exception(component));
    for (place, master) in series.masters.iter().enumerate() {
        let (exceptions, lost) = if place == 0 && repeats {
            (series.overrides.as_slice(), lost.as_slice())
        } else {
            Default::default()
        };
        if let Some(object) = read_master(reader, master, exceptions, lost, privacy) {
            objects.push((master.event.id, object));
        }
    }
    if !repeats {
        for exception in &series.overrides {
            let master = series.masters.first();
            if let Some(object) = read_alone(reader, exception, master, privacy) {
                objects.push((exception.event.id, object));
            }
        }
    }
    for (id, component) in alone {
        objects.push((*id, read_undated(reader, *id, component, privacy)));
    }
    for (_, object) in objects.iter_mut().skip(known) {
        object.trace.all.clone_from(&all);
    }
}

/// Événement sans début lisible, ou exception dont la date d'origine est illisible.
fn read_undated<'c>(
    reader: &mut Reader<'c, '_>,
    id: ComponentId,
    component: &'c Component,
    privacy: Option<&str>,
) -> EventObject {
    let mut draft = reader.draft(id, component, privacy);
    let mut fixed = None;
    let is_exception = component.entry(&Property::RecurrenceId).is_some();
    let event = is_exception
        .then(|| {
            read_event(
                &mut reader.context,
                id,
                component,
                ResourceKind::Event,
                None,
            )
        })
        .flatten();
    if let Some(event) = &event {
        let unknown = component
            .entry(&Property::Dtstart)
            .is_some_and(|entry| is_unknown(&reader.context, entry));
        when(reader, &mut draft, component, event, unknown);
    }
    for entry in component.entries() {
        match entry.name() {
            Property::Rrule | Property::Exrule | Property::Rdate | Property::Exdate => {
                fixed = Some(FixedDates::ExtraRules);
            }
            Property::RecurrenceId => {}
            Property::Dtstart | Property::Dtend | Property::Duration if event.is_none() => {}
            _ => continue,
        }
        draft.kept.line(entry);
    }
    let (object, main) = draft.finish(false);
    EventObject {
        object,
        fixed,
        trace: SeriesTrace {
            main,
            ..SeriesTrace::default()
        },
    }
}

/// Le début de cet événement est-il dans un fuseau inconnu ?
fn has_unknown_start(reader: &Reader<'_, '_>, master: &Master<'_>) -> bool {
    let entry = master.entry;
    entry.is_some_and(|entry| is_unknown(&reader.context, entry))
}

/// Exception reçue sans sa série.
fn read_alone<'c>(
    reader: &mut Reader<'c, '_>,
    exception: &Override<'c>,
    master: Option<&Master<'c>>,
    privacy: Option<&str>,
) -> Option<EventObject> {
    let component = reader.component(exception.event.id)?;
    let (mut draft, _) = read_exception(reader, component, exception, privacy, false);
    // Un jour sans heure désigne la date de l'événement qui en a une.
    let master =
        master.filter(|master| exception.origin.date_only && !master.event.start.date_only);
    let shown = match master {
        Some(master) => {
            let origin = in_series(&reader.context, &master.event.start, &exception.origin);
            dates::show(&origin, has_unknown_start(reader, master))
        }
        None => dates::show(
            &exception.origin,
            is_unknown(&reader.context, exception.entry),
        ),
    };
    draft.kept.params(
        "recurrenceId".into(),
        exception.entry,
        zone_said(exception.entry, shown.zone.as_deref()),
    );
    draft.put("recurrenceId", shown.local);
    if let Some(zone) = shown.zone {
        draft.put("recurrenceIdTimeZone", zone);
    }
    extra_dates(&mut draft, component);
    let (object, main) = draft.finish(false);
    Some(EventObject {
        object,
        fixed: exception.following.then_some(FixedDates::ThisAndFuture),
        trace: SeriesTrace {
            main,
            origin: Some(civil::date_time(exception.origin.local)),
            ..SeriesTrace::default()
        },
    })
}

/// Une exception ne se répète pas : ses règles restent dans le texte.
fn extra_dates(draft: &mut Draft, component: &Component) {
    for entry in component.entries() {
        if matches!(
            entry.name(),
            Property::Rrule | Property::Exrule | Property::Rdate | Property::Exdate
        ) {
            draft.kept.line(entry);
        }
    }
    component
        .entries_named(&Property::RecurrenceId)
        .skip(1)
        .for_each(|entry| {
            draft.kept.line(entry);
        });
}

/// Exception et ses dates ; faux si son fuseau n'a pas de nom.
fn read_exception<'c>(
    reader: &mut Reader<'c, '_>,
    component: &'c Component,
    exception: &Override<'c>,
    privacy: Option<&str>,
    series_unknown: bool,
) -> (Draft, bool) {
    let mut draft = reader.draft(exception.event.id, component, privacy);
    let entry = component
        .entry(&Property::Dtstart)
        .unwrap_or(exception.entry);
    // Une date d'origine sans fuseau a pris celui de la série.
    let unknown = match entry.param("TZID") {
        Some(_) => is_unknown(&reader.context, entry),
        None => series_unknown && !matches!(exception.event.start.zone, Zone::Utc | Zone::Floating),
    };
    let named = when(reader, &mut draft, component, &exception.event, unknown);
    (draft, named)
}

/// Dates d'une série, en construction.
struct Dates<'s> {
    start: &'s Moment,
    unknown: bool,
    named: bool,
    /// Le JSON dit toutes les dates vues jusqu'ici.
    exact: bool,
    /// La série n'a qu'une date par jour, à l'heure de son début.
    one_a_day: bool,
    overrides: Object,
    kept: Kept,
}

impl Dates<'_> {
    /// Un jour sans heure ne désigne une date de la série que si elle est la seule du jour.
    fn has_key(&self, date: &Moment) -> bool {
        self.one_a_day || !date.date_only || self.start.date_only
    }

    /// Clé d'une date de la série.
    fn key(&mut self, context: &Context<'_, '_>, date: &Moment) -> String {
        let date = in_series(context, self.start, date);
        // Une heure qui a lieu deux fois ne désigne que la première.
        self.exact &= context.place(date.local, &date.zone, date.date_only).at == date.at;
        dates::show(&date, self.unknown).local
    }

    /// Garde une ligne que rien d'autre ne dit.
    fn keep(&mut self, entry: &Entry) {
        self.kept.line(entry);
        self.exact = false;
    }
}

fn read_master<'c>(
    reader: &mut Reader<'c, '_>,
    master: &Master<'c>,
    exceptions: &[Override<'c>],
    lost: &[&(ComponentId, &'c Component)],
    privacy: Option<&str>,
) -> Option<EventObject> {
    let Event { id, start, .. } = &master.event;
    let component = reader.component(*id)?;
    let mut draft = reader.draft(*id, component, privacy);
    let unknown = has_unknown_start(reader, master);
    let named = when(reader, &mut draft, component, &master.event, unknown);
    let (mut object, main) = draft.finish(false);
    let mut trace = SeriesTrace {
        main,
        ..SeriesTrace::default()
    };
    if !master.recurring {
        return Some(EventObject {
            object,
            fixed: None,
            trace,
        });
    }
    let mut dates = Dates {
        start,
        unknown,
        named,
        exact: true,
        one_a_day: master.rules.iter().all(|rule| {
            let times = [&rule.by_hour, &rule.by_minute, &rule.by_second];
            rule.frequency < Frequency::Hourly && times.iter().all(|times| times.is_empty())
        }) && master.added.iter().all(|added| {
            let date = in_series(&reader.context, start, &added.start);
            (date.local - start.local) % crate::civil::DAY == 0
        }),
        overrides: Object::new(),
        kept: Kept::new("vevent", reader.options.limits),
    };
    let calendar = reader.context.calendar;
    for (id, component) in lost {
        dates.kept.component(calendar, *id, component);
        dates.exact = false;
    }
    let rule = read_rule(reader, component, &mut dates);
    let mut all_named = named;
    let mut following = false;
    for exception in exceptions {
        let Some(component) = reader.component(exception.event.id) else {
            continue;
        };
        dates.exact &= dates.has_key(&exception.origin);
        let key = dates.key(&reader.context, &exception.origin);
        if dates.overrides.contains_key(&key) {
            dates
                .kept
                .component(calendar, exception.event.id, component);
            dates.exact = false;
            continue;
        }
        let (mut wanted, named) = read_exception(reader, component, exception, privacy, unknown);
        // Son fuseau est celui de la série.
        wanted
            .kept
            .params("recurrenceId".into(), exception.entry, &["TZID"]);
        extra_dates(&mut wanted, component);
        all_named &= named;
        following |= exception.following;
        object.insert("start".into(), key.as_str().into());
        let max_path = reader.options.limits.max_path_bytes;
        let (wanted, found) = wanted.finish(false);
        trace.exceptions.insert(key.clone(), found);
        let patch = patch(&object, &wanted, max_path, reader.context.budget);
        dates.overrides.insert(key, patch.into());
    }
    object.insert("start".into(), dates::show(start, unknown).local.into());
    read_excluded(reader, component, &mut dates, &mut trace);
    let length = object.get("duration").cloned();
    read_dates(
        reader,
        component,
        master,
        length.as_ref(),
        &mut dates,
        &mut trace,
    );
    if let Some(rule) = rule {
        object.insert("recurrenceRule".into(), rule.into());
    }
    if !dates.overrides.is_empty() {
        object.insert(OVERRIDES.into(), dates.overrides.into());
    }
    add(&mut object, &mut trace.main, dates.kept);
    let fixed = if !dates.exact {
        Some(FixedDates::ExtraRules)
    } else if following {
        Some(FixedDates::ThisAndFuture)
    } else {
        (!all_named).then_some(FixedDates::UnknownZone)
    };
    Some(EventObject {
        object,
        fixed,
        trace,
    })
}

/// Première règle lisible ; les autres lignes sont gardées.
fn read_rule(
    reader: &Reader<'_, '_>,
    component: &Component,
    dates: &mut Dates<'_>,
) -> Option<Object> {
    let mut found = None;
    for entry in component.entries() {
        match entry.name() {
            Property::Rrule if found.is_none() => {
                let rule = parse(entry).and_then(|rule| {
                    rule.for_start(dates.start.date_only, dates.start.is_floating(), 0)
                });
                let Some(rule) = rule else {
                    dates.keep(entry);
                    continue;
                };
                let (rule, exact) = rule::to_json(&reader.context, &rule, dates.start, dates.named);
                if exact {
                    dates.kept.params("recurrenceRule".into(), entry, &[]);
                } else {
                    dates.keep(entry);
                }
                found = Some(rule);
            }
            Property::Rrule | Property::Exrule => dates.keep(entry),
            _ => {}
        }
    }
    found
}

fn parse(entry: &Entry) -> Option<Rule> {
    match entry.values().first()? {
        Value::Recur(text) => Rule::parse(text).ok().map(|(rule, _)| rule),
        _ => None,
    }
}

/// Dates retirées. Une exception l'emporte sur elles.
fn read_excluded<'c>(
    reader: &mut Reader<'c, '_>,
    component: &'c Component,
    dates: &mut Dates<'_>,
    trace: &mut SeriesTrace,
) {
    for entry in component.entries_named(&Property::Exdate) {
        let mut said = true;
        for (rank, value) in entry.values().iter().enumerate() {
            let Some(date) = reader.context.moment(entry, value) else {
                said = false;
                continue;
            };
            said &= dates.has_key(&date);
            let key = dates.key(&reader.context, &date);
            let place = entry.line().map(|line| (key.clone(), line, rank));
            trace.excluded.extend(place);
            dates
                .overrides
                .entry(key)
                .or_insert_with(|| json!({"excluded": true}));
        }
        if !said {
            dates.keep(entry);
        }
    }
}

/// Dates ajoutées. Une date retirée l'emporte sur elles.
fn read_dates<'c>(
    reader: &mut Reader<'c, '_>,
    component: &'c Component,
    master: &Master<'c>,
    series_length: Option<&Json>,
    dates: &mut Dates<'_>,
    trace: &mut SeriesTrace,
) {
    for entry in component.entries_named(&Property::Rdate) {
        let mut said = true;
        for (rank, value) in entry.values().iter().enumerate() {
            let Some(added) = read_added(&mut reader.context, dates.start, entry, value) else {
                said = false;
                continue;
            };
            // Un instant ajouté à une série en heures flottantes n'a pas d'heure locale fixe.
            if dates.start.is_floating() && !added.start.is_floating() {
                said = false;
                continue;
            }
            let place = |key: &str| entry.line().map(|line| (key.to_string(), line, rank));
            let day = added.start.local.div_euclid(crate::civil::DAY);
            if master.excluded_days.contains(&day) && !dates.start.date_only {
                let hidden = in_series(&reader.context, dates.start, &added.start);
                let hidden = dates::show(&hidden, dates.unknown).local;
                trace.added.extend(place(&hidden));
                continue;
            }
            let key = dates.key(&reader.context, &added.start);
            trace.added.extend(place(&key));
            // La date écrite en premier compte, avec ou sans durée propre.
            if dates.overrides.contains_key(&key) {
                continue;
            }
            let mut patch = Object::new();
            let length = added.period.map(|(length, _)| length);
            let own = period_text(value, length, dates.start);
            let elapsed = elapsed(
                &reader.context,
                dates.start,
                &added.start,
                length.unwrap_or(master.event.length),
            );
            if let Some(text) = elapsed.or_else(|| own.clone()) {
                if series_length != Some(&text) {
                    patch.insert("duration".into(), text);
                }
            }
            if own.is_some() {
                let place = path(&[OVERRIDES, &key]);
                dates.kept.source(place, entry, Some("period"), &["TZID"]);
            }
            dates.overrides.insert(key, patch.into());
        }
        if !said {
            dates.keep(entry);
        }
    }
}

/// Temps écoulé d'une date ajoutée dans un autre fuseau, si ses jours n'y durent pas autant que
/// dans celui de la série.
fn elapsed(
    context: &Context<'_, '_>,
    start: &Moment,
    added: &Moment,
    length: Length,
) -> Option<Json> {
    if added.zone == start.zone {
        return None;
    }
    let end = |from: &Moment| context.after(from, length, &from.zone).at;
    let here = context.place_instant(added.at, &start.zone);
    (end(added) != end(&here)).then(|| dates::exact_text(end(added) - added.at).into())
}

/// Durée propre d'une date ajoutée.
fn period_text(value: &Value, length: Option<Length>, start: &Moment) -> Option<Json> {
    let text = match (value, length?) {
        (Value::Period(period), Length::Nominal { .. }) => match &**period {
            Period::Lasting(_, duration) if !duration.negative => nominal_text(duration),
            _ => length_text(0, start.date_only),
        },
        (_, Length::Exact(seconds)) => length_text(seconds, start.date_only),
        _ => return None,
    };
    Some(text.into())
}
