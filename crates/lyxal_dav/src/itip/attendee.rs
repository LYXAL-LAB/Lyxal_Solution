// SPDX-License-Identifier: AGPL-3.0-only

//! Un invité change sa copie : ce qu'il répond à l'organisateur (RFC 6638 §3.2.2). Ce qu'il
//! modifie d'autre reste chez lui.

use super::{
    answers::{IGNORED, STATUS},
    render::{self, Draft},
    view::{self, dated, Instance, Origin, View, DECLINED, NEEDS_ACTION},
    Changes, ItipError, Message, Method, Scheduling,
};
use crate::{
    ical::{ComponentKind, Entry, Property},
    text::{Edit, Param},
};
use std::collections::BTreeMap;

impl Scheduling<'_> {
    pub(super) fn attendee_changes(
        &self,
        old: Option<View<'_>>,
        new: Option<View<'_>>,
    ) -> Result<Changes, ItipError> {
        let mut changes = Changes::default();
        let Some(view) = new.as_ref().or(old.as_ref()) else {
            return Ok(changes);
        };
        if view.organizer.is_none() || !self.is_guest(view) {
            return Ok(changes);
        }
        let mut forced = false;
        if let Some(new) = &new {
            let mut edits = Vec::new();
            for part in new.parts.values() {
                for entry in part.component.entries_named(&Property::Organizer) {
                    if let (Some(understood), Some(line)) =
                        (view::forced(entry, Method::Reply), entry.line())
                    {
                        forced |= understood;
                        edits.push(Edit::remove_param(line, "SCHEDULE-FORCE-SEND"));
                        if !understood {
                            edits.push(Edit::set_param(line, Param::new(STATUS, IGNORED)));
                        }
                    }
                }
            }
            if !edits.is_empty() {
                let edited = new.calendar.apply(edits, self.limits)?.value;
                changes.text = Some(edited.source().as_str().to_string());
            }
        }
        if !view.organizer_served() {
            return Ok(changes);
        }
        let answers = match (&old, &new) {
            (old, Some(new)) => self.answers(old.as_ref(), new, forced),
            (Some(old), None) => self.refusals(old),
            (None, None) => BTreeMap::new(),
        };
        if answers.is_empty() {
            return Ok(changes);
        }
        let Some(organizer) = view.organizer_address() else {
            changes.unreachable = 1;
            return Ok(changes);
        };
        let Some((sender, text)) = self.reply(view, &[new.as_ref(), old.as_ref()], &answers)?
        else {
            return Ok(changes);
        };
        changes.messages.push(Message {
            method: Method::Reply,
            sender,
            recipients: vec![organizer],
            first: false,
            significant: true,
            text,
        });
        Ok(changes)
    }

    fn is_guest(&self, view: &View<'_>) -> bool {
        let mut parts = view.parts.values();
        parts.any(|part| part.guest(self.owner).is_some())
    }

    /// Réponse du titulaire pour une occurrence ; `None` s'il n'y est pas invité, ou si elle est
    /// annulée.
    fn answer(&self, view: &View<'_>, instance: Instance) -> Option<&'static str> {
        let part = match view.parts.get(&instance) {
            Some(part) => part,
            None if instance.is_some_and(|origin| view.excluded.contains_key(&origin.at)) => {
                return Some(DECLINED)
            }
            None => view.parts.get(&None)?,
        };
        let guest = part.guest(self.owner).filter(|_| !part.cancelled)?;
        Some(guest.status)
    }

    fn answers(
        &self,
        old: Option<&View<'_>>,
        new: &View<'_>,
        forced: bool,
    ) -> BTreeMap<Instance, &'static str> {
        let mut instances: Vec<Instance> = new.parts.keys().copied().collect();
        if let Some(old) = old {
            instances.extend(old.parts.keys());
            // Retirer une date de sa copie, c'est la refuser ; l'y remettre, revenir à sa réponse
            for &at in new.excluded.keys().chain(old.excluded.keys()) {
                let following = false;
                instances.push(Some(Origin { at, following }));
            }
        }
        let mut answers = BTreeMap::new();
        for instance in instances {
            let before = match old {
                Some(old) => self.answer(old, instance),
                None => Some(NEEDS_ACTION),
            };
            if let Some(now) = self.answer(new, instance) {
                let written = new.parts.contains_key(&instance);
                if before != Some(now) || (forced && written) {
                    answers.insert(instance, now);
                }
            }
        }
        answers
    }

    /// Objet supprimé : tout ce qui n'était pas déjà refusé l'est.
    fn refusals(&self, old: &View<'_>) -> BTreeMap<Instance, &'static str> {
        let all = old.parts.keys();
        let open = all.filter(|instance| {
            let answer = self.answer(old, **instance);
            answer.is_some_and(|answer| answer != DECLINED)
        });
        open.map(|&instance| (instance, DECLINED)).collect()
    }

    fn reply(
        &self,
        view: &View<'_>,
        views: &[Option<&View<'_>>],
        answers: &BTreeMap<Instance, &'static str>,
    ) -> Result<Option<(crate::Address, String)>, ItipError> {
        let calendar = view.calendar;
        let mut draft = Draft::new(self.limits);
        let mut sender = None;
        for (instance, status) in answers {
            let described = view.parts.get(instance);
            let Some(part) = described.or_else(|| view.parts.get(&None)) else {
                continue;
            };
            let Some(guest) = part.guest(self.owner) else {
                continue;
            };
            let me = render::public(guest.entry)
                .without_param("RSVP")
                .with_param(Param::new("PARTSTAT", *status))
                .detached();
            let kind: &ComponentKind = part.component.kind();
            draft.boundary("BEGIN", kind)?;
            draft.entry(calendar, &render::stamp(self.now))?;
            for entry in part.component.entries() {
                match entry.name() {
                    Property::Organizer => draft.entry(calendar, &render::public(entry))?,
                    Property::Uid | Property::Sequence | Property::Summary => {
                        draft.entry(calendar, entry)?;
                    }
                    Property::RecurrenceId
                    | Property::Dtstart
                    | Property::Dtend
                    | Property::Due
                    | Property::Duration
                        if described.is_some() =>
                    {
                        draft.entry(calendar, entry)?;
                    }
                    _ => {}
                }
            }
            if described.is_none() {
                for entry in origin(views, *instance) {
                    draft.entry(calendar, &entry)?;
                }
            }
            draft.entry(calendar, &me)?;
            for comment in comments(views, *instance) {
                draft.entry(calendar, comment)?;
            }
            draft.boundary("END", kind)?;
            sender = Some(guest.address.clone());
        }
        let Some(sender) = sender else {
            return Ok(None);
        };
        let text = draft.finish(calendar, Some(Method::Reply), &[calendar])?;
        Ok(Some((sender, text)))
    }
}

/// Commentaires que l'invité vient d'écrire : l'organisateur les lit avec sa réponse.
fn comments<'v>(views: &'v [Option<&'v View<'_>>], instance: Instance) -> Vec<&'v Entry> {
    let [Some(new), Some(old)] = views else {
        return Vec::new();
    };
    let written = |view: &'v View<'_>| {
        let part = view.parts.get(&instance).or(view.parts.get(&None));
        let entries = part.map(|part| part.component.entries());
        let entries = entries.unwrap_or_default().iter();
        entries.filter(|entry| *entry.name() == Property::Comment)
    };
    let known: Vec<_> = written(old).filter_map(Entry::text).collect();
    let fresh = written(new).filter(|entry| entry.text().is_some_and(|one| !known.contains(&one)));
    fresh.collect()
}

/// Date d'une occurrence que la copie ne décrit pas : celle qui la retire ou la décrivait.
fn origin(views: &[Option<&View<'_>>], instance: Instance) -> Vec<Entry> {
    let mut known = views.iter().flatten().filter_map(|view| {
        let removed = instance.and_then(|origin| view.excluded.get(&origin.at));
        let described = view.parts.get(&instance);
        removed.or_else(|| described?.component.entry(&Property::RecurrenceId))
    });
    let Some((date, value)) = known
        .next()
        .and_then(|one| Some((one, one.values().first()?)))
    else {
        return Vec::new();
    };
    vec![
        dated(Property::RecurrenceId, date, value),
        dated(Property::Dtstart, date, value),
    ]
}
