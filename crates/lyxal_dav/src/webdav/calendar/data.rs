// SPDX-License-Identifier: AGPL-3.0-only

//! Texte rendu d'un objet (RFC 4791 §9.6) : entier, en partie, ou développé. Écrit pour Lyxal.
//!
//! Les lignes gardées ont leurs octets. Seules les dates d'une expansion sont réécrites, en UTC.

use super::query::{CalendarData, CalendarFilter, Recurrence, Selection};
use crate::{
    ical::{
        parse_calendar, Calendar, Component, ComponentId, ComponentKind, DateTime, Entry, Property,
        Value,
    },
    recur::{expand, placed, unaffected, Occurrence, ZonedMoment},
    text::{Caret, ContentLine, LineId},
    tz::{Zone, ZoneResolver},
    Budget, DavFormatError, Limits,
};
use std::collections::HashSet;

/// Un objet, jugé puis écrit.
#[derive(Debug, PartialEq, Eq)]
pub(in crate::webdav) enum Rendered {
    /// Il ne répond pas au filtre.
    Unmatched,
    Text(String),
    /// Trop d'occurrences, ou plus de budget : une partie seulement serait fausse.
    TooMuch,
}

impl Rendered {
    /// Juge `text` et écrit ce qu'en veut `data`. Un texte illisible, que le dépôt aurait refusé,
    /// est rendu tel quel : il se voit au lieu de manquer.
    pub(in crate::webdav) fn of(
        text: String,
        filter: Option<&CalendarFilter>,
        data: &CalendarData,
        zone: &Zone,
        budget: &mut Budget,
    ) -> Self {
        if filter.is_none() && data.is_whole() {
            return Self::Text(text);
        }
        let limits = Limits::default();
        let Ok(calendar) = parse_calendar(text.as_bytes(), &limits) else {
            return Self::Text(text);
        };
        let calendar = calendar.value;
        let zones = ZoneResolver::for_calendar(&calendar, zone);
        if filter.is_some_and(|filter| !filter.matches(&calendar, &zones, budget)) {
            return Self::Unmatched;
        }
        if data.is_whole() {
            return Self::Text(text);
        }
        let mut writer = Writer {
            calendar: &calendar,
            zones: &zones,
            budget,
            limits: &limits,
            out: String::new(),
        };
        match writer.calendar(data) {
            Ok(true) => Self::Text(writer.out),
            Ok(false) | Err(_) => Self::TooMuch,
        }
    }
}

struct Writer<'c, 'b> {
    calendar: &'c Calendar,
    zones: &'b ZoneResolver<'c>,
    budget: &'b mut Budget,
    limits: &'b Limits,
    out: String,
}

/// Ce qui place une occurrence dans le temps, réécrit pour chacune.
fn is_placement(name: &Property) -> bool {
    matches!(
        name,
        Property::Dtstart
            | Property::Dtend
            | Property::Due
            | Property::Duration
            | Property::RecurrenceId
            | Property::Rrule
            | Property::Exrule
            | Property::Rdate
            | Property::Exdate
    )
}

impl<'c> Writer<'c, '_> {
    /// Faux si une partie manquerait.
    fn calendar(&mut self, data: &CalendarData) -> Result<bool, DavFormatError> {
        let (mut dropped, mut occurrences) = (HashSet::new(), Vec::new());
        match &data.recurrence {
            Recurrence::Whole => {}
            Recurrence::Limit(window) => {
                let found = unaffected(self.calendar, window, self.zones, self.budget);
                dropped.extend(found);
            }
            Recurrence::Expand(window) => {
                let found = expand(self.calendar, window, self.zones, self.budget);
                if !found.complete {
                    return Ok(false);
                }
                occurrences = found.occurrences;
                let dated = |one: &Component| {
                    let mut names = [Property::Dtstart, Property::Due].into_iter();
                    names.any(|name| one.entry(&name).is_some())
                };
                // Une tâche sans date n'a pas d'occurrence : elle reste telle quelle
                let all = self.calendar.top_level();
                dropped.extend(all.filter_map(|(id, one)| {
                    (*one.kind() == ComponentKind::VTimeZone || dated(one)).then_some(id)
                }));
            }
        }
        for &root in self.calendar.roots() {
            let Some(component) = self.calendar.component(root) else {
                continue;
            };
            let selection = data.selection.as_ref();
            self.raw(component.begin())?;
            self.entries(component, selection)?;
            for (id, child) in self.calendar.children(root) {
                if !dropped.contains(&id) {
                    self.child(id, child, selection)?;
                }
            }
            for occurrence in &occurrences {
                self.occurrence(root, occurrence, selection)?;
            }
            self.raw(component.end())?;
        }
        Ok(true)
    }

    fn child(
        &mut self,
        id: ComponentId,
        component: &'c Component,
        parent: Option<&Selection>,
    ) -> Result<(), DavFormatError> {
        let Some(selection) = selected(parent, component) else {
            return Ok(());
        };
        self.raw(component.begin())?;
        self.entries(component, selection)?;
        self.children(id, selection)?;
        self.raw(component.end())
    }

    fn children(
        &mut self,
        id: ComponentId,
        selection: Option<&Selection>,
    ) -> Result<(), DavFormatError> {
        for (id, child) in self.calendar.children(id) {
            self.child(id, child, selection)?;
        }
        Ok(())
    }

    fn entries(
        &mut self,
        component: &'c Component,
        selection: Option<&Selection>,
    ) -> Result<(), DavFormatError> {
        for entry in component.entries() {
            self.entry(entry, selection)?;
        }
        Ok(())
    }

    fn entry(
        &mut self,
        entry: &'c Entry,
        selection: Option<&Selection>,
    ) -> Result<(), DavFormatError> {
        match (value_wanted(selection, entry.name()), entry.line()) {
            (Some(true), Some(line)) => self.raw(line),
            (Some(false), _) => {
                let name = entry.name().as_str();
                self.line(&ContentLine::compose(name, &[], "", Caret::Encoded)?)
            }
            _ => Ok(()),
        }
    }

    /// Composant d'une occurrence, qui se lit seul.
    fn occurrence(
        &mut self,
        root: ComponentId,
        occurrence: &Occurrence,
        parent: Option<&Selection>,
    ) -> Result<(), DavFormatError> {
        let mut children = self.calendar.children(root);
        let found = children.find(|(id, _)| *id == occurrence.component);
        let Some((id, component)) = found else {
            return Ok(());
        };
        let Some(selection) = selected(parent, component) else {
            return Ok(());
        };
        self.raw(component.begin())?;
        let has = |name: Property| component.entry(&name).is_some();
        let end = match component.kind() {
            ComponentKind::VTodo if has(Property::Due) || has(Property::Duration) => {
                Some(Property::Due)
            }
            ComponentKind::VEvent if has(Property::Dtend) || has(Property::Duration) => {
                Some(Property::Dtend)
            }
            _ => None,
        };
        let start = has(Property::Dtstart).then_some((Property::Dtstart, &occurrence.start));
        let origin = occurrence.recurrence_id.as_ref();
        let origin = origin.map(|origin| (Property::RecurrenceId, origin));
        let end = end.map(|name| (name, &occurrence.end));
        for (name, moment) in [start, end, origin].into_iter().flatten() {
            self.moments(&Entry::new(name, utc(moment)), selection)?;
        }
        for entry in component.entries() {
            if is_placement(entry.name()) {
                continue;
            }
            // Le fuseau n'est plus dans le texte : une date qui le nomme passe en UTC
            let dates = match entry.param("TZID") {
                Some(_) => placed(self.calendar, entry, self.zones, self.budget),
                None => Vec::new(),
            };
            match dates.split_first() {
                Some((first, rest)) if dates.len() == entry.values().len() => {
                    let first = Entry::new(entry.name().clone(), utc(first));
                    let all = rest.iter().fold(first, |all, one| all.with_value(utc(one)));
                    self.moments(&all, selection)?;
                }
                _ => self.entry(entry, selection)?,
            }
        }
        self.children(id, selection)?;
        self.raw(component.end())
    }

    fn moments(
        &mut self,
        entry: &Entry,
        selection: Option<&Selection>,
    ) -> Result<(), DavFormatError> {
        match value_wanted(selection, entry.name()) {
            Some(true) => self.line(&entry.to_line()?),
            Some(false) => {
                let name = entry.name().as_str();
                self.line(&ContentLine::compose(name, &[], "", Caret::Encoded)?)
            }
            None => Ok(()),
        }
    }

    fn raw(&mut self, line: LineId) -> Result<(), DavFormatError> {
        let source = self.calendar.source();
        let raw = source.raw_lines(line, line).unwrap_or_default();
        self.out.push_str(raw);
        // La dernière ligne d'un texte peut ne pas être finie
        if !raw.ends_with('\n') {
            self.out.push_str(source.newline().as_str());
        }
        self.bounded()
    }

    fn line(&mut self, line: &ContentLine) -> Result<(), DavFormatError> {
        let newline = self.calendar.source().newline();
        line.fold_into(&mut self.out, newline);
        self.out.push_str(newline.as_str());
        self.bounded()
    }

    fn bounded(&self) -> Result<(), DavFormatError> {
        if self.out.len() > self.limits.max_input_bytes {
            return Err(DavFormatError::too_large(crate::Limit::InputBytes));
        }
        Ok(())
    }
}

/// Partie voulue d'un composant : `None` s'il n'est pas voulu, `Some(None)` s'il l'est en entier.
fn selected<'s>(
    parent: Option<&'s Selection>,
    component: &Component,
) -> Option<Option<&'s Selection>> {
    let Some(named) = parent.and_then(|parent| parent.components.as_ref()) else {
        return Some(None);
    };
    let kind = component.kind().as_str();
    let mut named = named.iter();
    named
        .find(|one| one.name.eq_ignore_ascii_case(kind))
        .map(Some)
}

/// `None` : propriété non voulue ; faux : son nom sans sa valeur.
fn value_wanted(selection: Option<&Selection>, name: &Property) -> Option<bool> {
    let Some(named) = selection.and_then(|one| one.properties.as_ref()) else {
        return Some(true);
    };
    let mut named = named.iter();
    let found = named.find(|(wanted, _)| wanted.eq_ignore_ascii_case(name.as_str()));
    found.map(|(_, bare)| !bare)
}

fn utc(moment: &ZonedMoment) -> Value {
    if moment.date_only {
        return Value::Date(moment.local.date());
    }
    Value::DateTime(DateTime {
        local: jiff::tz::Offset::UTC.to_datetime(moment.timestamp),
        utc: true,
    })
}
