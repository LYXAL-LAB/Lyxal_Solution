// SPDX-License-Identifier: AGPL-3.0-only

//! Types des objets JSContact et JSCalendar : ce que doit être la valeur d'une propriété connue.
//! Une propriété inconnue est permise.

use super::{is_id, Object};
use serde_json::Value;

/// Ce que doit être une valeur.
pub(crate) enum Kind {
    Text,
    /// Texte d'une forme donnée.
    Matches(fn(&str) -> bool),
    /// Entier positif ou nul.
    Number,
    /// Entier entre deux bornes comprises.
    Between(i64, i64),
    Flag,
    /// Clés de valeur `true`.
    Set,
    /// Textes nommés.
    Texts,
    Is(&'static Type),
    Map(&'static Type),
    /// Clés libres.
    Named(&'static Type),
    List(&'static Type),
    /// Plusieurs types possibles.
    Custom(fn(&Value) -> bool),
    Object,
    Array,
}

/// Type d'objet.
pub(crate) struct Type {
    pub name: &'static str,
    pub mandatory: &'static [&'static str],
    pub fields: &'static [(&'static str, Kind)],
}

/// Déclare des types.
macro_rules! types {
    ($($(#[$meta:meta])* $id:ident = $name:literal [$($mandatory:literal),*] { $($field:literal: $kind:expr),* $(,)? })*) => {
        $($(#[$meta])* pub(super) static $id: $crate::json::Type = $crate::json::Type {
            name: $name,
            mandatory: &[$($mandatory),*],
            fields: &[$(($field, $kind)),*],
        };)*
    };
}
pub(crate) use types;

impl Type {
    pub fn field(&self, name: &str) -> Option<&'static Kind> {
        let field = self.fields.iter().find(|(field, _)| *field == name);
        field.map(|(_, kind)| kind)
    }

    /// Vrai si cette propriété peut avoir cette valeur.
    pub fn accepts(&self, name: &str, value: &Value) -> bool {
        match self.field(name) {
            Some(kind) => kind.accepts(value),
            // Rien ne dit ce que serait une propriété inconnue nulle.
            None => !value.is_null(),
        }
    }

    /// Vrai si cette valeur est un objet de ce type.
    pub fn is(&self, value: &Value) -> bool {
        let Some(object) = value.as_object() else {
            return false;
        };
        let named = object.get("@type").is_none_or(|name| name == self.name);
        named
            && self.mandatory.iter().all(|name| object.contains_key(*name))
            && object
                .iter()
                .filter(|(name, _)| *name != "@type")
                .all(|(name, value)| self.accepts(name, value))
    }
}

impl Kind {
    fn accepts(&self, value: &Value) -> bool {
        match self {
            Self::Text => value.is_string(),
            Self::Matches(valid) => value.as_str().is_some_and(valid),
            Self::Number => value.is_u64(),
            Self::Between(min, max) => value.as_i64().is_some_and(|n| (*min..=*max).contains(&n)),
            Self::Flag => value.is_boolean(),
            Self::Set => entries(value, |_, value| *value == Value::Bool(true)),
            Self::Texts => entries(value, |_, value| value.is_string()),
            Self::Is(kind) => kind.is(value),
            Self::Map(kind) => entries(value, |key, value| is_id(key) && kind.is(value)),
            Self::Named(kind) => entries(value, |_, value| kind.is(value)),
            Self::List(kind) => value
                .as_array()
                .is_some_and(|items| items.iter().all(|item| kind.is(item))),
            Self::Custom(valid) => valid(value),
            Self::Object => value.is_object(),
            Self::Array => value.is_array(),
        }
    }
}

fn entries(value: &Value, valid: impl Fn(&str, &Value) -> bool) -> bool {
    let entries: Option<&Object> = value.as_object();
    entries.is_some_and(|entries| entries.iter().all(|(key, value)| valid(key, value)))
}
