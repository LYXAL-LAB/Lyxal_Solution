// SPDX-License-Identifier: AGPL-3.0-only

//! Lieux : `LOCATION`, `GEO` et composants `VLOCATION` (RFC 9073).

use super::{
    draft::{filled, find, is, is_derived, set, text, Draft},
    extensions,
    kept::path,
    links::link,
    read::Reader,
    trace::Trace,
    validate::LOCATION,
};
use crate::{
    ical::{Component, ComponentId, ComponentKind, Entry, Property, Value},
    json::{derived_id, is_id, Object},
};
use serde_json::Value as Json;

const LOCATIONS: &str = "locations";
const MAIN: &str = "mainLocationId";

/// Lit les lieux d'un événement.
pub(super) fn read<'c>(
    reader: &mut Reader<'c, '_>,
    draft: &mut Draft,
    id: ComponentId,
    component: &'c Component,
) {
    let calendar = reader.context.calendar;
    let children = calendar.children(id);
    let children: Vec<_> = children
        .filter(|(_, child)| *child.kind() == ComponentKind::VLocation)
        .collect();
    let detailed = !children.is_empty();
    // Une ligne calculée des composants ne dit rien de plus qu'eux.
    let ignored = |entry: &Entry| detailed && is_derived(entry);

    let mut positions = component
        .entries_named(&Property::Geo)
        .filter(|entry| !ignored(entry));
    let mut position = positions.next();
    positions.for_each(|entry| {
        draft.kept.line(entry);
    });
    let mut main_name = None;
    for entry in component.entries_named(&Property::Location) {
        let Some(name) = text(entry) else {
            draft.kept.line(entry);
            continue;
        };
        if ignored(entry) {
            main_name = main_name.or(Some(name));
            continue;
        }
        if name.trim().is_empty() {
            continue;
        }
        let mut place = object();
        place.insert("name".into(), name.into());
        let jsid = entry.param("JSID");
        // La position va au premier lieu, sauf si elle nomme un autre élément.
        let own = position.take_if(|geo| {
            let same = |other: &str| jsid.is_none_or(|jsid| jsid == other);
            geo.param("JSID").is_none_or(same) && coordinates(geo).is_some()
        });
        let jsid = jsid.or_else(|| own?.param("JSID"));
        // Une clé qui ne dépend pas du nom : renommer le lieu d'une occurrence le modifie.
        let key = draft.key(LOCATIONS, jsid, derived_id("LOCATION", ""));
        draft
            .kept
            .params(path(&[LOCATIONS, &key, "name"]), entry, &["DERIVED"]);
        if let Some((geo, coordinates)) = own.and_then(|geo| Some((geo, coordinates(geo)?))) {
            place.insert("coordinates".into(), coordinates.into());
            from_geo(draft, &path(&[LOCATIONS, &key, "coordinates"]), geo);
        }
        if detailed && !draft.object.contains_key(MAIN) {
            draft.put(MAIN, key.as_str());
        }
        draft.insert(LOCATIONS, &key, place);
    }
    if let Some(geo) = position {
        match coordinates(geo) {
            Some(coordinates) => {
                let key = draft.key(LOCATIONS, geo.param("JSID"), derived_id("GEO", ""));
                from_geo(draft, &path(&[LOCATIONS, &key, "coordinates"]), geo);
                let mut place = object();
                place.insert("coordinates".into(), coordinates.into());
                draft.insert(LOCATIONS, &key, place);
            }
            None => {
                draft.kept.line(geo);
            }
        }
    }
    for (id, child) in children {
        let (key, place) = detailed_place(reader, draft, id, child);
        let named = place.0.get("name").and_then(Json::as_str);
        if named.is_some() && named == main_name.as_deref() && !draft.object.contains_key(MAIN) {
            draft.put(MAIN, key.as_str());
        }
        draft.child(LOCATIONS, &key, place);
    }
}

fn object() -> Object {
    let mut object = Object::new();
    object.insert("@type".into(), "Location".into());
    object
}

/// Note que des coordonnées viennent d'un `GEO`.
fn from_geo(draft: &mut Draft, path: &str, entry: &Entry) {
    draft.kept.source(path.into(), entry, None, &["DERIVED"]);
}

/// `geo:` d'un `GEO`.
fn coordinates(entry: &Entry) -> Option<String> {
    match entry.values() {
        [Value::Float(latitude), Value::Float(longitude)] => {
            Some(format!("geo:{latitude},{longitude}"))
        }
        _ => None,
    }
}

/// Lieu d'un composant `VLOCATION`.
fn detailed_place<'c>(
    reader: &mut Reader<'c, '_>,
    event: &mut Draft,
    id: ComponentId,
    component: &'c Component,
) -> (String, (Object, Trace)) {
    let calendar = reader.context.calendar;
    let mut draft = Draft::new("Location", "vlocation", reader.options.limits);
    draft.kept.trace.id = Some(id);
    let mut types = Vec::new();
    let mut extensions = Vec::new();
    let has_coordinates = find(component, "COORDINATES").and_then(filled).is_some();
    for entry in component.entries() {
        let said = match entry.name() {
            Property::Name if !draft.object.contains_key("name") => match text(entry) {
                Some(name) => {
                    draft.kept.params("name".into(), entry, &[]);
                    draft.put("name", name);
                    true
                }
                None => false,
            },
            Property::LocationType => {
                draft.kept.params("locationTypes".into(), entry, &[]);
                types.extend(entry.values().iter().filter_map(|value| match value {
                    Value::Text(text) => Some(text.clone()),
                    _ => None,
                }));
                true
            }
            Property::Geo if !has_coordinates && !draft.object.contains_key("coordinates") => {
                match coordinates(entry) {
                    Some(value) => {
                        from_geo(&mut draft, "coordinates", entry);
                        draft.put("coordinates", value);
                        true
                    }
                    None => false,
                }
            }
            Property::Attach | Property::Image | Property::Link | Property::Url => {
                link(&mut draft, entry, reader.options.blobs)
            }
            _ if is(entry, "COORDINATES") && !draft.object.contains_key("coordinates") => {
                match filled(entry) {
                    Some(value) => {
                        draft.kept.params("coordinates".into(), entry, &[]);
                        draft.put("coordinates", value);
                        true
                    }
                    None => false,
                }
            }
            _ if is(entry, "JSID") => true,
            _ if is(entry, "JSPROP") => {
                extensions.push(entry);
                true
            }
            _ => false,
        };
        if !said {
            reader.keep(&mut draft, entry);
        }
    }
    if let Some(types) = set(types) {
        draft.put("locationTypes", types);
    }
    for (id, child) in calendar.children(id) {
        draft.kept.component(calendar, id, child);
    }
    extensions::apply(reader, &mut draft, &extensions, &LOCATION);
    let name = draft
        .object
        .get("name")
        .and_then(Json::as_str)
        .unwrap_or_default();
    let derived = derived_id("VLOCATION", name);
    let key = event.key(LOCATIONS, component_key(component).as_deref(), derived);
    (key, draft.finish(true))
}

/// Clé que porte un composant : `JSID`, sinon son `UID` s'il est un identifiant.
pub(super) fn component_key(component: &Component) -> Option<String> {
    let jsid = find(component, "JSID").and_then(text);
    let jsid = jsid.map(|id| id.trim().to_string()).filter(|id| is_id(id));
    jsid.or_else(|| {
        let uid = component.text(&Property::Uid)?;
        is_id(uid).then(|| uid.to_string())
    })
}
