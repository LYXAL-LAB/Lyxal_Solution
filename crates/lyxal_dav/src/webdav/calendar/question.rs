// SPDX-License-Identifier: AGPL-3.0-only

//! Question posée à la boîte de départ : qui est occupé, et quand (RFC 6638 §5, RFC 5546 §3.3.2).
//! Écrit pour Lyxal.

use super::query::MAX_EXPANSION;
use crate::{
    ical::{parse_calendar, Calendar, Component, ComponentKind, Entry, Property, Value},
    itip::MAX_ATTENDEES,
    recur::placed,
    tz::{Zone, ZoneResolver},
    webdav::DavCondition,
    Address, Budget, Limits,
};
use jiff::Timestamp;
use std::collections::BTreeSet;

/// Question lue.
pub(in crate::webdav) struct BusyQuestion {
    pub(in crate::webdav) uid: String,
    /// Qui demande : son adresse, et la valeur écrite.
    pub(in crate::webdav) organizer: (Address, String),
    /// Personnes demandées, sans doublon, telles qu'écrites ; adresse absente si elle n'est pas
    /// électronique.
    pub(in crate::webdav) guests: Vec<(Option<Address>, String)>,
    pub(in crate::webdav) period: (Timestamp, Timestamp),
}

impl BusyQuestion {
    pub(in crate::webdav) fn read(text: &[u8]) -> Result<Self, DavCondition> {
        let calendar = parse_calendar(text, &Limits::default());
        let calendar = calendar.map_err(|_| DavCondition::ValidCalendarData)?.value;
        question(&calendar).ok_or(DavCondition::ValidSchedulingMessage)
    }
}

fn question(calendar: &Calendar) -> Option<BusyQuestion> {
    let root = calendar.component(*calendar.roots().first()?)?;
    if !root
        .text(&Property::Method)?
        .eq_ignore_ascii_case("REQUEST")
    {
        return None;
    }
    let mut asked = calendar
        .top_level()
        .map(|(_, component)| component)
        .filter(|component| *component.kind() != ComponentKind::VTimeZone);
    let busy = asked.next()?;
    if asked.next().is_some() || *busy.kind() != ComponentKind::VFreeBusy {
        return None;
    }
    let zones = ZoneResolver::for_calendar(calendar, &Zone::Utc);
    let mut budget = Budget::default();
    let mut date = |name| {
        let dates = placed(calendar, busy.entry(&name)?, &zones, &mut budget);
        dates.first().map(|date| date.timestamp)
    };
    let period = (date(Property::Dtstart)?, date(Property::Dtend)?);
    if period.0 >= period.1 || period.1.duration_since(period.0) > MAX_EXPANSION {
        return None;
    }
    let organizer = busy.entry(&Property::Organizer)?;
    let guests = guests(busy);
    let uid = busy.text(&Property::Uid)?.to_string();
    let valid = !guests.is_empty() && guests.len() <= MAX_ATTENDEES;
    valid.then_some(BusyQuestion {
        uid,
        organizer: (organizer.address()?, written(organizer)?),
        guests,
        period,
    })
}

fn guests(busy: &Component) -> Vec<(Option<Address>, String)> {
    let mut seen = BTreeSet::new();
    let entries = busy.entries_named(&Property::Attendee);
    let guests = entries.filter_map(|entry| Some((entry.address(), written(entry)?)));
    guests
        .filter(|(address, text)| {
            let same = address.as_ref().map_or(text.as_str(), Address::as_str);
            seen.insert(same.to_string())
        })
        .collect()
}

/// Adresse telle qu'écrite.
fn written(entry: &Entry) -> Option<String> {
    match entry.values().first()? {
        Value::Uri(text) => Some(text.clone()),
        _ => None,
    }
}
