// SPDX-License-Identifier: AGPL-3.0-only

//! Patch qui fait d'une occurrence de la série celle qu'écrit une exception.

use crate::{
    json::{escape_token, Object},
    Budget,
};
use serde_json::Value as Json;

/// Propriétés qu'un patch ne change pas (§4.3.5) : celles de la série valent pour l'exception.
pub(super) const SERIES_ONLY: [&str; 13] = [
    "@type",
    "method",
    "organizerCalendarAddress",
    "privacy",
    "prodId",
    "recurrenceId",
    "recurrenceIdTimeZone",
    "recurrenceOverrides",
    "recurrenceRule",
    "sentBy",
    "uid",
    "version",
    "excluded",
];

/// Changements d'une partie de l'objet, et leur taille.
struct Changes {
    list: Vec<(String, Json)>,
    size: usize,
}

/// Patch de `base` vers `wanted`. Chaque objet est dit au plus court : ses seuls changements, ou
/// lui-même. Un tableau est toujours entier.
pub(super) fn patch(
    base: &Object,
    wanted: &Object,
    max_path: usize,
    budget: &mut Budget,
) -> Object {
    let mut patch = Object::new();
    let names = base
        .keys()
        .chain(wanted.keys().filter(|name| !base.contains_key(*name)));
    for name in names.filter(|name| !SERIES_ONLY.contains(&name.as_str())) {
        let path = escape_token(name);
        let changes = change(path, base.get(name), wanted.get(name), max_path, budget);
        patch.extend(changes.into_iter().flat_map(|changes| changes.list));
    }
    patch
}

/// Changements d'une valeur ; `None` si un patch ne peut pas les dire.
fn change(
    path: String,
    base: Option<&Json>,
    wanted: Option<&Json>,
    max_path: usize,
    budget: &mut Budget,
) -> Option<Changes> {
    if !budget.spend(1) {
        return None;
    }
    let none = Changes {
        list: Vec::new(),
        size: 0,
    };
    let value = match (base, wanted) {
        (Some(base), Some(wanted)) if base == wanted => return Some(none),
        (_, Some(wanted)) => wanted,
        (Some(_), None) => &Json::Null,
        (None, None) => return Some(none),
    };
    // Une valeur nulle dirait un retrait ; un participant ne change pas d'adresse.
    let removes = value.is_null() && wanted.is_some();
    if removes || path.len() > max_path || is_address(&path) {
        return None;
    }
    let whole = path.len() + size(value);
    if let (Some(Json::Object(base)), Json::Object(wanted)) = (base, value) {
        if let Some(changes) = inside(&path, base, wanted, whole, max_path, budget) {
            return Some(changes);
        }
    }
    Some(Changes {
        size: whole,
        list: vec![(path, value.clone())],
    })
}

/// Changements des propriétés d'un objet ; `None` s'ils sont plus longs que lui.
fn inside(
    path: &str,
    base: &Object,
    wanted: &Object,
    whole: usize,
    max_path: usize,
    budget: &mut Budget,
) -> Option<Changes> {
    let mut all = Changes {
        list: Vec::new(),
        size: 0,
    };
    let names = base
        .keys()
        .chain(wanted.keys().filter(|name| !base.contains_key(*name)));
    for name in names {
        let path = format!("{path}/{}", escape_token(name));
        let changes = change(path, base.get(name), wanted.get(name), max_path, budget)?;
        all.size += changes.size;
        all.list.extend(changes.list);
        if all.size > whole {
            return None;
        }
    }
    Some(all)
}

fn is_address(path: &str) -> bool {
    let mut names = path.split('/');
    let names = (names.next(), names.next(), names.next());
    matches!(
        names,
        (Some("participants"), Some(_), Some("calendarAddress"))
    )
}

/// Taille d'un objet écrit, à peu près.
pub(super) fn size_of(object: &Object) -> usize {
    let fields = object.iter();
    fields
        .map(|(name, value)| name.len() + 4 + size(value))
        .sum::<usize>()
        + 3
}

/// Taille d'une valeur écrite, à peu près.
fn size(value: &Json) -> usize {
    match value {
        Json::Null | Json::Bool(_) | Json::Number(_) => 5,
        Json::String(text) => text.len() + 3,
        Json::Array(items) => items.iter().map(size).sum::<usize>() + 3,
        Json::Object(fields) => size_of(fields),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::json::{apply_patch, JsonLimits};
    use serde_json::json;

    #[track_caller]
    fn check(base: Json, wanted: Json, expected: Json) {
        let (Json::Object(mut base), Json::Object(wanted)) = (base, wanted) else {
            panic!("deux objets")
        };
        let patch = patch(&base, &wanted, 40, &mut Budget::default());
        assert_eq!(Json::from(patch.clone()), expected);
        apply_patch(&mut base, &patch, &JsonLimits::default()).unwrap();
        assert_eq!(base, wanted);
    }

    #[test]
    fn a_patch_says_the_shortest_change() {
        let long = "x".repeat(60);
        check(
            json!({"a": 1, "links": {"k/1": {"href": long, "size": 1}, "b": {"href": "b"}}}),
            json!({"links": {"k/1": {"href": long, "size": 2}}, "n": [1]}),
            json!({"a": null, "links/k~11/size": 2, "links/b": null, "n": [1]}),
        );
        check(
            json!({"links": {"a": 1, "b": 2, "c": 3, "d": 4}}),
            json!({"links": {"e": 5}}),
            json!({"links": {"e": 5}}),
        );
    }

    #[test]
    fn what_a_patch_cannot_say_replaces_its_parent() {
        let long = "x".repeat(60);
        check(
            json!({"participants": {"p": {"calendarAddress": "mailto:a", "name": long}}}),
            json!({"participants": {"p": {"calendarAddress": "mailto:b", "name": long}}}),
            json!({"participants/p": {"calendarAddress": "mailto:b", "name": long}}),
        );
        check(
            json!({"x": {"y": {"z": long}}}),
            json!({"x": {"y": {"z": long, "n": null}}}),
            json!({"x/y": {"z": long, "n": null}}),
        );
        check(
            json!({"x": {long.clone(): 1, "z": long}}),
            json!({"x": {long.clone(): 2, "z": long}}),
            json!({"x": {long.clone(): 2, "z": long}}),
        );
    }
}
