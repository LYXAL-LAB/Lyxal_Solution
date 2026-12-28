// SPDX-License-Identifier: AGPL-3.0-only

//! Propriétés d'un agenda : celles que la base connaît, et les inconnues, gardées en XML.

use super::CONTENT_TYPE;
use crate::models::{
    Calendar, CalendarCreateParams, CalendarUpdateParams, ExpectedEntry, StoredProperty,
};
use crate::object::MAX_ATTENDEES;
use jiff::Timestamp;
use lyxal_dav::{
    ical::{write_calendar, ComponentDraft},
    tz::{calendar_zone, time_zone_component, Zone},
    webdav::{
        DavCondition, DavProperty, DavStatus, PropertyChange, PropertyQuery, PropertyRefusal,
        PropertyValue,
    },
    xml::{
        XmlAttribute, XmlEvent, XmlLimits, XmlName, XmlNamespace, XmlNode, XmlReader, XmlStart,
        XmlValue, XmlWriter,
    },
    Limits,
};

/// 1ᵉʳ janvier 2020 : les fuseaux rendus décrivent les règles d'aujourd'hui, pas l'histoire.
const ZONE_SINCE: i64 = 1_577_836_800;

/// Propriétés que la base connaît, et leur champ.
const KNOWN: [(Known, XmlNamespace, &str, &str); 7] = [
    (Known::Name, XmlNamespace::Dav, "displayname", "name"),
    (
        Known::Description,
        XmlNamespace::CalDav,
        "calendar-description",
        "description",
    ),
    (Known::Color, XmlNamespace::Apple, "calendar-color", "color"),
    (
        Known::Order,
        XmlNamespace::Apple,
        "calendar-order",
        "sort_order",
    ),
    (
        Known::Zone,
        XmlNamespace::CalDav,
        "calendar-timezone",
        "timezone",
    ),
    (
        Known::ZoneName,
        XmlNamespace::CalDav,
        "calendar-timezone-id",
        "timezone",
    ),
    (
        Known::Transparency,
        XmlNamespace::CalDav,
        "schedule-calendar-transp",
        "transparent",
    ),
];

/// Propriétés de CalDAV que le serveur calcule (RFC 4791 §5.2, RFC 6638 §9).
const PROTECTED: [&str; 11] = [
    COMPONENTS,
    DATA,
    COLLATIONS,
    SIZE,
    "min-date-time",
    "max-date-time",
    "max-instances",
    ATTENDEES,
    "calendar-home-set",
    "calendar-user-address-set",
    "schedule-tag",
];
const COMPONENTS: &str = "supported-calendar-component-set";
const DATA: &str = "supported-calendar-data";
const COLLATIONS: &str = "supported-collation-set";
const SIZE: &str = "max-resource-size";
const ATTENDEES: &str = "max-attendees-per-instance";

#[derive(Clone, Copy, PartialEq, Eq)]
enum Known {
    Name,
    Description,
    Color,
    Order,
    Zone,
    ZoneName,
    Transparency,
}

impl Known {
    fn find(name: &XmlName) -> Option<(Self, &'static str)> {
        let mut all = KNOWN.iter();
        let found = all.find(|(_, namespace, local, _)| name.is(namespace, local));
        found.map(|&(known, _, _, field)| (known, field))
    }

    /// Valeur d'un agenda ; `None` s'il n'en a pas.
    fn value(self, calendar: &Calendar) -> Option<PropertyValue> {
        let text = match self {
            Self::Name => Some(calendar.name.clone()),
            Self::Description => calendar.description.clone(),
            Self::Color => calendar.color.clone(),
            Self::Order => calendar.sort_order.map(|order| order.to_string()),
            Self::Zone => calendar.timezone.as_deref().and_then(zone_text),
            Self::ZoneName => calendar.timezone.clone(),
            Self::Transparency => {
                let kind = if calendar.transparent {
                    "transparent"
                } else {
                    "opaque"
                };
                let kind = element(caldav(kind), Vec::new(), Vec::new());
                return Some(PropertyValue::Element(element(
                    caldav("schedule-calendar-transp"),
                    Vec::new(),
                    vec![XmlNode::Element(kind)],
                )));
            }
        };
        text.map(PropertyValue::Text)
    }
}

fn caldav(local: &'static str) -> XmlName {
    XmlName::new(XmlNamespace::CalDav, local)
}

fn element(name: XmlName, attributes: Vec<XmlAttribute>, children: Vec<XmlNode>) -> XmlValue {
    XmlValue {
        start: XmlStart { name, attributes },
        children,
    }
}

/// Propriétés de `calendar` parmi celles de `query`. `allprop` ne comprend pas celles de CalDAV
/// (RFC 4791 §5.2).
pub(super) fn of(calendar: &Calendar, query: &PropertyQuery) -> Vec<DavProperty> {
    let mut all = Vec::new();
    for (known, namespace, local, _) in KNOWN {
        let name = XmlName::new(namespace, local);
        if query.wants(&name, known == Known::Name) {
            let value = known.value(calendar);
            all.extend(value.map(|value| DavProperty { name, value }));
        }
    }
    for local in [COMPONENTS, DATA, COLLATIONS, SIZE, ATTENDEES] {
        if query.wants(&caldav(local), false) {
            all.push(DavProperty {
                name: caldav(local),
                value: computed(local, calendar),
            });
        }
    }
    for stored in &calendar.properties {
        // Rangée par ce module : illisible, elle manque sans cacher l'agenda
        let Some(name) = expanded(&stored.name).filter(|name| query.wants(name, true)) else {
            continue;
        };
        match read_element(&stored.value) {
            Some(value) => all.push(DavProperty {
                name,
                value: PropertyValue::Element(value),
            }),
            None => tracing::warn!("propriété d'agenda illisible"),
        }
    }
    all
}

/// Ce que l'agenda accepte.
fn computed(local: &'static str, calendar: &Calendar) -> PropertyValue {
    let attribute = |name: &'static str, value: &str| XmlAttribute {
        name: XmlName::new(XmlNamespace::None, name),
        value: value.to_string(),
    };
    let children = match local {
        COMPONENTS => {
            let accepted = calendar.components.iter();
            let one = |name: &String| (caldav("comp"), vec![attribute("name", name)], Vec::new());
            accepted.map(one).collect()
        }
        DATA => {
            let version = attribute("version", "2.0");
            let kind = attribute("content-type", CONTENT_TYPE);
            vec![(caldav("calendar-data"), vec![kind, version], Vec::new())]
        }
        COLLATIONS => ["i;ascii-casemap", "i;octet"]
            .map(|name| {
                let name = vec![XmlNode::Text(name.to_string())];
                (caldav("supported-collation"), Vec::new(), name)
            })
            .to_vec(),
        SIZE => return PropertyValue::Text(Limits::default().max_input_bytes.to_string()),
        _ => return PropertyValue::Text(MAX_ATTENDEES.to_string()),
    };
    let children = children.into_iter();
    let children = children
        .map(|(name, attributes, children)| XmlNode::Element(element(name, attributes, children)));
    PropertyValue::Element(element(caldav(local), Vec::new(), children.collect()))
}

fn expanded(name: &str) -> Option<XmlName> {
    let (namespace, local) = name.strip_prefix('{')?.split_once('}')?;
    let namespace = XmlNamespace::from_uri(namespace);
    Some(XmlName::new(namespace, local.to_string()))
}

fn stored_name(name: &XmlName) -> String {
    format!("{{{}}}{}", name.namespace().uri(), name.local())
}

fn read_element(text: &str) -> Option<XmlValue> {
    let mut reader = XmlReader::new(text.as_bytes(), XmlLimits::default()).ok()?;
    match reader.next().ok()? {
        Some(XmlEvent::Start(start)) => reader.read_value(start).ok(),
        _ => None,
    }
}

/// Modification demandée, pas encore jugée par la base.
#[derive(Default)]
pub(super) struct Draft {
    fields: CalendarUpdateParams,
    components: Option<Vec<String>>,
    stored: Vec<StoredProperty>,
    changed_stored: bool,
    /// Propriétés de la demande, pour leur rendre un refus de la base.
    names: Vec<XmlName>,
    refused: Vec<PropertyRefusal>,
}

impl Draft {
    /// Modification de `calendar`.
    pub(super) fn update(calendar: &Calendar, changes: &[PropertyChange]) -> Self {
        let mut draft = Self {
            stored: calendar.properties.clone(),
            ..Self::default()
        };
        for change in changes {
            match change {
                PropertyChange::Set(value)
                    if !value.start.name.is(&XmlNamespace::CalDav, COMPONENTS) =>
                {
                    draft.set(value);
                }
                PropertyChange::Set(value) => draft.protect(&value.start.name),
                PropertyChange::Remove(name) => draft.remove(name),
            }
        }
        draft
    }

    /// Création avec ces propriétés.
    pub(super) fn create(properties: &[XmlValue]) -> Self {
        let mut draft = Self::default();
        for value in properties {
            draft.set(value);
        }
        draft
    }

    /// Paramètres d'une modification, ou les propriétés refusées.
    pub(super) fn into_update(
        self,
        calendar: &str,
        expected: Vec<ExpectedEntry>,
    ) -> Result<(CalendarUpdateParams, Asked), Vec<PropertyRefusal>> {
        if !self.refused.is_empty() {
            return Err(self.refused);
        }
        let params = CalendarUpdateParams {
            calendar: calendar.to_string(),
            properties: self.changed_stored.then_some(self.stored),
            expected,
            ..self.fields
        };
        Ok((params, Asked(self.names)))
    }

    /// Paramètres d'une création, ou les propriétés refusées.
    pub(super) fn into_create(
        self,
        calendar: &str,
        expected: Vec<ExpectedEntry>,
    ) -> Result<(CalendarCreateParams, Asked), Vec<PropertyRefusal>> {
        if !self.refused.is_empty() {
            return Err(self.refused);
        }
        let params = CalendarCreateParams {
            calendar: calendar.to_string(),
            name: self.fields.name,
            components: self.components,
            description: self.fields.description,
            color: self.fields.color,
            sort_order: self.fields.sort_order,
            transparent: self.fields.transparent,
            timezone: self.fields.timezone,
            properties: Some(self.stored),
            expected,
        };
        Ok((params, Asked(self.names)))
    }

    fn refuse(&mut self, name: &XmlName, status: DavStatus, condition: Option<DavCondition>) {
        self.refused.push(PropertyRefusal {
            name: name.clone(),
            status,
            condition,
        });
    }

    fn protect(&mut self, name: &XmlName) {
        let condition = Some(DavCondition::ProtectedProperty);
        self.refuse(name, DavStatus::Forbidden, condition);
    }

    fn set(&mut self, value: &XmlValue) {
        let name = &value.start.name;
        self.names.push(name.clone());
        let Some((known, field)) = Known::find(name) else {
            return self.set_other(value);
        };
        let text = value.text();
        let text = text.trim();
        self.fields.clear.retain(|cleared| cleared != field);
        let fields = &mut self.fields;
        let taken = match known {
            // Sans nom, l'adresse en tient lieu
            Known::Name | Known::Color | Known::Zone | Known::ZoneName if text.is_empty() => {
                self.remove(name);
                true
            }
            Known::Name => {
                fields.name = Some(text.to_string());
                true
            }
            Known::Description => {
                fields.description = Some(value.text().into_owned());
                true
            }
            Known::Color => {
                fields.color = Some(text.to_string());
                true
            }
            Known::Order => {
                fields.sort_order = text.parse().ok();
                fields.sort_order.is_some()
            }
            Known::ZoneName => {
                fields.timezone = Zone::iana(text).and_then(|zone| zone_name(&zone));
                fields.timezone.is_some()
            }
            Known::Zone => {
                fields.timezone = calendar_zone(&value.text()).and_then(|zone| zone_name(&zone));
                if fields.timezone.is_none() {
                    let condition = Some(DavCondition::ValidCalendarData);
                    self.refuse(name, DavStatus::Forbidden, condition);
                }
                true
            }
            Known::Transparency => {
                let is = |kind: &'static str| {
                    let mut children = value.children.iter();
                    children.any(|child| matches!(child, XmlNode::Element(one) if one.start.name == caldav(kind)))
                };
                fields.transparent = Some(is("transparent"));
                is("transparent") || is("opaque")
            }
        };
        if !taken {
            self.refuse(name, DavStatus::Conflict, None);
        }
    }

    fn set_other(&mut self, value: &XmlValue) {
        let name = &value.start.name;
        if name.is(&XmlNamespace::CalDav, COMPONENTS) {
            let named = value.children.iter().filter_map(|child| match child {
                XmlNode::Element(comp) if comp.start.name == caldav("comp") => {
                    comp.start.attribute(&XmlNamespace::None, "name")
                }
                _ => None,
            });
            // Le reste (`VFREEBUSY`, `VTIMEZONE`) n'est pas une sorte d'objet ; le logiciel relit
            // ce qui a été retenu
            let mut kept: Vec<_> = named.map(str::to_ascii_uppercase).collect();
            kept.retain(|name| matches!(name.as_str(), "VEVENT" | "VTODO" | "VJOURNAL"));
            kept.sort();
            kept.dedup();
            if kept.is_empty() {
                self.refuse(name, DavStatus::Conflict, None);
            }
            self.components = Some(kept);
            return;
        }
        if *name.namespace() == XmlNamespace::CalDav && PROTECTED.contains(&name.local()) {
            return self.protect(name);
        }
        let mut xml = XmlWriter::fragment(String::new());
        let written = xml.value(value).and_then(|()| xml.finish());
        let Ok(text) = written else {
            return self.refuse(name, DavStatus::Conflict, None);
        };
        self.forget(name);
        self.stored.push(StoredProperty {
            name: stored_name(name),
            value: text,
        });
        self.changed_stored = true;
    }

    fn remove(&mut self, name: &XmlName) {
        self.names.push(name.clone());
        let Some((known, field)) = Known::find(name) else {
            if *name.namespace() == XmlNamespace::CalDav && PROTECTED.contains(&name.local()) {
                return self.protect(name);
            }
            return self.forget(name);
        };
        let fields = &mut self.fields;
        match known {
            Known::Name => fields.name = None,
            Known::Description => fields.description = None,
            Known::Color => fields.color = None,
            Known::Order => fields.sort_order = None,
            Known::Zone | Known::ZoneName => fields.timezone = None,
            Known::Transparency => {
                fields.transparent = Some(false);
                return;
            }
        }
        fields.clear.push(field.to_string());
    }

    fn forget(&mut self, name: &XmlName) {
        let name = stored_name(name);
        let count = self.stored.len();
        self.stored.retain(|stored| stored.name != name);
        self.changed_stored |= self.stored.len() != count;
    }
}

/// Propriétés demandées, pour leur rendre un refus de la base.
pub(super) struct Asked(Vec<XmlName>);

impl Asked {
    /// Refus des propriétés dont la base a refusé le champ. Vide : le refus ne vient pas d'elles.
    pub(super) fn refusals<'f>(
        self,
        fields: impl Iterator<Item = &'f str>,
    ) -> Vec<PropertyRefusal> {
        let fields: Vec<_> = fields.collect();
        let refused = self.0.into_iter().filter_map(|name| {
            let (field, status) = match Known::find(&name) {
                Some((_, field)) => (field, DavStatus::Conflict),
                None => ("properties", DavStatus::InsufficientStorage),
            };
            fields.contains(&field).then_some(PropertyRefusal {
                name,
                status,
                condition: None,
            })
        });
        refused.collect()
    }
}

/// Nom de la base IANA.
fn zone_name(zone: &Zone) -> Option<String> {
    match zone {
        Zone::Utc => Some("UTC".to_string()),
        Zone::Iana(zone) => zone.iana_name().map(str::to_string),
        _ => None,
    }
}

/// `VCALENDAR` qui définit ce fuseau.
fn zone_text(name: &str) -> Option<String> {
    let Some(Zone::Iana(zone)) = Zone::iana(name) else {
        // UTC ne s'écrit pas en `VTIMEZONE`
        return None;
    };
    let since = Timestamp::from_second(ZONE_SINCE).ok()?;
    let mut calendar = ComponentDraft::calendar("-//Lyxal//Lyxal Calendar//FR");
    calendar
        .children
        .push(time_zone_component(name, &zone, since, None));
    write_calendar(&calendar, &Limits::default()).ok()
}
