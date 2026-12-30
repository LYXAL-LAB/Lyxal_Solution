// SPDX-License-Identifier: AGPL-3.0-only

//! Contre-propositions (RFC 5546 §3.2.7 et §3.2.8). Aucune ne change la réunion : l'organisateur
//! la modifie lui-même, ou refuse. Écrit pour Lyxal.

use super::{
    receive::method,
    render::{self, Draft},
    view::{Instance, Origin, Part, View, NEEDS_ACTION},
    Applied, ItipError, Message, Method, Proposal, Scheduling,
};
use crate::{
    ical::{Calendar, Entry, Property, Value},
    text::Param,
    tz::ZoneResolver,
    Address, Budget,
};
use jiff::Timestamp;

/// Mis par Outlook sur une réunion dont l'organisateur refuse toute contre-proposition
/// ([MS-OXCICAL] §2.1.3.1.1.20.38).
const DISALLOWED: &str = "X-MICROSOFT-DISALLOW-COUNTER";
/// Dates d'avant, que lit Outlook ([MS-OXCICAL] §2.1.3.1.1.20.59 et 60).
const ORIGINAL: [&str; 2] = ["X-MS-OLK-ORIGINALSTART", "X-MS-OLK-ORIGINALEND"];

/// Réunion, ou occurrence, dont parle un message.
struct Subject<'v, 'c> {
    known: &'v Part<'c>,
    /// Début et fin ; `None` pour une journée entière ou sans date.
    dates: Option<(i64, i64)>,
}

impl Scheduling<'_> {
    /// Message que demande `asked`, `COUNTER` d'un invité ou `DECLINECOUNTER` de l'organisateur,
    /// pour la réunion `stored` du titulaire. De `asked` ne viennent que l'occurrence, les dates, le
    /// lieu, le commentaire et la réponse, ou l'invité refusé : le reste est ce qui est rangé.
    pub fn proposal(&self, stored: &Calendar, asked: &Calendar) -> Result<Proposal, ItipError> {
        let method = method(asked).ok_or(ItipError::Unsupported)?;
        let stored = self.view(stored)?.ok_or(ItipError::Unknown)?;
        let asked = self.view(asked)?.ok_or(ItipError::Unsupported)?;
        if stored.uid != asked.uid {
            return Err(ItipError::UidMismatch);
        }
        let (instance, part) = single(&asked)?;
        let subject = self.subject(&stored, instance)?;
        let organizer = stored.organizer_address().ok_or(ItipError::Unknown)?;
        let known = subject.known;
        let (sender, recipient, guest) = match method {
            Method::Counter => {
                let me = known.guest(self.owner).ok_or(ItipError::NotInvited)?;
                if !part.guests.is_empty() && part.guest(self.owner).is_none() {
                    return Err(ItipError::NotInvited);
                }
                if self.owner.contains(&organizer) {
                    return Err(ItipError::OrganizerMismatch);
                }
                countered(&subject, part)?;
                (me.address.clone(), organizer, me)
            }
            Method::DeclineCounter => {
                if !self.owner.contains(&organizer) {
                    return Err(ItipError::OrganizerMismatch);
                }
                let [refused] = &part.guests[..] else {
                    return Err(ItipError::Unsupported);
                };
                let refused = known.guest(std::slice::from_ref(&refused.address));
                let refused = refused.ok_or(ItipError::NotInvited)?;
                if self.owner.contains(&refused.address) {
                    return Err(ItipError::NotInvited);
                }
                (organizer, refused.address.clone(), refused)
            }
            _ => return Err(ItipError::Unsupported),
        };
        let mut attendee = render::public(guest.entry).without_param("RSVP");
        if method == Method::Counter {
            // Outlook ne lit pas une contre-proposition sans réponse
            let written = part.guest(self.owner).map(|me| me.status);
            let mut answers = written.into_iter().chain([guest.status]);
            let answer = answers.find(|answer| *answer != NEEDS_ACTION);
            attendee = attendee.with_param(Param::new("PARTSTAT", answer.unwrap_or("TENTATIVE")));
        }
        let text = self.proposed(&stored, &asked, part, &subject, method, attendee.detached())?;
        Ok(Proposal {
            message: Message {
                method,
                sender,
                recipients: vec![recipient],
                first: false,
                significant: true,
                text,
            },
            instance: instance.map(|origin| origin.at),
        })
    }

    fn proposed(
        &self,
        stored: &View<'_>,
        asked: &View<'_>,
        part: &Part<'_>,
        subject: &Subject<'_, '_>,
        method: Method,
        attendee: Entry,
    ) -> Result<String, ItipError> {
        let known = subject.known.component;
        let counter = method == Method::Counter;
        let mut draft = Draft::new(self.limits);
        draft.boundary("BEGIN", known.kind())?;
        draft.entry(stored.calendar, &render::stamp(self.now))?;
        if let Some(organizer) = known.entry(&Property::Organizer).or(stored.organizer) {
            draft.entry(stored.calendar, &render::public(organizer))?;
        }
        draft.entry(stored.calendar, &attendee)?;
        for name in [Property::Uid, Property::Summary] {
            if let Some(entry) = known.entry(&name) {
                draft.entry(stored.calendar, entry)?;
            }
        }
        let sequence = render::sequence(subject.known.sequence.unwrap_or(0));
        draft.entry(stored.calendar, &sequence)?;
        for entry in part.component.entries() {
            let taken = match entry.name() {
                Property::RecurrenceId | Property::Comment => true,
                Property::Dtstart
                | Property::Dtend
                | Property::Due
                | Property::Duration
                | Property::Location => counter,
                _ => false,
            };
            if taken {
                draft.entry(asked.calendar, entry)?;
            }
        }
        // Un refus rappelle le lieu et les dates, inchangés
        let placed = part.component.entry(&Property::Location).is_some();
        let kept: &[Property] = match counter {
            true if placed => &[],
            true => &[Property::Location],
            // Les dates d'une série ne sont pas celles de l'occurrence refusée
            false if known.entry(&Property::Rrule).is_some() => &[Property::Location],
            false => &[
                Property::Location,
                Property::Dtstart,
                Property::Dtend,
                Property::Due,
                Property::Duration,
            ],
        };
        for name in kept {
            if let Some(entry) = known.entry(name) {
                draft.entry(stored.calendar, entry)?;
            }
        }
        if let (true, Some((start, end))) = (counter, subject.dates) {
            for (name, at) in ORIGINAL.into_iter().zip([start, end]) {
                if let Ok(at) = Timestamp::from_second(at) {
                    let at = at.strftime("%Y%m%dT%H%M%SZ").to_string();
                    let entry = Entry::new(Property::parse(name), Value::Text(at));
                    draft.entry(stored.calendar, &entry)?;
                }
            }
        }
        draft.boundary("END", known.kind())?;
        let sources = [asked.calendar, stored.calendar];
        Ok(draft.finish(stored.calendar, Some(method), &sources)?)
    }

    /// Réunion dont parle un composant : l'occurrence décrite à part, sinon celle de la série.
    fn subject<'v, 'c>(
        &self,
        stored: &'v View<'c>,
        instance: Instance,
    ) -> Result<Subject<'v, 'c>, ItipError> {
        if let Some(known) = stored.parts.get(&instance) {
            let timing = &known.timing;
            let dates = timing.start.filter(|_| !timing.all_day);
            let dates = dates.map(|start| (start, start + timing.length.unwrap_or(0)));
            return Ok(Subject { known, dates });
        }
        let known = stored.parts.get(&None).ok_or(ItipError::Unknown)?;
        let Some(Origin { at, following }) = instance else {
            return Err(ItipError::Unknown);
        };
        if following {
            return Err(ItipError::Unsupported);
        }
        let zones = ZoneResolver::for_calendar(stored.calendar, self.zone);
        let found = self.occurrence(stored, known, at, &zones, &mut Budget::default());
        let found = found.ok_or(ItipError::Unknown)?;
        let dates = (
            found.start.timestamp.as_second(),
            found.end.timestamp.as_second(),
        );
        let dates = (!found.start.date_only).then_some(dates);
        Ok(Subject { known, dates })
    }

    /// Une contre-proposition se montre à l'organisateur, une seule réunion à la fois.
    pub(super) fn receive_counter(
        &self,
        stored: &View<'_>,
        message: &View<'_>,
        sender: &Address,
    ) -> Result<Applied, ItipError> {
        let (instance, part) = single(message)?;
        let sender = std::slice::from_ref(sender);
        let subject = self.subject(stored, instance)?;
        if part.guest(sender).is_none() || subject.known.guest(sender).is_none() {
            return Err(ItipError::NotInvited);
        }
        if part.sequence.unwrap_or(0) < subject.known.dated() {
            return Ok(Applied::Outdated);
        }
        countered(&subject, part)?;
        let instance = instance.map(|origin| origin.at);
        Ok(Applied::Proposed { instance })
    }

    /// Le refus d'une contre-proposition ne change rien : l'invité le lit.
    pub(super) fn receive_decline(
        &self,
        stored: &View<'_>,
        message: &View<'_>,
        sender: &Address,
    ) -> Result<Applied, ItipError> {
        if stored.organizer_address().as_ref() != Some(sender) {
            return Err(ItipError::OrganizerMismatch);
        }
        let mut parts = message.parts.keys();
        let invited = parts.any(|instance| {
            let known = stored.parts.get(instance);
            let known = known.or_else(|| stored.parts.get(&None));
            known.is_some_and(|known| known.guest(self.owner).is_some())
        });
        if !invited {
            return Err(ItipError::NotInvited);
        }
        Ok(Applied::Unchanged)
    }
}

/// Seul composant d'une demande.
fn single<'v, 'c>(view: &'v View<'c>) -> Result<(Instance, &'v Part<'c>), ItipError> {
    let mut parts = view.parts.iter();
    match (parts.next(), parts.next()) {
        (Some((instance, part)), None) => Ok((*instance, part)),
        _ => Err(ItipError::Unsupported),
    }
}

/// La réunion se tient encore, son organisateur accepte qu'on propose, et une date est proposée.
fn countered(subject: &Subject<'_, '_>, part: &Part<'_>) -> Result<(), ItipError> {
    if subject.known.cancelled {
        return Err(ItipError::Unknown);
    }
    let mut entries = subject.known.component.entries().iter();
    let refused = entries.any(|entry| {
        entry.name().as_str().eq_ignore_ascii_case(DISALLOWED)
            && entry
                .text()
                .is_some_and(|text| text.trim().eq_ignore_ascii_case("TRUE"))
    });
    if refused {
        return Err(ItipError::Forbidden);
    }
    part.timing.start.ok_or(ItipError::Unsupported)?;
    Ok(())
}
