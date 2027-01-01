// SPDX-License-Identifier: AGPL-3.0-only

//! Application d'un message reçu à l'objet rangé (RFC 5546 §3.2, RFC 6638 §4).

use super::{
    answers::{only_answers, STATUS},
    render::{self, Draft},
    view::{self, dated, Instance, Origin, Part, View, NEEDS_ACTION, REPLIED, REVOKED},
    Applied, ItipError, Method, Received, Scheduling,
};
use crate::{
    ical::{
        classification, parse_calendar, Calendar, ComponentKind, DateTime, Entry, Property, Value,
    },
    recur::{expand, Occurrence, Window},
    text::{ContentLine, Edit, LineId, Param},
    tz::ZoneResolver,
    Address, Budget,
};
use jiff::Timestamp;
use std::collections::{BTreeMap, BTreeSet, HashSet};

/// Codes gardés d'une réponse.
const MAX_CODES: usize = 8;

/// Sorte d'un message.
pub(super) fn method(message: &Calendar) -> Option<Method> {
    let root = message.component(*message.roots().first()?)?;
    Method::parse(root.text(&Property::Method)?)
}

impl Scheduling<'_> {
    pub(super) fn apply(
        &self,
        stored: Option<&Calendar>,
        message: &Calendar,
        sender: &Address,
    ) -> Result<Applied, ItipError> {
        let method = method(message).ok_or(ItipError::Unsupported)?;
        let from_guest = matches!(method, Method::Reply | Method::Counter);
        let message = self.view(message)?.ok_or(ItipError::Unsupported)?;
        let stored = stored.map(|one| self.view(one)).transpose()?.flatten();
        if let Some(stored) = &stored {
            if stored.uid != message.uid {
                return Err(ItipError::UidMismatch);
            }
            // Outlook ne nomme l'organisateur ni dans une réponse ni dans une contre-proposition
            // ([MS-STANOICAL] §2.2.118 et 2.2.122)
            let named = message.organizer.is_some() || !from_guest;
            if named && stored.organizer_address() != message.organizer_address() {
                return Err(ItipError::OrganizerMismatch);
            }
        }
        if from_guest {
            let stored = stored.ok_or(ItipError::Unknown)?;
            let organizer = stored.organizer_address();
            if !organizer.is_some_and(|organizer| self.owner.contains(&organizer)) {
                return Err(ItipError::OrganizerMismatch);
            }
            return match method {
                Method::Counter => self.receive_counter(&stored, &message, sender),
                _ => self.receive_reply(&stored, &message, sender),
            };
        }
        if method == Method::DeclineCounter {
            let stored = stored.ok_or(ItipError::Unknown)?;
            return self.receive_decline(&stored, &message, sender);
        }
        if message.organizer_address().as_ref() != Some(sender) {
            return Err(ItipError::OrganizerMismatch);
        }
        let mut parts = message.parts.values();
        let invited = parts.any(|part| part.guest(self.owner).is_some());
        if method == Method::Cancel {
            // Une annulation ne nomme pas toujours les personnes qu'elle vise
            let named = message.parts.values().any(|part| !part.guests.is_empty());
            if named && !invited {
                return Err(ItipError::NotInvited);
            }
            let stored = stored.ok_or(ItipError::Unknown)?;
            return self.receive_cancel(&stored, &message);
        }
        if !invited {
            return Err(ItipError::NotInvited);
        }
        self.receive_request(stored.as_ref(), &message)
    }

    fn receive_request(
        &self,
        stored: Option<&View<'_>>,
        message: &View<'_>,
    ) -> Result<Applied, ItipError> {
        let Some(stored) = stored else {
            let mut draft = Draft::new(self.limits);
            for part in message.parts.values() {
                self.receive_part(&mut draft, None, message, part)?;
            }
            let calendar = message.calendar;
            let text = draft.finish(calendar, None, &[calendar])?;
            let change = Received::Invitation;
            return Ok(Applied::Store { change, text });
        };
        // La série vient avec toutes ses exceptions ; une exception vient seule
        let whole = message.parts.contains_key(&None);
        let series = stored.parts.get(&None);
        let current = |instance: &Instance, part: &Part<'_>| {
            if let Some(known) = stored.parts.get(instance) {
                // Annulée puis créée de nouveau : `SEQUENCE` repart de zéro, l'heure du message compte
                let again = known.cancelled && !part.cancelled && part.stamp > known.stamp;
                return again || part.rank() >= known.rank();
            }
            let revoked = instance.and_then(|origin| stored.revoked.get(&origin.at));
            if revoked.is_some_and(|(rank, _)| part.rank() < *rank) {
                return false;
            }
            // Une exception inconnue, venue seule : sa série a pu être remplacée depuis. Certains
            // logiciels numérotent leurs exceptions à part : seule l'heure du message compte
            let replaced = series.and_then(|series| Some(part.stamp? < series.stamp?));
            whole || !replaced.unwrap_or(false)
        };
        let news = message.parts.iter();
        let news: BTreeSet<&Instance> = news
            .filter(|(instance, part)| current(instance, part))
            .map(|(instance, _)| instance)
            .collect();
        if news.is_empty() || (whole && !news.contains(&None)) {
            return Ok(Applied::Outdated);
        }
        let mut draft = Draft::new(self.limits);
        let kept = stored.parts.keys().filter(|instance| {
            // Une exception plus récente que la série reçue reste : elle l'a dépassée en route
            let newer = |instance: &Instance| {
                let received = message.parts.get(&None).map(Part::rank);
                let known = stored.parts.get(instance).map(Part::rank);
                received
                    .zip(known)
                    .is_some_and(|(received, known)| received < known)
            };
            !news.contains(instance)
                && (!whole || message.parts.contains_key(instance) || newer(instance))
        });
        let all: BTreeSet<&Instance> = kept.chain(news.iter().copied()).collect();
        for instance in all {
            let new = message.parts.get(instance);
            if let Some(part) = new.filter(|_| news.contains(instance)) {
                self.receive_part(&mut draft, Some((stored, *instance)), message, part)?;
            } else if let Some(part) = stored.parts.get(instance) {
                draft.boundary("BEGIN", part.component.kind())?;
                // Une date annulée puis proposée de nouveau
                let back = |entry: &Entry| {
                    let mut revoked = stored.revoked.iter();
                    revoked.any(|(&at, (_, revoked))| {
                        let named = |one: &Instance| one.is_some_and(|one| one.at == at);
                        entry.line() == revoked.line() && news.iter().any(|one| named(one))
                    })
                };
                for entry in part.component.entries() {
                    if entry.param(REVOKED).is_none() || !back(entry) {
                        draft.entry(stored.calendar, entry)?;
                    }
                }
                draft.children(stored.calendar, part.id, |_| true);
                draft.boundary("END", part.component.kind())?;
            }
        }
        let sources = [message.calendar, stored.calendar];
        let text = draft.finish(stored.calendar, None, &sources)?;
        let source = stored.calendar.source().as_str();
        if text == source {
            return Ok(Applied::Unchanged);
        }
        let read = parse_calendar(text.as_bytes(), self.limits)?.value;
        let change = match only_answers(stored.calendar, &read)? {
            true => Received::Answers,
            false => Received::Update,
        };
        Ok(Applied::Store { change, text })
    }

    /// Écrit un composant reçu, avec ce que le titulaire avait ajouté au sien : rappels, temps
    /// occupé, couleur. La classe reste la sienne, publique ou non : l'organisateur ne choisit pas
    /// ce que montre l'agenda d'un autre (draft-ietf-jmap-calendars-36 §5.9). Sa réponse est gardée si les dates n'ont pas changé.
    fn receive_part(
        &self,
        draft: &mut Draft<'_>,
        stored: Option<(&View<'_>, Instance)>,
        message: &View<'_>,
        part: &Part<'_>,
    ) -> Result<(), ItipError> {
        let same = stored.and_then(|(view, instance)| view.parts.get(&instance));
        let mine = same.or_else(|| stored.and_then(|(view, _)| view.parts.get(&None)));
        let answer = mine.and_then(|mine| {
            let moved = match (same, stored) {
                (None, Some((_, Some(origin)))) => mine.timing.moves(origin, &part.timing),
                _ => mine.timing.reschedules(&part.timing),
            };
            let status = mine.guest(self.owner)?.status;
            (!moved && status != NEEDS_ACTION).then_some(status)
        });
        // L'organisateur a déjà la réponse : la sienne fait foi
        let asked = part
            .guest(self.owner)
            .is_some_and(|me| me.status == NEEDS_ACTION);
        let answer = answer.filter(|_| asked);
        let own: HashSet<&Property> = mine
            .map(|mine| mine.component.entries())
            .unwrap_or_default()
            .iter()
            .filter(|entry| personal(entry))
            .map(Entry::name)
            .collect();
        let parts = stored.map(|(view, _)| view.parts.values());
        let strictest = parts.into_iter().flatten().map(|part| part.component);
        let strictest = strictest.max_by_key(|component| classification(component));
        let class = strictest.into_iter();
        let mut class: Vec<&Entry> = class
            .flat_map(|component| component.entries_named(&Property::Class))
            .collect();
        let calendar = message.calendar;
        let kind = part.component.kind();
        draft.boundary("BEGIN", kind)?;
        if let Some((view, None)) = stored {
            for (at, (rank, entry)) in &view.revoked {
                if part.rank() < *rank && !message.excluded.contains_key(at) {
                    draft.entry(view.calendar, entry)?;
                }
            }
        }
        for entry in part.component.entries() {
            if let Some((view, _)) = stored.filter(|_| *entry.name() == Property::Class) {
                for entry in class.drain(..) {
                    draft.entry(view.calendar, entry)?;
                }
                continue;
            }
            if own.contains(entry.name()) {
                continue;
            }
            let address = entry.address();
            let me = *entry.name() == Property::Attendee
                && address.is_some_and(|address| self.owner.contains(&address));
            match answer.filter(|_| me) {
                Some(answer) => {
                    let entry = entry.clone().with_param(Param::new("PARTSTAT", answer));
                    draft.entry(calendar, &entry.detached())?;
                }
                None => draft.entry(calendar, entry)?,
            }
        }
        if let Some((view, _)) = stored {
            for entry in class {
                draft.entry(view.calendar, entry)?;
            }
        }
        if let (Some(mine), Some((view, _))) = (mine, stored) {
            for entry in mine.component.entries().iter().filter(|one| personal(one)) {
                draft.entry(view.calendar, entry)?;
            }
        }
        draft.children(calendar, part.id, |kind| *kind != ComponentKind::VAlarm);
        if let (Some(mine), Some((view, _))) = (mine, stored) {
            draft.children(view.calendar, mine.id, |kind| {
                *kind == ComponentKind::VAlarm
            });
        }
        draft.boundary("END", kind)?;
        Ok(())
    }

    /// L'événement annulé reste visible, marqué annulé. Une occurrence que rien ne décrit à part
    /// est retirée de la série.
    fn receive_cancel(&self, stored: &View<'_>, message: &View<'_>) -> Result<Applied, ItipError> {
        let mut edits = Vec::new();
        let mut outdated = false;
        let mut cancel = |part: &Part<'_>, by: &Part<'_>| -> Result<(), ItipError> {
            if part.cancelled {
                return Ok(());
            }
            edits.push(render::set(part.component, &render::cancelled())?);
            // L'invitation d'avant, rejouée, ne doit pas la rétablir
            let stamp = by.component.entry(&Property::Dtstamp);
            if let Some(stamp) = stamp.filter(|_| by.stamp > part.stamp) {
                edits.push(render::set(part.component, stamp)?);
            }
            let sequence = by.sequence.unwrap_or(0);
            if sequence > part.sequence.unwrap_or(0) {
                edits.push(render::set(part.component, &render::sequence(sequence))?);
            }
            Ok(())
        };
        let mut removed = Vec::new();
        for (instance, part) in &message.parts {
            let series = stored.parts.get(&None);
            let known = stored.parts.get(instance).or(series);
            if known.is_some_and(|known| part.sequence.unwrap_or(0) < known.sequence.unwrap_or(0)) {
                outdated = true;
                continue;
            }
            match (instance, stored.parts.get(instance), series) {
                (None, ..) => {
                    for known in stored.parts.values() {
                        cancel(known, part)?;
                    }
                    // Le reste du message est compris dedans
                    break;
                }
                (Some(_), Some(known), _) => cancel(known, part)?,
                (Some(origin), None, Some(series)) => {
                    let date = part.component.entry(&Property::RecurrenceId);
                    let date = date.and_then(|date| Some((date, date.values().first()?)));
                    if let Some((date, value)) = date {
                        if !stored.excluded.contains_key(&origin.at) && !series.cancelled {
                            let (sequence, stamp) = part.rank();
                            let stamp = stamp.map(|at| at.to_string()).unwrap_or_default();
                            let mark = Param::new(REVOKED, format!("{sequence}.{stamp}"));
                            let entry = dated(Property::Exdate, date, value).with_param(mark);
                            removed.push(Edit::insert_after(
                                series.component.begin(),
                                entry.to_line()?,
                            ));
                        }
                    }
                }
                (Some(_), None, None) => {}
            }
        }
        edits.extend(removed);
        if edits.is_empty() {
            return Ok(if outdated {
                Applied::Outdated
            } else {
                Applied::Unchanged
            });
        }
        self.edited(stored, edits, Received::Cancellation)
    }

    fn receive_reply(
        &self,
        stored: &View<'_>,
        message: &View<'_>,
        sender: &Address,
    ) -> Result<Applied, ItipError> {
        let sender = std::slice::from_ref(sender);
        let mut edits = Vec::new();
        let mut outdated = false;
        let mut exceptions: BTreeMap<i64, Answer> = BTreeMap::new();
        // Réponse pour la série, lue avant celles de ses dates
        let mut series_answer = None;
        for (instance, part) in &message.parts {
            let guest = part.guest(sender).ok_or(ItipError::NotInvited)?;
            let status = view::status(guest.entry).ok_or(ItipError::Unsupported)?;
            let described = stored.parts.get(instance);
            let known = described.or_else(|| stored.parts.get(&None));
            let known = known.ok_or(ItipError::Unknown)?;
            let target = known.guest(sender).ok_or(ItipError::NotInvited)?;
            if part.sequence.unwrap_or(0) < known.dated() {
                outdated = true;
                continue;
            }
            let stamp = part.stamp.map(|at| at.to_string()).unwrap_or_default();
            if let (
                None,
                Some(Origin {
                    at,
                    following: false,
                }),
            ) = (described, instance)
            {
                if status != series_answer.unwrap_or(target.status) {
                    let received = received(part);
                    exceptions.insert(
                        *at,
                        Answer {
                            status,
                            stamp,
                            received,
                        },
                    );
                }
                continue;
            }
            if described.is_none() {
                return Err(ItipError::Unknown);
            }
            let last = target
                .entry
                .param(REPLIED)
                .and_then(|last| last.parse::<i64>().ok());
            if last.zip(part.stamp).is_some_and(|(last, now)| now < last) {
                outdated = true;
                continue;
            }
            let Some(line) = target.entry.line() else {
                continue;
            };
            let seen = target.entry.param(REPLIED) == Some(stamp.as_str()) || stamp.is_empty();
            if status == target.status && seen {
                continue;
            }
            if instance.is_none() {
                series_answer = Some(status);
            }
            edits.push(Edit::set_param(line, Param::new("PARTSTAT", status)));
            edits.push(Edit::remove_param(line, "RSVP"));
            if !stamp.is_empty() {
                edits.push(Edit::set_param(line, Param::new(REPLIED, stamp)));
            }
            edits.push(Edit::set_param(line, Param::new(STATUS, received(part))));
        }
        if let (Some(series), false) = (stored.parts.get(&None), exceptions.is_empty()) {
            edits.extend(self.exceptions(stored, series, &exceptions, sender)?);
        }
        if edits.is_empty() {
            return Ok(if outdated {
                Applied::Outdated
            } else {
                Applied::Unchanged
            });
        }
        self.edited(stored, edits, Received::Reply)
    }

    fn edited(
        &self,
        stored: &View<'_>,
        edits: Vec<Edit>,
        change: Received,
    ) -> Result<Applied, ItipError> {
        let edited = stored.calendar.apply(edits, self.limits)?.value;
        let text = edited.source().as_str().to_string();
        Ok(Applied::Store { change, text })
    }

    /// Occurrence de `series` à cette date d'origine.
    pub(super) fn occurrence(
        &self,
        view: &View<'_>,
        series: &Part<'_>,
        at: i64,
        zones: &ZoneResolver<'_>,
        budget: &mut Budget,
    ) -> Option<Occurrence> {
        let window = Window {
            start: Some(Timestamp::from_second(at).ok()?),
            end: Timestamp::from_second(at.saturating_add(1)).ok()?,
        };
        let found = expand(view.calendar, &window, zones, budget).occurrences;
        let mut found = found.into_iter().filter(|one| one.component == series.id);
        found.find(|one| {
            let origin = one.recurrence_id.as_ref();
            origin.is_some_and(|origin| origin.timestamp.as_second() == at)
        })
    }

    /// Décrit à part les occurrences dont la réponse n'est pas celle de la série.
    fn exceptions(
        &self,
        stored: &View<'_>,
        series: &Part<'_>,
        answers: &BTreeMap<i64, Answer>,
        sender: &[Address],
    ) -> Result<Vec<Edit>, ItipError> {
        let calendar = stored.calendar;
        let zones = ZoneResolver::for_calendar(calendar, self.zone);
        let mut budget = Budget::default();
        let mut edits = Vec::new();
        for (&at, answer) in answers {
            let found = self.occurrence(stored, series, at, &zones, &mut budget);
            let lines = exception(stored, series, &found.ok_or(ItipError::Unknown)?, |entry| {
                let address = entry.address();
                let answers = address.is_some_and(|address| sender.contains(&address));
                answers.then(|| {
                    let entry = entry.clone().without_param("RSVP");
                    let mut entry = entry.with_param(Param::new("PARTSTAT", answer.status));
                    if !answer.stamp.is_empty() {
                        entry = entry.with_param(Param::new(REPLIED, &answer.stamp));
                    }
                    let status = Param::new(STATUS, &answer.received);
                    entry.with_param(status).detached()
                })
            })?;
            let last = series.component.end();
            edits.extend(lines.into_iter().map(|line| Edit::insert_after(last, line)));
        }
        Ok(edits)
    }
}

/// Réponse à une occurrence.
struct Answer {
    status: &'static str,
    stamp: String,
    received: String,
}

/// `SCHEDULE-STATUS` d'une réponse reçue : les codes de ses `REQUEST-STATUS`, `2.0` sans eux (RFC
/// 6638 §4.2).
fn received(part: &Part<'_>) -> String {
    let entries = part.component.entries_named(&Property::RequestStatus);
    let codes = entries.filter_map(|entry| {
        let code = entry.text()?.split(';').next()?.trim();
        let digits = code.bytes().all(|one| one.is_ascii_digit() || one == b'.');
        (digits && (3..=8).contains(&code.len())).then_some(code)
    });
    let codes: Vec<_> = codes.take(MAX_CODES).collect();
    match codes[..] {
        [] => "2.0".to_string(),
        _ => codes.join(","),
    }
}

/// Propriété que chacun règle dans sa copie.
fn personal(entry: &Entry) -> bool {
    matches!(entry.name(), Property::Transp | Property::Color)
        || ["X-MOZ-", "X-APPLE-"]
            .iter()
            .any(|prefix| view::starts_with(entry.name(), prefix))
}

/// Composant d'une seule occurrence, copié de sa série ; `answer` rend la ligne changée d'un invité.
pub(super) fn exception(
    stored: &View<'_>,
    series: &Part<'_>,
    occurrence: &Occurrence,
    answer: impl Fn(&Entry) -> Option<Entry>,
) -> Result<Vec<ContentLine>, ItipError> {
    let component = series.component;
    let source = stored.calendar.source();
    let by_line: BTreeMap<LineId, &Entry> = component
        .entries()
        .iter()
        .filter_map(|entry| Some((entry.line()?, entry)))
        .collect();
    let mut lines = Vec::new();
    for line in (component.begin().0..=component.end().0).map(LineId) {
        let written = match by_line.get(&line) {
            Some(entry) => match entry.name() {
                Property::Rrule | Property::Exrule | Property::Rdate | Property::Exdate => continue,
                Property::Dtstart => {
                    if let Some(origin) = &occurrence.recurrence_id {
                        let origin = at(entry, origin.local, origin.date_only);
                        lines.push(dated(Property::RecurrenceId, entry, &origin).to_line()?);
                    }
                    let start = &occurrence.start;
                    let start = at(entry, start.local, start.date_only);
                    Some(dated(Property::Dtstart, entry, &start).to_line()?)
                }
                name @ (Property::Dtend | Property::Due) => {
                    let end = &occurrence.end;
                    let end = at(entry, end.local, end.date_only);
                    Some(dated(name.clone(), entry, &end).to_line()?)
                }
                Property::Attendee => answer(entry).map(|entry| entry.to_line()).transpose()?,
                _ => None,
            },
            None => None,
        };
        match (written, source.unfolded(line)) {
            (Some(written), _) => lines.push(written),
            (None, Some(line)) if !line.is_empty() => {
                lines.push(ContentLine::received(line.into_owned())?);
            }
            _ => {}
        }
    }
    Ok(lines)
}

/// Date écrite comme l'est celle de `like` : en UTC ou à l'heure de son fuseau.
fn at(like: &Entry, local: jiff::civil::DateTime, date_only: bool) -> Value {
    if date_only {
        return Value::Date(local.date());
    }
    let utc = matches!(like.values().first(), Some(Value::DateTime(date)) if date.utc);
    Value::DateTime(DateTime { local, utc })
}
