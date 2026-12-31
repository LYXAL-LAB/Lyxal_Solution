// SPDX-License-Identifier: AGPL-3.0-only

//! Un `VEVENT` sans sa répétition : ses dates, ses textes, ses éléments.

use super::{
    alarm,
    dates::{self, exact_text, is_unknown, nominal_text, utc_text},
    draft::{filled, find, is, is_derived, set, values, Draft},
    extensions,
    kept::path,
    links::{conference, link},
    people, places,
    read::Reader,
    validate::EVENT,
};
use crate::{
    civil::{self, DAY},
    ical::{Component, ComponentId, ComponentKind, Entry, Property, Value},
    recur::{moment::Length, series::Event},
};
use serde_json::{json, Value as Json};

/// Lit un événement : tout, sauf ses dates et sa répétition.
pub(super) fn read<'c>(
    reader: &mut Reader<'c, '_>,
    id: ComponentId,
    component: &'c Component,
    uid: String,
) -> Draft {
    let calendar = reader.context.calendar;
    reader
        .context
        .budget
        .spend(component.entries().len() as u64);
    let mut draft = Draft::new("Event", "vevent", reader.options.limits);
    draft.kept.trace.id = Some(id);
    draft.put("version", "2.0");
    draft.put("uid", uid);
    let method = envelope(reader, &mut draft, id);
    describe(&mut draft, component);
    let stamped = component
        .entry(&Property::Dtstamp)
        .and_then(instant)
        .is_some();
    let mut extensions = Vec::new();
    let (mut keywords, mut categories) = (Vec::new(), Vec::new());
    for entry in component.entries() {
        let said = match entry.name() {
            Property::Uid => std::ptr::eq(entry, component.entry(entry.name()).unwrap_or(entry)),
            // Lues par `when`, par la lecture de la série, ou avec leurs éléments.
            Property::Dtstart
            | Property::Dtend
            | Property::Duration
            | Property::RecurrenceId
            | Property::Rrule
            | Property::Exrule
            | Property::Rdate
            | Property::Exdate
            | Property::Description
            | Property::StyledDescription
            | Property::Location
            | Property::Geo
            | Property::Attendee
            | Property::Organizer => true,
            Property::Summary => {
                // Une langue illisible reste un paramètre : dite, elle ne pourrait pas se réécrire.
                let locale = entry
                    .param("LANGUAGE")
                    .filter(|text| !text.trim().is_empty() && !text.contains(char::is_control));
                let new = !draft.object.contains_key("title");
                let names = locale.map(|_| "LANGUAGE");
                let said = one(&mut draft, "title", entry, filled(entry), names.as_slice());
                if let Some(locale) = locale.filter(|_| said && new) {
                    draft.put("locale", locale);
                }
                said
            }
            Property::Color => one(&mut draft, "color", entry, filled(entry), &[]),
            Property::Status => {
                let status = filled(entry).map(|text| text.trim().to_ascii_lowercase());
                one(&mut draft, "status", entry, status, &[])
            }
            Property::Transp => {
                let text = filled(entry)
                    .unwrap_or_default()
                    .trim()
                    .to_ascii_uppercase();
                let status = [("OPAQUE", "busy"), ("TRANSPARENT", "free")];
                let status = status
                    .iter()
                    .find(|(name, _)| *name == text)
                    .map(|(_, status)| *status);
                one(&mut draft, "freeBusyStatus", entry, status, &[])
            }
            Property::Priority => one(&mut draft, "priority", entry, integer(entry), &[]),
            Property::Sequence => {
                let sequence = integer(entry).filter(|number| *number >= 0);
                one(&mut draft, "sequence", entry, sequence, &[])
            }
            Property::Created => one(&mut draft, "created", entry, instant(entry), &[]),
            Property::Dtstamp => one(&mut draft, "updated", entry, instant(entry), &[]),
            // Dans un message d'invitation, les deux dates diffèrent.
            Property::LastModified if stamped => !method,
            Property::LastModified => one(&mut draft, "updated", entry, instant(entry), &[]),
            // La plus restrictive de la série est dite ; une valeur inconnue vaut « privé ».
            Property::Class => reader.classification(entry).is_some(),
            Property::Categories => {
                let texts = entry.values().iter().filter_map(|value| match value {
                    Value::Text(text) => Some(text.clone()),
                    _ => None,
                });
                keywords.extend(texts);
                draft.kept.params("keywords".into(), entry, &[]);
                true
            }
            Property::Concept => {
                let concept = filled(entry);
                let said = concept.is_some();
                if said {
                    categories.extend(concept);
                    draft.kept.params("categories".into(), entry, &[]);
                }
                said
            }
            Property::RelatedTo => {
                filled(entry).is_some_and(|uid| relation(&mut draft, entry, &uid))
            }
            Property::Attach | Property::Image | Property::Link | Property::Url => {
                link(&mut draft, entry, reader.options.blobs)
            }
            Property::Conference => conference(&mut draft, entry),
            _ if is(entry, "SHOW-WITHOUT-TIME") => true,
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
    for (name, texts) in [("keywords", keywords), ("categories", categories)] {
        if let Some(texts) = set(texts) {
            draft.put(name, texts);
        }
    }
    places::read(reader, &mut draft, id, component);
    people::read(reader, &mut draft, id, component);
    alarm::read(reader, &mut draft, id);
    for (id, child) in calendar.children(id) {
        if !matches!(
            child.kind(),
            ComponentKind::VAlarm | ComponentKind::VLocation | ComponentKind::Participant
        ) {
            draft.kept.component(calendar, id, child);
        }
    }
    extensions::apply(reader, &mut draft, &extensions, &EVENT);
    draft
}

/// Propriétés du `VCALENDAR` qui porte l'événement ; vrai si c'est un message d'invitation.
fn envelope(reader: &Reader<'_, '_>, draft: &mut Draft, id: ComponentId) -> bool {
    let calendar = reader.context.calendar;
    let roots = calendar.roots();
    let after = roots.partition_point(|root| *root <= id);
    let root = after.checked_sub(1).and_then(|place| roots.get(place));
    let root = root.and_then(|root| calendar.component(*root));
    let text = |name| root.and_then(|root| root.entry(name)).and_then(filled);
    if let Some(product) = text(&Property::Prodid) {
        draft.put("prodId", product);
    }
    let method = text(&Property::Method).map(|method| method.trim().to_ascii_lowercase());
    let is_message = method.is_some();
    if let Some(method) = method {
        draft.put("method", method);
    }
    is_message
}

/// Pose une propriété à valeur unique ; faux si elle est illisible ou déjà dite.
fn one(
    draft: &mut Draft,
    name: &str,
    entry: &Entry,
    value: Option<impl Into<Json>>,
    said: &[&str],
) -> bool {
    match value {
        Some(value) if !draft.object.contains_key(name) => {
            draft.kept.params(name.into(), entry, said);
            draft.put(name, value);
            true
        }
        _ => false,
    }
}

fn integer(entry: &Entry) -> Option<i64> {
    match entry.values().first()? {
        Value::Integer(number) => Some(*number),
        _ => None,
    }
}

/// Date en UTC.
fn instant(entry: &Entry) -> Option<String> {
    match entry.values().first()? {
        Value::DateTime(at) if at.utc => Some(utc_text(civil::seconds(at.local))),
        _ => None,
    }
}

/// Ajoute un `RELATED-TO` ; faux si l'objet est déjà nommé.
pub(super) fn relation(draft: &mut Draft, entry: &Entry, key: &str) -> bool {
    const RELATED: &str = "relatedTo";
    let known = draft.object.get(RELATED);
    if known.is_some_and(|known| known.get(key).is_some()) {
        return false;
    }
    let mut relation = json!({"@type": "Relation"});
    let kinds = set(values(entry, "RELTYPE").map(str::to_ascii_lowercase));
    if let (Some(kinds), Some(relation)) = (kinds, relation.as_object_mut()) {
        relation.insert("relation".into(), kinds);
    }
    draft
        .kept
        .params(path(&[RELATED, key]), entry, &["RELTYPE"]);
    draft.insert(RELATED, key, relation);
    true
}

/// Description : celle mise en forme d'abord, et l'original avant ce qui en est tiré.
pub(super) fn describe(draft: &mut Draft, component: &Component) {
    let styled = component.entries_named(&Property::StyledDescription);
    let plain = component.entries_named(&Property::Description);
    let mut lines: Vec<&Entry> = styled.chain(plain).collect();
    lines.sort_by_key(|entry| is_derived(entry));
    for entry in lines {
        let styled = *entry.name() == Property::StyledDescription;
        let format = entry
            .param("FMTTYPE")
            .map(str::trim)
            .filter(|format| !format.is_empty());
        let is_text = format.is_none_or(|format| {
            format
                .get(..5)
                .is_some_and(|kind| kind.eq_ignore_ascii_case("text/"))
        });
        let text = filled(entry).filter(|_| is_text && !matches!(entry.values(), [Value::Uri(_)]));
        match text {
            Some(text) if !draft.object.contains_key("description") => {
                draft.put("description", text);
                let said = ["FMTTYPE", "DERIVED"];
                if let Some(format) = format {
                    draft.put("descriptionContentType", format);
                }
                if styled && format.is_none() {
                    draft.kept.source("description".into(), entry, None, &said);
                } else {
                    draft.kept.params("description".into(), entry, &said);
                }
            }
            // Un texte vide ou tiré d'un autre ne dit rien de plus.
            None if is_text && filled(entry).is_none() => {}
            _ if is_derived(entry) => {}
            _ => {
                draft.kept.line(entry);
            }
        }
    }
}

/// Dit le début et la durée ; `unknown` : le fuseau du début est inconnu. Faux si ce fuseau n'a pas
/// de nom IANA.
pub(super) fn when<'c>(
    reader: &mut Reader<'c, '_>,
    draft: &mut Draft,
    component: &'c Component,
    event: &Event,
    unknown: bool,
) -> bool {
    let start = &event.start;
    let shown = dates::show(start, unknown);
    draft.put("start", shown.local);
    let entry = component.entry(&Property::Dtstart);
    if let Some(entry) = entry {
        draft.kept.params(
            "start".into(),
            entry,
            zone_said(entry, shown.zone.as_deref()),
        );
    }
    let hidden = find(component, "SHOW-WITHOUT-TIME").and_then(filled);
    if start.date_only || hidden.is_some_and(|text| text.trim().eq_ignore_ascii_case("TRUE")) {
        draft.put("showWithoutTime", true);
    }
    for name in [Property::Dtstart, Property::Dtend, Property::Duration] {
        component.entries_named(&name).skip(1).for_each(|entry| {
            draft.kept.line(entry);
        });
    }
    let end = component.entry(&Property::Dtend);
    let length = component.entry(&Property::Duration);
    let readable = |entry: &&Entry| {
        matches!(
            entry.values().first(),
            Some(Value::Date(_) | Value::DateTime(_))
        )
    };
    let mut kept = end.filter(|entry| !readable(entry));
    let mut said = false;
    if let (Some(entry), Length::Exact(seconds)) = (end.filter(readable), event.length) {
        said = true;
        kept = length;
        let last = reader.context.after(start, event.length, &event.end_zone);
        let last = dates::show(&last, is_unknown(&reader.context, entry));
        let is_date = matches!(entry.values().first(), Some(Value::Date(_)));
        let same = component.entry(&Property::Dtstart).is_some_and(|start| {
            start.values().first() == entry.values().first()
                && start.param("TZID") == entry.param("TZID")
        });
        if (seconds == 0 && !same) || (start.date_only && !is_date) {
            // La fin écrite n'est pas celle qui compte.
            draft.kept.line(entry);
        } else {
            let zone = last
                .zone
                .filter(|zone| last.named && Some(zone) != shown.zone.as_ref());
            let zone = zone.filter(|_| !start.is_floating() && !is_date);
            let params = zone_said(entry, zone.as_deref().or(shown.zone.as_deref()));
            let kind = (is_date && !start.date_only).then_some("date");
            if zone.is_none() || kind.is_some() {
                draft.kept.source("duration".into(), entry, kind, params);
            } else {
                draft.kept.params("duration".into(), entry, params);
            }
            if let Some(zone) = zone {
                draft.put("endTimeZone", zone);
            }
        }
        if seconds > 0 || same {
            draft.put("duration", length_text(seconds, start.date_only));
        }
    } else if let Some(entry) = length {
        match entry.values().first() {
            Some(Value::Duration(value)) if !Length::signed(value).is_negative() => {
                // Dites en UTC, les journées d'un fuseau sans nom perdraient leur changement d'heure.
                let elapsed = reader.context.after(start, event.length, &start.zone).at - start.at;
                let repeats = [Property::Rrule, Property::Rdate]
                    .iter()
                    .any(|name| component.entry(name).is_some());
                let flat = match event.length {
                    Length::Nominal { days, seconds } => days * DAY + seconds,
                    Length::Exact(seconds) => seconds,
                };
                let same = shown.named || repeats || elapsed == flat;
                draft.put(
                    "duration",
                    if same {
                        nominal_text(value)
                    } else {
                        exact_text(elapsed)
                    },
                );
                draft.kept.params("duration".into(), entry, &[]);
                said = true;
            }
            _ => {
                draft.kept.line(entry);
            }
        }
    }
    if let Some(entry) = kept {
        draft.kept.line(entry);
    }
    // Une journée sans fin écrite dure un jour.
    if !said && start.date_only && event.length == Length::Exact(DAY) {
        draft.put("duration", "P1D");
    }
    if let Some(zone) = shown.zone {
        draft.put("timeZone", zone);
    }
    shown.named
}

/// Durée écoulée, en jours pour une journée entière.
pub(super) fn length_text(seconds: i64, date_only: bool) -> String {
    if date_only && seconds % DAY == 0 && seconds > 0 {
        format!("P{}D", seconds / DAY)
    } else {
        exact_text(seconds)
    }
}

/// `TZID` est dit s'il est le nom rendu.
pub(super) fn zone_said(entry: &Entry, zone: Option<&str>) -> &'static [&'static str] {
    if entry.param("TZID") == zone {
        &["TZID"]
    } else {
        &[]
    }
}
