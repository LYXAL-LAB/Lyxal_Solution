// SPDX-License-Identifier: AGPL-3.0-only

//! `JSPROP` : propriétés JSCalendar qu'aucune ligne iCalendar ne sait dire (§4.2.5).

use super::{
    draft::{filled, Draft},
    read::Reader,
    trace::Trace,
    validate::{EVENT, PARTICIPANT},
};
use crate::{
    ical::Entry,
    json::{apply_patch, find, parse_pointer, JsonLimits, Object, Type},
    DiagnosticKind,
};
use serde_json::Value as Json;

/// Niveaux que le reste de l'objet garde pour lui : une occurrence en ajoute.
const RESERVED_DEPTH: usize = 8;

/// Propriétés d'un événement qu'un `JSPROP` ne donne jamais : son identité, ses dates, sa place
/// dans les disponibilités et son invitation se lisent dans leurs propres lignes, comme le font
/// `recur`, la recherche et les invitations.
const RESERVED: [&str; 24] = [
    "@type",
    "duration",
    "endTimeZone",
    "excluded",
    "freeBusyStatus",
    "iCalendar",
    "method",
    "organizerCalendarAddress",
    "privacy",
    "prodId",
    "recurrenceId",
    "recurrenceIdTimeZone",
    "recurrenceOverrides",
    "recurrenceRule",
    "sentBy",
    "sequence",
    "showWithoutTime",
    "start",
    "status",
    "timeZone",
    "uid",
    "updated",
    "version",
    "created",
];

/// Ajoute à un objet fini les propriétés de ses `JSPROP`. Une ligne illisible est écartée ; un
/// ensemble qui ne s'applique pas l'est tout entier. Une propriété déjà lue l'emporte.
pub(super) fn apply<'c>(
    reader: &mut Reader<'c, '_>,
    draft: &mut Draft,
    lines: &[&'c Entry],
    kind: &Type,
) {
    let Draft { object, kept, .. } = draft;
    let (mut found, mut ignored) = (Vec::new(), Vec::new());
    let limits = reader.options.limits;
    let mut patch = Object::new();
    let mut broken = None;
    for entry in lines {
        match read(entry, object, kind, limits) {
            Some((path, Some(value)))
                if patch.len() < limits.max_extensions && !patch.contains_key(&path) =>
            {
                patch.insert(path.clone(), value);
                found.extend(entry.line().map(|line| (path, line)));
                continue;
            }
            Some((path, None)) if !patch.contains_key(&path) => {}
            _ => broken = Some(*entry),
        }
        ignored.extend(entry.line());
    }
    if !patch.is_empty() {
        let mut extended = object.clone();
        let applied = apply_patch(&mut extended, &patch, limits).is_ok();
        let valid = |path: &String| {
            let name = path.split('/').next().unwrap_or_default();
            extended
                .get(name)
                .is_some_and(|value| kind.accepts(name, value))
        };
        if applied && patch.keys().all(valid) {
            *object = extended;
        } else {
            broken = broken.or(lines.first().copied());
            ignored.extend(found.drain(..).map(|(_, line)| line));
        }
    }
    kept.trace = Trace {
        applied: found,
        ignored,
        ..std::mem::take(&mut kept.trace)
    };
    if let Some(entry) = broken {
        reader
            .context
            .note(DiagnosticKind::InvalidExtensions, Some(entry));
    }
}

/// Chemin et valeur ; pas de valeur si la propriété existe déjà.
fn read(
    entry: &Entry,
    object: &Object,
    kind: &Type,
    limits: &JsonLimits,
) -> Option<(String, Option<Json>)> {
    let pointer = entry.param("JSPTR")?;
    let path = parse_pointer(pointer, limits)?;
    let value: Json = serde_json::from_str(&filled(entry)?).ok()?;
    let inside_array = (1..path.len()).any(|length| {
        let parent = path.get(..length).and_then(|path| find(object, path));
        parent.is_some_and(Json::is_array)
    });
    let deep = depth(&value) + path.len() + RESERVED_DEPTH > limits.max_depth;
    if value.is_null() || inside_array || deep || is_reserved(&path, kind) {
        return None;
    }
    // Jugée seule : mauvaise, elle n'écarte pas les autres, qui reviendraient avec un titre neuf.
    if let [name] = path.as_slice() {
        if !kind.accepts(name, &value) {
            return None;
        }
    }
    let value = find(object, &path).is_none().then_some(value);
    Some((pointer.into(), value))
}

pub(super) fn is_reserved(path: &[String], kind: &Type) -> bool {
    let path: Vec<&str> = path.iter().map(String::as_str).collect();
    let attendee = |name: &str| PARTICIPANT.field(name).is_some() || name == "@type";
    if kind.name == EVENT.name {
        match path.as_slice() {
            ["participants"] | ["participants", _] => true,
            ["participants", _, name, ..] => attendee(name),
            [_, _, "@type" | "iCalendar", ..] => true,
            [first, ..] => RESERVED.contains(first),
            [] => true,
        }
    } else {
        let first = path.first().copied().unwrap_or_default();
        ["@type", "iCalendar"].contains(&first)
            || (kind.name == PARTICIPANT.name && attendee(first))
    }
}

/// Imbrication d'une valeur ; la lecture du JSON la borne à 128.
fn depth(value: &Json) -> usize {
    let deepest = match value {
        Json::Array(items) => items.iter().map(depth).max(),
        Json::Object(fields) => fields.values().map(depth).max(),
        _ => return 1,
    };
    1 + deepest.unwrap_or(0)
}
