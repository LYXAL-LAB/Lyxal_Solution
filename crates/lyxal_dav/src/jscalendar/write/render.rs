// SPDX-License-Identifier: AGPL-3.0-only

//! Lignes que demande un objet, propriété par propriété. L'objet lu et l'objet voulu passent par
//! ici ; seules les lignes qui diffèrent sont réécrites.

use super::{elements, people, places};
use crate::{
    ical::{Entry, Property, Value},
    jscalendar::{
        extensions::is_reserved,
        kept::{path, ICALENDAR},
        trace::Trace,
        validate::{ALERT, EVENT, LOCATION, PARTICIPANT},
    },
    json::{self, parse_pointer, ConvertError, Object, ReadOptions, Type},
    text::{is_token, is_writable, Caret, Param},
};
use serde_json::Value as Json;
use std::collections::BTreeMap;

/// Composant à écrire.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    Event,
    Place,
    Person,
    Alarm,
}

impl Kind {
    pub fn name(self) -> &'static str {
        match self {
            Self::Event => "VEVENT",
            Self::Place => "VLOCATION",
            Self::Person => "PARTICIPANT",
            Self::Alarm => "VALARM",
        }
    }

    pub fn object_type(self) -> &'static Type {
        match self {
            Self::Event => &EVENT,
            Self::Place => &LOCATION,
            Self::Person => &PARTICIPANT,
            Self::Alarm => &ALERT,
        }
    }
}

/// Élément écrit en composant.
#[derive(PartialEq)]
pub(super) struct Child {
    pub kind: Kind,
    pub object: Object,
    pub key: String,
    /// Clé qu'aurait l'élément sans `JSID`.
    pub derived: String,
    pub uid: Option<String>,
}

/// Ce que demande un objet.
#[derive(Default)]
pub(super) struct Rendered {
    /// Par propriété ou élément, comme dans [`Trace::lines`].
    pub lines: BTreeMap<String, Vec<Entry>>,
    pub children: BTreeMap<String, Child>,
    /// `JSPROP`, par chemin.
    pub extensions: BTreeMap<String, Entry>,
}

pub(super) struct Renderer<'r> {
    pub options: &'r ReadOptions<'r>,
    pub kind: Kind,
    /// Lignes existantes : un élément garde sa forme.
    pub trace: &'r Trace,
    hints: Option<&'r Object>,
    /// `UID` des alarmes, par clé.
    pub alarms: &'r BTreeMap<String, String>,
    pub out: Rendered,
}

pub(super) type Result<T> = std::result::Result<T, ConvertError>;

pub(super) fn render<'r>(
    options: &'r ReadOptions<'r>,
    kind: Kind,
    object: &'r Object,
    trace: &'r Trace,
    alarms: &'r BTreeMap<String, String>,
) -> Result<Rendered> {
    let mut renderer = Renderer {
        options,
        kind,
        trace,
        hints: object
            .get(ICALENDAR)
            .and_then(|kept| kept.get("convertedProperties"))
            .and_then(Json::as_object),
        alarms,
        out: Rendered::default(),
    };
    if trace.applied.is_empty() {
        renderer.all(object)?;
        return Ok(renderer.out);
    }
    // Ce qu'un `JSPROP` dit déjà continue d'y être dit.
    let mut rest = object.clone();
    for (pointer, _) in &trace.applied {
        let Some(place) = parse_pointer(pointer, options.limits) else {
            continue;
        };
        if let Some(value) = json::find(&rest, &place).cloned() {
            json::set(&mut rest, &place, &Json::Null);
            renderer.extension(pointer.clone(), &value)?;
        }
    }
    renderer.all(&rest)?;
    Ok(renderer.out)
}

impl Renderer<'_> {
    fn all(&mut self, object: &Object) -> Result<()> {
        for (name, value) in object {
            match (self.kind, name.as_str()) {
                // Dites par leurs propres lignes, ou par une autre propriété.
                (_, "@type" | ICALENDAR | "descriptionContentType") => {}
                (Kind::Event, "locale") if says_text(object, "title") => {}
                (
                    Kind::Event,
                    "version"
                    | "uid"
                    | "prodId"
                    | "method"
                    | "privacy"
                    | "recurrenceId"
                    | "recurrenceIdTimeZone"
                    | "recurrenceRule"
                    | "recurrenceOverrides"
                    | "start"
                    | "timeZone"
                    | "duration"
                    | "endTimeZone"
                    | "showWithoutTime"
                    | "mainLocationId"
                    | "sentBy"
                    | "organizerCalendarAddress"
                    | "locations"
                    | "participants",
                ) => {}
                (Kind::Event | Kind::Person, "description") => self.description(object)?,
                (Kind::Event | Kind::Person | Kind::Place, "links") => {
                    elements::links(self, value)?;
                }
                (Kind::Event, "virtualLocations") => elements::conferences(self, value)?,
                (Kind::Event, "relatedTo") => elements::relations(self, value)?,
                (Kind::Event, "alerts") => elements::alarms(self, value)?,
                (Kind::Event, _) => self.scalar(object, name, value)?,
                (Kind::Place, _) => places::component(self, name, value)?,
                (Kind::Person, _) => people::component(self, name, value)?,
                (Kind::Alarm, _) => elements::alarm(self, name, value)?,
            }
        }
        if self.kind == Kind::Event {
            places::render(self, object)?;
            people::render(self, object)?;
        }
        Ok(())
    }

    fn scalar(&mut self, object: &Object, name: &str, value: &Json) -> Result<()> {
        let refused = || ConvertError::unwritable(name);
        let text = value.as_str().unwrap_or_default();
        let entry = match name {
            "title" if says_text(object, name) => {
                let entry = Entry::new(Property::Summary, Value::Text(text.into()));
                match object.get("locale").and_then(Json::as_str) {
                    Some(locale) => entry.with_param(Param::new("LANGUAGE", locale)),
                    None => entry,
                }
            }
            "title" => return Ok(()),
            "color" => Entry::new(Property::Color, Value::Text(text.into())),
            "status" => Entry::new(Property::Status, Value::Text(text.to_ascii_uppercase())),
            "freeBusyStatus" => {
                let word = match text {
                    "busy" => "OPAQUE",
                    "free" => "TRANSPARENT",
                    _ => return Err(refused()),
                };
                Entry::new(Property::Transp, Value::Text(word.into()))
            }
            "priority" | "sequence" => {
                let property = match name {
                    "priority" => Property::Priority,
                    _ => Property::Sequence,
                };
                let number = value.as_i64().ok_or_else(refused)?;
                Entry::new(property, Value::Integer(number))
            }
            "created" => Entry::new(Property::Created, instant(text).ok_or_else(refused)?),
            "updated" => Entry::new(Property::Dtstamp, instant(text).ok_or_else(refused)?),
            "keywords" => {
                let mut texts = keys(value).map(|text| Value::Text(text.into()));
                let Some(first) = texts.next() else {
                    return Ok(());
                };
                texts.fold(Entry::new(Property::Categories, first), Entry::with_value)
            }
            "categories" => {
                for uri in keys(value) {
                    let entry = Entry::new(Property::Concept, Value::Uri(uri.into()));
                    self.line(name, name, entry);
                }
                return Ok(());
            }
            _ => return self.extension(path(&[name]), value),
        };
        self.line(name, name, entry);
        Ok(())
    }

    /// Texte mis en forme : `STYLED-DESCRIPTION`, sauf si la ligne existante est une
    /// `DESCRIPTION`.
    fn description(&mut self, object: &Object) -> Result<()> {
        const NAME: &str = "description";
        let format = object.get("descriptionContentType").and_then(Json::as_str);
        if !says_text(object, NAME) {
            return match format {
                Some(format) => {
                    self.extension("descriptionContentType".into(), &format.to_string().into())
                }
                None => Ok(()),
            };
        }
        let format = format.filter(|format| !format.trim().is_empty());
        let styled = self.hint_name(NAME) == Some("styled-description")
            || format.is_some_and(|format| !format.eq_ignore_ascii_case("text/plain"));
        let name = if styled {
            Property::StyledDescription
        } else {
            Property::Description
        };
        let text = object.get(NAME).and_then(Json::as_str).unwrap_or_default();
        let mut entry = Entry::new(name, Value::Text(text.into()));
        if let Some(format) = format {
            entry = entry.with_param(Param::new("FMTTYPE", format));
        }
        self.line(NAME, NAME, entry);
        Ok(())
    }

    /// Ajoute une ligne, avec les paramètres que la lecture a gardés pour ce chemin.
    pub fn line(&mut self, role: &str, path: &str, entry: Entry) {
        let entry = self.with_hint(path, entry);
        self.out.lines.entry(role.into()).or_default().push(entry);
    }

    pub fn with_hint(&self, path: &str, entry: Entry) -> Entry {
        let params = self.hint(path).and_then(|hint| hint.get("parameters"));
        with_params(entry, params)
    }

    fn hint(&self, path: &str) -> Option<&Json> {
        self.hints?.get(path)
    }

    /// Propriété d'origine.
    pub fn hint_name(&self, path: &str) -> Option<&str> {
        self.hint(path)?.get("name")?.as_str()
    }

    /// Propriété que seul un `JSPROP` sait dire.
    pub fn extension(&mut self, pointer: String, value: &Json) -> Result<()> {
        let name = || pointer.split('/').next().unwrap_or_default();
        let place = parse_pointer(&pointer, self.options.limits);
        let place = place.filter(|place| !is_reserved(place, self.kind.object_type()));
        if place.is_none() {
            return Err(ConvertError::unwritable(name()));
        }
        let entry = Entry::new(Property::parse("JSPROP"), Value::Text(value.to_string()));
        let entry = entry.with_param(Param::new("JSPTR", pointer.as_str()));
        self.out.extensions.insert(pointer, entry);
        Ok(())
    }

    /// Propriétés d'un élément qu'aucune ligne ne dit.
    pub fn unsaid(&mut self, place: &[&str], element: &Object, said: &[&str]) -> Result<()> {
        let mut names = place.to_vec();
        for (name, value) in element {
            if name != "@type" && name != ICALENDAR && !said.contains(&name.as_str()) {
                names.push(name);
                self.extension(path(&names), value)?;
                names.pop();
            }
        }
        Ok(())
    }
}

/// Ajoute des paramètres jCal, sans remplacer ceux de la ligne. Un paramètre lu qui ne peut pas
/// se réécrire (caractère de contrôle) n'empêche pas de changer sa ligne : la relecture refuse
/// seulement celui que le client a voulu.
pub(super) fn with_params(mut entry: Entry, params: Option<&Json>) -> Entry {
    let params = params.and_then(Json::as_object);
    for (name, value) in params.into_iter().flatten() {
        let known = ["value", "jsid"].contains(&name.as_str());
        if known || !is_token(name) || entry.param(name).is_some() {
            continue;
        }
        let param = param(name, value);
        if is_writable(&param, Caret::Encoded) {
            entry = entry.with_param(param);
        }
    }
    entry
}

/// Paramètre jCal.
pub(super) fn param(name: &str, value: &Json) -> Param {
    let text = |value: &Json| match value {
        Json::String(text) => text.clone(),
        other => other.to_string(),
    };
    let values = match value {
        Json::Array(values) => values.iter().map(text).collect(),
        value => vec![text(value)],
    };
    Param::with_values(name.to_ascii_uppercase(), values)
}

/// `JSID` d'une ligne, si sa clé ne se retrouve pas sans lui.
pub(super) fn identified(entry: Entry, key: &str, derived: &str) -> Entry {
    if key == derived {
        entry
    } else {
        entry.with_param(Param::new("JSID", key))
    }
}

/// Clés d'un ensemble.
pub(super) fn keys(set: &Json) -> impl Iterator<Item = &str> {
    let set = set.as_object().into_iter().flatten();
    set.map(|(key, _)| key.as_str())
}

/// Paramètre à plusieurs valeurs, tiré d'un ensemble.
pub(super) fn listed(entry: Entry, name: &str, set: Option<&Json>, upper: bool) -> Entry {
    let values: Vec<String> = set
        .into_iter()
        .flat_map(keys)
        .map(|key| match upper {
            true => key.to_ascii_uppercase(),
            false => key.to_string(),
        })
        .collect();
    if values.is_empty() {
        entry
    } else {
        entry.with_param(Param::with_values(name, values))
    }
}

pub(super) fn says_text(object: &Object, name: &str) -> bool {
    let text = object.get(name).and_then(Json::as_str);
    text.is_some_and(|text| !text.trim().is_empty())
}

/// `UTCDateTime`.
pub(super) fn instant(text: &str) -> Option<Value> {
    let local = text.strip_suffix('Z')?.parse().ok()?;
    Some(Value::DateTime(crate::ical::DateTime { local, utc: true }))
}
