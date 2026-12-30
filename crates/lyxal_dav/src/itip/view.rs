// SPDX-License-Identifier: AGPL-3.0-only

//! Ce qui compte d'un objet pour l'invitation : occurrences décrites, dates, invités.

use super::{ItipError, Method, Scheduling};
use crate::{
    civil::DAY,
    ical::{Calendar, Component, ComponentId, ComponentKind, Entry, Property, Value},
    recur::placed,
    text::Param,
    tz::{Zone, ZoneResolver},
    Address, Budget,
};
use std::collections::{BTreeMap, BTreeSet, HashSet};

/// Réponse d'un invité qui n'a pas répondu.
pub(super) const NEEDS_ACTION: &str = "NEEDS-ACTION";
pub(super) const DECLINED: &str = "DECLINED";
/// Réponses qu'un invité peut donner (RFC 5545 §3.2.12).
const STATUSES: [&str; 7] = [
    NEEDS_ACTION,
    "ACCEPTED",
    DECLINED,
    "TENTATIVE",
    "DELEGATED",
    "COMPLETED",
    "IN-PROCESS",
];
/// `DTSTAMP` de la dernière réponse appliquée : une réponse plus ancienne, arrivée après, ne la
/// remplace pas. Jamais envoyé.
pub(super) const REPLIED: &str = "X-LYXAL-REPLIED";

/// `SEQUENCE` à laquelle les dates ont changé pour la dernière fois, sur la ligne de
/// l'organisateur : une réponse donnée depuis vaut toujours. Jamais envoyé.
pub(super) const DATED: &str = "X-LYXAL-DATED";
/// `SEQUENCE` et `DTSTAMP` de l'annulation d'une occurrence, sur la date qui la retire.
pub(super) const REVOKED: &str = "X-LYXAL-REVOKED";

/// Un entier d'agenda tient sur 32 bits (RFC 5545 §3.3.8).
const MAX_SEQUENCE: i64 = i32::MAX as i64;

/// Occurrence que décrit un composant ; `None` : la série, ou l'événement unique.
pub(super) type Instance = Option<Origin>;

/// Date d'origine d'une occurrence.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(super) struct Origin {
    pub at: i64,
    /// `RANGE=THISANDFUTURE`.
    pub following: bool,
}

/// Âge d'un composant : `SEQUENCE`, puis `DTSTAMP` (RFC 5546 §2.1.5).
pub(super) type Rank = (i64, Option<i64>);

/// Dates d'un composant. Deux valeurs égales : personne n'a à répondre de nouveau.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub(super) struct Timing {
    pub start: Option<i64>,
    pub all_day: bool,
    pub length: Option<i64>,
    /// Fuseau, s'il décide des occurrences suivantes.
    zone: Option<Zone>,
    /// Éléments triés de chaque règle.
    rules: BTreeSet<Vec<String>>,
    added: BTreeSet<String>,
    excluded: BTreeSet<i64>,
}

pub(super) struct Guest<'c> {
    pub address: Address,
    pub entry: &'c Entry,
    pub status: &'static str,
    /// `SCHEDULE-AGENT` absent ou `SERVER`.
    pub served: bool,
    /// `SCHEDULE-FORCE-SEND` : demande comprise, ou non.
    pub forced: Option<bool>,
}

pub(super) struct Part<'c> {
    pub id: ComponentId,
    pub component: &'c Component,
    pub cancelled: bool,
    pub sequence: Option<i64>,
    pub stamp: Option<i64>,
    pub timing: Timing,
    /// Lignes que voient les invités, dates et participants à part.
    content: BTreeSet<String>,
    pub guests: Vec<Guest<'c>>,
    /// Participants sans adresse électronique.
    pub unreachable: usize,
}

pub(super) struct View<'c> {
    pub calendar: &'c Calendar,
    pub uid: &'c str,
    pub organizer: Option<&'c Entry>,
    pub parts: BTreeMap<Instance, Part<'c>>,
    /// Occurrences retirées, et la date qui les retire.
    pub excluded: BTreeMap<i64, Entry>,
    /// Occurrences que l'organisateur a annulées : âge de l'annulation, et sa ligne.
    pub revoked: BTreeMap<i64, (Rank, &'c Entry)>,
}

impl Scheduling<'_> {
    /// `None` s'il n'y a ni événement ni tâche. Deux composants pour une même occurrence : le
    /// premier compte.
    pub(super) fn view<'c>(&self, calendar: &'c Calendar) -> Result<Option<View<'c>>, ItipError> {
        let zones = ZoneResolver::for_calendar(calendar, self.zone);
        let mut dates = Dates {
            calendar,
            zones: &zones,
            budget: Budget::default(),
        };
        let mut found: Option<View<'c>> = None;
        for (id, component) in calendar.top_level() {
            if !matches!(
                component.kind(),
                ComponentKind::VEvent | ComponentKind::VTodo
            ) {
                continue;
            }
            let uid = component.text(&Property::Uid).unwrap_or_default();
            let organizer = component.entry(&Property::Organizer);
            let view = found.get_or_insert_with(|| View {
                calendar,
                uid,
                organizer,
                parts: BTreeMap::new(),
                excluded: BTreeMap::new(),
                revoked: BTreeMap::new(),
            });
            if view.uid != uid {
                return Err(ItipError::UidMismatch);
            }
            if let (Some(first), Some(other)) = (view.organizer, organizer) {
                if first.address() != other.address() {
                    return Err(ItipError::OrganizerMismatch);
                }
            }
            view.organizer = view.organizer.or(organizer);
            let instance = match component.entry(&Property::RecurrenceId) {
                None => None,
                Some(entry) => {
                    let Some(at) = dates.first(entry).map(|(at, ..)| at) else {
                        return Err(ItipError::Unknown);
                    };
                    let range = entry.param("RANGE").unwrap_or_default();
                    let following = range.eq_ignore_ascii_case("THISANDFUTURE");
                    Some(Origin { at, following })
                }
            };
            let part = dates.part(id, component);
            if instance.is_none() && !view.parts.contains_key(&None) {
                view.excluded = dates.exclusions(component);
                view.revoked = dates.revocations(component);
            }
            view.parts.entry(instance).or_insert(part);
        }
        // Un calcul interrompu ferait croire à des dates changées
        if dates.budget.is_exhausted() {
            return Err(ItipError::MessagesTooLarge);
        }
        Ok(found)
    }
}

struct Dates<'c, 'z> {
    calendar: &'c Calendar,
    zones: &'z ZoneResolver<'c>,
    budget: Budget,
}

impl<'c> Dates<'c, '_> {
    /// Première date d'une propriété : instant, date sans heure, fuseau.
    fn first(&mut self, entry: &Entry) -> Option<(i64, bool, Zone)> {
        let dates = placed(self.calendar, entry, self.zones, &mut self.budget);
        let first = dates.into_iter().next()?;
        Some((first.timestamp.as_second(), first.date_only, first.zone))
    }

    fn exclusions(&mut self, component: &Component) -> BTreeMap<i64, Entry> {
        let mut found = BTreeMap::new();
        for entry in component.entries_named(&Property::Exdate) {
            let dates = placed(self.calendar, entry, self.zones, &mut self.budget);
            // Une valeur illisible décalerait les suivantes
            if dates.len() == entry.values().len() {
                for (date, value) in dates.iter().zip(entry.values()) {
                    let date = date.timestamp.as_second();
                    found.insert(date, dated(Property::Exdate, entry, value));
                }
            }
        }
        found
    }

    fn revocations(&mut self, component: &'c Component) -> BTreeMap<i64, (Rank, &'c Entry)> {
        let mut found = BTreeMap::new();
        for entry in component.entries_named(&Property::Exdate) {
            let mark = entry.param(REVOKED).and_then(|mark| mark.split_once('.'));
            let Some((sequence, stamp)) = mark else {
                continue;
            };
            if let (Ok(sequence), Some((at, ..))) = (sequence.parse(), self.first(entry)) {
                found.insert(at, ((sequence, stamp.parse().ok()), entry));
            }
        }
        found
    }

    fn part(&mut self, id: ComponentId, component: &'c Component) -> Part<'c> {
        let mut timing = Timing::default();
        let mut end = None;
        let mut part = Part {
            id,
            component,
            cancelled: false,
            sequence: None,
            stamp: None,
            timing: Timing::default(),
            content: BTreeSet::new(),
            guests: Vec::new(),
            unreachable: 0,
        };
        let mut zone = None;
        // D'une propriété répétée à tort, la première compte, comme à la lecture des répétitions
        let mut seen = HashSet::new();
        for entry in component.entries() {
            let single = matches!(
                entry.name(),
                Property::Dtstart
                    | Property::Dtend
                    | Property::Due
                    | Property::Duration
                    | Property::Sequence
                    | Property::Dtstamp
            );
            if single && !seen.insert(entry.name()) {
                continue;
            }
            match entry.name() {
                Property::Dtstart => {
                    if let Some((at, all_day, place)) = self.first(entry) {
                        (timing.start, timing.all_day) = (Some(at), all_day);
                        zone = Some(place);
                    }
                }
                Property::Dtend | Property::Due => end = self.first(entry).map(|(at, ..)| at),
                Property::Duration => {
                    if let Some(Value::Duration(length)) = entry.values().first() {
                        timing.length = Some(seconds(length));
                    }
                }
                Property::Rrule | Property::Exrule => {
                    timing.rules.insert(rule(entry));
                }
                Property::Rdate => {
                    let dates = placed(self.calendar, entry, self.zones, &mut self.budget);
                    if dates.len() == entry.values().len() {
                        let dates = dates.iter().map(|date| date.timestamp.as_second());
                        timing.added.extend(dates.map(|date| date.to_string()));
                    } else {
                        timing.added.insert(self.text(entry));
                    }
                }
                Property::Exdate => {
                    let dates = placed(self.calendar, entry, self.zones, &mut self.budget);
                    let dates = dates.iter().map(|date| date.timestamp.as_second());
                    timing.excluded.extend(dates);
                }
                Property::Sequence => {
                    part.sequence = match entry.values().first() {
                        Some(Value::Integer(sequence)) => Some((*sequence).clamp(0, MAX_SEQUENCE)),
                        _ => None,
                    }
                }
                Property::Dtstamp => part.stamp = self.first(entry).map(|(at, ..)| at),
                Property::Attendee => match guest(entry) {
                    Some(guest) => part.guests.push(guest),
                    None => part.unreachable += usize::from(served(entry)),
                },
                Property::Uid
                | Property::Organizer
                | Property::RecurrenceId
                | Property::Created
                | Property::LastModified
                | Property::RequestStatus
                | Property::Transp
                | Property::Acknowledged => {}
                name => {
                    let status = entry.text().unwrap_or_default();
                    if *name == Property::Status && status.eq_ignore_ascii_case("CANCELLED") {
                        part.cancelled = true;
                    }
                    if !starts_with(name, "X-") {
                        part.content.insert(self.text(entry));
                    }
                }
            }
        }
        if let (Some(start), Some(end)) = (timing.start, end) {
            timing.length = Some(end - start);
        }
        // Une journée entière sans fin dure un jour, une heure sans fin ne dure pas
        if timing.start.is_some() && *component.kind() == ComponentKind::VEvent {
            let default = if timing.all_day { DAY } else { 0 };
            timing.length.get_or_insert(default);
        }
        if !(timing.rules.is_empty() && timing.added.is_empty()) {
            timing.zone = zone;
        }
        part.timing = timing;
        part
    }

    fn text(&self, entry: &Entry) -> String {
        let line = entry.line();
        let text = line.and_then(|line| self.calendar.source().unfolded(line));
        text.map(|text| text.into_owned()).unwrap_or_default()
    }
}

fn seconds(length: &crate::ical::Duration) -> i64 {
    let days = i64::from(length.weeks) * 7 + i64::from(length.days);
    let time = i64::from(length.hours) * 3_600
        + i64::from(length.minutes) * 60
        + i64::from(length.seconds);
    let total = days * DAY + time;
    if length.negative {
        -total
    } else {
        total
    }
}

/// Éléments d'une règle, triés : `FREQ=DAILY;COUNT=2` et `COUNT=2;FREQ=DAILY` sont la même.
fn rule(entry: &Entry) -> Vec<String> {
    let mut parts = vec![entry.name().as_str().to_string()];
    if let Some(Value::Recur(rule) | Value::Raw(rule)) = entry.values().first() {
        let elements = rule.split(';').map(str::trim).filter(|one| !one.is_empty());
        parts.extend(elements.map(str::to_ascii_uppercase));
    }
    parts.sort_unstable();
    parts
}

/// Sans casse : un nom inconnu est gardé tel qu'écrit.
pub(super) fn starts_with(name: &Property, prefix: &str) -> bool {
    let head = name.as_str().get(..prefix.len());
    head.is_some_and(|head| head.eq_ignore_ascii_case(prefix))
}

fn served(entry: &Entry) -> bool {
    let agent = entry.param("SCHEDULE-AGENT");
    agent.is_none_or(|agent| agent.eq_ignore_ascii_case("SERVER"))
}

fn guest(entry: &Entry) -> Option<Guest<'_>> {
    Some(Guest {
        address: entry.address()?,
        entry,
        status: status(entry).unwrap_or(NEEDS_ACTION),
        served: served(entry),
        forced: forced(entry, Method::Request),
    })
}

/// Envoi forcé d'un message `method` : `Some(false)` si la valeur n'est pas celle qui convient (RFC
/// 6638 §7.2).
pub(super) fn forced(entry: &Entry, method: Method) -> Option<bool> {
    let written = entry.param("SCHEDULE-FORCE-SEND")?;
    Some(Method::parse(written) == Some(method))
}

/// `PARTSTAT` ; `None` s'il est absent ou inconnu.
pub(super) fn status(entry: &Entry) -> Option<&'static str> {
    let written = entry.param("PARTSTAT")?;
    let mut known = STATUSES.into_iter();
    known.find(|known| known.eq_ignore_ascii_case(written))
}

/// Date d'une propriété portée par une autre, son fuseau compris.
pub(super) fn dated(name: Property, entry: &Entry, value: &Value) -> Entry {
    let dated = Entry::new(name, value.clone());
    match entry.param("TZID") {
        Some(zone) => dated.with_param(Param::new("TZID", zone)),
        None => dated,
    }
}

impl View<'_> {
    pub(super) fn organizer_address(&self) -> Option<Address> {
        self.organizer?.address()
    }

    /// L'organisateur laisse-t-il le serveur prévenir ?
    pub(super) fn organizer_served(&self) -> bool {
        self.organizer.is_some_and(served)
    }

    /// Plus haute `SEQUENCE`.
    pub(super) fn sequence(&self) -> i64 {
        let all = self.parts.values().filter_map(|part| part.sequence);
        all.max().unwrap_or(0)
    }

    /// Celle d'une version suivante.
    pub(super) fn next_sequence(&self) -> i64 {
        (self.sequence() + 1).min(MAX_SEQUENCE)
    }
}

impl Part<'_> {
    pub(super) fn rank(&self) -> Rank {
        (self.sequence.unwrap_or(0), self.stamp)
    }

    /// `SEQUENCE` à partir de laquelle une réponse vaut encore.
    pub(super) fn dated(&self) -> i64 {
        let organizer = self.component.entry(&Property::Organizer);
        let written = organizer.and_then(|entry| entry.param(DATED)?.parse().ok());
        let sequence = self.sequence.unwrap_or(0);
        written.map_or(sequence, |written: i64| written.min(sequence))
    }

    pub(super) fn guest(&self, addresses: &[Address]) -> Option<&Guest<'_>> {
        let mut guests = self.guests.iter();
        guests.find(|guest| addresses.contains(&guest.address))
    }

    /// Mêmes titre, lieu, description… et mêmes invités.
    pub(super) fn same_content(&self, other: &Self) -> bool {
        let people = |part: &Self| -> BTreeSet<Address> {
            let guests = part.guests.iter();
            guests.map(|guest| guest.address.clone()).collect()
        };
        self.content == other.content && people(self) == people(other)
    }
}

impl Timing {
    /// Ce changement demande-t-il une nouvelle réponse (RFC 6638 §3.2.8) ? Retirer des occurrences
    /// n'en demande pas.
    pub(super) fn reschedules(&self, new: &Self) -> bool {
        self.start != new.start
            || self.all_day != new.all_day
            || self.length != new.length
            || (self.zone != new.zone && self.zone.is_some() && new.zone.is_some())
            || !new.added.is_subset(&self.added)
            || !self.excluded.is_subset(&new.excluded)
            || (self.rules != new.rules && !shortened(&self.rules, &new.rules))
    }

    /// Dates ajoutées ou retirées une à une ; `None` si autre chose change : le début, la durée, la
    /// règle ou le fuseau de toute la série.
    pub(super) fn retouched(&self, new: &Self) -> Option<BTreeSet<i64>> {
        let same = Self {
            added: new.added.clone(),
            excluded: new.excluded.clone(),
            ..self.clone()
        };
        if same != *new {
            return None;
        }
        let excluded = self.excluded.symmetric_difference(&new.excluded);
        let added = self.added.symmetric_difference(&new.added);
        // Une date illisible ne se rattache à aucune occurrence
        let added = added.map(|date| date.parse().ok());
        excluded.map(|&at| Some(at)).chain(added).collect()
    }

    /// Dates d'une occurrence jusque-là décrite par la série `self`.
    pub(super) fn moves(&self, origin: Origin, new: &Self) -> bool {
        new.start != Some(origin.at) || self.length != new.length || self.all_day != new.all_day
    }
}

/// Même règle, arrêtée plus tôt.
fn shortened(old: &BTreeSet<Vec<String>>, new: &BTreeSet<Vec<String>>) -> bool {
    let (Some(old_rule), Some(new_rule), 1, 1) = (old.first(), new.first(), old.len(), new.len())
    else {
        // Une série réduite à sa première date
        return new.is_empty() && !old.is_empty();
    };
    let without = |rule: &[String]| -> Vec<String> {
        let kept = rule.iter().filter(|one| !one.starts_with("UNTIL="));
        kept.cloned().collect()
    };
    let until = |rule: &[String]| {
        let mut ends = rule.iter().filter_map(|one| one.strip_prefix("UNTIL="));
        ends.next().map(str::to_string)
    };
    let counted = |rule: &[String]| rule.iter().any(|one| one.starts_with("COUNT="));
    if without(old_rule) != without(new_rule) || counted(old_rule) {
        return false;
    }
    match (until(old_rule), until(new_rule)) {
        (None, Some(_)) => true,
        // `20260131` et `20260131T100000Z` se comparent par le jour
        (Some(old), Some(new)) => new.get(..8) < old.get(..8) || new == old,
        _ => false,
    }
}
