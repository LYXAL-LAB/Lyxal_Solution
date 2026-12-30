// SPDX-License-Identifier: AGPL-3.0-only

//! Égalité de deux cartes JSContact : même sens, quelle que soit l'écriture. Défauts, `@type`
//! facultatif, objets vides et ordre de composants non ordonnés ne comptent pas.

use super::{
    components::{rank, Layout},
    spec::SPECS,
};
use crate::{
    json::{escape_token, Object},
    vcard::Binary,
};
use serde_json::{Map, Value};
use std::borrow::Cow;

/// Forme comparable d'une carte.
pub(super) fn normal(card: &Object) -> Object {
    let mut out = Map::new();
    for (name, value) in card {
        let default = match name.as_str() {
            "@type" | "version" => true,
            "kind" => value == "individual",
            _ => false,
        };
        if default {
            continue;
        }
        let value = match name.as_str() {
            "name" => component_owner(Layout::Name, value),
            "vCardProps" => sorted(value),
            // Un élément vide existe encore : `relatedTo` nomme une carte sans dire le lien.
            _ if is_collection(name) => elements(name, value),
            _ => clean(value),
        };
        if !is_empty(&value) {
            out.insert(name.clone(), value);
        }
    }
    out
}

/// Même sens.
pub(super) fn same(one: &Value, other: &Value) -> bool {
    one == other || clean(one) == clean(other)
}

fn is_collection(name: &str) -> bool {
    SPECS.iter().any(|spec| spec.collection == name)
}

fn elements(collection: &str, value: &Value) -> Value {
    let Some(elements) = value.as_object() else {
        return clean(value);
    };
    let elements = elements.iter().map(|(key, element)| {
        let mut element = match collection {
            "addresses" => component_owner(Layout::Address, element),
            _ => clean(element),
        };
        if let Some(fields) = element.as_object_mut() {
            if collection == "titles" && fields.get("kind").is_some_and(|kind| kind == "title") {
                fields.remove("kind");
            }
            if let Some(Value::Object(date)) = fields.get_mut("date") {
                if date
                    .get("calendarScale")
                    .is_some_and(|scale| scale == "gregorian")
                {
                    date.remove("calendarScale");
                }
            }
            if fields
                .get("vCardName")
                .is_some_and(|name| name == "socialprofile")
            {
                fields.remove("vCardName");
            }
        }
        (key.clone(), element)
    });
    Value::Object(elements.collect())
}

/// Nom ou adresse : des composants non ordonnés sont comparés dans l'ordre de leurs sortes.
fn component_owner(layout: Layout, value: &Value) -> Value {
    let mut value = clean(value);
    if let Some(fields) = value.as_object_mut() {
        if fields.get("isOrdered") == Some(&Value::Bool(false)) {
            fields.remove("isOrdered");
        }
        if !fields.contains_key("isOrdered") {
            if let Some(Value::Array(items)) = fields.get_mut("components") {
                items.sort_by_key(|item| {
                    rank(
                        layout,
                        item.get("kind").and_then(Value::as_str).unwrap_or(""),
                    )
                });
            }
        }
    }
    value
}

/// L'ordre des lignes sans équivalent ne compte pas.
fn sorted(lines: &Value) -> Value {
    let mut lines = lines.clone();
    if let Some(lines) = lines.as_array_mut() {
        lines.sort_by_cached_key(Value::to_string);
    }
    lines
}

fn is_empty(value: &Value) -> bool {
    match value {
        Value::Object(fields) => fields.is_empty(),
        Value::Array(items) => items.is_empty(),
        _ => false,
    }
}

/// Retire `@type` et les vides ; sauts de ligne et adresses `data:` dans leur seule forme écrite.
fn clean(value: &Value) -> Value {
    match value {
        Value::Object(fields) => {
            let mut out = Map::new();
            for (name, value) in fields {
                if name == "@type" {
                    continue;
                }
                let value = match (name.as_str(), value) {
                    ("uri", Value::String(uri)) if uri.len() > 5 => {
                        let binary = Binary::from_data_uri(uri);
                        binary.map_or_else(|| clean(value), |b| b.to_data_uri().into())
                    }
                    _ => clean(value),
                };
                if !is_empty(&value) {
                    out.insert(name.clone(), value);
                }
            }
            Value::Object(out)
        }
        Value::Array(items) => items.iter().map(clean).collect(),
        Value::String(text) => match line_feeds(text) {
            Cow::Borrowed(_) => value.clone(),
            Cow::Owned(text) => text.into(),
        },
        other => other.clone(),
    }
}

/// `CRLF` et `CR` en `LF`, seuls sauts de ligne que le texte sait porter.
pub(super) fn line_feeds(text: &str) -> Cow<'_, str> {
    if text.contains('\r') {
        Cow::Owned(text.replace("\r\n", "\n").replace('\r', "\n"))
    } else {
        Cow::Borrowed(text)
    }
}

/// Ce que `wanted` a de plus que `read` : chemin et valeur, telle que reçue. Une erreur nomme la
/// propriété dont le texte dit autre chose.
pub(super) fn additions(wanted: &Object, read: &Object) -> Result<Vec<(String, Value)>, String> {
    let mut found = Vec::new();
    let (cleaned, read) = (normal(wanted), normal(read));
    if let Some((name, _)) = read.iter().find(|(name, _)| !cleaned.contains_key(*name)) {
        return Err(name.clone());
    }
    for (name, value) in &cleaned {
        let raw = wanted.get(name).unwrap_or(value);
        extra(name, value, raw, read.get(name), &mut found).ok_or_else(|| name.clone())?;
    }
    Ok(found)
}

/// `None` si les deux valeurs ne s'accordent pas.
fn extra(
    path: &str,
    wanted: &Value,
    raw: &Value,
    read: Option<&Value>,
    found: &mut Vec<(String, Value)>,
) -> Option<()> {
    let Some(read) = read else {
        // Ces propriétés décrivent des lignes : elles ne se rangent pas à côté d'elles.
        let name = path.rsplit('/').next().unwrap_or_default();
        let about_lines = ["vCardProps", "vCardParams", "vCardName", "uid"].contains(&name);
        if about_lines || raw.is_null() {
            return None;
        }
        found.push((path.to_string(), raw.clone()));
        return Some(());
    };
    if wanted == read {
        return Some(());
    }
    let (wanted, raw, read) = (wanted.as_object()?, raw.as_object()?, read.as_object()?);
    if read.keys().any(|name| !wanted.contains_key(name)) {
        return None;
    }
    for (name, value) in wanted {
        let path = format!("{path}/{}", escape_token(name));
        extra(&path, value, raw.get(name)?, read.get(name), found)?;
    }
    Some(())
}
