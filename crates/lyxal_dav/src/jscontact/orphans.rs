// SPDX-License-Identifier: AGPL-3.0-only

//! Traductions qu'une modification laisse sans objet.

use crate::json::{find, parse_pointer, JsonLimits, Object};
use serde_json::Value;
use std::collections::HashSet;

const NAME: &str = "localizations";

/// Retire de `wanted` les traductions que `old` avait déjà et dont la modification retire ou
/// remplace ce qu'elles traduisent. Une traduction que le client écrit lui-même n'est pas touchée :
/// sans parent, elle est refusée ensuite.
pub(super) fn remove(old: &Object, wanted: &mut Object, limits: &JsonLimits) {
    let Some(before) = old.get(NAME).and_then(Value::as_object) else {
        return;
    };
    if !wanted.get(NAME).is_some_and(Value::is_object) {
        return;
    }
    let Some(Value::Object(mut languages)) = wanted.remove(NAME) else {
        return;
    };
    languages.retain(|language, patch| {
        let known = before.get(language).and_then(Value::as_object);
        let (Some(patch), Some(known)) = (patch.as_object_mut(), known) else {
            return true;
        };
        let was_empty = patch.is_empty();
        remove_from(patch, known, (old, wanted), limits);
        was_empty || !patch.is_empty()
    });
    if !languages.is_empty() || before.is_empty() {
        wanted.insert(NAME.into(), languages.into());
    }
}

fn remove_from(
    patch: &mut Object,
    known: &Object,
    (old, wanted): (&Object, &Object),
    limits: &JsonLimits,
) {
    // Éléments dont une prononciation est retirée.
    let mut unspoken: HashSet<String> = HashSet::new();
    patch.retain(|path, value| {
        let lost = known.get(path) == Some(value)
            && parse_pointer(path, limits).is_some_and(|path| is_orphan(old, wanted, &path));
        if let (true, Some((element, _))) = (lost, path.split_once("/components/")) {
            unspoken.insert(element.to_string());
        }
        !lost
    });
    // Le système d'écriture d'une prononciation ne dit rien sans elle.
    for element in unspoken {
        let left = format!("{element}/components");
        if patch.keys().any(|path| path.starts_with(&left)) {
            continue;
        }
        for name in ["phoneticSystem", "phoneticScript"] {
            let path = format!("{element}/{name}");
            if patch.get(&path) == known.get(&path) {
                patch.remove(&path);
            }
        }
    }
}

/// Vrai si un parent de ce chemin n'est plus là, ou si un composant désigné par son rang est devenu
/// un autre.
fn is_orphan(old: &Object, wanted: &Object, path: &[String]) -> bool {
    (1..path.len()).any(|length| {
        let Some(parent) = path.get(..length) else {
            return false;
        };
        let Some(before) = find(old, parent) else {
            return false;
        };
        let Some(after) = find(wanted, parent) else {
            return true;
        };
        let holder = parent
            .split_last()
            .and_then(|(_, holder)| find(old, holder));
        let is_ranked = holder.is_some_and(Value::is_array);
        is_ranked
            && ["kind", "value"]
                .iter()
                .any(|name| before.get(name) != after.get(name))
    })
}
