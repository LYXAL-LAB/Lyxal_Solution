// SPDX-License-Identifier: AGPL-3.0-only

//! Un texte ouvert, jugé tel que la personne voit l'événement.

use super::{
    filter::{exact, texts, Dates, EventCondition, EventField},
    memory::{name, sort_key, Hit},
    EventSearch,
};
use crate::{
    event::{seen, Personal, Target},
    models::EventRow,
    view::Reader,
};
use jiff::Timestamp;
use lyxal_dav::{
    ical::{parse_calendar, Calendar},
    jscalendar::{exceptions, EventObject, EventView, RecurrenceKey},
    json::{ConvertError, JsonLimits, Object, ReadOptions},
    query::Words,
    recur::{overlaps, Overlap, Window},
    text::reading_weight,
    tz::ZoneResolver,
    Budget, Limits,
};
use std::{collections::HashMap, sync::Arc};

/// Texte sans réponse.
pub(super) enum Unjudged {
    /// Ne se lit pas en JSCalendar : l'événement n'est rendu nulle part.
    Unreadable,
    /// Trop de dates ou de calcul.
    TooMany,
}

/// Texte à juger.
pub(super) struct Opened {
    pub(super) row: EventRow,
    pub(super) text: Vec<u8>,
    /// Ce que la personne a posé sur l'événement d'un autre.
    pub(super) personal: Option<Vec<u8>>,
    pub(super) reader: Arc<Reader>,
}

impl Opened {
    /// Octets à réserver pour le lire.
    pub(super) fn weight(&self) -> u64 {
        let own = self.personal.as_deref().map_or(0, reading_weight);
        // Ce qu'en voit la personne, et l'une de ses dates, sont d'autres copies
        2 * reading_weight(&self.text) + own
    }
}

/// Mots cherchés, et ceux qu'un événement dit : ses dates sont lues l'une après l'autre, aucune n'est
/// gardée.
struct Heard<'s>(Vec<(EventField, &'s Words, bool)>);

impl<'s> Heard<'s> {
    fn new(search: &'s EventSearch) -> Self {
        let conditions = search.filter.conditions();
        let words = conditions.into_iter().filter_map(|one| match one {
            EventCondition::Matches(field, words) => Some((*field, words, false)),
            _ => None,
        });
        Self(words.collect())
    }

    /// Ajoute ce que dit cet objet.
    fn hear(&mut self, object: &Object) {
        let mut read: Vec<(EventField, Vec<String>)> = Vec::new();
        for (field, words, found) in self.0.iter_mut().filter(|(.., found)| !found) {
            let rank = read.iter().position(|(one, _)| one == field);
            let rank = rank.unwrap_or_else(|| {
                read.push((*field, texts(*field, object)));
                read.len() - 1
            });
            *found = words.are_in(&read[rank].1);
        }
    }

    fn has(&self, words: &Words) -> bool {
        let mut all = self.0.iter();
        all.any(|(_, one, found)| *found && std::ptr::eq(*one, words))
    }
}

/// Octets d'occurrences entières tenues ensemble, et leur nombre.
const GROUP_BYTES: usize = 1024 * 1024;
const GROUP: usize = 64;

/// Résultats de ce texte.
pub(super) fn judge(
    opened: &Opened,
    search: &EventSearch,
    budget: &mut Budget,
) -> Result<Vec<Hit>, Unjudged> {
    let found = found(opened, search, budget);
    // Le budget est commun : épuisé, il n'y a plus de réponse
    if budget.is_exhausted() {
        return Err(Unjudged::TooMany);
    }
    found
}

fn found(opened: &Opened, search: &EventSearch, budget: &mut Budget) -> Result<Vec<Hit>, Unjudged> {
    let calendar = parse_calendar(&opened.text, &Limits::default());
    let calendar = calendar.map_err(|_| Unjudged::Unreadable)?.value;
    let zones = ZoneResolver::for_calendar(&calendar, &search.zone);
    let view = EventView::read(&calendar, &zones, budget, &ReadOptions::default());
    let view = view?.value;
    let personal = match opened.personal.as_deref() {
        Some(own) => Personal::parse(own).ok_or(Unjudged::Unreadable)?,
        None => Personal::default(),
    };
    let event = Event {
        personal,
        opened,
        search,
        calendar: &calendar,
        zones: &zones,
        view: &view,
    };
    if search.expand {
        event.expanded(budget)
    } else if opened.row.instances.is_some() {
        event.detached(budget)
    } else {
        event.whole(budget)
    }
}

impl From<ConvertError> for Unjudged {
    fn from(_: ConvertError) -> Self {
        Self::Unreadable
    }
}

struct Event<'e, 'c> {
    personal: Personal,
    opened: &'e Opened,
    search: &'e EventSearch,
    calendar: &'c Calendar,
    zones: &'e ZoneResolver<'c>,
    view: &'e EventView<'c>,
}

impl Event<'_, '_> {
    /// L'événement, ou la série : chaque condition peut valoir pour une autre date.
    fn whole(&self, budget: &mut Budget) -> Result<Vec<Hit>, Unjudged> {
        let row = &self.opened.row;
        let exact = exact(row);
        let mut heard = Heard::new(self.search);
        for rank in 0..self.view.objects().len() {
            self.hear(&mut heard, rank, budget)?;
        }
        let filter = &self.search.filter;
        let answer = filter.judge(&mut |condition| {
            let dated = match exact {
                Some(dates) => condition.dated(dates),
                None => self.reaches(condition, budget),
            };
            dated.or_else(|| self.says(condition, &heard))
        });
        if answer != Some(true) {
            return Ok(Vec::new());
        }
        let start = match exact {
            Some((start, _)) => Some(start),
            None if self.search.sorts_by_start() => {
                let start = self.view.start(0, self.zones, budget);
                start.map(|start| start.timestamp)
            }
            None => None,
        };
        Ok(vec![self.hit(None, start)?])
    }

    /// Dates reçues sans leur série : autant d'événements.
    fn detached(&self, budget: &mut Budget) -> Result<Vec<Hit>, Unjudged> {
        let everything = Window {
            start: None,
            end: Timestamp::MAX,
        };
        let dates = self.dates(&everything, budget)?;
        let dates: HashMap<usize, Dates> = dates
            .into_iter()
            .map(|(rank, _, dates)| (rank, dates))
            .collect();
        let mut hits = Vec::new();
        for (rank, object) in self.view.objects().iter().enumerate() {
            let dates = dates.get(&rank).copied();
            let mut heard = Heard::new(self.search);
            self.hear(&mut heard, rank, budget)?;
            let answer = self.search.filter.judge(&mut |condition| {
                let dated = dates.and_then(|dates| condition.dated(dates));
                dated.or_else(|| self.says(condition, &heard))
            });
            if answer == Some(true) {
                let start = dates.map(|(start, _)| start);
                hits.push(self.hit(object.instance(), start)?);
            }
        }
        Ok(hits)
    }

    /// Une réponse par occurrence : toutes les conditions valent pour elle.
    fn expanded(&self, budget: &mut Budget) -> Result<Vec<Hit>, Unjudged> {
        let Some((after, before)) = self.search.window() else {
            return Ok(Vec::new());
        };
        let window = Window {
            start: Some(after),
            end: before,
        };
        let mut hits = Vec::new();
        let dates = self.dates(&window, budget)?;
        for (rank, object) in self.view.objects().iter().enumerate() {
            let dates = dates.iter().filter(|(one, ..)| *one == rank);
            let dates: Vec<_> = dates.map(|(_, key, dates)| (*key, *dates)).collect();
            let most = (GROUP_BYTES / self.opened.text.len().max(1)).clamp(1, GROUP);
            // Sans dates qui disent autre chose, un seul objet vaut pour toutes
            let most = if self.varies(object) {
                most
            } else {
                usize::MAX
            };
            for dates in dates.chunks(most) {
                let objects = self.at(rank, object, dates, budget)?;
                let mut heard = Heard::new(self.search);
                for (index, (key, dates)) in dates.iter().enumerate() {
                    if let Some(object) = objects.get(index) {
                        heard = Heard::new(self.search);
                        heard.hear(object);
                    }
                    let answer = self.search.filter.judge(&mut |condition| {
                        let dated = condition.dated(*dates);
                        dated.or_else(|| self.says(condition, &heard))
                    });
                    if answer == Some(true) {
                        let instance = key.or_else(|| self.instance(object));
                        hits.push(self.hit(instance, Some(dates.0))?);
                    }
                }
            }
        }
        Ok(hits)
    }

    fn instance(&self, object: &EventObject) -> Option<RecurrenceKey> {
        let named = self.opened.row.instances.is_some();
        object.instance().filter(|_| named)
    }

    /// Occurrences d'une fenêtre : rang de l'objet, date d'origine, début et fin.
    fn dates(
        &self,
        window: &Window,
        budget: &mut Budget,
    ) -> Result<Vec<(usize, Option<RecurrenceKey>, Dates)>, Unjudged> {
        let all = self.view.occurrences(window, self.zones, budget);
        if !all.complete {
            return Err(Unjudged::TooMany);
        }
        let all = all.found.into_iter().map(|one| {
            let dates = (one.start.timestamp, one.end.timestamp);
            (one.object, one.key, dates)
        });
        Ok(all.collect())
    }

    fn hit(
        &self,
        instance: Option<RecurrenceKey>,
        start: Option<Timestamp>,
    ) -> Result<Hit, Unjudged> {
        let row = &self.opened.row;
        Ok(Hit {
            key: sort_key(row, start, &self.search.sort),
            id: name(row).map_err(|_| Unjudged::Unreadable)?,
            instance,
        })
    }

    /// Des dates disent-elles autre chose que l'objet ?
    fn varies(&self, object: &EventObject) -> bool {
        self.search.reads_words()
            && (object.fixed_dates().is_some()
                || object.object().contains_key("recurrenceOverrides")
                || (object.instance().is_none() && !self.personal.dates.is_empty()))
    }

    /// Ce que dit chaque date, dans l'ordre ; un seul objet si elles disent toutes la même chose.
    fn at(
        &self,
        rank: usize,
        object: &EventObject,
        dates: &[(Option<RecurrenceKey>, Dates)],
        budget: &mut Budget,
    ) -> Result<Vec<Object>, Unjudged> {
        if !self.search.reads_words() || dates.is_empty() {
            return Ok(Vec::new());
        }
        let keys: Vec<_> = dates.iter().filter_map(|(key, _)| *key).collect();
        if !self.varies(object) || keys.len() != dates.len() {
            return Ok(vec![self.seen(
                Target::Whole(rank),
                object.object(),
                budget,
            )?]);
        }
        let found = self.view.occurrences_at(rank, &keys, self.zones, budget)?;
        let found = found.into_iter().zip(keys).map(|(one, key)| match one {
            Some(one) => self.seen(Target::Date(rank, key), &one, budget),
            None => Ok(Object::new()),
        });
        found.collect()
    }

    /// Lit l'objet et chacune de ses exceptions, tels que la personne les voit.
    fn hear(
        &self,
        heard: &mut Heard<'_>,
        rank: usize,
        budget: &mut Budget,
    ) -> Result<(), Unjudged> {
        if !self.search.reads_words() {
            return Ok(());
        }
        let object = self.view.objects().get(rank).ok_or(Unjudged::Unreadable)?;
        let object = self.seen(Target::Whole(rank), object.object(), budget)?;
        heard.hear(&object);
        exceptions(&object, &JsonLimits::default(), budget, |_, one, _| {
            heard.hear(&one);
            Ok(())
        })?;
        Ok(())
    }

    /// Un événement secret a déjà été écarté par la base.
    fn seen(&self, target: Target, full: &Object, budget: &mut Budget) -> Result<Object, Unjudged> {
        let person = (self.opened.reader.as_ref(), &self.personal);
        let seen = seen(self.view, self.zones, (target, full), person, budget)?;
        seen.ok_or(Unjudged::Unreadable)
    }

    fn says(&self, condition: &EventCondition, heard: &Heard<'_>) -> Option<bool> {
        match condition {
            EventCondition::Matches(_, words) => Some(heard.has(words)),
            // Sans date lisible, rien n'est avant ni après
            EventCondition::After(_) | EventCondition::Before(_) => Some(false),
            _ => condition.judge(&self.opened.row),
        }
    }

    /// Une date de la série répond-elle à cette condition de date ? Dans le doute, oui.
    fn reaches(&self, condition: &EventCondition, budget: &mut Budget) -> Option<bool> {
        let window = match condition {
            // Finir à cet instant n'est pas finir après
            EventCondition::After(at) => Window {
                start: Some(at.checked_add(jiff::SignedDuration::from_nanos(1)).ok()?),
                end: Timestamp::MAX,
            },
            EventCondition::Before(at) => Window {
                start: None,
                end: *at,
            },
            _ => return None,
        };
        let found = overlaps(self.calendar, &window, self.zones, budget);
        Some(found != Overlap::No)
    }
}
