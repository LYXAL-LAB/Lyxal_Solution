// SPDX-License-Identifier: AGPL-3.0-only

//! Alarmes par défaut d'un agenda : les `VALARM` que les téléphones rangent par CalDAV dans
//! `default-alarm-vevent-datetime` et `default-alarm-vevent-date`, rendus en `Alert`.

use crate::{models::AccountCalendar, schedule::parsed};
use lyxal_dav::{
    ical::{Calendar, ComponentKind, Property},
    jscalendar::EventView,
    json::{Object, ReadOptions},
    tz::{Zone, ZoneResolver},
    webdav::{read_stored_name, read_stored_value},
    xml::XmlNamespace,
    Budget,
};
use lyxal_jmap::state::mark;
use lyxal_surreal::ToSql;
use serde_json::Value;

/// Alarmes des événements à une heure.
pub(super) const WITH_TIME: &str = "default-alarm-vevent-datetime";
/// Alarmes des journées entières.
pub(super) const WITHOUT_TIME: &str = "default-alarm-vevent-date";

/// Alarmes de cette sorte ; `Ok(None)` : aucune n'est rangée. Une alarme sans identifiant en reçoit un
/// tiré de ce qu'elle dit et de l'agenda : deux agendas n'en ont pas de communs (§4). `Err` : illisibles.
pub(super) fn defaults(calendar: &AccountCalendar, kind: &str) -> Result<Option<Object>, ()> {
    let mut all = calendar.properties.iter();
    let found = all.find(|one| {
        read_stored_name(&one.name).is_some_and(|name| name.is(&XmlNamespace::CalDav, kind))
    });
    let Some(found) = found else {
        return Ok(None);
    };
    let value = read_stored_value(&found.value).ok_or(())?;
    let alarms = value.text();
    if alarms.trim().is_empty() {
        return Ok(None);
    }
    let alerts = read(alarms.trim()).ok_or(())?;
    let place = calendar.id.to_sql();
    let named = alerts.into_iter().map(|(id, alert, is_given)| {
        let id = if is_given {
            id
        } else {
            mark(&[&place, kind, &id])
        };
        (id, alert)
    });
    Ok(Some(named.collect()))
}

/// Identifiant, alerte, et si l'alarme dit elle-même cet identifiant.
fn read(alarms: &str) -> Option<Vec<(String, Value, bool)>> {
    // `UID` et `DTSTART` : ce qu'exige un événement, rien de plus
    let text = format!(
        "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:-//Lyxal//OS//FR\r\nBEGIN:VEVENT\r\nUID:x\r\n\
         DTSTAMP:20000101T000000Z\r\nDTSTART:20000101T000000Z\r\n{alarms}\r\nEND:VEVENT\r\n\
         END:VCALENDAR\r\n"
    );
    let calendar = parsed(text.as_bytes())?;
    let zones = ZoneResolver::for_calendar(&calendar, &Zone::Utc);
    let view = EventView::read(
        &calendar,
        &zones,
        &mut Budget::default(),
        &ReadOptions::default(),
    );
    let view = view.ok()?.value;
    let [event] = view.objects() else {
        return None;
    };
    let whole = event.object().get("alerts").and_then(Value::as_object);
    let mut alerts = event.public_object().remove("alerts");
    let alerts = alerts.as_mut().and_then(Value::as_object_mut);
    let alerts = alerts.map(std::mem::take).unwrap_or_default();
    let alerts = alerts.into_iter().filter(|(id, alert)| {
        // À une heure fixe, elle sonnerait pour tous les événements à la fois ; macOS écrit ainsi
        // « aucune alarme », avec `ACTION:NONE`
        let is_absolute = alert["trigger"]["@type"] == "AbsoluteTrigger";
        let is_none = whole.and_then(|all| all.get(id)).is_some_and(says_none);
        !is_absolute && !is_none
    });
    let given = given_ids(&calendar);
    let alerts = alerts.map(|(id, alert)| {
        let is_given = given.contains(&id.as_str());
        (id, alert, is_given)
    });
    Some(alerts.collect())
}

/// Identifiants que les alarmes disent elles-mêmes.
fn given_ids(calendar: &Calendar) -> Vec<&str> {
    let events = calendar.top_level();
    let alarms = events.flat_map(|(id, _)| calendar.children(id));
    let alarms = alarms.filter(|(_, one)| *one.kind() == ComponentKind::VAlarm);
    let lines = alarms.flat_map(|(_, one)| one.entries());
    let ids = lines.filter(|line| match line.name() {
        Property::Uid => true,
        Property::Other(name) => name.eq_ignore_ascii_case("JSID"),
        _ => false,
    });
    ids.filter_map(|line| line.text()).collect()
}

/// `ACTION:NONE`, que JSCalendar ne sait pas dire.
fn says_none(alert: &Value) -> bool {
    let kept = alert["iCalendar"]["properties"].as_array();
    let mut kept = kept.into_iter().flatten();
    kept.any(|line| {
        line[0] == "action"
            && line[3]
                .as_str()
                .is_some_and(|said| said.eq_ignore_ascii_case("none"))
    })
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;

    #[test]
    fn alarms_become_alerts() {
        let alarm = |lines: &str| format!("BEGIN:VALARM\n{lines}\nEND:VALARM");
        let two = [
            alarm("UID:a1\nACTION:AUDIO\nTRIGGER:-PT15M\nX-WR-ALARMUID:a1"),
            alarm("ACTION:DISPLAY\nDESCRIPTION:Rappel\nTRIGGER:-P1D"),
        ];
        let alerts = read(&two.join("\n")).unwrap();
        let [(_, _, false), (one, alert, true)] = alerts.as_slice() else {
            panic!("{alerts:?}")
        };
        assert_eq!(one, "a1");
        assert_eq!(alert["trigger"]["offset"], "-PT15M");
        assert!(alert.get("iCalendar").is_none());
        // Sans identifiant, toujours le même
        assert_eq!(read(&two.join("\n")).unwrap(), alerts);
        for silent in [
            alarm("ACTION:NONE\nTRIGGER;VALUE=DATE-TIME:19760401T005545Z"),
            alarm("ACTION:NONE\nTRIGGER:-PT15M"),
            alarm("ACTION:DISPLAY\nTRIGGER;VALUE=DATE-TIME:20270101T090000Z"),
        ] {
            assert_eq!(read(&silent), Some(Vec::new()), "{silent}");
        }
        assert_eq!(read("BEGIN:VALARM"), None);
        assert_eq!(
            read("END:VEVENT\nBEGIN:VEVENT\nUID:y\nDTSTART:20270101T090000Z"),
            None
        );
    }
}
