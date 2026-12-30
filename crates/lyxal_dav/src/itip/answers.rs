// SPDX-License-Identifier: AGPL-3.0-only

//! Réponses d'invités que garde l'écriture d'un logiciel qui ne les avait pas lues (RFC 6638
//! §3.2.10.1). Écrit pour Lyxal.

use super::{
    receive::exception,
    view::{Guest, Origin, Part, View, NEEDS_ACTION, REPLIED},
    ItipError, Scheduling,
};
use crate::{
    ical::{Calendar, Entry, Property},
    text::{ContentLine, Edit, LineId, Param},
    tz::ZoneResolver,
    Address, Budget,
};
use std::collections::BTreeMap;

/// Sort du dernier message échangé avec un participant (RFC 6638 §7.3).
pub(super) const STATUS: &str = "SCHEDULE-STATUS";
/// Demande d'envoi forcé non comprise, donc ignorée (RFC 6638 §7.2).
pub(super) const IGNORED: &str = "2.3";
/// Ce qu'une réponse écrit sur la ligne d'un invité.
const ANSWER: [&str; 3] = ["PARTSTAT", REPLIED, STATUS];

impl Scheduling<'_> {
    pub(super) fn merged(
        &self,
        stored: &View<'_>,
        new: &View<'_>,
    ) -> Result<Option<String>, ItipError> {
        let mut edits = Vec::new();
        let series = stored.parts.get(&None);
        for (instance, part) in &new.parts {
            // Une occurrence que le logiciel vient de décrire à part suivait la série
            let Some(known) = stored.parts.get(instance).or(series) else {
                continue;
            };
            for (guest, answer) in self.differing(known, part) {
                if let Some(line) = guest.entry.line() {
                    edits.extend(taken(line, guest, answer));
                }
            }
        }
        if let (Some(old), Some(series)) = (series, new.parts.get(&None)) {
            edits.extend(self.answered_dates(stored, old, new, series)?);
        }
        if edits.is_empty() {
            return Ok(None);
        }
        let edited = new.calendar.apply(edits, self.limits)?.value;
        Ok(Some(edited.source().as_str().to_string()))
    }

    /// Invités de `new` autres que le titulaire, avec leur ligne rangée quand la réponse y diffère.
    fn differing<'v, 'c>(
        &self,
        stored: &'v Part<'c>,
        new: &'v Part<'c>,
    ) -> Vec<(&'v Guest<'c>, &'v Guest<'c>)> {
        let known: BTreeMap<&Address, &Guest<'_>> = stored
            .guests
            .iter()
            .map(|guest| (&guest.address, guest))
            .collect();
        let others = new.guests.iter();
        let others = others.filter(|guest| !self.owner.contains(&guest.address));
        let known = others.filter_map(|guest| Some((guest, *known.get(&guest.address)?)));
        known
            .filter(|(guest, answer)| {
                let differs = |name: &&str| guest.entry.param(name) != answer.entry.param(name);
                ANSWER.iter().any(differs)
            })
            .collect()
    }

    /// Occurrences que seule une réponse décrit à part, et que le logiciel n'a pas écrites : il ne
    /// les a peut-être pas lues.
    fn answered_dates(
        &self,
        stored: &View<'_>,
        old: &Part<'_>,
        new: &View<'_>,
        series: &Part<'_>,
    ) -> Result<Vec<Edit>, ItipError> {
        // Les dates changent : chacun répond de nouveau
        if old.timing.reschedules(&series.timing) || series.cancelled {
            return Ok(Vec::new());
        }
        let zones = ZoneResolver::for_calendar(new.calendar, self.zone);
        let mut budget = Budget::default();
        let mut edits = Vec::new();
        for (instance, part) in &stored.parts {
            let Some(
                origin @ Origin {
                    at,
                    following: false,
                },
            ) = *instance
            else {
                continue;
            };
            let only = !part.cancelled
                && !old.timing.moves(origin, &part.timing)
                && old.same_content(part);
            if !only || new.parts.contains_key(instance) || new.excluded.contains_key(&at) {
                continue;
            }
            // Une réponse égale à celle de la série n'est pas à part
            let answers: BTreeMap<&Address, &Guest<'_>> = part
                .guests
                .iter()
                .filter(|guest| !self.owner.contains(&guest.address))
                .filter(|guest| {
                    let before = old.guest(std::slice::from_ref(&guest.address));
                    before.is_some_and(|before| before.status != guest.status)
                })
                .map(|guest| (&guest.address, guest))
                .collect();
            let mut invited = series.guests.iter();
            if !invited.any(|guest| answers.contains_key(&guest.address)) {
                continue;
            }
            let found = self.occurrence(new, series, at, &zones, &mut budget);
            if budget.is_exhausted() {
                return Err(ItipError::MessagesTooLarge);
            }
            let Some(found) = found else { continue };
            let lines = exception(new, series, &found, |entry| {
                let answer = answers.get(&entry.address()?)?;
                let mut entry = entry.clone().without_param("RSVP");
                for name in ANSWER {
                    entry = match answer.entry.param(name) {
                        Some(value) => entry.with_param(Param::new(name, value)),
                        None => entry.without_param(name),
                    };
                }
                Some(entry.detached())
            })?;
            let last = series.component.end();
            edits.extend(lines.into_iter().map(|line| Edit::insert_after(last, line)));
        }
        Ok(edits)
    }
}

/// La réponse rangée, sur la ligne écrite par le logiciel.
fn taken(line: LineId, new: &Guest<'_>, stored: &Guest<'_>) -> Vec<Edit> {
    let mut edits = Vec::new();
    for name in ANSWER {
        match (new.entry.param(name), stored.entry.param(name)) {
            (written, Some(value)) if written != Some(value) => {
                edits.push(Edit::set_param(line, Param::new(name, value)));
            }
            (Some(_), None) => edits.push(Edit::remove_param(line, name)),
            _ => {}
        }
    }
    // Il a répondu : on ne le lui demande plus
    let answered = new.status == NEEDS_ACTION && stored.status != NEEDS_ACTION;
    if answered && new.entry.param("RSVP").is_some() {
        edits.push(Edit::remove_param(line, "RSVP"));
    }
    edits
}

/// `new` ne diffère de `stored` que par des réponses, et par ce qui date une version.
pub(super) fn only_answers(stored: &Calendar, new: &Calendar) -> Result<bool, ItipError> {
    Ok(bare(stored)? == bare(new)?)
}

/// Lignes d'un texte, sans ses réponses ni ce qui date sa version.
fn bare(calendar: &Calendar) -> Result<Vec<ContentLine>, ItipError> {
    let mut changed: BTreeMap<LineId, Option<ContentLine>> = BTreeMap::new();
    for (_, component) in calendar.top_level() {
        for entry in component.entries() {
            let Some(line) = entry.line() else { continue };
            match entry.name() {
                Property::Dtstamp
                | Property::Sequence
                | Property::Created
                | Property::LastModified => {
                    changed.insert(line, None);
                }
                Property::Attendee => {
                    let names = ANSWER.into_iter().chain(["RSVP"]);
                    let entry = names.fold(entry.clone(), Entry::without_param);
                    changed.insert(line, Some(entry.detached().to_line()?));
                }
                _ => {}
            }
        }
    }
    let Some(root) = calendar
        .roots()
        .first()
        .and_then(|id| calendar.component(*id))
    else {
        return Ok(Vec::new());
    };
    let lines = (root.begin().0..=root.end().0).map(LineId);
    let mut kept = Vec::new();
    for line in lines {
        if let Some(written) = changed.remove(&line) {
            kept.extend(written);
        } else if let Some(line) = calendar.source().unfolded(line) {
            if !line.is_empty() {
                kept.push(ContentLine::received(line.into_owned())?);
            }
        }
    }
    Ok(kept)
}
