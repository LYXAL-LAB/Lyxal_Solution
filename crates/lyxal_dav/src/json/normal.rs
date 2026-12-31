// SPDX-License-Identifier: AGPL-3.0-only

//! Forme comparable d'une valeur : même sens, quelle que soit l'écriture.

use super::Shape;
use crate::vcard::Binary;
use serde_json::{Map, Value};
use std::borrow::Cow;

pub(crate) fn is_empty(value: &Value) -> bool {
    match value {
        Value::Object(fields) => fields.is_empty(),
        Value::Array(items) => items.is_empty(),
        _ => false,
    }
}

pub(crate) fn is_unknown(shape: Shape) -> bool {
    matches!(shape, Shape::Unknown)
}

/// Retire `@type` et les vides ; sauts de ligne et adresses `data:` dans leur seule forme écrite.
/// Une valeur inconnue reste telle quelle : le texte la porte en JSON.
pub(crate) fn clean(shape: Shape, value: &Value) -> Value {
    let is_object = matches!(shape, Shape::Object(_));
    match value {
        value if is_unknown(shape) => value.clone(),
        Value::Object(fields) => {
            let mut out = Map::new();
            for (name, value) in fields {
                if is_object && name == "@type" {
                    continue;
                }
                let child = shape.child(name, value);
                let value = match value {
                    Value::String(uri) if is_object && is_address(name) && uri.len() > 5 => {
                        let binary = Binary::from_data_uri(uri);
                        binary.map_or_else(|| clean(child, value), |b| b.to_data_uri().into())
                    }
                    _ => clean(child, value),
                };
                if !is_empty(&value) || is_unknown(child) {
                    out.insert(name.clone(), value);
                }
            }
            Value::Object(out)
        }
        Value::Array(items) => {
            let items = items.iter();
            items
                .map(|item| clean(shape.child("", item), item))
                .collect()
        }
        Value::String(text) => match line_feeds(text) {
            Cow::Borrowed(_) => value.clone(),
            Cow::Owned(text) => text.into(),
        },
        other => other.clone(),
    }
}

/// `CRLF` et `CR` en `LF`, seuls sauts de ligne que le texte sait porter.
fn line_feeds(text: &str) -> Cow<'_, str> {
    if text.contains('\r') {
        Cow::Owned(text.replace("\r\n", "\n").replace('\r', "\n"))
    } else {
        Cow::Borrowed(text)
    }
}

fn is_address(name: &str) -> bool {
    ["uri", "href"].contains(&name)
}
