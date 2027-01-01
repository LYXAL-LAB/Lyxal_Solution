// SPDX-License-Identifier: AGPL-3.0-only

//! Ce qu'une personne pose pour elle seule sur l'événement d'un autre (§5.4 de
//! `draft-ietf-jmap-calendars`) : rappels, couleur, mots clés, libre ou occupé.

use super::EventError;
use crate::view::PERSONAL;
use lyxal_dav::{
    jscalendar::{exceptions, is_valid, RecurrenceKey},
    json::{JsonLimits, Object},
    Budget,
};
use serde_json::{json, Value};

pub(super) const OVERRIDES: &str = "recurrenceOverrides";
const UPDATED: &str = "updated";
const MAX_KEYWORDS: usize = 64;
const MAX_ALERTS: usize = 32;
const MAX_DATES: usize = 128;
/// Texte rangé au plus, comme dans la base.
const MAX_BYTES: usize = 64 * 1024;

/// Ces propriétés d'un événement, et ce que des dates en disent autrement.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct Personal {
    /// Sur l'événement ou sur la série.
    pub(super) base: Object,
    /// Patchs, par date d'origine ; valeurs entières d'une date reçue sans sa série.
    pub(crate) dates: Object,
    /// Dernier changement.
    pub(super) updated: Option<String>,
}

pub(super) fn is_personal(path: &str) -> bool {
    let name = path.split('/').next().unwrap_or_default();
    PERSONAL.contains(&name)
}

impl Personal {
    /// Texte rangé. Illisible : `None`.
    pub(crate) fn parse(text: &[u8]) -> Option<Self> {
        let Ok(Value::Object(mut base)) = serde_json::from_slice(text) else {
            return None;
        };
        let dates = match base.remove(OVERRIDES) {
            Some(Value::Object(dates)) => dates,
            _ => Object::new(),
        };
        let updated = match base.remove(UPDATED) {
            Some(Value::String(updated)) => Some(updated),
            _ => None,
        };
        base.retain(|name, _| is_personal(name));
        Some(Self {
            base,
            dates,
            updated,
        })
    }

    pub(super) fn text(&self) -> Vec<u8> {
        let mut all = self.base.clone();
        if !self.dates.is_empty() {
            all.insert(OVERRIDES.into(), self.dates.clone().into());
        }
        if let Some(updated) = &self.updated {
            all.insert(UPDATED.into(), updated.as_str().into());
        }
        Value::from(all).to_string().into_bytes()
    }

    /// Sépare un événement en ce qui est commun et ce qui est à la personne.
    pub(super) fn split(object: &mut Object) -> Self {
        let mut personal = Self {
            base: taken(object),
            ..Self::default()
        };
        if let Some(Value::Object(patches)) = object.get_mut(OVERRIDES) {
            for (key, patch) in patches {
                let own = patch.as_object_mut().map(taken);
                if let Some(own) = own.filter(|own| !own.is_empty()) {
                    personal.dates.insert(key.clone(), own.into());
                }
            }
        }
        personal
    }

    /// Remet ces valeurs dans un événement qui n'en a pas. Une date que `is_date` ne connaît pas
    /// n'est pas ajoutée à la série.
    pub(super) fn join(&self, object: &mut Object, mut is_date: impl FnMut(RecurrenceKey) -> bool) {
        object.extend(self.base.clone());
        for (key, own) in &self.dates {
            let patches = object.get_mut(OVERRIDES).and_then(Value::as_object_mut);
            let patch = patches.and_then(|patches| patches.get_mut(key));
            if let (Some(patch), Some(own)) = (patch, own.as_object()) {
                if let Some(patch) = patch
                    .as_object_mut()
                    .filter(|one| !one.contains_key("excluded"))
                {
                    patch.extend(own.clone());
                }
            } else if RecurrenceKey::from_local(key).is_some_and(&mut is_date) {
                let patches = object.entry(OVERRIDES).or_insert_with(|| json!({}));
                if let Some(patches) = patches.as_object_mut() {
                    patches.insert(key.clone(), own.clone());
                }
            }
        }
        let latest = object.get(UPDATED).and_then(Value::as_str);
        if let Some(own) = self.updated.as_deref().filter(|own| latest < Some(*own)) {
            object.insert(UPDATED.into(), own.into());
        }
    }

    /// Valeurs d'une occurrence, ou d'une date reçue sans sa série, entières.
    pub(super) fn at(&self, key: RecurrenceKey) -> Object {
        let mut own = self.base.clone();
        if let Some(patch) = self.dates.get(&key.local()).and_then(Value::as_object) {
            // Contrôlé avant d'être rangé ; un patch qui ne s'applique plus ne change rien
            let _ = lyxal_dav::json::apply_patch(&mut own, patch, &JsonLimits::default());
        }
        own
    }

    /// Dit ces valeurs entières pour une occurrence.
    pub(super) fn set_at(&mut self, key: RecurrenceKey, own: &Object) {
        let changed = PERSONAL.iter().filter_map(|name| {
            let (base, own) = (self.base.get(*name), own.get(*name));
            let value = own.cloned().unwrap_or(Value::Null);
            (base != own).then(|| ((*name).to_string(), value))
        });
        let patch: Object = changed.collect();
        if patch.is_empty() {
            self.dates.remove(&key.local());
        } else {
            self.dates.insert(key.local(), patch.into());
        }
    }

    /// Valeurs justes, et dans les bornes.
    pub(super) fn check(&self, budget: &mut Budget) -> Result<(), EventError> {
        let count = |name: &str, one: &Object| {
            one.get(name)
                .and_then(Value::as_object)
                .map_or(0, Object::len)
        };
        let check = |one: &Object| {
            let bad = one
                .iter()
                .find(|(name, value)| is_personal(name) && !is_valid(name, value));
            if let Some((name, _)) = bad {
                return Err(EventError::invalid(name));
            }
            if count("keywords", one) > MAX_KEYWORDS {
                return Err(EventError::invalid("keywords"));
            }
            if count("alerts", one) > MAX_ALERTS {
                return Err(EventError::invalid("alerts"));
            }
            Ok(())
        };
        check(&self.base)?;
        if self.dates.len() > MAX_DATES {
            return Err(EventError::invalid(OVERRIDES));
        }
        let mut whole = self.base.clone();
        whole.insert(OVERRIDES.into(), self.dates.clone().into());
        let mut refused = None;
        exceptions(&whole, &JsonLimits::default(), budget, |_, one, _| {
            refused = refused.take().or(check(&one).err());
            Ok(())
        })?;
        match refused {
            Some(refused) => Err(refused),
            None if self.text().len() > MAX_BYTES => Err(EventError::TooLarge),
            None => Ok(()),
        }
    }
}

/// Retire d'un objet, ou d'un patch, ce qui est à la personne.
fn taken(object: &mut Object) -> Object {
    let names: Vec<_> = object
        .keys()
        .filter(|path| is_personal(path))
        .cloned()
        .collect();
    let taken = names
        .into_iter()
        .filter_map(|name| object.remove_entry(&name));
    taken.collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn object(value: Value) -> Object {
        value.as_object().cloned().unwrap()
    }

    fn series() -> Object {
        object(json!({
            "title": "Visite", "color": "red", "updated": "2027-01-01T00:00:00Z",
            "recurrenceOverrides": {
                "2027-01-11T09:00:00": {"title": "Relevé", "alerts/a/action": "email"},
                "2027-01-12T09:00:00": {"color": "blue"},
                "2027-01-13T09:00:00": {"excluded": true}
            }
        }))
    }

    #[test]
    fn what_is_split_joins_again() {
        let mut common = series();
        let personal = Personal::split(&mut common);
        assert_eq!(
            Value::from(common.clone()),
            json!({
                "title": "Visite", "updated": "2027-01-01T00:00:00Z",
                "recurrenceOverrides": {
                    "2027-01-11T09:00:00": {"title": "Relevé"},
                    "2027-01-12T09:00:00": {},
                    "2027-01-13T09:00:00": {"excluded": true}
                }
            })
        );
        let read = Personal::parse(&personal.text()).unwrap();
        assert_eq!(read, personal);
        read.join(&mut common, |_| false);
        assert_eq!(common, series());
    }

    #[test]
    fn a_date_the_series_no_longer_has_stays_out() {
        let mut personal = Personal::default();
        let key = |text: &str| RecurrenceKey::from_local(text).unwrap();
        let blue = object(json!({"color": "blue"}));
        for day in [
            "2027-01-13T09:00:00",
            "2027-01-14T09:00:00",
            "2027-01-15T09:00:00",
        ] {
            personal.set_at(key(day), &blue);
        }
        personal.updated = Some("2027-02-01T00:00:00Z".into());
        let mut seen = series();
        personal.join(&mut seen, |one| one == key("2027-01-14T09:00:00"));
        let dates = seen["recurrenceOverrides"].as_object().unwrap();
        assert_eq!(dates["2027-01-13T09:00:00"], json!({"excluded": true}));
        assert_eq!(dates["2027-01-14T09:00:00"], json!({"color": "blue"}));
        assert!(!dates.contains_key("2027-01-15T09:00:00"));
        assert_eq!(seen["updated"], "2027-02-01T00:00:00Z");
    }

    #[test]
    fn a_date_says_only_what_differs() {
        let mut personal = Personal {
            base: object(json!({"color": "red", "keywords": {"a": true}})),
            ..Personal::default()
        };
        let key = RecurrenceKey::from_local("2027-01-14T09:00:00").unwrap();
        let own = object(json!({"color": "red", "freeBusyStatus": "free"}));
        personal.set_at(key, &own);
        assert_eq!(
            personal.dates["2027-01-14T09:00:00"],
            json!({"keywords": null, "freeBusyStatus": "free"})
        );
        assert_eq!(personal.at(key), own);
        personal.set_at(key, &personal.base.clone());
        assert!(personal.dates.is_empty());
    }

    #[test]
    fn values_are_checked_dates_included() {
        let refused = |base: Value, patch: Value| {
            let personal = Personal {
                base: object(base),
                dates: object(json!({"2027-01-14T09:00:00": patch})),
                updated: None,
            };
            match personal.check(&mut Budget::default()) {
                Ok(()) => None,
                Err(EventError::Invalid { property }) => Some(property),
                Err(_) => Some("trop grand".to_string()),
            }
        };
        let alerts = |count: usize| {
            let alert = |n| (format!("a{n}"), json!({"trigger": {"offset": "-PT5M"}}));
            Value::from((0..count).map(alert).collect::<Object>())
        };
        assert_eq!(
            refused(json!({"alerts": alerts(32)}), json!({"color": "red"})),
            None
        );
        for (base, patch, name) in [
            (json!({"color": 5}), json!({}), "color"),
            (
                json!({"alerts": {"a": {"trigger": {}}}}),
                json!({}),
                "alerts",
            ),
            (json!({"alerts": alerts(33)}), json!({}), "alerts"),
            (
                json!({"alerts": alerts(1)}),
                json!({"alerts/a0/trigger": 1}),
                "alerts",
            ),
            (json!({}), json!({"alerts/a0/trigger": 1}), "alerts"),
            (
                json!({"color": "x".repeat(MAX_BYTES)}),
                json!({}),
                "trop grand",
            ),
        ] {
            assert_eq!(refused(base, patch).as_deref(), Some(name));
        }
    }
}
