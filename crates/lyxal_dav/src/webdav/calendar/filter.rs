// SPDX-License-Identifier: AGPL-3.0-only

//! Un objet répond-il au filtre (RFC 4791 §9.7) ? Écrit pour Lyxal.
//!
//! La période d'un composant porte sur toute la série : elle est touchée si une occurrence l'est,
//! même si une autre exception porte le texte cherché. Celle d'une alarme porte sur cette alarme, avec
//! ses autres critères. Un doute (budget épuisé) garde l'objet.

use super::query::{
    CalendarFilter, ComponentFilter, ParamFilter, ParamRule, PropertyFilter, PropertyRule,
    TextMatch, TimeRange,
};
use crate::{
    ical::{Calendar, Component, ComponentId, ComponentKind, Entry, Property},
    recur::{covered, expand_alarms, overlaps, Overlap},
    text::{unescape_text, Head},
    tz::ZoneResolver,
    Budget, Limits,
};
use std::collections::BTreeSet;

/// Travail d'une comparaison de textes, par octet lu.
const BYTES_PER_UNIT: usize = 256;

struct Judge<'c, 'b> {
    calendar: &'c Calendar,
    zones: &'b ZoneResolver<'c>,
    budget: &'b mut Budget,
}

impl CalendarFilter {
    /// Vrai si l'objet répond, ou si le budget ne permet plus d'en juger.
    pub(super) fn matches(
        &self,
        calendar: &Calendar,
        zones: &ZoneResolver<'_>,
        budget: &mut Budget,
    ) -> bool {
        let mut judge = Judge {
            calendar,
            zones,
            budget,
        };
        let all = calendar.roots().iter();
        let roots = all.filter_map(|&id| Some((id, calendar.component(id)?)));
        judge.component(&self.0, &roots.collect::<Vec<_>>())
    }
}

impl<'c> Judge<'c, '_> {
    /// Vrai s'il reste de quoi comparer.
    fn spend(&mut self, bytes: usize) -> bool {
        let units = u64::try_from(1 + bytes / BYTES_PER_UNIT).unwrap_or(u64::MAX);
        self.budget.spend(units)
    }

    fn component(
        &mut self,
        filter: &ComponentFilter,
        among: &[(ComponentId, &'c Component)],
    ) -> bool {
        let named = |one: &Component| one.kind().as_str().eq_ignore_ascii_case(&filter.name);
        let mut found: Vec<_> = among.iter().filter(|(_, one)| named(one)).collect();
        let Some(rule) = &filter.rule else {
            return found.is_empty();
        };
        if let Some(period) = rule.period.filter(|_| !found.is_empty()) {
            self.keep_within(filter, &period, &mut found);
        }
        found.into_iter().any(|&(id, component)| {
            if !self.spend(0) {
                return true;
            }
            let children: Vec<_> = self.calendar.children(id).collect();
            let mut properties = rule.properties.iter();
            properties.all(|filter| self.property(filter, component)) && {
                let mut components = rule.components.iter();
                components.all(|filter| self.component(filter, &children))
            }
        })
    }

    /// Retire les composants que la période ne touche pas.
    fn keep_within(
        &mut self,
        filter: &ComponentFilter,
        period: &TimeRange,
        found: &mut Vec<&(ComponentId, &'c Component)>,
    ) {
        let window = period.window();
        if ComponentKind::parse(&filter.name) == ComponentKind::VAlarm {
            let ringing = expand_alarms(self.calendar, &window, self.zones, self.budget);
            if ringing.complete {
                let rings: BTreeSet<_> = ringing.alarms.iter().map(|one| one.component).collect();
                found.retain(|(id, _)| rings.contains(id));
            }
        } else if overlaps(self.calendar, &window, self.zones, self.budget) == Overlap::No {
            // Un message de la boîte d'arrivée peut ne pas être daté : il répond toujours (RFC
            // 6638 §2.3). Un objet d'agenda l'est.
            found.retain(|(_, one)| {
                *one.kind() == ComponentKind::VEvent && one.entry(&Property::Dtstart).is_none()
            });
        }
    }

    fn property(&mut self, filter: &PropertyFilter, component: &'c Component) -> bool {
        if !self.spend(8 * component.entries().len()) {
            return true;
        }
        let named = |entry: &&Entry| entry.name().as_str().eq_ignore_ascii_case(&filter.name);
        let mut found = component.entries().iter().filter(named);
        match &filter.rule {
            None => found.next().is_none(),
            Some(rule) => found.any(|entry| self.entry(rule, entry)),
        }
    }

    fn entry(&mut self, rule: &PropertyRule, entry: &'c Entry) -> bool {
        rule.period.is_none_or(|period| self.dated(&period, entry))
            && rule
                .text
                .as_ref()
                .is_none_or(|text| self.value(text, entry))
            && rule.params.iter().all(|filter| self.param(filter, entry))
    }

    /// Une des dates de la propriété est dans la période ; un jour entier, dès qu'il la touche.
    fn dated(&mut self, period: &TimeRange, entry: &'c Entry) -> bool {
        let dates = covered(self.calendar, entry, self.zones, self.budget);
        dates.iter().any(|&(start, end)| {
            let reaches = |from| end.map_or(start >= from, |end| end > from);
            period.start.is_none_or(reaches) && period.end.is_none_or(|to| start < to)
        })
    }

    fn value(&mut self, wanted: &TextMatch, entry: &Entry) -> bool {
        let line = entry
            .line()
            .and_then(|line| self.calendar.source().unfolded(line));
        let line = line.unwrap_or_default();
        if !self.spend(line.len()) {
            return true;
        }
        let head = Head::split(&line, &Limits::default()).ok().flatten();
        let raw = head.map_or("", |head| head.value());
        wanted.found(&unescape_text(raw)) != wanted.negate
    }

    fn param(&mut self, filter: &ParamFilter, entry: &Entry) -> bool {
        let found = entry.params().iter().find(|param| param.is(&filter.name));
        match (&filter.rule, found) {
            (ParamRule::Absent, found) => found.is_none(),
            (_, None) => false,
            (ParamRule::Present, Some(_)) => true,
            (ParamRule::Text(wanted), Some(param)) => {
                let bytes = param.values().iter().map(String::len).sum();
                let mut values = param.values().iter();
                !self.spend(bytes) || values.any(|value| wanted.found(value)) != wanted.negate
            }
        }
    }
}

impl TextMatch {
    fn found(&self, text: &str) -> bool {
        if self.exact {
            text.contains(&self.text)
        } else {
            text.to_ascii_lowercase().contains(&self.text)
        }
    }
}
