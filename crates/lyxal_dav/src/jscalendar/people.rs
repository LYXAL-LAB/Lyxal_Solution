// SPDX-License-Identifier: AGPL-3.0-only

//! Participants : `ATTENDEE`, `ORGANIZER` et composants `PARTICIPANT` (RFC 9073), un seul par
//! adresse.

use super::{
    draft::{filled, flag, is, set, values, Draft},
    event::describe,
    extensions,
    kept::path,
    links::link,
    places::component_key,
    read::Reader,
    validate::PARTICIPANT,
};
use crate::{
    address::Address,
    ical::{Component, ComponentId, ComponentKind, Entry, Property},
    json::{derived_id, Object},
    percent,
};
use serde_json::Value as Json;
use std::collections::HashMap;

pub(super) const PARTICIPANTS: &str = "participants";
pub(super) const ORGANIZER: &str = "organizerCalendarAddress";

pub(super) const KINDS: [(&str, &str); 4] = [
    ("INDIVIDUAL", "individual"),
    ("GROUP", "group"),
    ("RESOURCE", "resource"),
    ("ROOM", "location"),
];
pub(super) const ROLES: [(&str, &str); 4] = [
    ("CHAIR", "chair"),
    ("REQ-PARTICIPANT", "required"),
    ("OPT-PARTICIPANT", "optional"),
    ("NON-PARTICIPANT", "informational"),
];
pub(super) const STATUSES: [(&str, &str); 5] = [
    ("NEEDS-ACTION", "needs-action"),
    ("ACCEPTED", "accepted"),
    ("DECLINED", "declined"),
    ("TENTATIVE", "tentative"),
    ("DELEGATED", "delegated"),
];

/// Lit les participants d'un événement.
pub(super) fn read<'c>(
    reader: &mut Reader<'c, '_>,
    draft: &mut Draft,
    id: ComponentId,
    component: &'c Component,
) {
    // Clé de chaque adresse.
    let mut keys: HashMap<String, String> = HashMap::new();
    for entry in component.entries_named(&Property::Attendee) {
        let Some((uri, identity)) = identity(entry).filter(|(_, one)| !keys.contains_key(one))
        else {
            draft.kept.line(entry);
            continue;
        };
        let mut person = person(&uri);
        let said = attendee(&mut person, entry);
        let key = draft.key(
            PARTICIPANTS,
            entry.param("JSID"),
            derived_id("ATTENDEE", &identity),
        );
        draft
            .kept
            .params(path(&[PARTICIPANTS, &key, "calendarAddress"]), entry, &said);
        draft.insert(PARTICIPANTS, &key, person);
        keys.insert(identity, key);
    }
    organizer(draft, component, &mut keys);
    let calendar = reader.context.calendar;
    for (id, child) in calendar.children(id) {
        if *child.kind() == ComponentKind::Participant {
            detailed(reader, draft, &mut keys, id, child);
        }
    }
}

/// Adresse écrite, et ce qui l'identifie.
pub(super) fn identity(entry: &Entry) -> Option<(String, String)> {
    let uri = filled(entry)?;
    let identity = entry.address().map(|address| address.as_str().to_string());
    let identity = identity.unwrap_or_else(|| uri.trim().to_string());
    Some((uri, identity))
}

fn person(uri: &str) -> Object {
    let mut person = Object::new();
    person.insert("@type".into(), "Participant".into());
    person.insert("calendarAddress".into(), uri.into());
    person
}

/// Pose une propriété absente ; vrai si elle dit maintenant cette valeur.
fn say(person: &mut Object, name: &str, value: Option<impl Into<Json>>) -> bool {
    let Some(value) = value.map(Into::into) else {
        return false;
    };
    *person.entry(name).or_insert_with(|| value.clone()) == value
}

/// Nom, adresse de courriel et expéditeur, communs à `ATTENDEE` et `ORGANIZER`.
fn common(person: &mut Object, entry: &Entry) -> Vec<&'static str> {
    let email = entry
        .param("EMAIL")
        .filter(|email| Address::new(email).is_some());
    let mut said = Vec::new();
    for (param, name, value) in [
        ("CN", "name", entry.param("CN").map(str::to_string)),
        ("EMAIL", "email", email.map(str::to_string)),
        ("SENT-BY", "sentBy", sender(entry)),
    ] {
        if say(person, name, value) {
            said.push(param);
        }
    }
    said
}

/// Adresse de `SENT-BY`, décodée (RFC 6068). `None` si c'est autre chose qu'une adresse seule.
fn sender(entry: &Entry) -> Option<String> {
    let (scheme, address) = entry.param("SENT-BY")?.trim().split_at_checked(7)?;
    let (address, well_formed) = percent::decode(address)?;
    let valid = scheme.eq_ignore_ascii_case("mailto:") && well_formed && !address.contains('?');
    (valid && Address::new(&address).is_some()).then_some(address)
}

/// Paramètres d'un `ATTENDEE` ; rend ceux que l'objet dit.
fn attendee(person: &mut Object, entry: &Entry) -> Vec<&'static str> {
    let mut said = common(person, entry);
    for (param, name, table) in [
        ("CUTYPE", "kind", KINDS.as_slice()),
        ("ROLE", "role", ROLES.as_slice()),
        ("PARTSTAT", "participationStatus", STATUSES.as_slice()),
    ] {
        let value = entry.param(param).map(str::trim).unwrap_or_default();
        let known = table
            .iter()
            .find(|(text, _)| value.eq_ignore_ascii_case(text));
        if say(person, name, known.map(|(_, known)| *known)) {
            said.push(param);
        }
    }
    for (param, name) in [("RSVP", "expectReply"), ("OWNER", "isOwner")] {
        // Faux est la valeur par défaut.
        if let Some(flag) = flag(entry, param) {
            say(person, name, flag.then_some(true));
            said.push(param);
        }
    }
    for (param, name) in [
        ("DELEGATED-FROM", "delegatedFrom"),
        ("DELEGATED-TO", "delegatedTo"),
        ("MEMBER", "memberOf"),
    ] {
        if say(person, name, set(values(entry, param).map(str::to_string))) {
            said.push(param);
        }
    }
    said
}

fn organizer(draft: &mut Draft, component: &Component, keys: &mut HashMap<String, String>) {
    let mut entries = component.entries_named(&Property::Organizer);
    let entry = entries.next();
    entries.for_each(|entry| {
        draft.kept.line(entry);
    });
    let Some(entry) = entry else {
        return;
    };
    let Some((uri, identity)) = identity(entry) else {
        draft.kept.line(entry);
        return;
    };
    let mut person = person(&uri);
    let mut said = common(&mut person, entry);
    if let Some(sender) = sender(entry) {
        draft.put("sentBy", sender);
    }
    let mut attendees = component.entries_named(&Property::Attendee);
    let owned = attendees.any(|entry| flag(entry, "OWNER") == Some(true));
    if !said.is_empty() || !owned {
        let found = keys.get(&identity).cloned();
        let key = found.unwrap_or_else(|| {
            draft.key(
                PARTICIPANTS,
                entry.param("JSID"),
                derived_id("ATTENDEE", &identity),
            )
        });
        let people = draft.collection(PARTICIPANTS);
        let one = people.map(|people| people.entry(key.as_str()).or_insert(person.into()));
        if let Some(one) = one.and_then(Json::as_object_mut) {
            // Ce que dit déjà son `ATTENDEE` l'emporte.
            said = common(one, entry);
            one.insert("isOwner".into(), true.into());
        }
        keys.insert(identity, key);
    }
    if draft.object.contains_key("sentBy") && !said.contains(&"SENT-BY") {
        said.push("SENT-BY");
    }
    draft.kept.params(ORGANIZER.into(), entry, &said);
    draft.put(ORGANIZER, uri);
}

/// Composant `PARTICIPANT` : complète le participant de même adresse, ou en ajoute un.
fn detailed<'c>(
    reader: &mut Reader<'c, '_>,
    event: &mut Draft,
    keys: &mut HashMap<String, String>,
    id: ComponentId,
    component: &'c Component,
) {
    let calendar = reader.context.calendar;
    let address = component.entry(&Property::CalendarAddress);
    let identity = address.and_then(|entry| Some((entry, identity(entry)?)));
    let found = identity
        .as_ref()
        .and_then(|(_, (_, identity))| keys.get(identity))
        .cloned();
    let known = found.as_ref().and_then(|key| {
        let person = event
            .collection(PARTICIPANTS)?
            .get_mut(key)?
            .as_object_mut()?;
        Some(std::mem::take(person))
    });
    // Un second composant de même adresse ne peut pas compléter le premier.
    if let (Some(key), Some(person)) = (&found, &known) {
        if person.contains_key(super::kept::ICALENDAR) {
            event.insert(PARTICIPANTS, key, person.clone());
            event.kept.component(calendar, id, component);
            return;
        }
    }
    let mut draft = Draft::new("Participant", "participant", reader.options.limits);
    draft.kept.trace.id = Some(id);
    let is_attendee = known.is_some();
    if let Some(person) = known {
        draft.object = person;
    }
    let mut extensions = Vec::new();
    describe(&mut draft, component);
    for entry in component.entries() {
        let said = match entry.name() {
            Property::Description | Property::StyledDescription => true,
            Property::Summary if !draft.object.contains_key("name") => match filled(entry) {
                Some(name) => {
                    draft.kept.params("name".into(), entry, &[]);
                    draft.put("name", name);
                    true
                }
                None => false,
            },
            Property::CalendarAddress => match &identity {
                Some((first, (uri, _))) if std::ptr::eq(*first, entry) => {
                    if is_attendee {
                        draft.kept.params("calendarAddress".into(), entry, &[]);
                    } else {
                        draft
                            .kept
                            .source("calendarAddress".into(), entry, None, &[]);
                        draft.put("calendarAddress", uri.as_str());
                    }
                    true
                }
                _ => false,
            },
            Property::Attach | Property::Image | Property::Link | Property::Url => {
                link(&mut draft, entry, reader.options.blobs)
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
    for (id, child) in calendar.children(id) {
        draft.kept.component(calendar, id, child);
    }
    extensions::apply(reader, &mut draft, &extensions, &PARTICIPANT);
    let key = found.unwrap_or_else(|| {
        let derived = match &identity {
            Some((_, (_, identity))) => derived_id("ATTENDEE", identity),
            None => {
                let name = draft.object.get("name").and_then(Json::as_str);
                derived_id("PARTICIPANT", name.unwrap_or_default())
            }
        };
        event.key(PARTICIPANTS, component_key(component).as_deref(), derived)
    });
    if let Some((_, (_, identity))) = identity {
        keys.insert(identity, key.clone());
    }
    event.child(PARTICIPANTS, &key, draft.finish(true));
}
