// SPDX-License-Identifier: AGPL-3.0-only

//! Paramètres d'une ligne en forme jCal ou jCard (RFC 7265 §3.5, RFC 7095 §3.4).

use super::Object;
use crate::text::{is_token, Param};
use serde_json::{json, Value as Json};

/// Paramètres ; ceux de même nom sont réunis. Un nom contraire à la norme n'est pas rendu.
pub(crate) fn jcal_params<'p>(params: impl Iterator<Item = &'p Param>) -> Object {
    let mut out: Object = Object::new();
    for param in params.filter(|param| is_token(param.name())) {
        let values = param
            .values()
            .iter()
            .map(|value| Json::from(value.as_str()));
        add_param(&mut out, param.name(), values);
    }
    out
}

/// Ajoute des valeurs à un paramètre : un texte seul, ou une liste.
fn add_param(params: &mut Object, name: &str, values: impl IntoIterator<Item = Json>) {
    for value in values {
        match params.get_mut(&name.to_ascii_lowercase()) {
            Some(Json::Array(items)) => items.push(value),
            Some(first) => *first = json!([first.take(), value]),
            None => {
                params.insert(name.to_ascii_lowercase(), value);
            }
        }
    }
}
