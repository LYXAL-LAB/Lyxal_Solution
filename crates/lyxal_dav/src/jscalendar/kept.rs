// SPDX-License-Identifier: AGPL-3.0-only

//! Propriété `iCalendar` (`ICalComponent`) : ce que JSCalendar ne sait pas dire d'un composant.

use super::{jcal, trace::Trace};
use crate::{
    ical::{Calendar, Component, ComponentId, Entry},
    json::{escape_token, jcal_params, JsonLimits, Object},
    text::Param,
};
use serde_json::Value as Json;

pub(super) const ICALENDAR: &str = "iCalendar";
const CONVERTED: &str = "convertedProperties";

/// Chemin d'un élément ou de sa propriété.
pub(super) fn path(tokens: &[&str]) -> String {
    let tokens: Vec<String> = tokens.iter().map(|token| escape_token(token)).collect();
    tokens.join("/")
}

/// Reste d'un composant.
pub(super) struct Kept {
    name: &'static str,
    properties: Vec<Json>,
    components: Vec<Json>,
    converted: Object,
    max_path: usize,
    pub trace: Trace,
}

impl Kept {
    pub fn new(name: &'static str, limits: &JsonLimits) -> Self {
        Self {
            name,
            properties: Vec::new(),
            components: Vec::new(),
            converted: Object::new(),
            max_path: limits.max_path_bytes,
            trace: Trace::default(),
        }
    }

    /// Ligne sans équivalent ; faux si son nom ne peut pas être dit.
    pub fn line(&mut self, entry: &Entry) -> bool {
        let line = jcal::property(entry);
        let said = line.is_some();
        self.properties.extend(line);
        self.trace.extras.extend(entry.line().filter(|_| said));
        said
    }

    /// Composant sans équivalent.
    pub fn component(&mut self, calendar: &Calendar, id: ComponentId, component: &Component) {
        self.components
            .push(jcal::component(calendar, id, component));
        self.trace.components.push(id);
    }

    /// Paramètres d'une ligne convertie que le JSON ne dit pas, `said` mis à part.
    pub fn params(&mut self, path: String, entry: &Entry, said: &[&str]) {
        if rest(entry, said).is_empty() {
            self.converted_line(path, entry);
        } else {
            self.source(path, entry, None, said);
        }
    }

    /// Dit de quelle ligne vient une propriété. Un chemin déjà pris ou trop long laisse la ligne
    /// entière.
    pub fn source(&mut self, path: String, entry: &Entry, kind: Option<&str>, said: &[&str]) {
        if path.len() > self.max_path || self.converted.contains_key(&path) {
            self.line(entry);
            return;
        }
        let origin = origin(entry, kind, rest(entry, said));
        self.converted.insert(path.clone(), origin);
        self.converted_line(path, entry);
    }

    fn converted_line(&mut self, path: String, entry: &Entry) {
        let line = entry.line().map(|line| (path, line));
        self.trace.lines.extend(line);
    }

    /// `ICalComponent` ; `None` s'il ne dit rien, sauf si `always`.
    pub fn finish(self, always: bool) -> (Option<Json>, Trace) {
        let mut out = Object::new();
        if !self.converted.is_empty() {
            out.insert(CONVERTED.into(), self.converted.into());
        }
        for (name, list) in [
            ("properties", self.properties),
            ("components", self.components),
        ] {
            if !list.is_empty() {
                out.insert(name.into(), list.into());
            }
        }
        let kept = (always || !out.is_empty()).then(|| {
            out.insert("@type".into(), "ICalComponent".into());
            out.insert("name".into(), self.name.into());
            out.into()
        });
        (kept, self.trace)
    }
}

/// Ajoute à un objet fini ce que la lecture de la série a gardé.
pub(super) fn add(object: &mut Object, trace: &mut Trace, more: Kept) {
    let (more, found) = more.finish(false);
    trace.lines.extend(found.lines);
    trace.extras.extend(found.extras);
    trace.components.extend(found.components);
    let Some(more) = more else {
        return;
    };
    let Some(Json::Object(kept)) = object.get_mut(ICALENDAR) else {
        object.insert(ICALENDAR.into(), more);
        return;
    };
    let Json::Object(more) = more else { return };
    for (name, value) in more {
        match (kept.get_mut(&name), value) {
            (Some(Json::Array(old)), Json::Array(new)) => old.extend(new),
            (Some(Json::Object(old)), Json::Object(new)) => old.extend(new),
            (Some(_), _) => {}
            (None, value) => {
                kept.insert(name, value);
            }
        }
    }
}

/// Paramètres que rien d'autre ne dit.
pub(super) fn rest(entry: &Entry, said: &[&str]) -> Object {
    let is_said = |param: &&Param| {
        let mut names = ["VALUE", "JSID"].iter().chain(said);
        names.any(|name| param.is(name))
    };
    jcal_params(entry.params().iter().filter(|param| !is_said(param)))
}

fn origin(entry: &Entry, kind: Option<&str>, params: Object) -> Json {
    let mut origin = Object::new();
    origin.insert("@type".into(), "ICalProperty".into());
    let name = entry.name().as_str().to_ascii_lowercase();
    origin.insert("name".into(), name.into());
    if let Some(kind) = kind {
        origin.insert("valueType".into(), kind.into());
    }
    if !params.is_empty() {
        origin.insert("parameters".into(), params.into());
    }
    origin.into()
}
