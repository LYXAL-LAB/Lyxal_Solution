// SPDX-License-Identifier: AGPL-3.0-only

//! `PatchObject` : chemins sans `/` initial, appliqués tous ou aucun.

use super::{limits::check_received, ConvertError, JsonLimit, JsonLimits, Object};
use serde_json::Value;
use std::collections::BTreeSet;

/// Applique un patch : tout ou rien. Sont refusés un chemin illisible, un parent absent, un ajout
/// ou un retrait dans un tableau, et deux chemins dont l'un contient l'autre.
pub fn apply_patch(
    object: &mut Object,
    patch: &Object,
    limits: &JsonLimits,
) -> Result<(), ConvertError> {
    check_received(patch, limits)?;
    if patch.len() > limits.max_patch_paths {
        return Err(ConvertError::TooLarge {
            limit: JsonLimit::PatchPaths,
        });
    }
    let mut paths = Vec::with_capacity(patch.len());
    for (pointer, value) in patch {
        let path = parse_pointer(pointer, limits)
            .ok_or_else(|| ConvertError::invalid(&first_token(pointer)))?;
        paths.push((path, value));
    }
    let rejected = |path: &[String]| {
        ConvertError::invalid(path.first().map(String::as_str).unwrap_or_default())
    };
    // Dans l'ordre des chemins, un chemin précède aussitôt ceux qu'il contient.
    let sorted: BTreeSet<&Vec<String>> = paths.iter().map(|(path, _)| path).collect();
    let overlap = sorted
        .iter()
        .zip(sorted.iter().skip(1))
        .find(|(one, next)| next.starts_with(one));
    if let Some((path, _)) = overlap {
        return Err(rejected(path));
    }
    if sorted.len() != paths.len() {
        return Err(ConvertError::invalid(""));
    }
    if let Some((path, _)) = paths
        .iter()
        .find(|(path, value)| !fits(object, path, value))
    {
        return Err(rejected(path));
    }
    for (path, value) in paths {
        set(object, &path, value);
    }
    Ok(())
}

/// Jetons d'un chemin (RFC 6901), sans `/` initial ; `None` s'il est illisible ou trop long.
pub(crate) fn parse_pointer(pointer: &str, limits: &JsonLimits) -> Option<Vec<String>> {
    if pointer.is_empty() || pointer.len() > limits.max_path_bytes {
        return None;
    }
    let path: Option<Vec<String>> = pointer.split('/').map(unescape_token).collect();
    path.filter(|path| path.len() <= limits.max_depth)
}

/// Premier nom d'un chemin, décodé. Un nom mal écrit est rendu tel quel.
pub(crate) fn first_token(pointer: &str) -> String {
    let token = pointer.split('/').next().unwrap_or_default();
    unescape_token(token).unwrap_or_else(|| token.to_string())
}

fn unescape_token(token: &str) -> Option<String> {
    let mut text = String::with_capacity(token.len());
    let mut chars = token.chars();
    while let Some(c) = chars.next() {
        text.push(match c {
            '~' => match chars.next()? {
                '0' => '~',
                '1' => '/',
                _ => return None,
            },
            c => c,
        });
    }
    Some(text)
}

pub(crate) fn escape_token(token: &str) -> String {
    token.replace('~', "~0").replace('/', "~1")
}

/// Rang d'un tableau : jamais `-`, ni zéro en tête.
fn index(token: &str) -> Option<usize> {
    let canonical = token == "0" || !token.starts_with(['0', '+']);
    token.parse().ok().filter(|_| canonical)
}

fn child<'v>(value: &'v Value, token: &str) -> Option<&'v Value> {
    match value {
        Value::Object(fields) => fields.get(token),
        Value::Array(items) => items.get(index(token)?),
        _ => None,
    }
}

/// Valeur que nomme un chemin.
pub(crate) fn find<'v, T: AsRef<str>>(object: &'v Object, path: &[T]) -> Option<&'v Value> {
    let (first, rest) = path.split_first()?;
    rest.iter()
        .try_fold(object.get(first.as_ref())?, |value, token| {
            child(value, token.as_ref())
        })
}

fn fits(object: &Object, path: &[String], value: &Value) -> bool {
    let Some((last, parents)) = path.split_last() else {
        return false;
    };
    if parents.is_empty() {
        return true;
    }
    match find(object, parents) {
        Some(Value::Object(_)) => true,
        Some(Value::Array(items)) => {
            !value.is_null() && index(last).is_some_and(|place| place < items.len())
        }
        _ => false,
    }
}

/// Pose une valeur, ou retire la propriété si elle est nulle. Sans effet si le parent manque.
pub(crate) fn set<T: AsRef<str>>(object: &mut Object, path: &[T], value: &Value) {
    let Some((last, parents)) = path.split_last() else {
        return;
    };
    let last = last.as_ref();
    let put = |fields: &mut Object| {
        if value.is_null() {
            fields.remove(last);
        } else {
            fields.insert(last.to_string(), value.clone());
        }
    };
    let Some((first, rest)) = parents.split_first() else {
        put(object);
        return;
    };
    let mut target = object.get_mut(first.as_ref());
    for token in rest {
        target = match target {
            Some(Value::Object(fields)) => fields.get_mut(token.as_ref()),
            Some(Value::Array(items)) => index(token.as_ref()).and_then(|at| items.get_mut(at)),
            _ => None,
        };
    }
    match target {
        Some(Value::Object(fields)) => put(fields),
        Some(Value::Array(items)) => {
            if let Some(item) = index(last).and_then(|at| items.get_mut(at)) {
                item.clone_from(value);
            }
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn object(value: Value) -> Object {
        value.as_object().unwrap().clone()
    }

    fn patched(patch: Value) -> Result<Value, ConvertError> {
        let mut card = object(json!({
            "name": {"components": [{"value": "a"}, {"value": "b"}]},
            "phones": {"k": {"number": "1", "a/b": 1, "~": 2}},
            "keywords": {"x": true}
        }));
        let before = card.clone();
        let result = apply_patch(&mut card, &object(patch), &JsonLimits::default());
        if result.is_err() {
            assert_eq!(card, before, "rien n'est appliqué");
        }
        result.map(|()| Value::Object(card))
    }

    #[test]
    fn a_patch_adds_replaces_and_removes() {
        let card = patched(json!({
            "phones/k/number": "2",
            "phones/k/a~1b": null,
            "phones/k/~0": 3,
            "phones/new": {"number": "3"},
            "keywords": null,
            "absent": null,
            "name/components/1/value": "c",
            "name/components/0": {"value": "z"}
        }))
        .unwrap();
        assert_eq!(
            card,
            json!({
                "name": {"components": [{"value": "z"}, {"value": "c"}]},
                "phones": {"k": {"number": "2", "~": 3}, "new": {"number": "3"}}
            })
        );
    }

    #[test]
    fn an_invalid_patch_changes_nothing() {
        for patch in [
            json!({"phones/k/number": "2", "emails/k/address": "x"}),
            json!({"phones": {}, "phones/k": {}}),
            json!({"phones/k": {}, "phones/k/number/x": 1, "phones/k2": {}}),
            json!({"name/components/2": {}}),
            json!({"name/components/-": {}}),
            json!({"name/components/01": {}}),
            json!({"name/components/+1": {}}),
            json!({"name/components/1": null}),
            json!({"phones/k/number/x": 1}),
            json!({"phones/k/~2": 1}),
            json!({"phones/k/~": 1}),
            json!({"": 1}),
            json!({"/phones": {}}),
            json!({"x".repeat(1025): 1}),
        ] {
            assert!(matches!(patched(patch), Err(ConvertError::Invalid(_))));
        }
    }

    #[test]
    fn bounds_are_checked_first() {
        let too_large =
            |patch: Object| match apply_patch(&mut Object::new(), &patch, &JsonLimits::default()) {
                Err(ConvertError::TooLarge { limit }) => limit,
                other => panic!("{other:?}"),
            };
        let mut deep = json!(1);
        for _ in 0..40 {
            deep = json!([deep]);
        }
        assert_eq!(too_large(object(json!({ "a": deep }))), JsonLimit::Depth);
        let many = (0..5_001).map(|n| (n.to_string(), json!(1))).collect();
        assert_eq!(too_large(many), JsonLimit::PatchPaths);
        assert_eq!(
            too_large(object(json!({ "a": vec![0; 200_001] }))),
            JsonLimit::Nodes
        );
        let long = "x".repeat(1024 * 1024 + 1);
        assert_eq!(too_large(object(json!({ "a": long }))), JsonLimit::Bytes);
    }
}
