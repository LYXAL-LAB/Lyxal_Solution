// SPDX-License-Identifier: AGPL-3.0-only

//! Écriture d'un message ou d'un objet à partir de composants reçus.

use super::view::{DATED, REPLIED};
use crate::{
    ical::{Calendar, Component, ComponentId, ComponentKind, DateTime, Entry, Property, Value},
    text::{push_line, Caret, ContentLine, Edit},
    DavFormatError, Limits,
};
use jiff::{tz::Offset, Timestamp};
use std::collections::BTreeSet;

/// Paramètres propres au serveur et à son client (RFC 6638 §7) : ils ne sortent pas.
const PRIVATE: [&str; 5] = [
    "SCHEDULE-AGENT",
    "SCHEDULE-FORCE-SEND",
    "SCHEDULE-STATUS",
    REPLIED,
    DATED,
];

/// Composants écrits, et fuseaux qu'ils nomment.
pub(super) struct Draft<'a> {
    limits: &'a Limits,
    body: String,
    zones: BTreeSet<String>,
}

impl<'a> Draft<'a> {
    pub(super) fn new(limits: &'a Limits) -> Self {
        Self {
            limits,
            body: String::new(),
            zones: BTreeSet::new(),
        }
    }

    pub(super) fn boundary(
        &mut self,
        word: &str,
        kind: &ComponentKind,
    ) -> Result<(), DavFormatError> {
        let line = ContentLine::compose(word, &[], kind.as_str(), Caret::Encoded)?;
        push_line(&mut self.body, &line, self.limits)
    }

    /// Propriété. Une ligne reçue que rien ne change garde ses octets.
    pub(super) fn entry(
        &mut self,
        calendar: &Calendar,
        entry: &Entry,
    ) -> Result<(), DavFormatError> {
        if let Some(zone) = entry.param("TZID") {
            self.zones.insert(zone.trim_end().to_string());
        }
        let source = calendar.source();
        let received = entry.line().and_then(|line| source.raw_lines(line, line));
        match received {
            Some(line) => {
                self.body.push_str(line.trim_end_matches(['\r', '\n']));
                self.body.push_str("\r\n");
                Ok(())
            }
            None => push_line(&mut self.body, &entry.to_line()?, self.limits),
        }
    }

    /// Composants enfants permis par `keep`, à l'octet près.
    pub(super) fn children(
        &mut self,
        calendar: &Calendar,
        id: ComponentId,
        keep: impl Fn(&ComponentKind) -> bool,
    ) {
        for (child, component) in calendar.children(id) {
            if keep(component.kind()) {
                let entries = calendar.subtree(child).flat_map(Component::entries);
                let zones = entries.filter_map(|entry| entry.param("TZID"));
                self.zones
                    .extend(zones.map(|zone| zone.trim_end().to_string()));
                self.body.push_str(calendar.raw(component).trim_end());
                self.body.push_str("\r\n");
            }
        }
    }

    /// `VCALENDAR` entier. L'en-tête est celui de `head` ; les fuseaux viennent du premier texte
    /// qui les définit.
    pub(super) fn finish(
        self,
        head: &Calendar,
        method: Option<super::Method>,
        sources: &[&Calendar],
    ) -> Result<String, DavFormatError> {
        let mut file = Self::new(self.limits);
        file.boundary("BEGIN", &ComponentKind::VCalendar)?;
        let root = head.roots().first().and_then(|&root| head.component(root));
        for entry in root.map(Component::entries).unwrap_or_default() {
            if *entry.name() != Property::Method {
                file.entry(head, entry)?;
            }
        }
        if let Some(method) = method {
            let method = Entry::new(Property::Method, Value::Text(method.as_str().into()));
            file.entry(head, &method)?;
        }
        for name in &self.zones {
            let defines = |component: &Component| {
                *component.kind() == ComponentKind::VTimeZone
                    && component.text(&Property::Tzid).map(str::trim_end) == Some(name)
            };
            let mut found = sources.iter().filter_map(|calendar| {
                let mut all = calendar.top_level();
                let (_, zone) = all.find(|(_, component)| defines(component))?;
                Some(calendar.raw(zone))
            });
            if let Some(zone) = found.next() {
                file.body.push_str(zone.trim_end());
                file.body.push_str("\r\n");
            }
        }
        file.body.push_str(&self.body);
        file.boundary("END", &ComponentKind::VCalendar)?;
        Ok(file.body)
    }
}

/// Participant sans les paramètres propres au serveur.
pub(super) fn public(entry: &Entry) -> Entry {
    let mut public = entry.clone();
    let mut changed = false;
    for name in PRIVATE {
        if entry.param(name).is_some() {
            public = public.without_param(name);
            changed = true;
        }
    }
    if changed {
        public.detached()
    } else {
        public
    }
}

pub(super) fn stamp(now: Timestamp) -> Entry {
    let local = Offset::UTC.to_datetime(now);
    let local = local.with().subsec_nanosecond(0).build().unwrap_or(local);
    Entry::new(
        Property::Dtstamp,
        Value::DateTime(DateTime { local, utc: true }),
    )
}

pub(super) fn sequence(sequence: i64) -> Entry {
    Entry::new(Property::Sequence, Value::Integer(sequence))
}

pub(super) fn cancelled() -> Entry {
    Entry::new(Property::Status, Value::Text("CANCELLED".into()))
}

/// Donne sa valeur à une propriété unique d'un composant.
pub(super) fn set(component: &Component, entry: &Entry) -> Result<Edit, DavFormatError> {
    let line = component.entry(entry.name()).and_then(Entry::line);
    let content = entry.to_line()?;
    Ok(match line {
        Some(line) => Edit::replace(line, content),
        None => Edit::insert_after(component.begin(), content),
    })
}
