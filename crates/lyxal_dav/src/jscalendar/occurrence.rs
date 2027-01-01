// SPDX-License-Identifier: AGPL-3.0-only

//! Dates d'une série, une par une : celles d'une fenêtre, l'objet entier de l'une d'elles, et la
//! série dont l'une d'elles change.

use super::{
    dates::{self, UTC},
    overrides::{patch, size_of, SERIES_ONLY},
    write::wanted::{occurrence, restore_occurrence, Wanted, OVERRIDES},
    EventObject, EventView,
};
use crate::{
    civil,
    ical::Property,
    json::{check_received, widened, ConvertError, JsonLimit, JsonLimits, Object},
    recur::{
        at_origins, expand_dated,
        moment::{Context, Moment},
        Window, ZonedMoment,
    },
    tz::{Zone, ZoneResolver},
    Budget,
};
use jiff::civil::DateTime;
use serde_json::{json, Value};
use std::{
    borrow::Cow,
    collections::{HashMap, HashSet},
    fmt,
    str::FromStr,
};

/// Date d'origine d'une occurrence, à l'heure locale de la série : `20250305T090000`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RecurrenceKey(DateTime);

impl From<DateTime> for RecurrenceKey {
    fn from(date: DateTime) -> Self {
        Self(date)
    }
}

impl fmt::Display for RecurrenceKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (day, time) = (self.0.date(), self.0.time());
        write!(
            f,
            "{:04}{:02}{:02}T{:02}{:02}{:02}",
            day.year().max(0),
            day.month(),
            day.day(),
            time.hour(),
            time.minute(),
            time.second()
        )
    }
}

impl FromStr for RecurrenceKey {
    type Err = ConvertError;

    /// Seule la forme écrite par `Display` est lue.
    fn from_str(text: &str) -> Result<Self, ConvertError> {
        let date = DateTime::strptime("%Y%m%dT%H%M%S", text);
        let key = date.ok().map(Self).filter(|key| key.to_string() == text);
        key.ok_or_else(|| ConvertError::invalid("recurrenceId"))
    }
}

impl RecurrenceKey {
    /// `LocalDateTime` : la clé de `recurrenceOverrides`.
    pub fn local(self) -> String {
        dates::local_text(civil::seconds(self.0))
    }

    /// Date que dit une clé de `recurrenceOverrides`.
    pub fn from_local(text: &str) -> Option<Self> {
        let seconds = super::write::dates::local(text)?;
        Some(Self(civil::date_time(seconds)))
    }
}

/// Une occurrence dans le temps.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EventOccurrence {
    /// Rang de l'objet dans [`EventView::objects`].
    pub object: usize,
    /// Date d'origine, si l'objet est une série.
    pub key: Option<RecurrenceKey>,
    /// Début.
    pub start: ZonedMoment,
    /// Fin.
    pub end: ZonedMoment,
}

/// Occurrences d'une fenêtre, triées par début.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EventOccurrences {
    /// Occurrences.
    pub found: Vec<EventOccurrence>,
    /// Faux s'il peut en manquer : budget épuisé, plus de 3 000, ou trop de règles.
    pub complete: bool,
}

impl EventView<'_> {
    /// Occurrences dans une fenêtre, selon le texte : justes même pour une série dont l'objet ne
    /// montre pas toutes les dates. Une date sans fuseau est placée dans celui de `zones`.
    ///
    /// Deux dates à la même heure locale (retour à l'heure d'hiver) ont la même clé : la première
    /// est rendue.
    pub fn occurrences(
        &self,
        window: &Window,
        zones: &ZoneResolver<'_>,
        budget: &mut Budget,
    ) -> EventOccurrences {
        let (all, complete) = expand_dated(self.calendar, window, zones, budget);
        let mut objects = HashMap::new();
        // Une seconde exception de la même date n'est pas dans l'objet : elle n'est pas rendue.
        for (rank, object) in self.objects.iter().enumerate() {
            let traces = [&object.trace.main].into_iter();
            let traces = traces.chain(object.trace.exceptions.values());
            objects.extend(traces.filter_map(|trace| Some((trace.id?, rank))));
        }
        let mut seen = HashSet::new();
        let found = all.into_iter().filter_map(|one| {
            let object = *objects.get(&one.occurrence.component)?;
            let event = self.objects.get(object)?;
            let origin = one.origin.filter(|_| event.is_series());
            let key = origin.map(|origin| {
                let seconds = if event.is_in_utc() {
                    origin.at
                } else {
                    origin.local
                };
                RecurrenceKey(civil::date_time(seconds))
            });
            let is_new = key.is_none_or(|key| seen.insert((object, key)));
            is_new.then_some(EventOccurrence {
                object,
                key,
                start: one.occurrence.start,
                end: one.occurrence.end,
            })
        });
        EventOccurrences {
            found: found.collect(),
            complete,
        }
    }

    /// Début de l'événement ou de la série, tel que l'écrit le texte.
    pub fn start(
        &self,
        object: usize,
        zones: &ZoneResolver<'_>,
        budget: &mut Budget,
    ) -> Option<ZonedMoment> {
        let component = self.objects.get(object)?.trace.main.id?;
        let entry = self
            .calendar
            .component(component)?
            .entry(&Property::Dtstart)?;
        let mut context = Context::new(self.calendar, zones, budget);
        let start = context.moment(entry, entry.values().first()?)?;
        Some(start.shown())
    }

    /// Occurrences entières d'une série, sans `iCalendar`, à leurs dates d'origine : début et
    /// `recurrenceId` posés, sans règle ni exceptions. `None` pour une date que la série n'a pas.
    pub fn occurrences_at(
        &self,
        object: usize,
        keys: &[RecurrenceKey],
        zones: &ZoneResolver<'_>,
        budget: &mut Budget,
    ) -> Result<Vec<Option<Object>>, ConvertError> {
        let found = self.dated(object, keys, zones, budget)?;
        let found = found.into_iter();
        Ok(found.map(|one| Some(super::public(&one?))).collect())
    }

    /// Série dont ces occurrences disent ce qui est voulu, ou n'existent plus (`None`) : à remettre
    /// à [`EventView::edits`], seul juge de ce que le texte peut porter. Une occurrence voulue est
    /// celle que rend [`EventView::occurrences_at`], modifiée.
    pub fn with_occurrences(
        &self,
        object: usize,
        changes: &[(RecurrenceKey, Option<&Object>)],
        zones: &ZoneResolver<'_>,
        budget: &mut Budget,
    ) -> Result<Object, ConvertError> {
        let limits = self.options.limits;
        let keys: Vec<_> = changes.iter().map(|(key, _)| *key).collect();
        let known = self.dated(object, &keys, zones, budget)?;
        let mut series = self.objects.get(object).map(|one| one.object.clone());
        let series = series.get_or_insert_default();
        let old = series.clone();
        for ((key, wanted), known) in changes.iter().zip(known) {
            let known = known.ok_or_else(|| ConvertError::invalid("recurrenceId"))?;
            let said = match wanted {
                None => json!({"excluded": true}),
                Some(wanted) => {
                    check_received(wanted, &widened(limits, &known))?;
                    let mut wanted = (*wanted).clone();
                    restore_occurrence(&known, &mut wanted);
                    if wanted == known {
                        continue;
                    }
                    let other = SERIES_ONLY
                        .iter()
                        .find(|name| wanted.get(**name) != known.get(**name));
                    if let Some(name) = other {
                        return Err(ConvertError::invalid(name));
                    }
                    let mut base = old.clone();
                    occurrence(&mut base, &key.local(), None, limits)?;
                    patch(&base, &wanted, limits.max_path_bytes, budget).into()
                }
            };
            let overrides = series.entry(OVERRIDES).or_insert_with(|| json!({}));
            if let Some(overrides) = overrides.as_object_mut() {
                overrides.insert(key.local(), said);
            }
        }
        exhausted(budget)?;
        Ok(std::mem::take(series))
    }

    /// Occurrences entières, avec ce qui décrit le texte.
    fn dated(
        &self,
        object: usize,
        keys: &[RecurrenceKey],
        zones: &ZoneResolver<'_>,
        budget: &mut Budget,
    ) -> Result<Vec<Option<Object>>, ConvertError> {
        let event = self.objects.get(object);
        let event = event.ok_or_else(|| ConvertError::invalid(""))?;
        let Some(main) = event.trace.main.id.filter(|_| event.is_series()) else {
            return Ok(vec![None; keys.len()]);
        };
        let dates: Vec<i64> = keys.iter().map(|key| civil::seconds(key.0)).collect();
        let utc = event.is_in_utc();
        let found = at_origins(self.calendar, main, &dates, utc, zones, budget);
        exhausted(budget)?;
        // Chaque date relit toute la série
        let weight = u64::try_from(size_of(&event.object) / 64).unwrap_or(u64::MAX);
        let mut all = Vec::with_capacity(keys.len());
        for (key, found) in keys.iter().zip(found) {
            let Some(found) = found else {
                all.push(None);
                continue;
            };
            budget.spend(weight.saturating_add(1));
            exhausted(budget)?;
            let key = key.local();
            let own = Wanted::patch(&event.object, &key);
            // Une exception « et les suivantes » décrit aussi les dates d'après.
            let component = found.occurrence.component;
            let mut exceptions = event.trace.exceptions.iter();
            let follows = exceptions
                .find(|(_, trace)| trace.id == Some(component))
                .filter(|(origin, _)| **origin != key);
            let said = match follows {
                Some((origin, _)) => Wanted::patch(&event.object, origin),
                None => own,
            };
            let mut one = event.object.clone();
            let limits = widened(self.options.limits, &event.object);
            let said = said.map(Cow::Borrowed);
            occurrence(&mut one, &key, said, &limits)?;
            let start = &found.occurrence.start;
            if !one.contains_key("timeZone") && start.zone != Zone::Floating && own.is_none() {
                // Un instant ajouté à une série sans fuseau.
                let shown = dates::show(&Moment::from(start), false);
                one.insert("start".into(), shown.local.into());
                one.insert("timeZone".into(), shown.zone.into());
                let length =
                    found.occurrence.end.timestamp.as_second() - start.timestamp.as_second();
                one.insert("duration".into(), dates::exact_text(length).into());
            } else if follows.is_some() {
                let start = if one.get("timeZone").is_some_and(|zone| zone == UTC) {
                    start.timestamp.as_second()
                } else {
                    civil::seconds(start.local)
                };
                one.insert("start".into(), dates::local_text(start).into());
            }
            if let Some(zone) = event.object.get("timeZone") {
                one.insert("recurrenceIdTimeZone".into(), zone.clone());
            }
            one.insert("recurrenceId".into(), key.into());
            all.push(Some(one));
        }
        Ok(all)
    }
}

/// Donne à `each` chaque exception d'une série : sa clé, et l'occurrence entière. Les dates retirées
/// n'en ont pas.
pub fn exceptions(
    object: &Object,
    limits: &JsonLimits,
    budget: &mut Budget,
    mut each: impl FnMut(&str, Object, &mut Budget) -> Result<(), ConvertError>,
) -> Result<(), ConvertError> {
    let limits = &widened(limits, object);
    let mut whole = object.clone();
    let Some(Value::Object(overrides)) = whole.remove(OVERRIDES) else {
        return Ok(());
    };
    // Une exception relit tout l'objet
    let weight = u64::try_from(size_of(&whole) / 64).unwrap_or(u64::MAX);
    for (key, said) in &overrides {
        let Some(said) = said.as_object().filter(|said| !is_excluded(said)) else {
            continue;
        };
        budget.spend(weight.saturating_add(1));
        exhausted(budget)?;
        let mut one = whole.clone();
        occurrence(&mut one, key, Some(Cow::Borrowed(said)), limits)?;
        each(key, one, budget)?;
    }
    Ok(())
}

/// Ce qu'une personne voit d'un événement : `filter` réduit l'objet, puis chaque exception une fois
/// entière, et les patchs disent ce qui reste. `filter` ne touche ni `start` ni ce qu'une exception
/// ne peut pas changer.
pub fn restrict(
    object: &Object,
    filter: impl Fn(&mut Object),
    limits: &JsonLimits,
    budget: &mut Budget,
) -> Result<Object, ConvertError> {
    let mut seen = object.clone();
    let Some(Value::Object(mut left)) = seen.remove(OVERRIDES) else {
        filter(&mut seen);
        return Ok(seen);
    };
    filter(&mut seen);
    exceptions(object, limits, budget, |key, mut one, budget| {
        filter(&mut one);
        let mut base = seen.clone();
        occurrence(&mut base, key, None, limits)?;
        let said = patch(&base, &one, limits.max_path_bytes, budget);
        left.insert(key.into(), said.into());
        exhausted(budget)
    })?;
    seen.insert(OVERRIDES.into(), left.into());
    Ok(seen)
}

fn is_excluded(said: &Object) -> bool {
    said.contains_key("excluded")
}

impl EventObject {
    /// Dates dites en UTC : leur fuseau, ou celui qui n'a pas de nom.
    fn is_in_utc(&self) -> bool {
        self.object.get("timeZone").is_some_and(|zone| zone == UTC)
    }
}

fn exhausted(budget: &Budget) -> Result<(), ConvertError> {
    if budget.is_exhausted() {
        return Err(ConvertError::TooLarge {
            limit: JsonLimit::Work,
        });
    }
    Ok(())
}
