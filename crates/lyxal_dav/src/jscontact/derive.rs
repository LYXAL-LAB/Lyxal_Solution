// SPDX-License-Identifier: AGPL-3.0-only

//! Nom affiché calculé d'une carte JSContact, écrit dans le `FN` que la vCard exige.

use crate::json::Object;
use serde_json::Value;

/// Composants d'un nom sans ordre : civilité, prénoms, noms, génération, titres.
const ORDER: [&str; 7] = [
    "title",
    "given",
    "given2",
    "surname",
    "surname2",
    "generation",
    "credential",
];

/// Texte tiré du nom composé, sinon de l'organisation, d'un surnom, d'une adresse électronique ou
/// d'un numéro. Vide si la carte n'a rien de tout cela.
pub(super) fn display_name(card: &Object) -> String {
    let components = card.get("name").and_then(Value::as_object).map(composed);
    let sources = [
        ("organizations", "name"),
        ("nicknames", "name"),
        ("emails", "address"),
        ("phones", "number"),
    ];
    let first = || {
        sources.iter().find_map(|(collection, field)| {
            let elements = card.get(*collection)?.as_object()?;
            elements
                .values()
                .find_map(|element| filled(element.get(*field)?))
        })
    };
    components
        .filter(|name| !name.is_empty())
        .or_else(first)
        .unwrap_or_default()
}

fn filled(value: &Value) -> Option<String> {
    let text = value.as_str()?.trim();
    (!text.is_empty()).then(|| text.to_string())
}

fn composed(name: &Object) -> String {
    let items = name.get("components").and_then(Value::as_array);
    let mut items: Vec<(&str, &str)> = items
        .into_iter()
        .flatten()
        .filter_map(|item| Some((item.get("kind")?.as_str()?, item.get("value")?.as_str()?)))
        .collect();
    let ordered = name.get("isOrdered").and_then(Value::as_bool) == Some(true);
    if !ordered {
        items.sort_by_key(|(kind, _)| ORDER.iter().position(|other| other == kind));
    }
    let separator = name.get("defaultSeparator").and_then(Value::as_str);
    let separator = separator.unwrap_or(" ");
    let mut text = String::new();
    let mut separated = true;
    for (kind, value) in items {
        if kind == "separator" {
            text.push_str(value);
            separated = true;
        } else {
            if !separated {
                text.push_str(separator);
            }
            text.push_str(value);
            separated = false;
        }
    }
    text.trim().to_string()
}
