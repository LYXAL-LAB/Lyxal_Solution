// SPDX-License-Identifier: AGPL-3.0-only

//! Alarmes : composants `VALARM` (RFC 5545 §3.6.6, RFC 9074).

use super::{
    dates::{nominal_text, utc_text},
    draft::{find, is, text, Draft},
    event::relation,
    extensions,
    places::component_key,
    read::Reader,
    trace::Trace,
    validate::ALERT,
};
use crate::{
    civil,
    ical::{Component, ComponentId, ComponentKind, Entry, Property, Value},
    json::{derived_id, Object},
};
use serde_json::{json, Value as Json};
use std::collections::HashMap;

const ALERTS: &str = "alerts";

/// Lit les alarmes d'un événement.
pub(super) fn read(reader: &mut Reader<'_, '_>, event: &mut Draft, id: ComponentId) {
    let calendar = reader.context.calendar;
    let mut alarms = Vec::new();
    // Une alarme en nomme une autre par son `UID` ; le JSON, par sa clé.
    let mut keys: HashMap<&str, String> = HashMap::new();
    for (id, child) in calendar.children(id) {
        if *child.kind() != ComponentKind::VAlarm {
            continue;
        }
        let entry = child.entry(&Property::Trigger);
        let Some((entry, trigger)) = entry.and_then(|entry| Some((entry, trigger(entry)?))) else {
            event.kept.component(calendar, id, child);
            continue;
        };
        let action = child.text(&Property::Action).unwrap_or_default();
        let derived = derived_id(
            "VALARM",
            &format!("{trigger}\0{}", action.to_ascii_uppercase()),
        );
        let key = event.key(ALERTS, component_key(child).as_deref(), derived);
        // Prend la clé ; l'alarme est posée une fois toutes les clés connues.
        event.insert(ALERTS, &key, Json::Null);
        if let Some(uid) = child.text(&Property::Uid) {
            keys.entry(uid).or_insert_with(|| key.clone());
        }
        alarms.push((key, id, child, entry, trigger));
    }
    for (key, id, child, entry, trigger) in alarms {
        let alarm = alarm(reader, &keys, id, child, entry, trigger);
        event.child(ALERTS, &key, alarm);
    }
}

/// Déclencheur ; `None` s'il est illisible, ou absolu sans être en UTC.
fn trigger(entry: &Entry) -> Option<Json> {
    match entry.values().first()? {
        Value::Duration(offset) => {
            let mut trigger = json!({"@type": "OffsetTrigger", "offset": nominal_text(offset)});
            let related = entry.param("RELATED").unwrap_or_default().trim();
            if related.eq_ignore_ascii_case("END") {
                trigger
                    .as_object_mut()?
                    .insert("relativeTo".into(), "end".into());
            }
            Some(trigger)
        }
        Value::DateTime(at) if at.utc => {
            let when = utc_text(civil::seconds(at.local));
            Some(json!({"@type": "AbsoluteTrigger", "when": when}))
        }
        _ => None,
    }
}

fn alarm<'c>(
    reader: &mut Reader<'c, '_>,
    keys: &HashMap<&str, String>,
    id: ComponentId,
    component: &'c Component,
    first: &'c Entry,
    trigger: Json,
) -> (Object, Trace) {
    let calendar = reader.context.calendar;
    let mut draft = Draft::new("Alert", "valarm", reader.options.limits);
    draft.kept.trace.id = Some(id);
    draft.put("trigger", trigger);
    let mut extensions = Vec::new();
    for entry in component.entries() {
        let said = match entry.name() {
            Property::Trigger if std::ptr::eq(entry, first) => {
                let related = entry.param("RELATED").unwrap_or_default().trim();
                let known = ["START", "END"]
                    .iter()
                    .any(|one| related.eq_ignore_ascii_case(one));
                let said: &[&str] = if known { &["RELATED"] } else { &[] };
                draft.kept.params("trigger".into(), entry, said);
                true
            }
            Property::Action if !draft.object.contains_key("action") => {
                let action = text(entry).unwrap_or_default().trim().to_ascii_lowercase();
                let known = matches!(action.as_str(), "display" | "email");
                if known {
                    draft.kept.params("action".into(), entry, &[]);
                    draft.put("action", action);
                }
                known
            }
            Property::Acknowledged if !draft.object.contains_key("acknowledged") => {
                match entry.values().first() {
                    Some(Value::DateTime(at)) if at.utc => {
                        draft.kept.params("acknowledged".into(), entry, &[]);
                        draft.put("acknowledged", utc_text(civil::seconds(at.local)));
                        true
                    }
                    _ => false,
                }
            }
            Property::RelatedTo => {
                let key = text(entry).and_then(|uid| keys.get(uid.as_str()));
                key.is_some_and(|key| relation(&mut draft, entry, key))
            }
            _ if is(entry, "JSID") => {
                find(component, "JSID").is_some_and(|one| std::ptr::eq(one, entry))
            }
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
    for (id, child) in calendar.children(id) {
        draft.kept.component(calendar, id, child);
    }
    extensions::apply(reader, &mut draft, &extensions, &ALERT);
    draft.finish(false)
}
