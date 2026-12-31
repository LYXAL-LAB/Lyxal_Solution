// SPDX-License-Identifier: AGPL-3.0-only

//! Objet en construction : un événement, un lieu, un participant ou une alarme.

use super::{
    kept::{path, Kept, ICALENDAR},
    trace::Trace,
};
use crate::{
    ical::{Component, Entry, Property, Value},
    json::{is_id, JsonLimits, Object},
    text::unescape_text,
};
use serde_json::Value as Json;
use std::collections::HashMap;

pub(super) struct Draft {
    pub object: Object,
    pub kept: Kept,
    /// Prochain rang d'une clé déjà prise.
    ranks: HashMap<(&'static str, String), u32>,
}

impl Draft {
    /// Objet de ce type, tiré d'un composant de ce nom.
    pub fn new(kind: &str, component: &'static str, limits: &JsonLimits) -> Self {
        let mut object = Object::new();
        object.insert("@type".into(), kind.into());
        Self {
            object,
            kept: Kept::new(component, limits),
            ranks: HashMap::new(),
        }
    }

    pub fn put(&mut self, name: &str, value: impl Into<Json>) {
        self.object.insert(name.into(), value.into());
    }

    /// Clé libre d'une collection : celle demandée si elle est un identifiant, sinon `derived`,
    /// avec un rang si elle est prise.
    pub fn key(
        &mut self,
        collection: &'static str,
        wanted: Option<&str>,
        derived: String,
    ) -> String {
        let taken = self.object.get(collection).and_then(Json::as_object);
        let is_free = |key: &str| taken.is_none_or(|taken| !taken.contains_key(key));
        if let Some(key) = wanted.filter(|key| is_id(key) && is_free(key)) {
            return key.into();
        }
        if is_free(&derived) {
            if wanted.is_some() {
                self.loose(collection, &derived);
            }
            return derived;
        }
        let rank = self.ranks.entry((collection, derived.clone())).or_insert(1);
        let key = loop {
            *rank += 1;
            let key = format!("{derived}-{rank}");
            if is_free(&key) {
                break key;
            }
        };
        self.loose(collection, &key);
        key
    }

    fn loose(&mut self, collection: &str, key: &str) {
        self.kept.trace.loose.push(path(&[collection, key]));
    }

    /// Élément tiré d'un composant.
    pub fn child(&mut self, collection: &str, key: &str, (value, trace): (Object, Trace)) {
        let place = path(&[collection, key]);
        self.kept.trace.children.insert(place, trace);
        self.insert(collection, key, value);
    }

    /// Collection, créée au besoin.
    pub fn collection(&mut self, name: &str) -> Option<&mut Object> {
        let collection = self
            .object
            .entry(name)
            .or_insert_with(|| Object::new().into());
        collection.as_object_mut()
    }

    pub fn insert(&mut self, collection: &str, key: &str, value: impl Into<Json>) {
        if let Some(collection) = self.collection(collection) {
            collection.insert(key.into(), value.into());
        }
    }

    /// Objet fini ; `always` : dit de quel composant il vient, même si rien n'en est gardé.
    pub fn finish(self, always: bool) -> (Object, Trace) {
        let mut object = self.object;
        let (kept, trace) = self.kept.finish(always);
        if let Some(kept) = kept {
            object.insert(ICALENDAR.into(), kept);
        }
        (object, trace)
    }
}

/// Texte d'une ligne, même si son nom est inconnu de la lecture.
pub(super) fn text(entry: &Entry) -> Option<String> {
    match entry.values().first()? {
        Value::Text(text) | Value::Uri(text) => Some(text.clone()),
        Value::Raw(text) if matches!(entry.name(), Property::Other(_)) => Some(unescape_text(text)),
        _ => None,
    }
}

/// Texte non vide.
pub(super) fn filled(entry: &Entry) -> Option<String> {
    text(entry).filter(|text| !text.trim().is_empty())
}

/// Un nom que la lecture ne connaît pas.
pub(super) fn is(entry: &Entry, name: &str) -> bool {
    matches!(entry.name(), Property::Other(other) if other.eq_ignore_ascii_case(name))
}

/// Première ligne d'un tel nom.
pub(super) fn find<'c>(component: &'c Component, name: &str) -> Option<&'c Entry> {
    component.entries().iter().find(|entry| is(entry, name))
}

/// Paramètre `TRUE` ou `FALSE` ; `None` pour toute autre valeur.
pub(super) fn flag(entry: &Entry, name: &str) -> Option<bool> {
    let value = entry.param(name)?.trim();
    [("TRUE", true), ("FALSE", false)]
        .into_iter()
        .find(|(text, _)| value.eq_ignore_ascii_case(text))
        .map(|(_, flag)| flag)
}

/// Ligne calculée d'une autre (`DERIVED=TRUE`, RFC 9073 §5.3).
pub(super) fn is_derived(entry: &Entry) -> bool {
    flag(entry, "DERIVED") == Some(true)
}

/// Ensemble JSON ; `None` s'il est vide.
pub(super) fn set(keys: impl IntoIterator<Item = String>) -> Option<Json> {
    let keys = keys.into_iter().filter(|key| !key.trim().is_empty());
    let set: Object = keys.map(|key| (key, Json::Bool(true))).collect();
    (!set.is_empty()).then(|| set.into())
}

/// Toutes les valeurs des paramètres de ce nom.
pub(super) fn values<'e>(entry: &'e Entry, name: &'e str) -> impl Iterator<Item = &'e str> {
    let params = entry.params().iter().filter(move |param| param.is(name));
    params.flat_map(|param| param.values().iter().map(String::as_str))
}
