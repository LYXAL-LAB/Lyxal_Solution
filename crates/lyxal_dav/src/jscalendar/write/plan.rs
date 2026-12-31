// SPDX-License-Identifier: AGPL-3.0-only

//! Changements du texte : une décision par ligne, composant par composant.

use super::{
    elements::{alarm_uid, child_uid},
    jcal::{self, boundary, is_reserved},
    render::{render, Child, Kind, Rendered, Result},
};
use crate::{
    ical::{Calendar, Component, ComponentId, ComponentKind, Entry, Property, Value},
    jscalendar::{
        draft::{filled, find, is_derived},
        kept::{path, ICALENDAR},
        trace::Trace,
    },
    json::{self, parse_pointer, ConvertError, Object, ReadOptions},
    text::{ContentLine, Edit, LineId, Param},
};
use serde_json::Value as Json;
use std::collections::{BTreeMap, BTreeSet, HashMap};

pub(super) struct Plan<'c> {
    pub calendar: &'c Calendar,
    pub options: &'c ReadOptions<'c>,
    /// `UID` de l'événement.
    pub uid: &'c str,
    replaced: BTreeMap<LineId, Entry>,
    removed: BTreeSet<LineId>,
    ranges: Vec<(LineId, LineId)>,
    params: BTreeMap<LineId, Param>,
    after: Vec<(LineId, ContentLine)>,
    before: Vec<(LineId, ContentLine)>,
    /// `TZID` des lignes neuves ; vrai si c'est celui d'une date.
    zones: BTreeMap<String, bool>,
    /// Lignes de `iCalendar` parties avec la propriété qu'elles répétaient.
    pub dropped: Vec<Json>,
}

pub(super) fn properties(object: &Object) -> &[Json] {
    kept(object, "properties")
}

pub(super) fn components(object: &Object) -> &[Json] {
    kept(object, "components")
}

fn kept<'o>(object: &'o Object, name: &str) -> &'o [Json] {
    let kept = object.get(ICALENDAR).and_then(|kept| kept.get(name));
    kept.and_then(Json::as_array).map_or(&[], Vec::as_slice)
}

/// `UID` que chaque alarme a, ou aura.
fn alarms(object: &Object, trace: &Trace, event: &str) -> BTreeMap<String, String> {
    let all = object.get("alerts").and_then(Json::as_object);
    let mut uids = BTreeMap::new();
    for (key, alarm) in all.into_iter().flatten() {
        let Some(alarm) = alarm.as_object() else {
            continue;
        };
        let known = trace.children.contains_key(&path(&["alerts", key]));
        let uid = alarm_uid(properties(alarm)).or_else(|| (!known).then(|| child_uid(event, key)));
        uids.extend(uid.map(|uid| (key.clone(), uid)));
    }
    uids
}

/// Ce qui n'est pas dans l'autre liste, avec son rang.
fn missing<'j>(from: &'j [Json], other: &[Json]) -> Vec<(usize, &'j Json)> {
    let mut other: Vec<&Json> = other.iter().collect();
    let mut found = Vec::new();
    for (rank, one) in from.iter().enumerate() {
        // Le plus souvent, les deux listes sont les mêmes.
        match other.iter().position(|two| *two == one) {
            Some(place) => {
                other.remove(place);
            }
            None => found.push((rank, one)),
        }
    }
    found
}

impl<'c> Plan<'c> {
    pub fn new(calendar: &'c Calendar, options: &'c ReadOptions<'c>, uid: &'c str) -> Self {
        Self {
            calendar,
            options,
            uid,
            replaced: BTreeMap::new(),
            removed: BTreeSet::new(),
            ranges: Vec::new(),
            params: BTreeMap::new(),
            after: Vec::new(),
            before: Vec::new(),
            zones: BTreeMap::new(),
            dropped: Vec::new(),
        }
    }

    pub fn get(&self, id: Option<ComponentId>) -> Option<&'c Component> {
        self.calendar.component(id?)
    }

    fn write(entry: &Entry) -> Result<ContentLine> {
        let line = entry.to_line();
        line.map_err(|_| ConvertError::unwritable(said_by(entry.name())))
    }

    fn note_zone(&mut self, entry: &Entry) {
        let value = entry.values().first();
        let is_date = matches!(value, Some(Value::DateTime(_)));
        if let Some(name) = entry.param("TZID") {
            *self.zones.entry(name.to_string()).or_default() |= is_date;
        }
    }

    /// Après l'`UID`, ou en tête du composant.
    fn anchor(component: &Component) -> LineId {
        let uid = component.entry(&Property::Uid).and_then(Entry::line);
        let is_event = *component.kind() == ComponentKind::VEvent;
        uid.filter(|_| is_event).unwrap_or(component.begin())
    }

    pub fn insert(&mut self, component: &Component, entry: &Entry) -> Result<()> {
        self.note_zone(entry);
        self.after
            .push((Self::anchor(component), Self::write(entry)?));
        Ok(())
    }

    pub fn replace(&mut self, line: LineId, entry: Entry) {
        self.note_zone(&entry);
        self.removed.remove(&line);
        self.replaced.insert(line, entry);
    }

    pub fn remove(&mut self, line: LineId) {
        if !self.replaced.contains_key(&line) {
            self.removed.insert(line);
        }
    }

    pub fn remove_component(&mut self, id: ComponentId) {
        if let Some(component) = self.calendar.component(id) {
            self.ranges.push((component.begin(), component.end()));
        }
    }

    /// Lignes neuves avant celle-ci, ou après.
    pub fn insert_lines(&mut self, line: LineId, before: bool, lines: Vec<ContentLine>) {
        let list = if before {
            &mut self.before
        } else {
            &mut self.after
        };
        list.extend(lines.into_iter().map(|content| (line, content)));
    }

    /// Donne à des lignes existantes ces valeurs : la première est changée, puis les suivantes ;
    /// celles en trop partent, celles qui manquent s'ajoutent.
    pub fn set(&mut self, component: &Component, lines: &[LineId], new: Vec<Entry>) -> Result<()> {
        let mut lines = lines.iter();
        for entry in new {
            match lines.next() {
                Some(line) => {
                    let known = component.entries().iter();
                    let mut known = known.filter(|known| known.line() == Some(*line));
                    if known.next() != Some(&entry) {
                        self.replace(*line, entry);
                    }
                }
                None => self.insert(component, &entry)?,
            }
        }
        lines.for_each(|line| self.remove(*line));
        Ok(())
    }

    /// Lignes d'un composant qui portent ce nom, ou `None` si aucune propriété ne l'a.
    pub fn named(component: &Component, name: &Property) -> Vec<LineId> {
        let entries = component.entries_named(name);
        entries.filter_map(Entry::line).collect()
    }

    /// Lignes qui disent une propriété.
    fn lines(component: &Component, trace: &Trace, role: &str) -> Vec<LineId> {
        let mut lines: Vec<LineId> = trace.of(role).collect();
        let more = |entry: &&Entry| match role {
            "keywords" => *entry.name() == Property::Categories,
            "categories" => *entry.name() == Property::Concept && filled(entry).is_some(),
            "mainLocationId" => *entry.name() == Property::Location && is_derived(entry),
            "updated" => {
                *entry.name() == Property::LastModified
                    && entry
                        .line()
                        .is_some_and(|line| !trace.extras.contains(&line))
            }
            // Un texte vide, ou tiré de celui qui change.
            "description" => {
                [Property::Description, Property::StyledDescription].contains(entry.name())
                    && (is_derived(entry) || filled(entry).is_none())
            }
            _ => false,
        };
        let more = component.entries().iter().filter(more);
        for line in more.filter_map(Entry::line) {
            if !lines.contains(&line) {
                lines.push(line);
            }
        }
        lines
    }

    /// Fait dire à un composant l'objet voulu. Les deux objets n'ont que les propriétés qui
    /// changent, et `iCalendar`.
    pub fn component(
        &mut self,
        kind: Kind,
        old: &Object,
        new: &Object,
        trace: &Trace,
    ) -> Result<()> {
        let Some(component) = self.get(trace.id).filter(|_| old != new) else {
            return Ok(());
        };
        let alarms = [old, new].map(|object| alarms(object, trace, self.uid));
        let [old_alarms, new_alarms] = &alarms;
        // L'objet lu se dit toujours, au moins en partie.
        let before = render(self.options, kind, old, trace, old_alarms).unwrap_or_default();
        let after = render(self.options, kind, new, trace, new_alarms)?;
        let mut changed: BTreeSet<&str> = BTreeSet::new();
        let removes = self.changed_lines(component, trace, &before, &after, &mut changed)?;
        self.extensions(component, trace, &before, &after, removes)?;
        self.children(component, trace, &before, &after, &mut changed)?;
        self.kept(kind, component, trace, old, new)?;
        self.keys(component, trace, new, &after, &changed)
    }

    /// Vrai si une propriété s'en va.
    fn changed_lines<'a>(
        &mut self,
        component: &'c Component,
        trace: &Trace,
        old: &'a Rendered,
        new: &'a Rendered,
        changed: &mut BTreeSet<&'a str>,
    ) -> Result<bool> {
        let roles = old.lines.keys().chain(new.lines.keys());
        let roles: BTreeSet<&String> = roles.collect();
        let mut removes = false;
        for role in roles {
            let wanted = new.lines.get(role);
            if old.lines.get(role) == wanted {
                continue;
            }
            changed.insert(collection(role));
            let lines = Self::lines(component, trace, role);
            let mut entries = wanted.cloned().unwrap_or_default();
            if entries.is_empty() {
                removes = true;
                self.forget(component, trace, role, &lines);
            }
            if role == "updated" {
                self.modified(component, &lines, &mut entries);
            }
            // Une ligne à la fois dite et gardée change : ce qui en était gardé part avec elle.
            for entry in component.entries() {
                let line = entry.line().filter(|line| lines.contains(line));
                if line.is_some_and(|line| trace.extras.contains(&line)) {
                    let line = crate::jscalendar::jcal::property(entry);
                    self.dropped.extend(line);
                }
            }
            self.set(component, &lines, entries)?;
        }
        Ok(removes)
    }

    /// La date de modification suit celle du message.
    fn modified(&self, component: &Component, lines: &[LineId], entries: &mut Vec<Entry>) {
        let [entry] = entries.as_slice() else { return };
        let more = lines.iter().skip(1).filter_map(|line| {
            let mut all = component.entries().iter();
            let known = all.find(|known| known.line() == Some(*line))?;
            let value = entry.values().first()?.clone();
            Some(Entry::new(known.name().clone(), value))
        });
        let more: Vec<Entry> = more.collect();
        entries.extend(more);
    }

    /// Une propriété retirée emporte les lignes qui la répètent : l'une prendrait sa place.
    fn forget(&mut self, component: &Component, trace: &Trace, role: &str, lines: &[LineId]) {
        let entry_of = |line: LineId| {
            let mut entries = component.entries().iter();
            entries.find(|entry| entry.line() == Some(line))
        };
        let first = lines.first().and_then(|line| entry_of(*line));
        let description = [Property::Description, Property::StyledDescription];
        for line in &trace.extras {
            let Some(entry) = entry_of(*line) else {
                continue;
            };
            let repeats = match first {
                _ if role == "description" => description.contains(entry.name()),
                Some(first) if first.name() == entry.name() => {
                    !role.contains('/')
                        || *entry.name() == Property::Geo
                        || entry.values() == first.values()
                        || entry
                            .address()
                            .is_some_and(|one| Some(one) == first.address())
                }
                _ => false,
            };
            if repeats {
                self.drop_line(entry, *line);
            }
        }
    }

    pub fn drop_line(&mut self, entry: &Entry, line: LineId) {
        self.dropped
            .extend(crate::jscalendar::jcal::property(entry));
        self.remove(line);
    }

    fn extensions(
        &mut self,
        component: &'c Component,
        trace: &Trace,
        old: &Rendered,
        new: &Rendered,
        removes: bool,
    ) -> Result<()> {
        let pointers = old.extensions.keys().chain(new.extensions.keys());
        let pointers: BTreeSet<&String> = pointers.collect();
        let mut changes = removes;
        for pointer in pointers {
            let wanted = new.extensions.get(pointer);
            if old.extensions.get(pointer) == wanted {
                continue;
            }
            changes = true;
            let applied = trace.applied.iter().filter(|(path, _)| path == pointer);
            let lines: Vec<LineId> = applied.map(|(_, line)| *line).collect();
            self.set(component, &lines, wanted.cloned().into_iter().collect())?;
        }
        // Une ligne sans effet pourrait se remettre à en avoir, ou casser les neuves.
        if changes {
            trace.ignored.iter().for_each(|line| self.remove(*line));
        }
        Ok(())
    }

    fn children<'a>(
        &mut self,
        component: &'c Component,
        trace: &Trace,
        old: &'a Rendered,
        new: &'a Rendered,
        changed: &mut BTreeSet<&'a str>,
    ) -> Result<()> {
        let roles = old.children.keys().chain(new.children.keys());
        let roles: BTreeSet<&String> = roles.collect();
        for role in roles {
            let (before, after) = (old.children.get(role), new.children.get(role));
            if before == after {
                continue;
            }
            changed.insert(collection(role));
            let known = trace.children.get(role);
            match (known, after) {
                (Some(known), Some(after)) => {
                    let empty = Object::new();
                    let before = before.map_or(&empty, |before| &before.object);
                    self.component(after.kind, before, &after.object, known)?;
                    if after.key != after.derived {
                        self.keep_key(known, &after.key)?;
                    }
                }
                (Some(known), None) => {
                    if let Some(id) = known.id {
                        self.remove_component(id);
                        self.forget_component(trace, id);
                    }
                }
                (None, Some(after)) => {
                    // L'élément quitte ses lignes pour un composant.
                    let lines = trace.lines.iter().filter(|(path, _)| {
                        collection(path) == collection(role)
                            && path
                                .strip_prefix(role.as_str())
                                .is_some_and(|rest| rest.starts_with('/'))
                            && !new.lines.contains_key(path)
                    });
                    lines.for_each(|(_, line)| self.remove(*line));
                    let mut lines = Vec::new();
                    self.child(after, &mut lines)?;
                    self.insert_lines(component.end(), true, lines);
                }
                (None, None) => {}
            }
        }
        Ok(())
    }

    /// Écrit la clé d'un composant qui n'en donne plus la même.
    fn keep_key(&mut self, trace: &Trace, key: &str) -> Result<()> {
        let Some(component) = self.get(trace.id) else {
            return Ok(());
        };
        let line = find(component, "JSID").and_then(Entry::line);
        let lines: Vec<LineId> = line.into_iter().collect();
        let jsid = Entry::new(Property::parse("JSID"), Value::Text(key.into()));
        self.set(component, &lines, vec![jsid])
    }

    /// Un second composant de même adresse prendrait la place de celui qui part.
    fn forget_component(&mut self, trace: &Trace, id: ComponentId) {
        let address = |id: ComponentId| {
            let entry = self
                .calendar
                .component(id)?
                .entry(&Property::CalendarAddress)?;
            crate::jscalendar::people::identity(entry).map(|(_, identity)| identity)
        };
        let Some(address_left) = address(id) else {
            return;
        };
        let same = trace.components.iter().copied();
        let same: Vec<ComponentId> = same
            .filter(|other| address(*other).as_ref() == Some(&address_left))
            .collect();
        for id in same {
            if let Some(component) = self.calendar.component(id) {
                self.dropped.push(crate::jscalendar::jcal::component(
                    self.calendar,
                    id,
                    component,
                ));
            }
            self.remove_component(id);
        }
    }

    /// Lignes et composants gardés dans `iCalendar`.
    fn kept(
        &mut self,
        kind: Kind,
        component: &'c Component,
        trace: &Trace,
        old: &Object,
        new: &Object,
    ) -> Result<()> {
        if !old.contains_key(ICALENDAR) && !new.contains_key(ICALENDAR) {
            return Ok(());
        }
        let refused = || ConvertError::unwritable(ICALENDAR);
        let (before, after) = (properties(old), properties(new));
        if before != after {
            for (rank, _) in missing(before, after) {
                let line = trace.extras.get(rank).ok_or_else(refused)?;
                self.remove(*line);
            }
            for (_, line) in missing(after, before) {
                let entry = jcal::property(line).filter(|_| !is_reserved(kind, line));
                self.insert(component, &entry.ok_or_else(refused)?)?;
            }
        }
        let (before, after) = (components(old), components(new));
        if before != after {
            for (rank, _) in missing(before, after) {
                let id = trace.components.get(rank).ok_or_else(refused)?;
                self.remove_component(*id);
            }
            for (_, one) in missing(after, before) {
                let mut lines = Vec::new();
                jcal::component(one, true, &mut lines).ok_or_else(refused)?;
                self.insert_lines(component.end(), true, lines);
            }
        }
        Ok(())
    }

    /// Quand une collection change, la clé d'un élément qui dépendait des autres est écrite.
    fn keys(
        &mut self,
        component: &'c Component,
        trace: &Trace,
        new: &Object,
        rendered: &Rendered,
        changed: &BTreeSet<&str>,
    ) -> Result<()> {
        for role in &trace.loose {
            let stays = parse_pointer(role, self.options.limits)
                .is_some_and(|place| json::find(new, &place).is_some());
            let (true, true, Some((_, key))) = (
                changed.contains(collection(role)),
                stays,
                role.split_once('/'),
            ) else {
                continue;
            };
            if let Some(child) = trace.children.get(role) {
                self.keep_key(child, key)?;
                continue;
            }
            if rendered.children.contains_key(role) {
                continue;
            }
            let mut lines: Vec<LineId> = trace.of(role).collect();
            if lines.is_empty() && collection(role) == "participants" {
                lines = Self::named(component, &Property::Organizer);
                lines.truncate(1);
            }
            for line in lines {
                match self.replaced.get_mut(&line) {
                    Some(entry) => {
                        let owned = entry.clone().with_param(Param::new("JSID", key));
                        *entry = owned;
                    }
                    None => {
                        self.params.insert(line, Param::new("JSID", key));
                    }
                }
            }
        }
        Ok(())
    }

    /// Lignes d'un élément neuf.
    fn child(&mut self, child: &Child, out: &mut Vec<ContentLine>) -> Result<()> {
        let mut head = Vec::new();
        let has = |name: &str| {
            let mut all = properties(&child.object).iter();
            all.any(|line| jcal::name(line).eq_ignore_ascii_case(name))
        };
        if !has("uid") {
            let uid = child.uid.clone();
            let uid = uid.unwrap_or_else(|| child_uid(self.uid, &child.key));
            head.push(Entry::new(Property::Uid, Value::Text(uid)));
        }
        if child.key != child.derived {
            let key = Value::Text(child.key.clone());
            head.push(Entry::new(Property::parse("JSID"), key));
        }
        let word = |name, text: &str| Entry::new(name, Value::Text(text.into()));
        match child.kind {
            Kind::Person if !has("participant-type") => {
                head.push(word(Property::ParticipantType, "ACTIVE"));
            }
            Kind::Alarm => {
                let action = child.object.get("action").and_then(Json::as_str);
                if action.is_none() && !has("action") {
                    head.push(word(Property::Action, "DISPLAY"));
                }
                // Exigée par la RFC 5545 ; les logiciels affichent le titre de l'événement.
                if !has("description") {
                    head.push(word(Property::Description, "Rappel"));
                }
                if action == Some("email") && !has("summary") {
                    head.push(word(Property::Summary, "Rappel"));
                }
            }
            _ => {}
        }
        self.new_component(child.kind, head, &child.object, out)
    }

    /// Lignes d'un composant neuf qui dit cet objet. Une ligne gardée qui a sa propriété
    /// JSCalendar n'est pas recopiée.
    pub fn new_component(
        &mut self,
        kind: Kind,
        head: Vec<Entry>,
        object: &Object,
        out: &mut Vec<ContentLine>,
    ) -> Result<()> {
        let refused = || ConvertError::unwritable(ICALENDAR);
        let trace = Trace::default();
        let alarms = alarms(object, &trace, self.uid);
        let new = render(self.options, kind, object, &trace, &alarms)?;
        out.push(boundary("BEGIN", kind.name()).ok_or_else(refused)?);
        let kept = properties(object)
            .iter()
            .filter(|line| !is_reserved(kind, line));
        let kept: Option<Vec<Entry>> = kept.map(jcal::property).collect();
        let lines = new.lines.values().flatten().chain(new.extensions.values());
        for entry in head.iter().chain(lines).chain(&kept.ok_or_else(refused)?) {
            self.note_zone(entry);
            out.push(Self::write(entry)?);
        }
        for child in new.children.values() {
            self.child(child, out)?;
        }
        for one in components(object) {
            jcal::component(one, false, out).ok_or_else(refused)?;
        }
        out.push(boundary("END", kind.name()).ok_or_else(refused)?);
        Ok(())
    }

    /// Fuseaux que les lignes neuves nomment et que l'agenda ne définit pas, et `VTIMEZONE` que
    /// plus rien ne nomme.
    pub fn zones(&mut self) -> (Vec<String>, Vec<ComponentId>) {
        let mut touched: BTreeSet<&str> = BTreeSet::new();
        let mut used: BTreeSet<&str> = self.zones.keys().map(|name| name.trim_end()).collect();
        let is_gone = |line: LineId| {
            self.removed.contains(&line)
                || self.replaced.contains_key(&line)
                || self
                    .ranges
                    .iter()
                    .any(|(first, last)| (*first..=*last).contains(&line))
        };
        if self.removed.is_empty()
            && self.replaced.is_empty()
            && self.ranges.is_empty()
            && used.is_empty()
        {
            return Default::default();
        }
        let mut defined: HashMap<&str, Vec<ComponentId>> = HashMap::new();
        for (id, component) in self.calendar.top_level() {
            if *component.kind() == ComponentKind::VTimeZone {
                if let Some(name) = component.text(&Property::Tzid) {
                    defined.entry(name.trim_end()).or_default().push(id);
                }
            }
        }
        for (id, _) in self.calendar.top_level() {
            for entry in self.calendar.subtree(id).flat_map(Component::entries) {
                let (Some(name), Some(line)) = (entry.param("TZID"), entry.line()) else {
                    continue;
                };
                if is_gone(line) {
                    touched.insert(name.trim_end());
                } else {
                    used.insert(name.trim_end());
                }
            }
        }
        let added = self.zones.iter().filter(|(_, is_date)| **is_date);
        let added = added.map(|(name, _)| name.trim_end());
        let added = added.filter(|name| !defined.contains_key(name));
        let added = added.map(str::to_string).collect();
        let unused = touched.difference(&used);
        let unused = unused.filter_map(|name| defined.get(name)).flatten();
        (added, unused.copied().collect())
    }

    pub fn finish(self) -> Result<Vec<Edit>> {
        let inside = |line: &LineId| {
            let mut ranges = self.ranges.iter();
            ranges.any(|(first, last)| (*first..=*last).contains(line))
        };
        let mut edits = Vec::new();
        for (line, param) in self.params {
            if !inside(&line) && !self.removed.contains(&line) {
                edits.push(Edit::set_param(line, param));
            }
        }
        for (line, entry) in &self.replaced {
            if !inside(line) {
                edits.push(Edit::replace(*line, Self::write(entry)?));
            }
        }
        let removed = self.removed.iter().filter(|line| !inside(line));
        edits.extend(removed.map(|line| Edit::remove(*line)));
        let before = self.before.into_iter();
        edits.extend(before.map(|(line, content)| Edit::insert_before(line, content)));
        let after = self.after.into_iter();
        edits.extend(after.map(|(line, content)| Edit::insert_after(line, content)));
        let ranges = self.ranges.iter();
        edits.extend(ranges.map(|(first, last)| Edit::remove_lines(*first, *last)));
        Ok(edits)
    }
}

/// Premier nom d'un chemin.
fn collection(role: &str) -> &str {
    role.split('/').next().unwrap_or_default()
}

/// Propriété JSCalendar que dit une ligne, pour nommer un refus.
fn said_by(name: &Property) -> &str {
    match name {
        Property::Uid => "uid",
        Property::Dtstart => "start",
        Property::Dtend | Property::Duration => "duration",
        Property::Rrule => "recurrenceRule",
        Property::RecurrenceId | Property::Rdate | Property::Exdate => "recurrenceOverrides",
        Property::Summary => "title",
        Property::Description | Property::StyledDescription => "description",
        Property::Color => "color",
        Property::Status => "status",
        Property::Priority => "priority",
        Property::Sequence => "sequence",
        Property::Created => "created",
        Property::Dtstamp | Property::LastModified => "updated",
        Property::Categories => "keywords",
        Property::Concept => "categories",
        Property::Location | Property::Geo => "locations",
        Property::Organizer | Property::Attendee => "participants",
        Property::Conference => "virtualLocations",
        Property::RelatedTo => "relatedTo",
        Property::Trigger | Property::Action => "alerts",
        Property::Attach | Property::Image | Property::Url | Property::Link => "links",
        _ => ICALENDAR,
    }
}
