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
    /// Un type parmi plusieurs ; une valeur d'un autre type est permise.
    OneOf(fn(&Value) -> Option<&'static Type>),
    /// Patchs nommés d'un objet de ce type, d'une forme donnée.
    Patches(&'static Type, fn(&Value) -> bool),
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
            Self::OneOf(choose) => match choose(value) {
                Some(kind) => kind.is(value),
                None => value.get("@type").is_some_and(Value::is_string),
            },
            Self::Patches(_, valid) => valid(value),
            Self::Object => value.is_object(),
            Self::Array => value.is_array(),
        }
    }
}

/// Ce que sont les clés d'une valeur : seules celles d'un objet typé nomment ses propriétés. Les
/// autres viennent des données : un mot-clé peut s'appeler `@type`.
#[derive(Clone, Copy)]
pub(crate) enum Shape {
    Object(&'static Type),
    /// Clés libres, ou rangs, d'objets de ce type.
    Many(&'static Type),
    /// Patchs nommés d'un objet de ce type.
    Patches(&'static Type),
    /// Chemins dans un objet de ce type.
    Patch(&'static Type),
    /// Valeur d'une propriété connue ; ses clés, s'il y en a, sont des données.
    Known,
    /// Valeur dont on ne sait rien.
    Unknown,
}

impl Shape {
    /// Forme de la valeur `value` rangée sous cette clé.
    pub fn child(self, key: &str, value: &Value) -> Self {
        match self {
            Self::Object(_) if key == "@type" => Self::Known,
            Self::Object(kind) => match kind.field(key) {
                None => Self::Unknown,
                Some(Kind::Is(kind)) => Self::Object(kind),
                Some(Kind::Map(kind) | Kind::Named(kind) | Kind::List(kind)) => Self::Many(kind),
                Some(Kind::OneOf(choose)) => choose(value).map_or(Self::Unknown, Self::Object),
                Some(Kind::Patches(kind, _)) => Self::Patches(kind),
                Some(_) => Self::Known,
            },
            Self::Many(kind) => Self::Object(kind),
            Self::Patches(kind) => Self::Patch(kind),
            Self::Patch(kind) => {
                let (parents, last) = key.rsplit_once('/').unwrap_or(("", key));
                let parents = parents.split('/').filter(|token| !token.is_empty());
                let parent = parents.fold(Self::Object(kind), |shape, token| {
                    shape.child(token, &Value::Null)
                });
                parent.child(last, value)
            }
            Self::Known | Self::Unknown => self,
        }
    }

    /// Cette clé désigne-t-elle l'une de ces propriétés, ou une valeur rangée dedans ?
    fn is_in(self, key: &str, names: &[&str]) -> bool {
        match self {
            Self::Object(_) => names.contains(&key),
            Self::Patch(kind) => {
                let mut shape = Self::Object(kind);
                key.split('/').any(|token| {
                    let found = shape.is_in(token, names);
                    shape = shape.child(token, &Value::Null);
                    found
                })
            }
            _ => false,
        }
    }

    /// Cette valeur sans les propriétés de ces noms, à aucun niveau.
    pub fn without(self, value: &Value, names: &[&str]) -> Value {
        match value {
            Value::Object(fields) => {
                let kept = fields.iter().filter(|(key, _)| !self.is_in(key, names));
                let kept = kept.map(|(key, value)| {
                    (key.clone(), self.child(key, value).without(value, names))
                });
                kept.collect::<Object>().into()
            }
            Value::Array(items) => {
                let items = items.iter();
                items
                    .map(|item| self.child("", item).without(item, names))
                    .collect()
            }
            other => other.clone(),
        }
    }

    /// Remet dans `wanted` les propriétés de ces noms que `read` a et que [`Self::without`] en a
    /// retirées ; celles que `wanted` a déjà sont gardées. `changed` : même là où le reste diffère.
    pub fn restore(self, read: &Value, wanted: &mut Value, names: &[&str], changed: bool) {
        let whole = changed || self.without(read, names) == *wanted;
        match (read, wanted) {
            (Value::Object(read), Value::Object(wanted)) => {
                for (key, value) in read {
                    if self.is_in(key, names) {
                        if whole {
                            wanted.entry(key).or_insert_with(|| value.clone());
                        }
                    } else if let Some(wanted) = wanted.get_mut(key) {
                        let child = self.child(key, value);
                        child.restore(value, wanted, names, changed);
                    }
                }
            }
            (Value::Array(read), Value::Array(wanted)) if read.len() == wanted.len() => {
                for (value, wanted) in read.iter().zip(wanted) {
                    let child = self.child("", value);
                    child.restore(value, wanted, names, changed);
                }
            }
            _ => {}
        }
    }
}

fn entries(value: &Value, valid: impl Fn(&str, &Value) -> bool) -> bool {
    let entries: Option<&Object> = value.as_object();
    entries.is_some_and(|entries| entries.iter().all(|(key, value)| valid(key, value)))
}
