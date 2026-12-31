// SPDX-License-Identifier: AGPL-3.0-only

//! Lieux : une ligne `LOCATION` pour un lieu simple et seul, un composant `VLOCATION` sinon.

use super::{
    elements::{elements, text},
    render::{identified, keys, says_text, Child, Kind, Renderer, Result},
};
use crate::{
    ical::{Entry, Property, Value},
    jscalendar::kept::path,
    json::{derived_id, ConvertError, Object},
    text::Param,
};
use serde_json::Value as Json;

const LOCATIONS: &str = "locations";
const MAIN: &str = "mainLocationId";

pub(super) fn render(out: &mut Renderer<'_>, object: &Object) -> Result<()> {
    let main = text(object, MAIN);
    let all = object.get(LOCATIONS);
    let all: Vec<(&str, &Object)> = all.into_iter().flat_map(elements).collect();
    let sole = all.len() == 1;
    let is_line = |out: &Renderer<'_>, key: &str, place: &Object| {
        let role = path(&[LOCATIONS, key]);
        let known = out.trace.has(&role);
        let simple = place
            .keys()
            .all(|name| ["@type", "name", "coordinates"].contains(&name.as_str()));
        let located = place.get("coordinates").is_none_or(|text| {
            let had = out.trace.has(&path(&[LOCATIONS, key, "coordinates"]));
            (sole || had) && text.as_str().is_some_and(|text| geo(text).is_some())
        });
        let says = says_text(place, "name") || place.contains_key("coordinates");
        !out.trace.children.contains_key(&role) && simple && located && says && (sole || known)
    };
    let (mut lines, mut components): (Vec<_>, Vec<_>) = all
        .iter()
        .partition(|(key, place)| is_line(out, key, place));
    // Près d'un composant, la première ligne à nom est le lieu principal.
    let named = lines.iter().find(|(_, place)| says_text(place, "name"));
    if !components.is_empty() && named.is_some_and(|(key, _)| main != Some(*key)) {
        components.append(&mut lines);
    }
    let lines_only = components.is_empty();
    for (key, place) in lines {
        line(out, key, place);
    }
    let mut main_line = None;
    for (key, place) in components {
        let name = text(place, "name").unwrap_or_default();
        if (main == Some(key) || (sole && main.is_none())) && !name.trim().is_empty() {
            main_line = Some(name);
        }
        let child = Child {
            kind: Kind::Place,
            object: place.clone(),
            key: key.into(),
            derived: derived_id("VLOCATION", name),
            uid: None,
        };
        out.out.children.insert(path(&[LOCATIONS, key]), child);
    }
    if let Some(name) = main_line {
        // Pour les logiciels qui ne lisent pas les composants.
        let entry = Entry::new(Property::Location, Value::Text(name.into()));
        let entry = entry.with_param(Param::new("DERIVED", "TRUE"));
        out.line(MAIN, MAIN, entry);
    } else if let Some(main) = main {
        let said = (sole && lines_only) || out.out.lines.keys().any(|role| is_name(role, main));
        if !said || (lines_only && !sole) {
            out.extension(MAIN.into(), &main.into())?;
        }
    }
    Ok(())
}

fn is_name(role: &str, key: &str) -> bool {
    role == path(&[LOCATIONS, key, "name"])
}

fn line(out: &mut Renderer<'_>, key: &str, place: &Object) {
    if says_text(place, "name") {
        let name = text(place, "name").unwrap_or_default();
        let entry = Entry::new(Property::Location, Value::Text(name.into()));
        let role = path(&[LOCATIONS, key, "name"]);
        let entry = identified(entry, key, &derived_id("LOCATION", ""));
        out.line(&role, &role, entry);
    }
    if let Some(entry) = text(place, "coordinates").and_then(geo) {
        let role = path(&[LOCATIONS, key, "coordinates"]);
        let entry = match says_text(place, "name") {
            true => entry,
            false => identified(entry, key, &derived_id("GEO", "")),
        };
        out.line(&role, &role, entry);
    }
}

/// `GEO` qui dit exactement ces coordonnées.
fn geo(uri: &str) -> Option<Entry> {
    let (latitude, longitude) = uri.strip_prefix("geo:")?.split_once(',')?;
    let float = |text: &str| {
        let number: f64 = text.parse().ok()?;
        (number.is_finite() && number.to_string() == text).then_some(Value::Float(number))
    };
    let entry = Entry::new(Property::Geo, float(latitude)?);
    Some(entry.with_value(float(longitude)?))
}

/// Propriété d'un `VLOCATION`.
pub(super) fn component(out: &mut Renderer<'_>, name: &str, value: &Json) -> Result<()> {
    let refused = || ConvertError::unwritable(LOCATIONS);
    let entry = match name {
        "name" => {
            let name = value.as_str().ok_or_else(refused)?;
            Entry::new(Property::Name, Value::Text(name.into()))
        }
        "locationTypes" => {
            let mut types = keys(value).map(|text| Value::Text(text.into()));
            let Some(first) = types.next() else {
                return Ok(());
            };
            types.fold(Entry::new(Property::LocationType, first), Entry::with_value)
        }
        "coordinates" => {
            let uri = value.as_str().ok_or_else(refused)?;
            let geo = geo(uri).filter(|_| out.hint_name(name) == Some("geo"));
            geo.unwrap_or_else(|| {
                Entry::new(Property::parse("COORDINATES"), Value::Uri(uri.into()))
            })
        }
        _ => return out.extension(path(&[name]), value),
    };
    out.line(name, name, entry);
    Ok(())
}
