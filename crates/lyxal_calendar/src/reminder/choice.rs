// SPDX-License-Identifier: AGPL-3.0-only

//! Quels rappels envoyer pour un objet, et quand le relire. Aucun accès à la base.

use crate::{
    models::CalendarDatetime,
    object::{datetime, zone_name},
    privacy::private,
};
use jiff::{tz::TimeZone, SignedDuration, Timestamp};
use lyxal_dav::{
    ical::{Calendar, Component, ComponentId, ComponentKind, Property, Value},
    recur::{expand, expand_alarms, Alarm, AlarmExpansion, Occurrence, Window},
    tz::{Zone, ZoneResolver},
    Address, Budget,
};
use std::collections::HashMap;

const HOUR: SignedDuration = SignedDuration::from_hours(1);
const DAY: SignedDuration = SignedDuration::from_hours(24);

/// Avance prise par un examen : les envois d'une heure pile sont étalés.
const AHEAD: SignedDuration = SignedDuration::from_secs(30);
/// Au-delà, un rappel en retard n'est plus envoyé.
const LATE: SignedDuration = DAY;
/// Alarmes plus rapprochées d'une même occurrence : un seul rappel.
const APART: SignedDuration = SignedDuration::from_mins(5);
/// Répétitions suivies, après la première.
const REPEATS: i64 = 5;
/// Occurrences rappelées par examen.
const OCCURRENCES: usize = 5;
/// Caractères gardés du titre et du lieu.
const TEXT_CHARS: usize = 200;
/// Recherche de la prochaine alarme : de près en près, la dernière fois sans fin.
const HORIZONS: [Option<SignedDuration>; 3] = [
    Some(SignedDuration::from_hours(8 * 24)),
    Some(SignedDuration::from_hours(400 * 24)),
    None,
];

/// Rappel d'une occurrence, le même pour chaque personne.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Reminder {
    /// Alarme, occurrence et instant : le même rappel, rejoué, a le même.
    pub(crate) alarm_id: String,
    pub(crate) occurrence: Option<CalendarDatetime>,
    pub(crate) trigger_at: CalendarDatetime,
    pub(crate) starts_at: Option<CalendarDatetime>,
    pub(crate) all_day: bool,
    /// Fuseau de l'événement, sinon de l'agenda.
    pub(crate) timezone: Option<String>,
    pub(crate) expires_at: CalendarDatetime,
    pub(crate) title: Option<String>,
    pub(crate) place: Option<String>,
}

/// Résultat d'un examen.
pub(crate) struct Examined {
    /// Les alarmes d'avant sont traitées.
    pub(crate) until: Timestamp,
    /// Prochaine alarme, ou nouvel examen ; `None` : plus rien ne sonnera.
    pub(crate) next: Option<Timestamp>,
    pub(crate) reminders: Vec<Reminder>,
    /// Une seule date privée rend toute la série privée ([`crate::privacy`]).
    pub(crate) private: bool,
}

/// Objet examiné.
pub(crate) struct Examination<'a> {
    pub(crate) object: &'a str,
    pub(crate) calendar: &'a Calendar,
    /// Fuseau de l'agenda, pour les dates sans fuseau.
    pub(crate) zone: Zone,
    /// Adresses du propriétaire de l'agenda.
    pub(crate) owner: &'a [Address],
    /// Les alarmes d'avant sont traitées.
    pub(crate) since: Timestamp,
    pub(crate) now: Timestamp,
}

impl Examination<'_> {
    pub(crate) fn run(&self) -> Examined {
        let zones = ZoneResolver::for_calendar(self.calendar, &self.zone);
        let parents = self.live();
        let until = later(self.now, AHEAD);
        let mut components = self.calendar.top_level();
        Examined {
            until,
            next: (!parents.is_empty())
                .then(|| self.next(until, &zones, &parents))
                .flatten(),
            reminders: self.reminders(until, &zones, &parents),
            private: components.any(|(_, component)| private(component)),
        }
    }

    /// Alarmes à suivre, et le composant de chacune : celles d'un événement annulé ou refusé, ou d'une
    /// tâche faite, n'y sont pas.
    fn live(&self) -> HashMap<ComponentId, ComponentId> {
        let mut live = HashMap::new();
        for (parent, component) in self.calendar.top_level() {
            if self.is_over(component) {
                continue;
            }
            for (id, child) in self.calendar.children(parent) {
                if *child.kind() == ComponentKind::VAlarm && rings(child) {
                    live.insert(id, parent);
                }
            }
        }
        live
    }

    fn is_over(&self, component: &Component) -> bool {
        let is = |text: Option<&str>, value: &str| {
            text.is_some_and(|text| text.trim().eq_ignore_ascii_case(value))
        };
        let status = component.text(&Property::Status);
        let done = *component.kind() == ComponentKind::VTodo
            && (is(status, "COMPLETED") || component.entry(&Property::Completed).is_some());
        let mut guests = component.entries_named(&Property::Attendee);
        let declined = guests.any(|guest| {
            is(guest.param("PARTSTAT"), "DECLINED")
                && guest.address().is_some_and(|one| self.owner.contains(&one))
        });
        done || declined || is(status, "CANCELLED")
    }

    /// Alarmes suivies d'une fenêtre, acquittées et répétitions de trop écartées.
    fn alarms(
        &self,
        window: &Window,
        zones: &ZoneResolver<'_>,
        live: &HashMap<ComponentId, ComponentId>,
    ) -> AlarmExpansion {
        let mut found = expand_alarms(self.calendar, window, zones, &mut Budget::default());
        found.alarms.retain(|alarm| {
            live.contains_key(&alarm.component)
                && alarm.repetition <= REPEATS
                && !self.is_acknowledged(alarm)
        });
        found
    }

    /// RFC 9074 §6.1 : acquittée si `ACKNOWLEDGED` n'est pas antérieur au déclenchement.
    fn is_acknowledged(&self, alarm: &Alarm) -> bool {
        let component = self.calendar.component(alarm.component);
        let entry = component.and_then(|component| component.entry(&Property::Acknowledged));
        match entry.and_then(|entry| entry.values().first()) {
            Some(Value::DateTime(at)) => {
                let at = at.local.to_zoned(TimeZone::UTC);
                at.is_ok_and(|at| at.timestamp() >= alarm.trigger)
            }
            _ => false,
        }
    }

    fn next(
        &self,
        until: Timestamp,
        zones: &ZoneResolver<'_>,
        live: &HashMap<ComponentId, ComponentId>,
    ) -> Option<Timestamp> {
        let mut quiet = until;
        for horizon in HORIZONS {
            let end = horizon.map_or(Timestamp::MAX, |horizon| later(until, horizon));
            let window = Window {
                start: Some(until),
                end,
            };
            let found = self.alarms(&window, zones, live);
            if let Some(alarm) = found.alarms.first() {
                return Some(alarm.trigger);
            }
            // Calcul trop long : d'autres alarmes peuvent manquer
            if !found.complete {
                return Some(quiet.max(later(until, DAY)));
            }
            quiet = end;
        }
        None
    }

    fn reminders(
        &self,
        until: Timestamp,
        zones: &ZoneResolver<'_>,
        live: &HashMap<ComponentId, ComponentId>,
    ) -> Vec<Reminder> {
        if live.is_empty() {
            return Vec::new();
        }
        let start = self.since.max(earlier(self.now, LATE));
        // Un peu avant : une alarme trop proche d'une autre déjà envoyée est sautée
        let window = Window {
            start: Some(earlier(start, APART)),
            end: until,
        };
        let mut groups: Vec<(Option<Occurrence>, Vec<Timestamp>)> = Vec::new();
        for alarm in self.alarms(&window, zones, live).alarms {
            let parent = live.get(&alarm.component).copied();
            let occurrence = match alarm.occurrence {
                Some(occurrence) => Some(occurrence),
                None => parent.and_then(|parent| self.reminded(parent, alarm.trigger, zones)),
            };
            match groups.iter_mut().find(|(known, _)| *known == occurrence) {
                Some((_, triggers)) => triggers.push(alarm.trigger),
                None => groups.push((occurrence, vec![alarm.trigger])),
            }
        }
        let mut chosen: Vec<_> = groups
            .into_iter()
            .filter_map(|(occurrence, triggers)| {
                let trigger = triggers.iter().copied().max().filter(|at| *at >= start)?;
                let first = triggers.iter().copied().filter(|at| *at >= start).min()?;
                let close = triggers
                    .iter()
                    .any(|at| *at < start && first.duration_since(*at) < APART);
                let ended = occurrence.as_ref().is_some_and(|occurrence| {
                    let end = occurrence.end.timestamp;
                    end <= self.now && trigger < end
                });
                (!close && !ended).then_some((trigger, occurrence))
            })
            .collect();
        chosen.sort_by_key(|(trigger, _)| *trigger);
        let skipped = chosen.len().saturating_sub(OCCURRENCES);
        let chosen = chosen.into_iter().skip(skipped);
        chosen
            .filter_map(|(trigger, occurrence)| self.reminder(trigger, occurrence))
            .collect()
    }

    /// Occurrence que rappelle une alarme à date fixe : la première qui n'est pas finie.
    fn reminded(
        &self,
        parent: ComponentId,
        trigger: Timestamp,
        zones: &ZoneResolver<'_>,
    ) -> Option<Occurrence> {
        let window = Window {
            start: Some(trigger),
            end: later(trigger, HORIZONS[1]?),
        };
        let found = expand(self.calendar, &window, zones, &mut Budget::default());
        found
            .occurrences
            .into_iter()
            .find(|occurrence| occurrence.component == parent)
    }

    fn reminder(&self, trigger: Timestamp, occurrence: Option<Occurrence>) -> Option<Reminder> {
        let origin = occurrence
            .as_ref()
            .and_then(|occurrence| occurrence.recurrence_id.as_ref())
            .map(|origin| origin.timestamp);
        let component = occurrence
            .as_ref()
            .and_then(|occurrence| self.calendar.component(occurrence.component))
            .or_else(|| {
                let mut components = self.calendar.top_level();
                components
                    .find(|(_, component)| *component.kind() != ComponentKind::VTimeZone)
                    .map(|(_, component)| component)
            });
        let text = |name: &Property| {
            let text = component?.text(name)?.trim();
            (!text.is_empty()).then(|| text.chars().take(TEXT_CHARS).collect::<String>())
        };
        let start = occurrence.as_ref().map(|occurrence| &occurrence.start);
        let end = occurrence.as_ref().map_or(trigger, |one| one.end.timestamp);
        let expires = end.min(later(trigger, LATE)).max(later(trigger, HOUR));
        let zone = match start.map(|start| &start.zone) {
            Some(zone @ Zone::Iana(_)) => zone,
            // « Z » dit un instant, pas une heure à lire
            _ => &self.zone,
        };
        let key = format!("{}\n{origin:?}\n{trigger}", self.object);
        Some(Reminder {
            alarm_id: lyxal_crypto::hash::blake3_hex(key.as_bytes())[..32].to_string(),
            occurrence: origin.and_then(datetime),
            trigger_at: datetime(trigger)?,
            starts_at: start.and_then(|start| datetime(start.timestamp)),
            all_day: start.is_some_and(|start| start.date_only),
            timezone: zone_name(zone),
            expires_at: datetime(expires)?,
            title: text(&Property::Summary),
            place: text(&Property::Location),
        })
    }
}

/// `ACTION` connue : une autre est ignorée (RFC 5545 §3.8.6.1). Une alarme de lieu porte une date
/// factice (RFC 9074 §8).
fn rings(alarm: &Component) -> bool {
    let action = alarm.text(&Property::Action).map(str::trim);
    alarm.entry(&Property::Proximity).is_none()
        && action.is_some_and(|action| {
            ["AUDIO", "DISPLAY", "EMAIL"]
                .iter()
                .any(|known| action.eq_ignore_ascii_case(known))
        })
}

fn later(at: Timestamp, by: SignedDuration) -> Timestamp {
    at.checked_add(by).unwrap_or(Timestamp::MAX)
}

fn earlier(at: Timestamp, by: SignedDuration) -> Timestamp {
    at.checked_sub(by).unwrap_or(Timestamp::MIN)
}

#[cfg(test)]
mod tests;
