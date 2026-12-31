// SPDX-License-Identifier: AGPL-3.0-only

//! Écriture : changements du texte qui lui font dire un objet voulu, et événements neufs.
//!
//! L'objet lu et l'objet voulu sont rendus en lignes de la même façon ; une ligne n'est touchée que
//! si son rendu diffère. Le texte produit est relu : il dit l'objet voulu, ou rien n'est écrit.

mod compare;
mod dates;
mod elements;
mod jcal;
mod people;
mod places;
mod plan;
mod render;
mod series;
pub(super) mod wanted;

use super::{read, EventView};
use crate::{
    ical::{parse_calendar, Entry, Property, Value, PRODID},
    json::{check_received, widened, ConvertError, JsonLimit, Object, ReadOptions, WriteOptions},
    text::{Edit, Newline},
    tz::{Zone, ZoneResolver},
    Budget, Limits,
};
use compare::Comparison;
use elements::text;
use plan::Plan;
use render::Result;
use series::Writer;
use std::collections::BTreeSet;
use wanted::Wanted;

pub(super) fn edits(
    view: &EventView<'_>,
    index: usize,
    wanted: &Object,
    budget: &mut Budget,
    is_new: bool,
) -> Result<Vec<Edit>> {
    let object = view.objects.get(index);
    let object = object.ok_or_else(|| ConvertError::invalid(""))?;
    let limits = view.options.limits;
    check_received(wanted, &widened(limits, &object.object))?;
    let wanted = Wanted::new(&object.object, wanted, limits)?;
    if wanted.new == object.object && !is_new {
        return Ok(Vec::new());
    }
    wanted.check_patches()?;
    let uid = text(&wanted.new, "uid").unwrap_or_default();
    let mut writer = Writer {
        plan: Plan::new(view.calendar, &view.options, uid),
        wanted: &wanted,
        trace: &object.trace,
        fixed: object.fixed.is_some(),
        new: is_new,
        budget,
        implied: BTreeSet::new(),
    };
    writer.write()?;
    writer.zones()?;
    let Writer { plan, implied, .. } = writer;
    let dropped = plan.dropped.clone();
    let edits = plan.finish()?;

    let calendar = view.calendar.apply(edits.clone(), &Limits::default())?;
    let zones = ZoneResolver::for_calendar(&calendar.value, &view.default_zone);
    let options = ReadOptions {
        fallback_uid: Some(uid),
        ..view.options
    };
    let read = read::read(&calendar.value, &zones, budget, &options).value;
    if budget.is_exhausted() {
        return Err(ConvertError::TooLarge {
            limit: JsonLimit::Work,
        });
    }
    // Une répétition nouvelle peut prendre pour elle des exceptions reçues sans leur série.
    let found = read.get(index);
    let found = found.filter(|found| {
        read.len() == view.objects.len() && (found.fixed.is_none() || found.fixed == object.fixed)
    });
    let found = found.ok_or_else(|| ConvertError::unwritable(dates::RULE))?;
    Comparison {
        wanted: &wanted,
        read: &found.object,
        dropped: &dropped,
        implied: &implied,
        limits,
    }
    .check()?;
    Ok(edits)
}

/// `VCALENDAR` d'un seul événement, sans ses propriétés.
fn skeleton(wanted: &Object) -> Result<String> {
    let write = |out: &mut String, entry: Entry, name: &str| -> Result<()> {
        let line = entry.to_line();
        let line = line.map_err(|_| ConvertError::unwritable(name))?;
        line.fold_into(out, Newline::CrLf);
        out.push_str(Newline::CrLf.as_str());
        Ok(())
    };
    let word = |name, text: &str| Entry::new(name, Value::Text(text.into()));
    let mut out = String::from("BEGIN:VCALENDAR\r\nVERSION:2.0\r\n");
    let product = text(wanted, "prodId").unwrap_or(PRODID);
    write(&mut out, word(Property::Prodid, product), "prodId")?;
    if let Some(method) = text(wanted, "method") {
        let method = method.to_ascii_uppercase();
        write(&mut out, word(Property::Method, &method), "method")?;
    }
    out.push_str("BEGIN:VEVENT\r\n");
    let uid = text(wanted, "uid").filter(|uid| !uid.trim().is_empty());
    let uid = uid.ok_or_else(|| ConvertError::invalid("uid"))?;
    write(&mut out, word(Property::Uid, uid), "uid")?;
    if let Some(origin) = text(wanted, "recurrenceId") {
        const ZONE: &str = "recurrenceIdTimeZone";
        let origin = dates::local(origin).ok_or_else(|| ConvertError::invalid("recurrenceId"))?;
        let form = match text(wanted, ZONE) {
            Some(name) => dates::zone(name, None, ZONE)?,
            None => dates::floating(),
        };
        let entry = form.entry(Property::RecurrenceId, origin);
        write(&mut out, entry, "recurrenceId")?;
    }
    out.push_str("END:VEVENT\r\nEND:VCALENDAR\r\n");
    Ok(out)
}

pub(super) fn write_event(
    wanted: &Object,
    options: &WriteOptions<'_>,
    budget: &mut Budget,
) -> Result<String> {
    check_received(wanted, options.limits)?;
    if !wanted.contains_key("start") {
        return Err(ConvertError::invalid("start"));
    }
    let limits = Limits::default();
    let calendar = parse_calendar(skeleton(wanted)?.as_bytes(), &limits)?.value;
    let zones = ZoneResolver::for_calendar(&calendar, &Zone::Utc);
    let options = ReadOptions {
        fallback_uid: None,
        blobs: options.blobs,
        limits: options.limits,
    };
    let view = EventView::read(&calendar, &zones, budget, &options)?.value;
    let edits = edits(&view, 0, wanted, budget, true)?;
    Ok(calendar
        .apply(edits, &limits)?
        .value
        .source()
        .as_str()
        .to_string())
}
