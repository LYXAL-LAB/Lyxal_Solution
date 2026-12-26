// SPDX-License-Identifier: AGPL-3.0-only

//! Bornes d'une série, rangées par la base pour un premier tri (écrit pour Lyxal).

use super::{
    moment::{Context, Moment},
    series::{self, Event, Master, Series},
    starts::last_start,
};
use crate::{
    civil::{self, HOUR},
    ical::Calendar,
    tz::{Zone, ZoneResolver},
    Budget,
};
use jiff::Timestamp;

/// Bornes d'une série : parfois plus larges que ses occurrences, jamais plus étroites. Elles ne
/// dépendent pas du fuseau de l'agenda.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SeriesBounds {
    /// Aucune occurrence ne commence avant cet instant.
    pub first: Timestamp,
    /// Aucune ne finit après cet instant ; `None` si la série n'a pas de fin, ou si sa fin n'a pas
    /// pu être calculée.
    pub last: Option<Timestamp>,
}

/// Bornes de tout ce que contient `calendar`, exceptions et dates ajoutées comprises. Un composant
/// sans date lisible a des bornes extrêmes : il sort de toute recherche.
pub fn series_bounds(
    calendar: &Calendar,
    zones: &ZoneResolver<'_>,
    budget: &mut Budget,
) -> SeriesBounds {
    let mut context = Context::new(calendar, zones, budget).without_reader();
    let mut reach = Reach {
        first: i64::MAX,
        last: Some(i64::MIN),
    };
    for series in series::read(&mut context) {
        reach.add_series(&mut context, &series);
    }
    // Rien de lu, ou lecture interrompue.
    if reach.first == i64::MAX || context.budget.is_exhausted() {
        reach.last = None;
    }
    if reach.first == i64::MAX {
        reach.first = i64::MIN;
    }
    SeriesBounds {
        first: civil::timestamp(reach.first),
        last: reach.last.map(civil::timestamp),
    }
}

struct Reach {
    first: i64,
    last: Option<i64>,
}

impl Reach {
    fn add_series(&mut self, context: &mut Context<'_, '_>, series: &Series<'_>) {
        if !series.undated.is_empty() {
            self.first = i64::MIN;
            self.last = None;
        }
        let events: Vec<(&Event, bool, i64)> = series
            .overrides
            .iter()
            .map(|exception| {
                let event = &exception.event;
                let shift = event.start.at - exception.origin.at;
                (event, exception.following, shift)
            })
            .collect();
        for (event, ..) in &events {
            self.add(context, event, &event.start);
        }
        for master in &series.masters {
            self.add(context, &master.event, &master.event.start);
            let mut last = Some(master.event.start.at);
            for added in &master.added {
                last = last.map(|last| last.max(added.start.at));
                self.add(context, &master.event, &added.start);
                if let Some((length, zone)) = &added.period {
                    let end = context.after(&added.start, *length, zone);
                    self.extend(context, &added.start, &end);
                }
            }
            last = last_of_rules(context, master).and_then(|rules| Some(last?.max(rules)));
            // La dernière date, telle que la placerait chaque exception qui vaut pour la suite.
            match last {
                None => self.last = None,
                Some(at) => {
                    let start = &master.event.start;
                    self.add(context, &master.event, &moved(at, start));
                    for (event, following, shift) in &events {
                        if *following {
                            // Un changement d'heure peut allonger le décalage.
                            let at = at.saturating_add(*shift).saturating_add(2 * HOUR);
                            self.add(context, event, &moved(at, &event.start));
                        }
                    }
                }
            }
        }
    }

    fn add(&mut self, context: &Context<'_, '_>, event: &Event, start: &Moment) {
        let end = context.after(start, event.length, &event.end_zone);
        self.extend(context, start, &end);
    }

    fn extend(&mut self, context: &Context<'_, '_>, start: &Moment, end: &Moment) {
        // Une date mal placée, et un décalage calculé avec elle.
        let doubt = 2 * context.doubt();
        let (before, _) = margins(&start.zone);
        let (_, after) = margins(&end.zone);
        self.first = self.first.min(start.at.saturating_sub(before + doubt));
        let end = end.at.max(start.at).saturating_add(after + doubt);
        self.last = self.last.map(|last| last.max(end));
    }
}

/// `start` déplacé à un autre instant. Une date sans fuseau est ici lue en UTC.
fn moved(at: i64, start: &Moment) -> Moment {
    let local = start.zone.local(at);
    Moment {
        local,
        clock: local,
        date_only: start.date_only,
        zone: start.zone.clone(),
        at,
    }
}

/// Dernier début donné par les règles ; `None` si la série n'a pas de fin connue.
fn last_of_rules(context: &mut Context<'_, '_>, master: &Master<'_>) -> Option<i64> {
    let start = &master.event.start;
    if master.unfinished || master.rules.iter().any(|rule| rule.is_endless()) {
        return None;
    }
    let zone = context.effective(&start.zone).clone();
    let mut last = start.at;
    for rule in &master.rules {
        let found = last_start(rule, start.local, &zone, i64::MAX, context.budget);
        if context.budget.is_exhausted() {
            return None;
        }
        last = found.map_or(last, |local| last.max(zone.instant(local)));
    }
    Some(last)
}

/// Secondes à ajouter avant et après une date selon son fuseau. Sans fuseau, la date a lieu
/// ailleurs plus tôt (UTC+14) ou plus tard (UTC−12) ; dans un fuseau, les règles d'heure d'été
/// peuvent changer après le rangement des bornes.
fn margins(zone: &Zone) -> (i64, i64) {
    match zone {
        Zone::Floating => (14 * HOUR, 12 * HOUR),
        Zone::Utc | Zone::Fixed(_) => (0, 0),
        Zone::Iana(_) | Zone::Custom(_) => (2 * HOUR, 2 * HOUR),
    }
}
