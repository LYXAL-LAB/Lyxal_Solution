// SPDX-License-Identifier: AGPL-3.0-only

//! Participants : `ORGANIZER` pour l'organisateur, `ATTENDEE` pour les autres, `PARTICIPANT` pour
//! ce que ces lignes ne savent pas dire.

use super::{
    elements::{elements, text},
    render::{identified, listed, says_text, Child, Kind, Renderer, Result},
};
use crate::{
    address::Address,
    ical::{Entry, Property, Value},
    jscalendar::{
        kept::{path, ICALENDAR},
        people::{identity, KINDS, ORGANIZER, PARTICIPANTS, ROLES, STATUSES},
    },
    json::{derived_id, ConvertError, Object},
    percent::Encoded,
    text::Param,
};
use serde_json::Value as Json;

/// Dit par un composant `PARTICIPANT`.
const DETAILS: [&str; 4] = ["description", "descriptionContentType", "links", ICALENDAR];
/// Dit par un `ATTENDEE`.
const LINE: [&str; 13] = [
    "calendarAddress",
    "name",
    "email",
    "sentBy",
    "kind",
    "role",
    "participationStatus",
    "expectReply",
    "isOwner",
    "delegatedFrom",
    "delegatedTo",
    "memberOf",
    "@type",
];

/// Ligne d'une adresse, et ce qui l'identifie.
pub(super) fn address(property: Property, uri: &str) -> Option<(Entry, String)> {
    let entry = Entry::new(property, Value::Uri(uri.into()));
    let (_, identity) = identity(&entry)?;
    Some((entry, identity))
}

/// Participant que dit `ORGANIZER`. Deux participants peuvent avoir son adresse, si `EMAIL` les
/// distingue : celui qui organise l'emporte, puis celui qui n'a que cette adresse.
fn owner_key<'o>(
    people: impl Iterator<Item = (&'o str, &'o Object)>,
    organizer: &str,
) -> Option<&'o str> {
    let same = |person: &Object| {
        let uri = text(person, "calendarAddress");
        let found = uri.and_then(|uri| address(Property::Attendee, uri));
        found.is_some_and(|(_, identity)| identity == organizer)
    };
    let rank = |person: &Object| {
        let owns = person.get("isOwner") == Some(&Json::Bool(true));
        (!owns, person.contains_key("email"))
    };
    let found = people.filter(|(_, person)| same(person));
    found
        .min_by_key(|(_, person)| rank(person))
        .map(|(key, _)| key)
}

pub(super) fn render(out: &mut Renderer<'_>, object: &Object) -> Result<()> {
    let refused = || ConvertError::unwritable(PARTICIPANTS);
    let sender = text(object, "sentBy");
    let organizer = match text(object, ORGANIZER) {
        Some(uri) => {
            let found = address(Property::Organizer, uri);
            Some(found.ok_or_else(|| ConvertError::unwritable(ORGANIZER))?)
        }
        None if sender.is_some() => return Err(ConvertError::unwritable("sentBy")),
        None => None,
    };
    let mut owner = None;
    let all = object.get(PARTICIPANTS);
    let owner_key = organizer
        .as_ref()
        .and_then(|(_, one)| owner_key(all.into_iter().flat_map(elements), one));
    for (key, person) in all.into_iter().flat_map(elements) {
        let place = path(&[PARTICIPANTS, key]);
        let source = path(&[PARTICIPANTS, key, "calendarAddress"]);
        let uri = text(person, "calendarAddress");
        let found = match uri {
            Some(uri) => Some(address(Property::Attendee, uri).ok_or_else(refused)?),
            None => None,
        };
        let identity = found.as_ref().map(|(_, identity)| identity.clone());
        let identity = identity.as_deref();
        let is_owner = owner_key == Some(key);
        let known = out.trace.children.get(&place);
        let has_child = known.is_some()
            || identity.is_none()
            || DETAILS.iter().any(|name| person.contains_key(*name));
        // Ce que `ORGANIZER`, ou un composant seul, dit déjà.
        let is_plain = |name: &String| match name.as_str() {
            "@type" | "name" => true,
            "calendarAddress" => !is_owner || uri == text(object, ORGANIZER),
            "isOwner" | "email" => is_owner,
            "sentBy" => is_owner && text(person, name) == sender,
            name => !LINE.contains(&name),
        };
        let plain = person.keys().all(is_plain);
        let has_line =
            found.is_some() && (out.trace.has(&source) || !plain || !(is_owner || known.is_some()));
        if !has_line && !plain {
            return Err(refused());
        }
        let own_name = known.is_some_and(|known| known.has("name"));
        // À la lecture, `EMAIL` identifie un participant avant son adresse.
        let email = text(person, "email").filter(|_| has_line || is_owner);
        let email = email.and_then(Address::new);
        let email = email.map(|email| email.as_str().to_string());
        let read_as = email.as_deref().or(identity);
        let derived = match read_as {
            Some(identity) => derived_id("ATTENDEE", identity),
            None => derived_id("PARTICIPANT", text(person, "name").unwrap_or_default()),
        };
        if let Some((entry, _)) = found.as_ref().filter(|_| has_line) {
            let entry = attendee(entry.clone(), person, is_owner, own_name)?;
            let entry = identified(entry, key, &derived);
            out.line(&source, &source, entry);
        }
        if is_owner {
            owner = Some((key, person, has_line, derived.clone()));
        }
        if has_child {
            let mut details = person.clone();
            let named = (has_line || is_owner) && !own_name;
            details.retain(|name, _| match name.as_str() {
                "calendarAddress" => true,
                "name" => !named,
                name => !LINE.contains(&name),
            });
            if read_as != identity {
                if let Some(uri) = email.as_deref().and_then(mailto) {
                    details.insert("calendarAddress".into(), uri.into());
                }
            }
            let child = Child {
                kind: Kind::Person,
                object: details,
                key: key.into(),
                derived,
                uid: None,
            };
            out.out.children.insert(place, child);
        } else {
            out.unsaid(&[PARTICIPANTS, key], person, &LINE)?;
        }
    }
    if let Some((mut entry, _)) = organizer {
        if let Some((key, person, has_line, derived)) = owner {
            // `SENT-BY` d'`ORGANIZER` dit l'expéditeur de l'événement, pas celui du participant.
            entry = common(entry, person)?.without_param("SENT-BY");
            if !has_line {
                entry = identified(entry, key, &derived);
            }
        }
        if let Some(sender) = sender {
            entry = sent_by(entry, sender).ok_or_else(|| ConvertError::unwritable("sentBy"))?;
        }
        out.line(ORGANIZER, ORGANIZER, entry);
    }
    Ok(())
}

fn common(mut entry: Entry, person: &Object) -> Result<Entry> {
    let refused = || ConvertError::unwritable(PARTICIPANTS);
    if let Some(name) = text(person, "name") {
        entry = entry.with_param(Param::new("CN", name));
    }
    if let Some(email) = text(person, "email") {
        Address::new(email).ok_or_else(refused)?;
        entry = entry.with_param(Param::new("EMAIL", email));
    }
    if let Some(sender) = text(person, "sentBy") {
        entry = sent_by(entry, sender).ok_or_else(refused)?;
    }
    Ok(entry)
}

fn sent_by(entry: Entry, sender: &str) -> Option<Entry> {
    Address::new(sender)?;
    Some(entry.with_param(Param::new("SENT-BY", mailto(sender)?)))
}

fn mailto(address: &str) -> Option<String> {
    let (local, domain) = address.rsplit_once('@')?;
    Some(format!("mailto:{}@{}", Encoded(local), Encoded(domain)))
}

fn attendee(entry: Entry, person: &Object, is_owner: bool, own_name: bool) -> Result<Entry> {
    let mut entry = common(entry, person)?;
    if own_name {
        entry = entry.without_param("CN");
    }
    for (param, name, table) in [
        ("CUTYPE", "kind", KINDS.as_slice()),
        ("ROLE", "role", ROLES.as_slice()),
        ("PARTSTAT", "participationStatus", STATUSES.as_slice()),
    ] {
        let Some(value) = text(person, name) else {
            continue;
        };
        let known = table.iter().find(|(_, known)| *known == value);
        let (word, _) = known.ok_or_else(|| ConvertError::unwritable(PARTICIPANTS))?;
        entry = entry.with_param(Param::new(param, *word));
    }
    let is = |name: &str| person.get(name) == Some(&Json::Bool(true));
    for (param, set) in [
        ("RSVP", is("expectReply")),
        ("OWNER", is("isOwner") && !is_owner),
    ] {
        if set {
            entry = entry.with_param(Param::new(param, "TRUE"));
        }
    }
    for (param, name) in [
        ("DELEGATED-FROM", "delegatedFrom"),
        ("DELEGATED-TO", "delegatedTo"),
        ("MEMBER", "memberOf"),
    ] {
        entry = listed(entry, param, person.get(name), false);
    }
    Ok(entry)
}

/// Propriété d'un `PARTICIPANT`.
pub(super) fn component(out: &mut Renderer<'_>, name: &str, value: &Json) -> Result<()> {
    let refused = || ConvertError::unwritable(PARTICIPANTS);
    let entry = match name {
        "name" => {
            let mut object = Object::new();
            object.insert("name".into(), value.clone());
            if !says_text(&object, "name") {
                return Ok(());
            }
            let name = value.as_str().ok_or_else(refused)?;
            Entry::new(Property::Summary, Value::Text(name.into()))
        }
        "calendarAddress" => {
            let uri = value.as_str().ok_or_else(refused)?;
            Entry::new(Property::CalendarAddress, Value::Uri(uri.into()))
        }
        _ => return out.extension(path(&[name]), value),
    };
    out.line(name, name, entry);
    Ok(())
}
