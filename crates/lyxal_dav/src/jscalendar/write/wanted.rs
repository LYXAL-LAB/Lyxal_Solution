// SPDX-License-Identifier: AGPL-3.0-only

//! L'objet lu et l'objet voulu, côte à côte : ce qui change, et les occurrences de chacun.

use super::{
    dates::{DATES, RULE},
    render::Result,
};
use crate::{
    jscalendar::{kept::ICALENDAR, overrides::SERIES_ONLY, validate::EVENT},
    json::{apply_patch, first_token, ConvertError, JsonLimits, Object, Shape},
};
use serde_json::Value as Json;
use std::{borrow::Cow, collections::BTreeSet};

pub(in crate::jscalendar) const OVERRIDES: &str = "recurrenceOverrides";
const START: &str = "start";

/// Propriétés écrites ensemble.
const GROUPS: [&[&str]; 5] = [
    &DATES,
    &["title", "locale"],
    &["description", "descriptionContentType"],
    &["locations", "mainLocationId"],
    &["participants", "organizerCalendarAddress", "sentBy"],
];

/// Collections dont les éléments ont leur propre `iCalendar`.
const DETAILED: [&str; 3] = ["participants", "locations", "alerts"];

/// Propriétés qu'une écriture ne change pas.
const CONSTANT: [&str; 6] = [
    "version",
    "uid",
    "method",
    "prodId",
    "recurrenceId",
    "recurrenceIdTimeZone",
];

pub(in crate::jscalendar) struct Wanted<'w> {
    pub old: &'w Object,
    pub new: Object,
    pub limits: &'w JsonLimits,
}

impl<'w> Wanted<'w> {
    /// `iCalendar` absent veut dire « non touché », pas « à retirer ».
    pub fn new(old: &'w Object, wanted: &Object, limits: &'w JsonLimits) -> Result<Self> {
        let mut new = wanted.clone();
        for name in CONSTANT {
            // Un client peut taire ce que tout événement dit.
            if name == "uid" && !wanted.contains_key(name) {
                return Err(ConvertError::invalid(name));
            }
            match (old.get(name), wanted.get(name)) {
                (Some(old), None) => {
                    new.insert(name.into(), old.clone());
                }
                (old, wanted) if old != wanted => return Err(ConvertError::unwritable(name)),
                _ => {}
            }
        }
        restore(old, &mut new);
        let named = |(name, value): (&String, &Json)| {
            let valid = match name.as_str() {
                "@type" => value == EVENT.name,
                _ => old.get(name) == Some(value) || EVENT.accepts(name, value),
            };
            if valid {
                Ok(())
            } else {
                Err(ConvertError::invalid(name))
            }
        };
        new.iter().try_for_each(named)?;
        // Un vide ne dit rien.
        new.retain(|name, value| {
            let is_same = old.get(name) == Some(value);
            is_same || EVENT.field(name).is_none() || !crate::json::is_empty(value)
        });
        Ok(Self { old, new, limits })
    }

    /// Propriétés à réécrire, avec celles qui s'écrivent avec elles.
    pub fn changed(&self) -> BTreeSet<String> {
        let names = self.old.keys().chain(self.new.keys());
        let names = names.filter(|name| self.old.get(*name) != self.new.get(*name));
        let mut found: BTreeSet<String> = names.cloned().collect();
        if found.remove(ICALENDAR) {
            found.extend(changed_hints(
                self.old.get(ICALENDAR),
                self.new.get(ICALENDAR),
            ));
        }
        for name in [RULE, OVERRIDES, "privacy", "@type"] {
            found.remove(name);
        }
        group(&mut found);
        found
    }

    pub fn patches(object: &Object) -> impl Iterator<Item = (&String, &Object)> {
        let patches = object.get(OVERRIDES).and_then(Json::as_object);
        let patches = patches.into_iter().flatten();
        patches.filter_map(|(key, patch)| Some((key, patch.as_object()?)))
    }

    pub fn patch<'o>(object: &'o Object, key: &str) -> Option<&'o Object> {
        object.get(OVERRIDES)?.get(key)?.as_object()
    }

    /// Ce qui change d'une exception : ce qui change de la série, et ce que son patch dit
    /// autrement.
    pub fn changed_in(
        &self,
        names: &BTreeSet<String>,
        old: Option<&Object>,
        new: &Object,
    ) -> BTreeSet<String> {
        let empty = Object::new();
        let old = old.unwrap_or(&empty);
        if old == new {
            return names.clone();
        }
        let paths = old.keys().chain(new.keys());
        let paths = paths.filter(|path| old.get(*path) != new.get(*path));
        let mut found: BTreeSet<String> = paths.map(|path| first_token(path)).collect();
        if found.remove(ICALENDAR) {
            let hints = [old, new].map(|patch| {
                let hints = patch
                    .iter()
                    .filter(|(path, _)| first_token(path) == ICALENDAR);
                hints.flat_map(|(path, value)| patched_hints(path, value))
            });
            found.extend(hints.into_iter().flatten());
        }
        found.extend(names.iter().cloned());
        group(&mut found);
        found
    }

    /// Occurrences actuelle et voulue d'une exception, réduites à ces propriétés.
    pub fn occurrences(
        &self,
        key: &str,
        names: &BTreeSet<String>,
        old: Option<&Object>,
        new: &Object,
    ) -> Result<(Object, Object)> {
        let mut before = restricted(self.old, names);
        occurrence(
            &mut before,
            key,
            old.map(|patch| part(patch, names)),
            self.limits,
        )?;
        let mut after = restricted(&self.new, names);
        occurrence(&mut after, key, Some(part(new, names)), self.limits)?;
        if old.is_some_and(mentions) && !mentions(new) {
            restore_all(&before, &mut after);
        }
        Ok((before, after))
    }

    /// Un patch qui change doit pouvoir s'appliquer, et laisser une occurrence valable.
    pub fn check_patches(&self) -> Result<()> {
        for (key, patch) in Self::patches(&self.new) {
            if Self::patch(self.old, key) == Some(patch) || patch.contains_key("excluded") {
                continue;
            }
            let names: BTreeSet<String> = patch.keys().map(|path| first_token(path)).collect();
            if SERIES_ONLY.iter().any(|name| names.contains(*name)) {
                return Err(ConvertError::invalid(OVERRIDES));
            }
            let mut one = restricted(&self.new, &names);
            occurrence(&mut one, key, Some(Cow::Borrowed(patch)), self.limits)?;
            for name in names {
                let valid = one
                    .get(&name)
                    .is_none_or(|value| EVENT.accepts(&name, value));
                if !valid {
                    return Err(ConvertError::invalid(&name));
                }
            }
        }
        Ok(())
    }
}

/// Fait d'une série l'une de ses dates.
pub(in crate::jscalendar) fn occurrence(
    object: &mut Object,
    key: &str,
    patch: Option<Cow<'_, Object>>,
    limits: &JsonLimits,
) -> Result<()> {
    object.remove(RULE);
    object.remove(OVERRIDES);
    object.insert(START.into(), key.into());
    match patch {
        Some(patch) => apply_patch(object, &patch, limits),
        None => Ok(()),
    }
}

/// Ces propriétés d'un objet, et `iCalendar`.
pub(super) fn restricted(object: &Object, names: &BTreeSet<String>) -> Object {
    let names = names.iter().map(String::as_str).chain([ICALENDAR]);
    let fields = names.filter_map(|name| Some((name.to_string(), object.get(name)?.clone())));
    fields.collect()
}

/// Ce que dit un patch de ces propriétés.
fn part<'p>(patch: &'p Object, names: &BTreeSet<String>) -> Cow<'p, Object> {
    let is_part = |path: &String| {
        let name = first_token(path);
        name == ICALENDAR || names.contains(&name)
    };
    if patch.keys().all(is_part) {
        return Cow::Borrowed(patch);
    }
    let fields = patch.iter().filter(|(path, _)| is_part(path));
    Cow::Owned(
        fields
            .map(|(path, value)| (path.clone(), value.clone()))
            .collect(),
    )
}

/// Ajoute les propriétés qui s'écrivent avec celles-ci.
pub(super) fn group(names: &mut BTreeSet<String>) {
    for group in GROUPS {
        if group.iter().any(|name| names.contains(*name)) {
            names.extend(group.iter().map(|name| (*name).to_string()));
        }
    }
}

/// Origines d'un `iCalendar`.
pub(super) fn hints(kept: Option<&Json>) -> Option<&Object> {
    kept?.get("convertedProperties")?.as_object()
}

/// Propriétés dont la ligne d'origine est décrite autrement.
fn changed_hints(old: Option<&Json>, new: Option<&Json>) -> Vec<String> {
    let (old, new) = (hints(old), hints(new));
    if old == new {
        return Vec::new();
    }
    let get = |hints: Option<&Object>, path: &str| hints.and_then(|all| all.get(path).cloned());
    let paths = old.into_iter().chain(new).flat_map(Object::keys);
    let paths = paths.filter(|path| get(old, path) != get(new, path));
    paths.map(|path| first_token(path)).collect()
}

/// Propriétés dont parle un chemin de patch sous `iCalendar`.
fn patched_hints(path: &str, value: &Json) -> Vec<String> {
    let tokens: Vec<&str> = path.split('/').collect();
    let named = |hints: &Json| -> Vec<String> {
        let hints = hints.as_object().into_iter().flat_map(Object::keys);
        hints.map(|path| first_token(path)).collect()
    };
    match tokens.as_slice() {
        [_, "convertedProperties", hint, ..] => {
            // Un chemin dans un chemin : décodé deux fois.
            vec![first_token(&first_token(hint))]
        }
        [_, "convertedProperties"] => named(value),
        [_] => value
            .get("convertedProperties")
            .map(named)
            .unwrap_or_default(),
        _ => Vec::new(),
    }
}

/// Patch sans ce qui décrit le texte iCalendar.
fn public(patch: &Object) -> Json {
    let patch = Json::Object(patch.clone());
    let shape = Shape::Patches(&EVENT).child("", &patch);
    shape.without(&patch, &[ICALENDAR])
}

/// Ce patch parle-t-il du texte iCalendar ?
fn mentions(patch: &Object) -> bool {
    public(patch).as_object() != Some(patch)
}

/// Recopie les `iCalendar` que l'objet voulu ne dit pas.
fn restore(old: &Object, new: &mut Object) {
    copy(old, new, false);
    let Some(Json::Object(patches)) = new.get_mut(OVERRIDES) else {
        return;
    };
    for (key, patch) in patches {
        let known = Wanted::patch(old, key);
        if let Some(known) = known.filter(|known| Some(*known) != patch.as_object()) {
            if public(known) == *patch {
                *patch = known.clone().into();
            }
        }
    }
}

/// Recopie les `iCalendar` qu'une occurrence voulue ne dit pas.
pub(in crate::jscalendar) fn restore_occurrence(old: &Object, new: &mut Object) {
    copy(old, new, false);
}

/// Recopie tous les `iCalendar`.
fn restore_all(old: &Object, new: &mut Object) {
    copy(old, new, true);
}

fn copy(old: &Object, new: &mut Object, all: bool) {
    let put = |old: &Object, new: &mut Object| match old.get(ICALENDAR) {
        Some(kept) if all || !new.contains_key(ICALENDAR) => {
            new.insert(ICALENDAR.into(), kept.clone());
        }
        None if all => {
            new.remove(ICALENDAR);
        }
        _ => {}
    };
    put(old, new);
    for name in DETAILED {
        let Some(Json::Object(elements)) = new.get_mut(name) else {
            continue;
        };
        for (key, element) in elements {
            let known = old.get(name).and_then(|known| known.get(key));
            if let (Some(Json::Object(known)), Json::Object(element)) = (known, element) {
                put(known, element);
            }
        }
    }
}

/// Lignes et composants gardés, à tous les niveaux : `(élément, iCalendar)`.
pub(super) fn all_kept(object: &Object) -> Vec<(String, &Object)> {
    let mut found = Vec::new();
    let own = object.get(ICALENDAR).and_then(Json::as_object);
    found.extend(own.map(|kept| (String::new(), kept)));
    for name in DETAILED {
        let elements = object.get(name).and_then(Json::as_object);
        for (key, element) in elements.into_iter().flatten() {
            let kept = element.get(ICALENDAR).and_then(Json::as_object);
            found.extend(kept.map(|kept| (format!("{name}/{key}"), kept)));
        }
    }
    found
}
