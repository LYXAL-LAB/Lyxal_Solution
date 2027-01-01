// SPDX-License-Identifier: AGPL-3.0-only

//! `utcStart` et `utcEnd` de JMAP (§5 de `draft-ietf-jmap-calendars`), qui ne vont pas dans le texte.

use super::{
    dates::{exact_text, local_text, utc_text, zone_name, UTC},
    validate::{is_local, is_utc},
    write::{
        dates::{length, local},
        wanted::OVERRIDES,
    },
};
use crate::{
    civil::DAY,
    json::{ConvertError, Object},
    tz::Zone,
};
use jiff::Timestamp;
use serde_json::Value;

const START: &str = "utcStart";
const END: &str = "utcEnd";
/// Une date de JMAP a quatre chiffres d'année.
const YEAR_1: i64 = -62_135_596_800;
const YEAR_10000: i64 = 253_402_300_800;

/// Traduit `utcStart` et `utcEnd` en `start` et `duration`, dans le fuseau de l'événement ; sans
/// fuseau, il reçoit `default`, ou `Etc/UTC` s'il n'a pas de nom.
pub fn set_instants(object: &mut Object, default: &Zone) -> Result<(), ConvertError> {
    let start = instant(object, START)?;
    let end = instant(object, END)?;
    if start.is_none() && end.is_none() {
        return Ok(());
    }
    if object.get("timeZone").is_none_or(Value::is_null) {
        let name = zone_name(default).unwrap_or_else(|| UTC.into());
        object.insert("timeZone".into(), name.into());
    }
    let zone = object.get("timeZone").and_then(Value::as_str);
    let zone = zone.and_then(Zone::iana);
    let zone = zone.ok_or_else(|| ConvertError::invalid("timeZone"))?;
    if let Some(start) = start {
        object.insert("start".into(), local_text(zone.local(start)).into());
    }
    if let Some(end) = end {
        let start = start.or_else(|| {
            let start = object.get("start").and_then(Value::as_str);
            Some(zone.instant(local(start?)?))
        });
        let start = start.ok_or_else(|| ConvertError::invalid("start"))?;
        if end < start {
            return Err(ConvertError::invalid(END));
        }
        object.insert("duration".into(), exact_text(end - start).into());
    }
    Ok(())
}

/// `utcStart` et `utcEnd` d'un événement ; sans fuseau, dans `floating`. `None` : dates illisibles, ou
/// fuseau inconnu.
pub fn instants(object: &Object, floating: &Zone) -> Option<(String, String)> {
    let zone = zone_of(object, floating)?;
    let start = local(object.get("start")?.as_str()?)?;
    let (days, seconds) = match object.get("duration") {
        Some(duration) => length(duration.as_str()?)?,
        None => (0, 0),
    };
    let end = start.checked_add(days.checked_mul(DAY)?)?;
    let end = zone.instant(end).checked_add(seconds)?;
    let is_year = |at: &i64| (YEAR_1..YEAR_10000).contains(at);
    let all = [zone.instant(start), end];
    let [start, end] = all.iter().all(is_year).then_some(all)?;
    Some((utc_text(start), utc_text(end)))
}

/// Instant d'un `LocalDateTime` dans un fuseau.
pub fn instant_in(text: &str, zone: &Zone) -> Option<Timestamp> {
    let at = local(text).filter(|_| is_local(text))?;
    Timestamp::from_second(zone.instant(at)).ok()
}

/// Ne garde d'une série que les exceptions dont la date d'origine, sans fuseau dans `floating`, n'est
/// pas avant `from` et est avant `until`.
pub fn keep_dates(
    object: &mut Object,
    floating: &Zone,
    from: Option<Timestamp>,
    until: Option<Timestamp>,
) {
    let Some(zone) = zone_of(object, floating) else {
        return;
    };
    if let Some(Value::Object(dates)) = object.get_mut(OVERRIDES) {
        dates.retain(|date, _| {
            instant_in(date, &zone).is_some_and(|at| {
                from.is_none_or(|from| at >= from) && until.is_none_or(|until| at < until)
            })
        });
    }
}

fn zone_of(object: &Object, floating: &Zone) -> Option<Zone> {
    match object.get("timeZone").filter(|zone| !zone.is_null()) {
        Some(zone) => Zone::iana(zone.as_str()?),
        None => Some(floating.clone()),
    }
}

/// Retire cette propriété et rend son instant, en secondes.
fn instant(object: &mut Object, name: &str) -> Result<Option<i64>, ConvertError> {
    match object.remove(name) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(text)) if is_utc(&text) => Ok(local(text.trim_end_matches('Z'))),
        Some(_) => Err(ConvertError::invalid(name)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn set(object: Value, default: &str) -> Result<Value, String> {
        let Value::Object(mut object) = object else {
            panic!("un objet")
        };
        let default = Zone::iana(default).unwrap_or(Zone::Floating);
        match set_instants(&mut object, &default) {
            Ok(()) => Ok(object.into()),
            Err(ConvertError::Invalid(name)) => Err(name.property().into()),
            Err(error) => panic!("{error}"),
        }
    }

    #[test]
    fn instants_become_local_dates() {
        let paris = json!({"timeZone": "Europe/Paris", "utcStart": "2027-07-01T08:00:00Z"});
        let expected = json!({"timeZone": "Europe/Paris", "start": "2027-07-01T10:00:00"});
        assert_eq!(set(paris, "UTC"), Ok(expected));
        // Le changement d'heure ne compte pas : la durée est du temps écoulé
        let both = json!({"utcStart": "2027-03-27T23:00:00Z", "utcEnd": "2027-03-28T04:30:00Z"});
        let expected = json!({"timeZone": "Europe/Paris", "start": "2027-03-28T00:00:00", "duration": "PT5H30M"});
        assert_eq!(set(both.clone(), "Europe/Paris"), Ok(expected));
        let unnamed = set(both, "flottant").unwrap();
        assert_eq!(unnamed["timeZone"], "Etc/UTC");
        let end = json!({"timeZone": "Asia/Tokyo", "start": "2027-01-01T09:00:00", "utcEnd": "2027-01-01T01:00:00Z"});
        assert_eq!(set(end, "UTC").unwrap()["duration"], "PT1H");
        let none = json!({"start": "2027-01-01T09:00:00", "utcStart": null});
        assert_eq!(
            set(none, "UTC"),
            Ok(json!({"start": "2027-01-01T09:00:00"}))
        );
    }

    fn said(object: &Value, floating: &str) -> Option<(String, String)> {
        instants(object.as_object()?, &Zone::iana(floating)?)
    }

    #[test]
    fn instants_come_from_the_dates_of_the_event() {
        let own = |one: &str, other: &str| Some((one.to_string(), other.to_string()));
        // Un jour entier traverse le changement d'heure : 23 heures
        let day =
            json!({"timeZone": "Europe/Paris", "start": "2027-03-28T00:00:00", "duration": "P1D"});
        assert_eq!(
            said(&day, "UTC"),
            own("2027-03-27T23:00:00Z", "2027-03-28T22:00:00Z")
        );
        let floating = json!({"start": "2027-01-01T09:00:00", "timeZone": null});
        assert_eq!(
            said(&floating, "Asia/Tokyo"),
            own("2027-01-01T00:00:00Z", "2027-01-01T00:00:00Z")
        );
        for wrong in [
            json!({"start": "2027-01-01T09:00:00", "timeZone": "Mars/Olympus"}),
            json!({"start": "demain"}),
            json!({"start": "9999-12-31T23:00:00", "duration": "PT2H"}),
            json!({}),
        ] {
            assert_eq!(said(&wrong, "UTC"), None, "{wrong}");
        }
    }

    #[test]
    fn exceptions_are_kept_by_their_instant() {
        let series = json!({
            "timeZone": "Europe/Paris",
            "recurrenceOverrides": {
                "2027-01-10T09:00:00": {"excluded": true},
                "2027-01-11T09:00:00": {"title": "x"},
                "2027-01-12T09:00:00": {},
            }
        });
        let at = |text: &str| Some(text.parse().unwrap());
        let kept = |from, until| {
            let mut series = series.as_object().unwrap().clone();
            keep_dates(&mut series, &Zone::Utc, from, until);
            let dates = series[OVERRIDES].as_object().unwrap().keys();
            dates
                .map(|date| date[8..10].to_string())
                .collect::<Vec<_>>()
        };
        assert_eq!(kept(None, None), ["10", "11", "12"]);
        assert_eq!(kept(at("2027-01-11T08:00:00Z"), None), ["11", "12"]);
        assert_eq!(kept(at("2027-01-11T08:00:01Z"), None), ["12"]);
        assert_eq!(kept(None, at("2027-01-11T08:00:00Z")), ["10"]);
    }

    #[test]
    fn a_local_date_has_one_form_only() {
        let paris = Zone::iana("Europe/Paris").unwrap();
        let at = instant_in("2027-07-01T10:00:00", &paris).unwrap();
        assert_eq!(at.to_string(), "2027-07-01T08:00:00Z");
        for wrong in [
            "2027-07-01",
            "2027-07-01T10:00:00Z",
            "2027-07-01T10:00",
            "2027-02-30T10:00:00",
        ] {
            assert_eq!(instant_in(wrong, &paris), None, "{wrong}");
        }
    }

    #[test]
    fn unusable_instants_are_named() {
        for (object, name) in [
            (json!({"utcStart": "2027-07-01T08:00:00"}), "utcStart"),
            (json!({"utcStart": 5}), "utcStart"),
            (json!({"utcEnd": "2027-07-01T08:00:00Z"}), "start"),
            (
                json!({"utcStart": "2027-07-01T08:00:00Z", "utcEnd": "2027-07-01T07:00:00Z"}),
                "utcEnd",
            ),
            (
                json!({"utcStart": "2027-07-01T08:00:00Z", "timeZone": "Mars/Olympus"}),
                "timeZone",
            ),
        ] {
            assert_eq!(set(object, "UTC"), Err(name.into()));
        }
    }
}
