// SPDX-License-Identifier: AGPL-3.0-only

//! Propriétés d'un carnet : nom et description, et les inconnues, gardées en XML.

use super::CONTENT_TYPE;
use crate::models::{Book, BookCreateParams, BookUpdateParams, ExpectedEntry, StoredProperty};
use lyxal_dav::{
    webdav::{
        read_stored_name, read_stored_value, stored_name, stored_value, DavCondition, DavProperty,
        DavStatus, PropertyChange, PropertyQuery, PropertyRefusal, PropertyValue,
    },
    xml::{XmlAttribute, XmlName, XmlNamespace, XmlNode, XmlStart, XmlValue},
    Limits,
};

const DATA: &str = "supported-address-data";
const COLLATIONS: &str = "supported-collation-set";
const SIZE: &str = "max-resource-size";
/// Propriétés de CardDAV que le serveur calcule (RFC 6352 §6.2, §7.1).
const PROTECTED: [&str; 5] = [
    DATA,
    COLLATIONS,
    SIZE,
    "addressbook-home-set",
    "principal-address",
];

fn carddav(local: &'static str) -> XmlName {
    XmlName::new(XmlNamespace::CardDav, local)
}

/// Fiche de la personne elle-même (Contacts d'Apple), rendue par le dossier des carnets et rangée
/// avec le carnet qui contient cette fiche.
pub(super) fn me_card() -> XmlName {
    XmlName::new(XmlNamespace::CalendarServer, "me-card")
}

/// Champ de la base d'une propriété connue.
fn field(name: &XmlName) -> Option<&'static str> {
    if name.is(&XmlNamespace::Dav, "displayname") {
        return Some("name");
    }
    name.is(&XmlNamespace::CardDav, "addressbook-description")
        .then_some("description")
}

fn is_protected(name: &XmlName) -> bool {
    (*name.namespace() == XmlNamespace::CardDav && PROTECTED.contains(&name.local()))
        || *name == me_card()
}

fn element(name: XmlName, attributes: Vec<XmlAttribute>, children: Vec<XmlNode>) -> XmlValue {
    XmlValue {
        start: XmlStart { name, attributes },
        children,
    }
}

/// Propriétés de `book` parmi celles de `query`. `allprop` ne comprend pas celles de CardDAV
/// (RFC 6352 §6.2).
pub(super) fn of(book: &Book, query: &PropertyQuery) -> Vec<DavProperty> {
    let mut all = Vec::new();
    let name = XmlName::new(XmlNamespace::Dav, "displayname");
    if query.wants(&name, true) {
        let value = PropertyValue::Text(book.name.clone());
        all.push(DavProperty { name, value });
    }
    let name = carddav("addressbook-description");
    if let Some(description) = &book.description {
        if query.wants(&name, false) {
            let value = PropertyValue::Text(description.clone());
            all.push(DavProperty { name, value });
        }
    }
    for local in [DATA, COLLATIONS, SIZE] {
        if query.wants(&carddav(local), false) {
            all.push(DavProperty {
                name: carddav(local),
                value: computed(local),
            });
        }
    }
    for stored in &book.properties {
        // Rangée par ce module : illisible, elle manque sans cacher le carnet
        let name = read_stored_name(&stored.name)
            .filter(|name| *name != me_card() && query.wants(name, true));
        let Some(name) = name else {
            continue;
        };
        match read_stored_value(&stored.value) {
            Some(value) => all.push(DavProperty {
                name,
                value: PropertyValue::Element(value),
            }),
            None => tracing::warn!("propriété de carnet illisible"),
        }
    }
    all
}

/// `me-card` rangée avec ce carnet.
pub(super) fn me_card_of(book: &Book) -> Option<DavProperty> {
    let wanted = stored_name(&me_card());
    let stored = book.properties.iter().find(|one| one.name == wanted)?;
    Some(DavProperty {
        name: me_card(),
        value: PropertyValue::Element(read_stored_value(&stored.value)?),
    })
}

/// Propriétés rangées de `book`, avec cette `me-card` ou sans ; `None` si rien ne change.
pub(super) fn with_me_card(book: &Book, value: Option<&XmlValue>) -> Option<Vec<StoredProperty>> {
    let name = stored_name(&me_card());
    let mut all = book.properties.clone();
    all.retain(|one| one.name != name);
    if let Some(value) = value.and_then(stored_value) {
        all.push(StoredProperty { name, value });
    }
    (all != book.properties).then_some(all)
}

/// Ce que le carnet accepte.
fn computed(local: &'static str) -> PropertyValue {
    let attribute = |name: &'static str, value: &str| XmlAttribute {
        name: XmlName::new(XmlNamespace::None, name),
        value: value.to_string(),
    };
    let children: Vec<XmlValue> = match local {
        DATA => ["3.0", "4.0"]
            .map(|version| {
                let kind = attribute("content-type", CONTENT_TYPE);
                let attributes = vec![kind, attribute("version", version)];
                element(carddav("address-data-type"), attributes, Vec::new())
            })
            .to_vec(),
        COLLATIONS => ["i;ascii-casemap", "i;octet", "i;unicode-casemap"]
            .map(|name| {
                let name = vec![XmlNode::Text(name.to_string())];
                element(carddav("supported-collation"), Vec::new(), name)
            })
            .to_vec(),
        _ => return PropertyValue::Text(Limits::default().max_input_bytes.to_string()),
    };
    let children = children.into_iter().map(XmlNode::Element).collect();
    PropertyValue::Element(element(carddav(local), Vec::new(), children))
}

/// Modification demandée, pas encore jugée par la base.
#[derive(Default)]
pub(super) struct Draft {
    fields: BookUpdateParams,
    stored: Vec<StoredProperty>,
    changed_stored: bool,
    /// Propriétés de la demande, pour leur rendre un refus de la base.
    names: Vec<XmlName>,
    refused: Vec<PropertyRefusal>,
}

impl Draft {
    /// Modification de `book`.
    pub(super) fn update(book: &Book, changes: &[PropertyChange]) -> Self {
        let mut draft = Self {
            stored: book.properties.clone(),
            ..Self::default()
        };
        for change in changes {
            match change {
                PropertyChange::Set(value) => draft.set(value),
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
        book: &str,
        expected: Vec<ExpectedEntry>,
    ) -> Result<(BookUpdateParams, Asked), Vec<PropertyRefusal>> {
        if !self.refused.is_empty() {
            return Err(self.refused);
        }
        let params = BookUpdateParams {
            book: book.to_string(),
            properties: self.changed_stored.then_some(self.stored),
            expected,
            ..self.fields
        };
        Ok((params, Asked(self.names)))
    }

    /// Paramètres d'une création, ou les propriétés refusées.
    pub(super) fn into_create(
        self,
        book: &str,
        expected: Vec<ExpectedEntry>,
    ) -> Result<(BookCreateParams, Asked), Vec<PropertyRefusal>> {
        if !self.refused.is_empty() {
            return Err(self.refused);
        }
        let params = BookCreateParams {
            book: book.to_string(),
            name: self.fields.name,
            description: self.fields.description,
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
        let text = value.text();
        match field(name) {
            // Sans nom, l'adresse en tient lieu
            Some("name") if text.trim().is_empty() => self.remove(name),
            Some(known) => {
                self.fields.clear.retain(|cleared| cleared != known);
                if known == "name" {
                    self.fields.name = Some(text.trim().to_string());
                } else {
                    self.fields.description = Some(text.into_owned());
                }
            }
            None if is_protected(name) => self.protect(name),
            None => {
                let Some(text) = stored_value(value) else {
                    return self.refuse(name, DavStatus::Conflict, None);
                };
                self.forget(name);
                self.stored.push(StoredProperty {
                    name: stored_name(name),
                    value: text,
                });
                self.changed_stored = true;
            }
        }
    }

    fn remove(&mut self, name: &XmlName) {
        self.names.push(name.clone());
        match field(name) {
            Some(known) => {
                if known == "name" {
                    self.fields.name = None;
                } else {
                    self.fields.description = None;
                }
                self.fields.clear.push(known.to_string());
            }
            None if is_protected(name) => self.protect(name),
            None => self.forget(name),
        }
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
            let (known, status) = match field(&name) {
                Some(known) => (known, DavStatus::Conflict),
                None => ("properties", DavStatus::InsufficientStorage),
            };
            fields.contains(&known).then_some(PropertyRefusal {
                name,
                status,
                condition: None,
            })
        });
        refused.collect()
    }
}
