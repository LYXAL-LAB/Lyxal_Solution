// SPDX-License-Identifier: AGPL-3.0-only

//! Ce qu'une personne voit d'un événement en JSCalendar (§5.4 et §5.7 de
//! `draft-ietf-jmap-calendars`). Pour CalDAV : `privacy`.

use crate::models::AccessLevel;
use lyxal_dav::{
    jscalendar::restrict,
    json::{ConvertError, JsonLimits, Object},
    Address, Budget,
};
use serde_json::Value;
use std::{borrow::Cow, sync::Arc};

/// Valeurs propres à chaque personne : celles du propriétaire ne regardent que lui.
pub(crate) const PERSONAL: [&str; 5] = [
    "alerts",
    "color",
    "freeBusyStatus",
    "keywords",
    "useDefaultAlerts",
];

/// Tout ce qui se lit de l'événement privé d'un autre (§3.4.3 et §4.1 de
/// `draft-ietf-calext-jscalendarbis`).
const PRIVATE: [&str; 17] = [
    "@type",
    "created",
    "duration",
    "endTimeZone",
    "freeBusyStatus",
    "privacy",
    "recurrenceId",
    "recurrenceIdTimeZone",
    "recurrenceOverrides",
    "recurrenceRule",
    "sequence",
    "showWithoutTime",
    "start",
    "timeZone",
    "uid",
    "updated",
    "version",
];

/// Qui lit un agenda.
#[derive(Debug, Clone)]
pub(crate) struct Reader {
    /// Son niveau dans l'agenda.
    pub(crate) level: AccessLevel,
    /// Ses adresses.
    pub(crate) own: Arc<[Address]>,
    /// Celles du propriétaire de l'agenda.
    pub(crate) owner: Arc<[Address]>,
}

impl Reader {
    /// L'événement tel qu'elle le voit, exceptions comprises ; `None` : il n'existe pas pour elle.
    pub(crate) fn see<'o>(
        &self,
        object: &'o Object,
        budget: &mut Budget,
    ) -> Result<Option<Cow<'o, Object>>, ConvertError> {
        if self.is_owner() {
            return Ok(Some(Cow::Borrowed(object)));
        }
        if is_secret(object) {
            return Ok(None);
        }
        let limits = JsonLimits::default();
        let seen = restrict(object, |one| self.reduce(one), &limits, budget)?;
        Ok(Some(Cow::Owned(seen)))
    }

    /// Réduit un événement sans répétition, ou une occurrence entière.
    pub(crate) fn reduce(&self, object: &mut Object) {
        if self.is_owner() {
            return;
        }
        if object.get("privacy").is_some_and(|said| said != "public") {
            let free = is_free(object, &self.owner);
            object.retain(|name, _| PRIVATE.contains(&name.as_str()));
            if free {
                object.insert("freeBusyStatus".into(), "free".into());
            }
            return;
        }
        object.retain(|name, _| !PERSONAL.contains(&name.as_str()));
        let hides = object.get("hideAttendees") == Some(&Value::Bool(true));
        if hides && !self.level.writes() {
            self.keep_concerned(object);
        }
    }

    /// Ne garde des participants que les organisateurs et la personne.
    pub(crate) fn keep_concerned(&self, object: &mut Object) {
        if let Some(Value::Object(people)) = object.get_mut("participants") {
            people.retain(|_, one| {
                one.get("isOwner") == Some(&Value::Bool(true)) || is_one_of(one, &self.own)
            });
        }
    }

    pub(crate) fn is_owner(&self) -> bool {
        self.level == AccessLevel::Owner
    }
}

/// Événement qui n'existe que pour le propriétaire de l'agenda.
pub(crate) fn is_secret(object: &Object) -> bool {
    object.get("privacy").is_some_and(|said| said == "secret")
}

/// Annulé, libre, ou refusé par le propriétaire de l'agenda, sauf s'il l'organise.
fn is_free(object: &Object, owner: &[Address]) -> bool {
    let says = |name: &str, wanted: &str| object.get(name).is_some_and(|said| said == wanted);
    if says("status", "cancelled") || says("freeBusyStatus", "free") {
        return true;
    }
    let organizer = object.get("organizerCalendarAddress");
    let organizer = organizer
        .and_then(Value::as_str)
        .and_then(Address::from_mailto);
    if organizer.is_none_or(|one| owner.contains(&one)) {
        return false;
    }
    let people = object.get("participants").and_then(Value::as_object);
    let mut people = people.into_iter().flat_map(|people| people.values());
    let own = people.find(|one| is_one_of(one, owner));
    let answer = own.and_then(|one| one.get("participationStatus"));
    answer.is_some_and(|answer| answer == "declined" || answer == "delegated")
}

fn is_one_of(person: &Value, addresses: &[Address]) -> bool {
    let uri = person.get("calendarAddress").and_then(Value::as_str);
    uri.and_then(Address::from_mailto)
        .is_some_and(|one| addresses.contains(&one))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn reader(level: AccessLevel) -> Reader {
        let one = |text| Arc::from([Address::new(text).unwrap()]);
        Reader {
            level,
            own: one("marie@essai.fr"),
            owner: one("jean@essai.fr"),
        }
    }

    fn seen(level: AccessLevel, object: Value) -> Option<Value> {
        let Value::Object(object) = object else {
            panic!("un objet")
        };
        let mut budget = Budget::default();
        let seen = reader(level).see(&object, &mut budget).unwrap();
        seen.map(|seen| Value::from(seen.into_owned()))
    }

    fn person(address: &str, status: &str) -> Value {
        json!({"@type": "Participant", "calendarAddress": address, "participationStatus": status})
    }

    /// Série de Jean, avec une exception par sorte.
    fn series(privacy: &str) -> Value {
        json!({
            "@type": "Event", "uid": "a", "version": "2.0", "privacy": privacy, "title": "Visite",
            "start": "2027-01-10T09:00:00", "timeZone": "Europe/Paris", "duration": "PT1H",
            "keywords": {"chantier": true}, "color": "red", "hideAttendees": true,
            "organizerCalendarAddress": "mailto:anne@essai.fr",
            "participants": {
                "a": {"@type": "Participant", "calendarAddress": "mailto:anne@essai.fr", "isOwner": true},
                "j": person("mailto:Jean@essai.fr", "accepted"),
                "m": person("mailto:marie@essai.fr", "accepted")
            },
            "recurrenceRule": {"frequency": "daily", "count": 5},
            "recurrenceOverrides": {
                "2027-01-11T09:00:00": {"title": "Relevé", "duration": "PT2H"},
                "2027-01-12T09:00:00": {"participants/j/participationStatus": "declined"},
                "2027-01-13T09:00:00": {"excluded": true}
            }
        })
    }

    #[test]
    fn the_owner_sees_everything_and_a_secret_is_theirs_alone() {
        let secret = series("secret");
        assert_eq!(
            seen(AccessLevel::Owner, secret.clone()),
            Some(secret.clone())
        );
        for level in [AccessLevel::Read, AccessLevel::Write, AccessLevel::Manage] {
            assert_eq!(seen(level, secret.clone()), None);
        }
    }

    #[test]
    fn a_private_event_shows_its_time_only_even_to_who_writes() {
        for level in [AccessLevel::Read, AccessLevel::Manage] {
            // Une classe inconnue vaut « privé »
            for privacy in ["private", "x-direction"] {
                let expected = json!({
                    "@type": "Event", "uid": "a", "version": "2.0", "privacy": privacy,
                    "start": "2027-01-10T09:00:00", "timeZone": "Europe/Paris", "duration": "PT1H",
                    "recurrenceRule": {"frequency": "daily", "count": 5},
                    "recurrenceOverrides": {
                        "2027-01-11T09:00:00": {"duration": "PT2H"},
                        "2027-01-12T09:00:00": {"freeBusyStatus": "free"},
                        "2027-01-13T09:00:00": {"excluded": true}
                    }
                });
                assert_eq!(seen(level, series(privacy)), Some(expected), "{privacy}");
            }
        }
    }

    #[test]
    fn hidden_guests_are_told_to_who_writes_only() {
        let writer = seen(AccessLevel::Write, series("public")).unwrap();
        assert_eq!(writer["participants"].as_object().unwrap().len(), 3);
        assert_eq!(writer["title"], "Visite");
        assert!(writer.get("keywords").is_none() && writer.get("color").is_none());

        let reader = seen(AccessLevel::Read, series("public")).unwrap();
        let people: Vec<_> = reader["participants"].as_object().unwrap().keys().collect();
        assert_eq!(people, ["a", "m"]);
        // Le refus d'un invité caché ne se dit pas
        assert_eq!(
            reader["recurrenceOverrides"]["2027-01-12T09:00:00"],
            json!({})
        );
        assert_eq!(
            reader["recurrenceOverrides"]["2027-01-11T09:00:00"]["title"],
            "Relevé"
        );
    }

    #[test]
    fn an_organizer_who_declines_is_still_busy() {
        let mut event = series("private");
        event["organizerCalendarAddress"] = "mailto:jean@essai.fr".into();
        let seen = seen(AccessLevel::Read, event).unwrap();
        assert_eq!(
            seen["recurrenceOverrides"]["2027-01-12T09:00:00"],
            json!({})
        );
    }
}
