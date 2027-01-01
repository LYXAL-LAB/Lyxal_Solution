// SPDX-License-Identifier: AGPL-3.0-only

//! Champs d'un contact à ranger à côté de son texte, pour l'afficher et le chercher (écrit pour
//! Lyxal).

use super::{
    date::PartialDate,
    model::{Entry, Vcard},
    names::Property,
    value::{is_uri, Value},
};
use crate::Address;
use jiff::Timestamp;
use std::{collections::HashSet, fmt};

/// Résumé d'une carte. `Debug` n'écrit ni nom, ni adresse.
#[derive(Clone, PartialEq, Eq)]
pub struct ContactProjection {
    /// `UID`, tel qu'écrit.
    pub uid: Option<String>,
    /// Sorte de contact.
    pub kind: CardKind,
    /// Nom à afficher : `FN`, sinon composé de `N`, sinon l'organisation, sinon une adresse ou un
    /// numéro. Vide si la carte n'a rien de tout cela.
    pub display_name: String,
    /// Prénom : celui de `N`.
    pub given: Option<String>,
    /// Nom de famille : celui de `N`, sans ce qu'il répète d'un second nom (RFC 9554 §2.2).
    pub surname: Option<String>,
    /// `CREATED` ; absent si l'instant n'est pas entier.
    pub created: Option<Timestamp>,
    /// `REV` ; absent si l'instant n'est pas entier.
    pub updated: Option<Timestamp>,
    /// Organisation, sans ses services.
    pub organization: Option<String>,
    /// Adresses électroniques, sans doublon, dans l'ordre du texte.
    pub emails: Vec<Address>,
    /// Membres d'un groupe, dans l'ordre du texte.
    pub members: Vec<MemberRef>,
    /// La carte a une photo, incluse ou à une adresse.
    pub has_photo: bool,
}

impl fmt::Debug for ContactProjection {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ContactProjection")
            .field("kind", &self.kind)
            .field("emails", &self.emails.len())
            .field("members", &self.members.len())
            .field("has_photo", &self.has_photo)
            .finish_non_exhaustive()
    }
}

/// Sorte de contact (`KIND`, ou ses équivalents d'Apple). Toute autre sorte est une personne
/// (RFC 6350 §6.1.4).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CardKind {
    /// Personne.
    Individual,
    /// Groupe de contacts.
    Group,
    /// Organisation.
    Org,
    /// Lieu.
    Location,
    /// Appareil.
    Device,
    /// Logiciel (RFC 6473).
    Application,
}

impl CardKind {
    /// Valeur de `KIND`, la même en JSContact.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Individual => "individual",
            Self::Group => "group",
            Self::Org => "org",
            Self::Location => "location",
            Self::Device => "device",
            Self::Application => "application",
        }
    }
}

/// Membre d'un groupe. `Debug` ne l'écrit pas.
#[derive(Clone, PartialEq, Eq, Hash)]
pub enum MemberRef {
    /// `UID` d'une carte, sans `urn:uuid:`.
    Uid(String),
    /// Adresse électronique.
    Email(Address),
    /// Autre adresse (URI), telle qu'écrite.
    Uri(String),
}

impl fmt::Debug for MemberRef {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Uid(_) => "Uid(..)",
            Self::Email(_) => "Email(..)",
            Self::Uri(_) => "Uri(..)",
        })
    }
}

impl MemberRef {
    fn new(text: &str) -> Self {
        let uuid = text.split_at_checked(9);
        match uuid.filter(|(scheme, _)| scheme.eq_ignore_ascii_case("urn:uuid:")) {
            Some((_, uid)) => Self::Uid(uid.to_string()),
            None => match Address::from_mailto(text) {
                Some(address) => Self::Email(address),
                None if is_uri(text) => Self::Uri(text.to_string()),
                None => Self::Uid(text.to_string()),
            },
        }
    }
}

impl Vcard {
    /// Résumé de la carte.
    pub fn projection(&self) -> ContactProjection {
        let mut emails = Vec::new();
        let mut seen = HashSet::new();
        for entry in self.entries_named(&Property::Email) {
            let text = entry.text().unwrap_or_default();
            let address = Address::from_mailto(text).or_else(|| Address::new(text));
            emails.extend(address.filter(|address| seen.insert(address.clone())));
        }
        let members = self.entries.iter().filter(|entry| {
            matches!(
                entry.name,
                Property::Member | Property::XAddressbookserverMember
            )
        });
        let (given, surname) = self.name_parts();
        let photo = self.entry(&Property::Photo).map(Entry::value);
        ContactProjection {
            uid: self.text_of(&Property::Uid).map(str::to_string),
            kind: self.kind(),
            display_name: self.display_name(),
            given,
            surname,
            created: self.instant(&Property::Created),
            updated: self.instant(&Property::Rev),
            organization: self.organization(),
            emails,
            members: members
                .filter_map(|entry| entry.text().map(MemberRef::new))
                .collect(),
            has_photo: match photo {
                Some(Value::Binary(binary)) => binary.byte_len() > 0,
                Some(Value::Uri(uri)) => !uri.trim().is_empty(),
                _ => false,
            },
        }
    }

    /// Premier texte non vide d'une propriété.
    fn text_of(&self, name: &Property) -> Option<&str> {
        let mut entries = self.entries.iter().filter(|entry| entry.name == *name);
        entries.find_map(Entry::text)
    }

    fn kind(&self) -> CardKind {
        let kind = self
            .text_of(&Property::Kind)
            .or_else(|| self.text_of(&Property::XAddressbookserverKind));
        let company = self
            .text_of(&Property::XAbShowAs)
            .is_some_and(|text| text.eq_ignore_ascii_case("COMPANY"));
        match kind.map(str::to_ascii_lowercase).as_deref() {
            Some("group") => CardKind::Group,
            Some("org") => CardKind::Org,
            Some("location") => CardKind::Location,
            Some("device") => CardKind::Device,
            Some("application") => CardKind::Application,
            None if company => CardKind::Org,
            _ => CardKind::Individual,
        }
    }

    fn instant(&self, name: &Property) -> Option<Timestamp> {
        PartialDate::parse(self.text_of(name)?)?.utc()?.parse().ok()
    }

    /// Prénom et nom de `N`.
    fn name_parts(&self) -> (Option<String>, Option<String>) {
        let Some(Value::Fields(fields)) = self.entry(&Property::N).map(Entry::value) else {
            return (None, None);
        };
        let parts = |index: usize| {
            let field = fields.get(index).into_iter().flatten();
            field.filter_map(|part| filled(part)).collect::<Vec<_>>()
        };
        let joined = |parts: Vec<String>| (!parts.is_empty()).then(|| parts.join(" "));
        let mut surnames = parts(0);
        for second in parts(5) {
            if let Some(place) = surnames.iter().position(|one| *one == second) {
                surnames.remove(place);
            }
        }
        (joined(parts(1)), joined(surnames))
    }

    fn organization(&self) -> Option<String> {
        self.entries_named(&Property::Org)
            .find_map(|entry| match &entry.value {
                Value::Fields(fields) => fields.iter().flatten().find_map(|name| filled(name)),
                _ => None,
            })
    }

    pub(super) fn display_name(&self) -> String {
        let contact = [Property::Email, Property::Tel];
        self.text_of(&Property::Fn)
            .map(str::to_string)
            .or_else(|| self.composed_name())
            .or_else(|| self.organization())
            .or_else(|| {
                contact
                    .iter()
                    .find_map(|name| self.text_of(name))
                    .map(str::to_string)
            })
            .unwrap_or_default()
    }

    /// Nom composé de `N` : civilité, prénom, autres prénoms, nom, suffixe.
    fn composed_name(&self) -> Option<String> {
        let Value::Fields(fields) = self.entry(&Property::N)?.value() else {
            return None;
        };
        let parts: Vec<String> = [3, 1, 2, 0, 4]
            .iter()
            .filter_map(|&index| fields.get(index))
            .flatten()
            .filter_map(|part| filled(part))
            .collect();
        (!parts.is_empty()).then(|| parts.join(" "))
    }
}

fn filled(text: &str) -> Option<String> {
    let text = text.trim();
    (!text.is_empty()).then(|| text.to_string())
}
