// SPDX-License-Identifier: AGPL-3.0-only

//! Liens, lieux virtuels, relations et alarmes.

use super::render::{identified, instant, listed, Child, Kind, Renderer, Result};
use crate::{
    ical::{Entry, Property, Value, ValueType},
    jscalendar::kept::path,
    json::{derived_id, derived_uid, write_content, ConvertError, Object},
    text::Param,
};
use serde_json::Value as Json;

/// Éléments d'une collection.
pub(super) fn elements(all: &Json) -> impl Iterator<Item = (&str, &Object)> {
    let all = all.as_object().into_iter().flatten();
    all.filter_map(|(key, one)| Some((key.as_str(), one.as_object()?)))
}

pub(super) fn text<'o>(object: &'o Object, name: &str) -> Option<&'o str> {
    object.get(name).and_then(Json::as_str)
}

pub(super) fn links(out: &mut Renderer<'_>, all: &Json) -> Result<()> {
    for (key, link) in elements(all) {
        let refused = || ConvertError::unwritable("links");
        let field = if link.contains_key("blobId") {
            "blobId"
        } else {
            "href"
        };
        let content = text(link, field)
            .filter(|text| !text.trim().is_empty())
            .ok_or_else(refused)?;
        let place = path(&["links", key]);
        let source = path(&["links", key, field]);
        let rel = text(link, "rel");
        // Au plus une `URL` ; elle ne porte que l'adresse et son type.
        let is_url = |out: &Renderer<'_>| {
            let plain = link
                .keys()
                .all(|name| ["@type", "href", "rel", "contentType"].contains(&name.as_str()));
            let mut lines = out.out.lines.values().flatten();
            plain && !lines.any(|line| *line.name() == Property::Url)
        };
        let name = match (out.hint_name(&source), rel) {
            (Some("link"), _) => Property::Link,
            (_, Some("enclosure")) => Property::Attach,
            (_, Some("icon")) => Property::Image,
            (Some("url"), Some("describedby")) => Property::Url,
            (_, Some("describedby")) if is_url(out) => Property::Url,
            _ => Property::Link,
        };
        let file = matches!(name, Property::Attach | Property::Image);
        let format = text(link, "contentType");
        let value = if field == "blobId" {
            let binary = write_content(out.options.blobs, content, format)
                .ok_or_else(|| ConvertError::unknown_blob("links"))?;
            match file {
                true => Value::Base64(binary.base64().into()),
                false => Value::Uri(binary.to_data_uri()),
            }
        } else {
            Value::Uri(content.into())
        };
        let (Value::Uri(raw) | Value::Base64(raw)) = &value else {
            return Err(refused());
        };
        let derived = derived_id(name.as_str(), raw);
        let binary = matches!(value, Value::Base64(_));
        let mut entry = Entry::new(name.clone(), value);
        // La RFC 7986 l'exige.
        if name == Property::Image && !binary {
            entry = entry.with_param(Param::new("VALUE", "URI"));
        }
        let mut said = vec!["href", "blobId"];
        let mut say = |entry: Entry, param: &str, field: &'static str| match text(link, field) {
            Some(text) if !text.trim().is_empty() => {
                said.push(field);
                entry.with_param(Param::new(param, text))
            }
            _ => entry,
        };
        entry = say(entry, "FMTTYPE", "contentType");
        match name {
            Property::Link => {
                entry = say(entry, "LINKREL", "rel");
                entry = say(entry, "LABEL", "title");
            }
            Property::Attach | Property::Image => {
                entry = say(entry, "FILENAME", "title");
                said.push("rel");
                if let Some(size) = link.get("size").and_then(Json::as_u64) {
                    entry = entry.with_param(Param::new("SIZE", size.to_string()));
                    said.push("size");
                }
                if name == Property::Image {
                    entry = listed(entry, "DISPLAY", link.get("display"), true);
                    said.push("display");
                }
            }
            _ => said.push("rel"),
        }
        out.line(&place, &source, identified(entry, key, &derived));
        out.unsaid(&["links", key], link, &said)?;
    }
    Ok(())
}

pub(super) fn conferences(out: &mut Renderer<'_>, all: &Json) -> Result<()> {
    const VIRTUAL: &str = "virtualLocations";
    for (key, one) in elements(all) {
        let uri = text(one, "uri").filter(|uri| !uri.trim().is_empty());
        let uri = uri.ok_or_else(|| ConvertError::unwritable(VIRTUAL))?;
        let entry = Entry::new(Property::Conference, Value::Uri(uri.into()));
        // La RFC 7986 l'exige.
        let mut entry = entry.with_param(Param::new("VALUE", "URI"));
        if let Some(name) = text(one, "name") {
            entry = entry.with_param(Param::new("LABEL", name));
        }
        entry = listed(entry, "FEATURE", one.get("features"), true);
        let entry = identified(entry, key, &derived_id("CONFERENCE", uri));
        let source = path(&[VIRTUAL, key, "uri"]);
        out.line(&path(&[VIRTUAL, key]), &source, entry);
        out.unsaid(&[VIRTUAL, key], one, &["uri", "name", "features"])?;
    }
    Ok(())
}

const RELATED: &str = "relatedTo";

pub(super) fn relations(out: &mut Renderer<'_>, all: &Json) -> Result<()> {
    for (uid, relation) in elements(all) {
        relation_line(out, uid, uid, relation)?;
    }
    Ok(())
}

fn relation_line(out: &mut Renderer<'_>, key: &str, uid: &str, relation: &Object) -> Result<()> {
    let entry = Entry::new(Property::RelatedTo, Value::Text(uid.into()));
    let entry = listed(entry, "RELTYPE", relation.get("relation"), true);
    let place = path(&[RELATED, key]);
    out.line(&place, &place, entry);
    out.unsaid(&[RELATED, key], relation, &["relation"])
}

/// Clé qu'a une alarme sans `JSID` ni `UID`.
fn alarm_key(alarm: &Object) -> Option<String> {
    let mut trigger = alarm.get("trigger")?.clone();
    let action = text(alarm, "action").unwrap_or("display");
    if let Some(trigger) = trigger.as_object_mut() {
        trigger
            .entry("@type")
            .or_insert_with(|| "OffsetTrigger".into());
    }
    let action = action.to_ascii_uppercase();
    Some(derived_id("VALARM", &format!("{trigger}\0{action}")))
}

pub(super) fn alarms(out: &mut Renderer<'_>, all: &Json) -> Result<()> {
    for (key, alarm) in elements(all) {
        let refused = || ConvertError::unwritable("alerts");
        let child = Child {
            kind: Kind::Alarm,
            object: alarm.clone(),
            key: key.into(),
            derived: alarm_key(alarm).ok_or_else(refused)?,
            uid: out.alarms.get(key).cloned(),
        };
        out.out.children.insert(path(&["alerts", key]), child);
    }
    Ok(())
}

/// Propriété d'une alarme.
pub(super) fn alarm(out: &mut Renderer<'_>, name: &str, value: &Json) -> Result<()> {
    let refused = || ConvertError::unwritable("alerts");
    let entry = match (name, value) {
        ("trigger", Json::Object(trigger)) => {
            let value = match text(trigger, "@type").unwrap_or("OffsetTrigger") {
                "OffsetTrigger" => duration(text(trigger, "offset").unwrap_or_default()),
                "AbsoluteTrigger" => instant(text(trigger, "when").unwrap_or_default()),
                _ => None,
            };
            let entry = Entry::new(Property::Trigger, value.ok_or_else(refused)?);
            match text(trigger, "relativeTo") {
                Some("end") => entry.with_param(Param::new("RELATED", "END")),
                _ => entry,
            }
        }
        ("action", Json::String(action)) if matches!(action.as_str(), "display" | "email") => {
            Entry::new(Property::Action, Value::Text(action.to_ascii_uppercase()))
        }
        ("acknowledged", Json::String(when)) => {
            Entry::new(Property::Acknowledged, instant(when).ok_or_else(refused)?)
        }
        (RELATED, all) => {
            for (key, relation) in elements(all) {
                match out.alarms.get(key) {
                    Some(uid) => relation_line(out, key, uid, relation)?,
                    None => {
                        let whole = Json::from(relation.clone());
                        out.extension(path(&[RELATED, key]), &whole)?;
                    }
                }
            }
            return Ok(());
        }
        _ => return out.extension(path(&[name]), value),
    };
    out.line(name, name, entry);
    Ok(())
}

/// Durée, en semaines ou en jours, jamais les deux (RFC 5545 §3.3.6).
pub(super) fn duration(text: &str) -> Option<Value> {
    match Value::read(ValueType::Duration, text).0 {
        Value::Duration(mut value) => {
            let mixed = [value.days, value.hours, value.minutes, value.seconds] != [0; 4];
            if mixed && value.weeks > 0 {
                value.days = value.weeks.checked_mul(7)?.checked_add(value.days)?;
                value.weeks = 0;
            }
            Some(Value::Duration(value))
        }
        _ => None,
    }
}

/// `UID` d'un élément neuf, tiré de l'événement et de sa clé.
pub(super) fn child_uid(event: &str, key: &str) -> String {
    derived_uid(&format!("{event}\0{key}"))
}

/// `UID` parmi les lignes gardées d'une alarme.
pub(super) fn alarm_uid(kept: &[Json]) -> Option<String> {
    let mut lines = kept.iter();
    let uid = lines.find(|line| line.get(0).is_some_and(|name| name == "uid"))?;
    Some(uid.get(3)?.as_str()?.to_string())
}
