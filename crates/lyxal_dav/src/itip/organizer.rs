// SPDX-License-Identifier: AGPL-3.0-only

//! L'organisateur change son événement : qui invite-t-on, qui prévient-on, qui désinvite-t-on
//! (RFC 6638 §3.2.1). Un invité ne reçoit que les occurrences où il est invité.

use super::{
    answers::{IGNORED, STATUS},
    render::{self, Draft},
    view::{dated, Instance, Origin, Part, View, DATED, NEEDS_ACTION, REPLIED},
    Changes, ItipError, Message, Method, Rescheduled, Scheduling, MAX_ATTENDEES,
};
use crate::{
    ical::{Calendar, ComponentKind, Property},
    text::{Edit, Param},
    Address,
};
use std::collections::{BTreeMap, BTreeSet, HashMap};

/// Taille de tous les messages d'un changement.
const MAX_MESSAGES_BYTES: usize = 16 * 1024 * 1024;

/// Occurrences où une personne est invitée.
type Seats = BTreeSet<Instance>;

#[derive(Default)]
struct Seat {
    seats: Seats,
    forced: bool,
}

/// Messages d'un même texte.
#[derive(PartialEq, Eq, PartialOrd, Ord)]
enum Group {
    Cancel(Seats),
    Request {
        seats: Seats,
        first: bool,
        significant: bool,
    },
}

impl Scheduling<'_> {
    pub(super) fn organizer_changes(
        &self,
        old: Option<View<'_>>,
        new: Option<View<'_>>,
    ) -> Result<Changes, ItipError> {
        let mut changes = Changes::default();
        // Un objet que personne n'organisait n'a encore invité personne
        let old = old.filter(|old| old.organizer.is_some());
        let before = old.as_ref().map(|old| self.seats(old)).unwrap_or_default();
        let after = new.as_ref().map(|new| self.seats(new)).unwrap_or_default();
        if after.len() > MAX_ATTENDEES {
            return Err(ItipError::TooManyAttendees);
        }
        let next = old.as_ref().map_or(0, View::next_sequence);
        let edited = match &new {
            Some(new) if new.organizer.is_some() => {
                let parts = new.parts.values();
                changes.unreachable = parts.map(|part| part.unreachable).max().unwrap_or(0);
                self.prepared(old.as_ref(), new)?
            }
            _ => None,
        };
        let new = match &edited {
            Some(edited) => self.view(edited)?,
            None => new,
        };
        let sender = new.as_ref().and_then(View::organizer_address);
        let sender = sender.or_else(|| old.as_ref()?.organizer_address());
        let Some(sender) = sender else {
            return Ok(changes);
        };

        let mut groups: BTreeMap<Group, Vec<Address>> = BTreeMap::new();
        let nobody = Seat::default();
        // Beaucoup d'invités ont les mêmes occurrences : la comparaison n'est faite qu'une fois
        let mut compared: HashMap<(&Seats, &Seats), (bool, bool)> = HashMap::new();
        let mut moved: BTreeMap<(&Seats, &Seats), Vec<Address>> = BTreeMap::new();
        let people: BTreeSet<&Address> = before.keys().chain(after.keys()).collect();
        for person in people {
            let was = before.get(person).unwrap_or(&nobody);
            let is = after.get(person).unwrap_or(&nobody);
            let gone: Seats = if is.seats.contains(&None) {
                Seats::new()
            } else if was.seats.contains(&None) {
                [None].into()
            } else {
                was.seats.difference(&is.seats).copied().collect()
            };
            if !was.seats.is_empty() {
                let group = moved.entry((&was.seats, &is.seats)).or_default();
                group.push(person.clone());
            }
            if !gone.is_empty() {
                let group = groups.entry(Group::Cancel(gone)).or_default();
                group.push(person.clone());
            }
            if is.seats.is_empty() {
                continue;
            }
            let Some(new) = &new else { continue };
            let invited = was.seats.is_empty() || is.forced;
            let (changed, significant) = match &old {
                Some(old) if !invited => *compared
                    .entry((&was.seats, &is.seats))
                    .or_insert_with(|| differs(old, &was.seats, new, &is.seats)),
                _ => (true, true),
            };
            if changed {
                let seats = is.seats.clone();
                let group = Group::Request {
                    seats,
                    first: was.seats.is_empty(),
                    significant,
                };
                groups.entry(group).or_default().push(person.clone());
            }
        }

        if let Some(old) = &old {
            for ((was, is), guests) in moved {
                let instances = rescheduled(old, was, new.as_ref(), is);
                if instances.as_ref().is_none_or(|dates| !dates.is_empty()) {
                    let one = Rescheduled { guests, instances };
                    changes.rescheduled.push(one);
                }
            }
        }

        let mut bytes = 0;
        for (group, recipients) in groups {
            let (method, first, significant, text) = match group {
                Group::Cancel(seats) => {
                    let now = new.as_ref().map_or(0, View::sequence);
                    let Some(old) = &old else { continue };
                    let text = self.cancel(old, &seats, &recipients, next.max(now))?;
                    (Method::Cancel, false, true, text)
                }
                Group::Request {
                    seats,
                    first,
                    significant,
                } => {
                    let Some(new) = &new else { continue };
                    let text = self.request(new, &seats)?;
                    (Method::Request, first, significant, text)
                }
            };
            bytes += text.len();
            if bytes > MAX_MESSAGES_BYTES {
                return Err(ItipError::MessagesTooLarge);
            }
            changes.messages.push(Message {
                method,
                sender: sender.clone(),
                recipients,
                first,
                significant,
                text,
            });
        }
        changes.text = edited.map(|edited| edited.source().as_str().to_string());
        Ok(changes)
    }

    /// Invités, le titulaire à part. Celui que l'organisateur prévient lui-même n'a pas d'occurrence :
    /// passer de l'un à l'autre l'invite ou le désinvite (table du §3.2.1.2). Une occurrence annulée n'a pas d'invité : l'annuler, c'est
    /// désinviter ; la supprimer ensuite ne prévient plus personne.
    fn seats(&self, view: &View<'_>) -> BTreeMap<Address, Seat> {
        let mut found: BTreeMap<Address, Seat> = BTreeMap::new();
        if view.organizer.is_none() {
            return found;
        }
        for (instance, part) in view.parts.iter().filter(|(_, part)| !part.cancelled) {
            for guest in &part.guests {
                if !self.owner.contains(&guest.address) {
                    let seat = found.entry(guest.address.clone()).or_default();
                    if guest.served {
                        seat.seats.insert(*instance);
                        seat.forced |= guest.forced == Some(true);
                    }
                }
            }
        }
        // Une série annulée emporte ses occurrences
        if view.parts.get(&None).is_some_and(|series| series.cancelled) {
            found.clear();
        }
        found
    }

    /// Texte à ranger : `SEQUENCE` avancée et réponses remises à zéro là où les dates changent,
    /// réponses écrites à la place d'un invité et demande d'envoi forcé retirées.
    fn prepared(
        &self,
        old: Option<&View<'_>>,
        new: &View<'_>,
    ) -> Result<Option<Calendar>, ItipError> {
        let mut edits = Vec::new();
        let next = old.map(View::next_sequence);
        let old_series = old.and_then(|old| old.parts.get(&None));
        let before = old.into_iter().flat_map(|old| old.parts.values());
        let before = before.flat_map(|part| &part.guests);
        let invited: BTreeSet<&Address> = before.map(|guest| &guest.address).collect();
        for (instance, part) in &new.parts {
            let known = old.and_then(|old| old.parts.get(instance));
            let (moved, redated) = match (known, instance, old_series) {
                (Some(known), ..) => (
                    known.timing.reschedules(&part.timing),
                    known.timing != part.timing
                        || known.cancelled != part.cancelled
                        || self.lost(known, part),
                ),
                (None, Some(origin), Some(series)) => {
                    (series.timing.moves(*origin, &part.timing), true)
                }
                (None, ..) => (false, old.is_some()),
            };
            let mut sequence = part.sequence.unwrap_or(0);
            // Un logiciel qui n'a pas relu renvoie l'ancienne `SEQUENCE` : elle ne recule jamais
            let least = match known.filter(|_| !redated) {
                Some(known) => known.sequence,
                None => next.filter(|_| redated),
            };
            if let Some(least) = least.filter(|least| sequence < *least) {
                edits.push(render::set(part.component, &render::sequence(least))?);
                sequence = least;
            }
            // Les dates n'ont pas changé : une réponse à la version d'avant, en route, vaut encore
            let organizer = part.component.entry(&Property::Organizer);
            if let Some((organizer, line)) = organizer.and_then(|one| Some((one, one.line()?))) {
                let dated = known.filter(|_| !moved).map(Part::dated);
                let dated = dated.filter(|dated| *dated < sequence);
                let dated = dated.map(|dated| dated.to_string());
                match (organizer.param(DATED), dated) {
                    (written, Some(dated)) if written != Some(dated.as_str()) => {
                        edits.push(Edit::set_param(line, Param::new(DATED, dated)));
                    }
                    (Some(_), None) => edits.push(Edit::remove_param(line, DATED)),
                    _ => {}
                }
            }
            for guest in &part.guests {
                let Some(line) = guest.entry.line() else {
                    continue;
                };
                if let Some(understood) = guest.forced {
                    edits.push(Edit::remove_param(line, "SCHEDULE-FORCE-SEND"));
                    if !understood {
                        edits.push(Edit::set_param(line, Param::new(STATUS, IGNORED)));
                    }
                }
                let answered = guest.status != NEEDS_ACTION;
                // Une date changée se redemande ; et nul ne répond pour qui n'est pas encore invité
                let first = !invited.contains(&guest.address);
                if (moved || first)
                    && answered
                    && guest.served
                    && !self.owner.contains(&guest.address)
                {
                    edits.push(Edit::set_param(line, Param::new("PARTSTAT", NEEDS_ACTION)));
                    edits.push(Edit::remove_param(line, REPLIED));
                }
            }
        }
        if edits.is_empty() {
            return Ok(None);
        }
        Ok(Some(new.calendar.apply(edits, self.limits)?.value))
    }

    /// Un invité de `old` ne l'est plus : il reçoit une annulation, d'une version de plus. S'il est
    /// réinvité, l'invitation doit être au moins aussi récente.
    fn lost(&self, old: &Part<'_>, new: &Part<'_>) -> bool {
        let still = new.guests.iter().filter(|guest| guest.served);
        let still: BTreeSet<&Address> = still.map(|guest| &guest.address).collect();
        let mut before = old.guests.iter();
        before.any(|guest| {
            guest.served && !still.contains(&guest.address) && !self.owner.contains(&guest.address)
        })
    }

    fn request(&self, view: &View<'_>, seats: &Seats) -> Result<String, ItipError> {
        let calendar = view.calendar;
        let mut draft = Draft::new(self.limits);
        for instance in seats {
            let Some(part) = view.parts.get(instance) else {
                continue;
            };
            let kind = part.component.kind();
            draft.boundary("BEGIN", kind)?;
            draft.entry(calendar, &render::stamp(self.now))?;
            for entry in part.component.entries() {
                match entry.name() {
                    Property::Dtstamp | Property::RequestStatus => {}
                    Property::Organizer | Property::Attendee => {
                        draft.entry(calendar, &render::public(entry))?;
                    }
                    _ => draft.entry(calendar, entry)?,
                }
            }
            if instance.is_none() {
                for (_, part) in withheld(view, seats) {
                    if let Some(date) = part.component.entry(&Property::RecurrenceId) {
                        if let Some(value) = date.values().first() {
                            draft.entry(calendar, &dated(Property::Exdate, date, value))?;
                        }
                    }
                }
            }
            // Les rappels de l'organisateur sont à lui
            draft.children(calendar, part.id, |kind| *kind != ComponentKind::VAlarm);
            draft.boundary("END", kind)?;
        }
        Ok(draft.finish(calendar, Some(Method::Request), &[calendar])?)
    }

    fn cancel(
        &self,
        view: &View<'_>,
        seats: &Seats,
        recipients: &[Address],
        sequence: i64,
    ) -> Result<String, ItipError> {
        let calendar = view.calendar;
        let mut draft = Draft::new(self.limits);
        for part in seats.iter().filter_map(|seat| view.parts.get(seat)) {
            let kind = part.component.kind();
            draft.boundary("BEGIN", kind)?;
            for entry in [
                render::stamp(self.now),
                render::sequence(sequence),
                render::cancelled(),
            ] {
                draft.entry(calendar, &entry)?;
            }
            for entry in part.component.entries() {
                match entry.name() {
                    Property::Attendee => {
                        let address = entry.address();
                        if address.is_some_and(|one| recipients.contains(&one)) {
                            draft.entry(calendar, &render::public(entry))?;
                        }
                    }
                    Property::Organizer => draft.entry(calendar, &render::public(entry))?,
                    Property::Uid
                    | Property::RecurrenceId
                    | Property::Dtstart
                    | Property::Dtend
                    | Property::Due
                    | Property::Duration
                    | Property::Summary
                    | Property::Location => draft.entry(calendar, entry)?,
                    _ => {}
                }
            }
            draft.boundary("END", kind)?;
        }
        Ok(draft.finish(calendar, Some(Method::Cancel), &[calendar])?)
    }
}

/// Occurrences décrites à part, où un invité de la série n'est pas : retirées de ce qu'il reçoit.
fn withheld<'v, 'c>(
    view: &'v View<'c>,
    seats: &'v Seats,
) -> impl Iterator<Item = (&'v Instance, &'v Part<'c>)> {
    let apart = view.parts.iter();
    apart.filter(|(instance, _)| instance.is_some() && !seats.contains(instance))
}

/// Occurrences dont la date n'est plus la même pour un invité ; `None` : toute la réunion.
fn rescheduled(
    old: &View<'_>,
    was: &Seats,
    new: Option<&View<'_>>,
    is: &Seats,
) -> Option<BTreeSet<i64>> {
    let mut found = BTreeSet::new();
    if was.contains(&None) {
        let after = new.filter(|_| is.contains(&None))?.parts.get(&None)?;
        found = old.parts.get(&None)?.timing.retouched(&after.timing)?;
    }
    // Début, durée et journée entière d'une occurrence, si l'invité y est
    let dates = |view: &View<'_>, seats: &Seats, origin: Origin| {
        let apart = view.parts.get(&Some(origin));
        let seat = apart.map(|_| origin);
        let timing = &apart.or_else(|| view.parts.get(&None))?.timing;
        let start = apart.map_or(Some(origin.at), |_| timing.start);
        seats
            .contains(&seat)
            .then_some((start, timing.length, timing.all_day))
    };
    let parts = old
        .parts
        .keys()
        .chain(new.into_iter().flat_map(|new| new.parts.keys()));
    for origin in parts.copied().flatten() {
        if dates(old, was, origin) != new.and_then(|new| dates(new, is, origin)) {
            // Cette date et les suivantes : leur nombre n'est pas borné
            if origin.following {
                return None;
            }
            found.insert(origin.at);
        }
    }
    Some(found)
}

/// Ce que voit un invité a-t-il changé, et dans ses dates ?
fn differs(old: &View<'_>, was: &Seats, new: &View<'_>, is: &Seats) -> (bool, bool) {
    let hidden = |view: &View<'_>, seats: &Seats| -> Seats {
        if seats.contains(&None) {
            withheld(view, seats)
                .map(|(&instance, _)| instance)
                .collect()
        } else {
            Seats::new()
        }
    };
    if was != is || hidden(old, was) != hidden(new, is) {
        return (true, true);
    }
    let mut changed = false;
    for instance in is {
        let (Some(before), Some(after)) = (old.parts.get(instance), new.parts.get(instance)) else {
            return (true, true);
        };
        if before.timing != after.timing {
            return (true, true);
        }
        changed |= !before.same_content(after);
    }
    (changed, false)
}
