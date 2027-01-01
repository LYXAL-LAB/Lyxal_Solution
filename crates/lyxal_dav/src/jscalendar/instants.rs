// SPDX-License-Identifier: AGPL-3.0-only

//! `utcStart` et `utcEnd` de JMAP (§5 de `draft-ietf-jmap-calendars`), qui ne vont pas dans le texte.

use super::{
    dates::{exact_text, local_text, zone_name, UTC},
    validate::is_utc,
    write::dates::local,
};
use crate::{
    json::{ConvertError, Object},
    tz::Zone,
};
use serde_json::Value;

const START: &str = "utcStart";
const END: &str = "utcEnd";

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
