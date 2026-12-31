// SPDX-License-Identifier: AGPL-3.0-only

//! Relecture : le texte produit dit-il l'objet voulu ? Même sens, quelle que soit l'écriture.

use super::{
    dates::{length, local, RULE},
    elements::text,
    jcal::is_reserved,
    people::address,
    render::{Kind, Result},
    wanted::{all_kept, group, hints, Wanted, OVERRIDES},
};
use crate::{
    civil::DAY,
    ical::Property,
    jscalendar::{
        dates::{local_text, zone_name},
        kept::ICALENDAR,
        validate::EVENT,
    },
    json::{clean, first_token, is_empty, is_unknown, ConvertError, JsonLimits, Object, Shape},
    tz::Zone,
};
use serde_json::Value as Json;
use std::collections::{BTreeSet, VecDeque};

pub(super) struct Comparison<'w> {
    pub wanted: &'w Wanted<'w>,
    pub read: &'w Object,
    /// Lignes parties avec la propriété qu'elles répétaient.
    pub dropped: &'w [Json],
    pub implied: &'w BTreeSet<String>,
    pub limits: &'w JsonLimits,
}

impl Comparison<'_> {
    /// Refuse la première propriété que le texte dit autrement.
    pub fn check(&self) -> Result<()> {
        let (old, new) = (self.wanted.old, &self.wanted.new);
        same(new, self.read)?;
        self.kept(new, self.read, None)?;
        self.hints(old, new)?;
        let refused = || ConvertError::unwritable(OVERRIDES);
        // Rien ne reste d'une exception retirée.
        if Wanted::patches(self.read).any(|(key, _)| Wanted::patch(new, key).is_none()) {
            return Err(refused());
        }
        for (key, wanted) in Wanted::patches(new) {
            let read = Wanted::patch(self.read, key);
            if read == Some(wanted) {
                continue;
            }
            let excluded = |patch: &Object| patch.contains_key("excluded");
            let Some(read) = read else {
                if wanted.is_empty() && self.implied.contains(key) {
                    continue;
                }
                return Err(refused());
            };
            if excluded(wanted) || excluded(read) {
                return Err(refused());
            }
            self.occurrence(key, wanted, read)?;
        }
        Ok(())
    }

    fn occurrence(&self, key: &str, wanted: &Object, read: &Object) -> Result<()> {
        let heads = wanted.keys().chain(read.keys());
        let heads: BTreeSet<String> = heads.map(|path| first_token(path)).collect();
        // Les durées et les heures se comparent ensemble.
        let mut names = heads;
        group(&mut names);
        names.insert("start".into());
        let before = Wanted::patch(self.wanted.old, key);
        let (_, wanted) = self.wanted.occurrences(key, &names, before, wanted)?;
        let result = Wanted {
            old: self.read,
            new: self.read.clone(),
            limits: self.limits,
        };
        let (_, read) = result.occurrences(key, &names, None, read)?;
        same(&wanted, &read)?;
        self.kept(&wanted, &read, Some(&self.wanted.new))
    }

    /// Aucune ligne gardée ne manque. Une exception neuve n'a pas celles de sa série qu'une autre
    /// propriété dit déjà.
    fn kept(&self, wanted: &Object, read: &Object, series: Option<&Object>) -> Result<()> {
        let found = all_kept(read);
        let series = series.map(all_kept).unwrap_or_default();
        for (place, wanted) in all_kept(wanted) {
            let read = found.iter().find(|(other, _)| *other == place);
            let series = series.iter().find(|(other, _)| *other == place);
            let kind = match first_token(&place).as_str() {
                "participants" => Kind::Person,
                "locations" => Kind::Place,
                "alerts" => Kind::Alarm,
                _ => Kind::Event,
            };
            for name in ["properties", "components"] {
                let read = read.map_or(&[][..], |(_, read)| list(read, name));
                let said = |line: &Json| {
                    name == "properties"
                        && is_reserved(kind, line)
                        && series.is_some_and(|(_, series)| list(series, name).contains(line))
                };
                if list(wanted, name) == read {
                    continue;
                }
                let mut rest: VecDeque<&Json> = read.iter().chain(self.dropped).collect();
                for line in list(wanted, name) {
                    match rest.iter().position(|one| same_line(one, line)) {
                        Some(place) => {
                            rest.remove(place);
                        }
                        None if said(line) => {}
                        None => return Err(ConvertError::unwritable(ICALENDAR)),
                    }
                }
            }
        }
        Ok(())
    }

    /// Les paramètres que le client change sont écrits.
    fn hints(&self, old: &Object, new: &Object) -> Result<()> {
        let [old, new, read] = [old, new, self.read].map(|object| hints(object.get(ICALENDAR)));
        let params = |hints: Option<&Object>, path: &str| {
            let params = hints.and_then(|hints| hints.get(path)?.get("parameters"));
            let mut params = params.and_then(Json::as_object).cloned();
            if let Some(params) = &mut params {
                params.remove("tzid");
            }
            params.filter(|params| !params.is_empty())
        };
        if old == new {
            return Ok(());
        }
        for path in new.into_iter().flat_map(Object::keys) {
            let wanted = params(new, path);
            if wanted != params(old, path) && wanted != params(read, path) {
                return Err(ConvertError::unwritable(&first_token(path)));
            }
        }
        Ok(())
    }
}

fn list<'o>(kept: &'o Object, name: &str) -> &'o [Json] {
    let list = kept.get(name).and_then(Json::as_array);
    list.map_or(&[], Vec::as_slice)
}

/// Lignes jCal de même sens : la casse d'un nom ne compte pas.
fn same_line(one: &Json, other: &Json) -> bool {
    if one == other {
        return true;
    }
    let (Some([name, rest @ ..]), Some([other_name, other_rest @ ..])) = (
        one.as_array().map(Vec::as_slice),
        other.as_array().map(Vec::as_slice),
    ) else {
        return false;
    };
    let names = name.as_str().zip(other_name.as_str());
    names.is_some_and(|(one, other)| one.eq_ignore_ascii_case(other)) && rest == other_rest
}

/// Compare deux événements, exceptions et `iCalendar` mis à part.
fn same(wanted: &Object, read: &Object) -> Result<()> {
    let mut read_normal = normal(read);
    let mut wanted_normal = normal(wanted);
    complete(&mut wanted_normal, &mut read_normal);
    let names = wanted_normal.keys().chain(read_normal.keys());
    for name in names {
        let (one, two) = (wanted_normal.get(name), read_normal.get(name));
        // Ce qui n'a pas changé n'a pas à être dit mieux qu'avant.
        if one != two && wanted.get(name) != read.get(name) {
            return Err(ConvertError::unwritable(name));
        }
    }
    Ok(())
}

fn normal(event: &Object) -> Object {
    const DEFAULTS: [(&str, &str); 3] = [
        ("freeBusyStatus", "busy"),
        ("privacy", "public"),
        ("descriptionContentType", "text/plain"),
    ];
    let shape = Shape::Object(&EVENT);
    let days = event.get("showWithoutTime") == Some(&Json::Bool(true));
    let zone = text(event, "timeZone").and_then(Zone::iana);
    let mut out = Object::new();
    for (name, value) in event {
        if ["@type", "version", "prodId", ICALENDAR, OVERRIDES].contains(&name.as_str()) {
            continue;
        }
        let shape = shape.child(name, value);
        let mut value = clean(shape, &shape.without(value, &[ICALENDAR]));
        let word = value.as_str();
        let is_default = match name.as_str() {
            "showWithoutTime" => value == false,
            "priority" | "sequence" => value == 0,
            "duration" => word.and_then(length) == Some((0, 0)),
            _ => DEFAULTS.contains(&(name.as_str(), word.unwrap_or_default())),
        };
        if is_default || (is_empty(&value) && !is_unknown(shape)) {
            continue;
        }
        match (name.as_str(), &mut value) {
            ("duration", Json::String(text)) => canonical_length(text),
            ("timeZone" | "endTimeZone", Json::String(name)) => canonical_zone(name),
            (RULE, Json::Object(rule)) => canonical_rule(rule, days, zone.as_ref()),
            ("participants", Json::Object(people)) => {
                for person in people.values_mut().filter_map(Json::as_object_mut) {
                    for name in ["isOwner", "expectReply"] {
                        if person.get(name) == Some(&Json::Bool(false)) {
                            person.remove(name);
                        }
                    }
                }
            }
            ("alerts", Json::Object(alerts)) => {
                for alert in alerts.values_mut().filter_map(Json::as_object_mut) {
                    canonical_alarm(alert);
                }
            }
            _ => {}
        }
        out.insert(name.clone(), value);
    }
    out
}

/// Jours et secondes : `PT90M` vaut `PT1H30M`, un jour ne vaut pas 24 heures.
fn canonical_length(text: &mut String) {
    let negative = text.starts_with('-');
    if let Some((days, seconds)) = length(text.trim_start_matches(['-', '+'])) {
        let sign = if negative && (days, seconds) != (0, 0) {
            "-"
        } else {
            ""
        };
        *text = format!("{sign}{days} {seconds}");
    }
}

fn canonical_zone(name: &mut String) {
    if let Some(known) = Zone::iana(name).as_ref().and_then(zone_name) {
        *name = known;
    }
}

fn canonical_rule(rule: &mut Object, days: bool, zone: Option<&Zone>) {
    for (name, default) in [
        ("skip", Json::from("omit")),
        ("interval", 1.into()),
        ("firstDayOfWeek", "mo".into()),
    ] {
        if rule.get(name) == Some(&default) {
            rule.remove(name);
        }
    }
    let calendar = text(rule, "rscale");
    if calendar.is_some_and(|name| name.eq_ignore_ascii_case("gregorian")) {
        rule.remove("rscale");
    }
    if let Some(until) = text(rule, "until").and_then(local) {
        let until = match zone {
            None if days => until.div_euclid(DAY) * DAY,
            None => until,
            // Une heure sautée au printemps n'a pas d'autre écriture.
            Some(zone) => zone.local(zone.instant(until)),
        };
        rule.insert("until".into(), local_text(until).into());
    }
}

fn canonical_alarm(alert: &mut Object) {
    alert.entry("action").or_insert_with(|| "display".into());
    let Some(Json::Object(trigger)) = alert.get_mut("trigger") else {
        return;
    };
    if trigger
        .get("relativeTo")
        .is_some_and(|edge| edge == "start")
    {
        trigger.remove("relativeTo");
    }
    if let Some(Json::String(offset)) = trigger.get_mut("offset") {
        canonical_length(offset);
    }
}

/// Ce que la lecture ajoute d'elle-même n'est pas une différence.
fn complete(wanted: &mut Object, read: &mut Object) {
    let count = |object: &Object| {
        let all = object.get("locations").and_then(Json::as_object);
        all.map_or(0, Object::len)
    };
    if count(read) <= 1 && count(wanted) <= 1 {
        wanted.remove("mainLocationId");
        read.remove("mainLocationId");
    }
    if let (Some(Json::Object(wanted)), Some(Json::Object(read))) =
        (wanted.get("links"), read.get_mut("links"))
    {
        for (key, link) in read {
            // Un contenu joint dit lui-même son type.
            let is_silent = wanted
                .get(key)
                .is_some_and(|one| one.get("contentType").is_none());
            if let Some(link) = link.as_object_mut().filter(|_| is_silent) {
                let own = link.contains_key("blobId")
                    || text(link, "href").is_some_and(|href| href.starts_with("data:"));
                if own {
                    link.remove("contentType");
                }
            }
        }
    }
    complete_organizer(wanted, read);
}

/// L'organisateur est toujours un participant.
fn complete_organizer(wanted: &mut Object, read: &mut Object) {
    const PEOPLE: &str = "participants";
    let identity = |uri: &str| address(Property::Attendee, uri).map(|(_, identity)| identity);
    let Some(organizer) = text(read, "organizerCalendarAddress").and_then(identity) else {
        return;
    };
    let sender = read.get("sentBy").cloned();
    let has = wanted.contains_key(PEOPLE);
    let Some(Json::Object(found)) = read.get_mut(PEOPLE) else {
        return;
    };
    let known = wanted.get(PEOPLE).and_then(Json::as_object).cloned();
    let known = known.unwrap_or_default();
    found.retain(|key, person| {
        let Some(person) = person.as_object_mut() else {
            return true;
        };
        let address = person.get("calendarAddress").and_then(Json::as_str);
        if address.and_then(identity).as_ref() != Some(&organizer) {
            return true;
        }
        let wanted = known.get(key);
        let said = |name: &str| wanted.is_some_and(|one| one.get(name).is_some());
        if !said("isOwner") {
            person.remove("isOwner");
        }
        if !said("sentBy") && person.get("sentBy") == sender.as_ref() {
            person.remove("sentBy");
        }
        wanted.is_some() || person.len() > 1
    });
    if found.is_empty() && !has {
        read.remove(PEOPLE);
    }
}
