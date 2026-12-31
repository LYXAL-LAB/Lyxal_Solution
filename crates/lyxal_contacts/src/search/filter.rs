// SPDX-License-Identifier: AGPL-3.0-only

//! Filtre d'une recherche, jugé sur ce qui est en clair, puis sur le texte ouvert.

use super::words::{fold, Words};
use crate::{
    models::{ContactsRecordId, LightCard},
    text::{bare, timestamp, MAX_CHARS, MAX_EMAILS, MAX_MEMBERS},
};
use jiff::Timestamp;
use lyxal_dav::vcard::CardKind;
use serde_json::{Map, Value};
use std::fmt;

/// Objet JSContact.
pub(super) type Object = Map<String, Value>;

/// Conditions liées entre elles.
#[derive(Debug, Clone)]
pub enum CardFilter {
    /// Toutes ; vraie si elle est vide.
    All(Vec<CardFilter>),
    /// Au moins une.
    Any(Vec<CardFilter>),
    /// Aucune.
    None(Vec<CardFilter>),
    /// Une condition.
    Is(CardCondition),
}

/// Condition d'une recherche (RFC 9610 §3.3.1).
#[derive(Clone)]
pub enum CardCondition {
    /// Dans ce carnet.
    Book(ContactsRecordId),
    /// Cet `uid`, avec ou sans `urn:uuid:`.
    Uid(String),
    /// Groupe qui a ce membre.
    Member(String),
    /// Cette sorte, telle que la fiche la dit.
    Kind(String),
    /// `created` avant cette date ; faux sans `created`.
    CreatedBefore(Timestamp),
    /// `created` à cette date ou après.
    CreatedAfter(Timestamp),
    /// `updated` avant cette date ; faux sans `updated`.
    UpdatedBefore(Timestamp),
    /// `updated` à cette date ou après.
    UpdatedAfter(Timestamp),
    /// Mots cherchés.
    Matches(CardField, Words),
}

/// N'écrit pas ce qui est cherché.
impl fmt::Debug for CardCondition {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Book(_) => "Book",
            Self::Uid(_) => "Uid",
            Self::Member(_) => "Member",
            Self::Kind(_) => "Kind",
            Self::CreatedBefore(_) => "CreatedBefore",
            Self::CreatedAfter(_) => "CreatedAfter",
            Self::UpdatedBefore(_) => "UpdatedBefore",
            Self::UpdatedAfter(_) => "UpdatedAfter",
            Self::Matches(field, _) => return write!(f, "Matches({field:?})"),
        })
    }
}

/// Où des mots sont cherchés.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CardField {
    /// Toute la fiche.
    Any,
    /// Nom affiché, prénom et nom ; pas les autres parties d'un nom.
    Name,
    /// Prénom.
    Given,
    /// Nom.
    Surname,
    /// Second nom de famille.
    Surname2,
    /// Surnom.
    Nickname,
    /// Organisation, sans ses services.
    Organization,
    /// Adresse électronique, ou son étiquette.
    Email,
    /// Numéro, ou son étiquette.
    Phone,
    /// Compte en ligne.
    OnlineService,
    /// Adresse postale.
    Address,
    /// Note.
    Note,
}

impl CardFilter {
    /// Réponse du filtre ; sans objet, `None` si seul le texte peut trancher. L'objet ne change
    /// jamais une réponse donnée sans lui.
    pub(super) fn judge(&self, card: &LightCard, object: Option<&Object>) -> Option<bool> {
        let any = |all: &[Self], wanted: bool| {
            let mut unsure = false;
            for one in all {
                match one.judge(card, object) {
                    Some(answer) if answer == wanted => return Some(true),
                    Some(_) => {}
                    None => unsure = true,
                }
            }
            (!unsure).then_some(false)
        };
        match self {
            Self::All(all) => any(all, false).map(|refused| !refused),
            Self::Any(all) => any(all, true),
            Self::None(all) => any(all, true).map(|found| !found),
            Self::Is(condition) => condition.judge(card, object),
        }
    }

    /// Première condition que toute fiche trouvée remplit, parmi celles que `pick` reconnaît.
    pub(super) fn required<'f, T>(
        &'f self,
        pick: &impl Fn(&'f CardCondition) -> Option<T>,
    ) -> Option<T> {
        match self {
            Self::All(all) => all.iter().find_map(|one| one.required(pick)),
            Self::Is(condition) => pick(condition),
            Self::Any(_) | Self::None(_) => None,
        }
    }
}

impl CardCondition {
    fn judge(&self, card: &LightCard, object: Option<&Object>) -> Option<bool> {
        let created = card.created.as_ref().and_then(timestamp);
        let updated = card.updated.as_ref().and_then(timestamp);
        Some(match self {
            Self::Book(book) => card.book == *book,
            Self::Uid(uid) => card.uid == bare(uid),
            Self::Member(uid) => return is_member(card, uid, object),
            Self::Kind(kind) => return is_kind(card, kind, object),
            Self::CreatedBefore(at) => created.is_some_and(|created| created < *at),
            Self::CreatedAfter(at) => created.is_some_and(|created| created >= *at),
            Self::UpdatedBefore(at) => updated.is_some_and(|updated| updated < *at),
            Self::UpdatedAfter(at) => updated.is_some_and(|updated| updated >= *at),
            Self::Matches(field, words) => {
                let texts = clear(*field, card);
                if words.are_in(&texts) {
                    return Some(true);
                }
                if !hides(*field, card, words, &texts) {
                    return Some(false);
                }
                words.are_in(&written(*field, object?))
            }
        })
    }
}

/// Seuls les membres nommés par un `uid` sont en clair, et les premiers seulement.
fn is_member(card: &LightCard, uid: &str, object: Option<&Object>) -> Option<bool> {
    let bare = bare(uid);
    if card.members.contains(&bare) {
        return Some(true);
    }
    let hidden = card.kind == CardKind::Group.as_str()
        && (bare.contains(':') || card.members.len() >= MAX_MEMBERS);
    if !hidden {
        return Some(false);
    }
    let members = object?.get("members").and_then(Value::as_object);
    Some(members.is_some_and(|members| members.contains_key(uid)))
}

/// Une sorte inconnue de la norme est rangée comme une personne : le texte seul la dit.
fn is_kind(card: &LightCard, kind: &str, object: Option<&Object>) -> Option<bool> {
    let individual = CardKind::Individual.as_str();
    let known = ["group", "org", "location", "device", "application"];
    if kind == individual || known.contains(&kind) || card.kind != individual {
        return Some(card.kind == kind);
    }
    Some(object?.get("kind").and_then(Value::as_str) == Some(kind))
}

/// Textes en clair d'un champ, pliés.
fn clear(field: CardField, card: &LightCard) -> Vec<String> {
    let names = [&card.given, &card.surname].into_iter().flatten();
    let organization = card.organization.iter();
    let emails = card.emails.iter();
    let texts: Vec<&String> = match field {
        CardField::Any => std::iter::once(&card.display_name)
            .chain(names)
            .chain(organization)
            .chain(emails)
            .collect(),
        CardField::Name => std::iter::once(&card.display_name).chain(names).collect(),
        CardField::Given => card.given.iter().collect(),
        CardField::Surname => card.surname.iter().collect(),
        CardField::Organization => organization.collect(),
        CardField::Email => emails.collect(),
        CardField::Surname2
        | CardField::Nickname
        | CardField::Phone
        | CardField::OnlineService
        | CardField::Address
        | CardField::Note => Vec::new(),
    };
    texts.into_iter().map(|text| fold(text)).collect()
}

/// Le texte peut-il encore répondre oui, quand ce qui est en clair (`texts`) a répondu non ?
fn hides(field: CardField, card: &LightCard, words: &Words, texts: &[String]) -> bool {
    let cut = |text: &str| text.chars().count() >= MAX_CHARS;
    let cut_name = || {
        let names = [&card.given, &card.surname].into_iter().flatten();
        std::iter::once(&card.display_name)
            .chain(names)
            .any(|name| cut(name))
    };
    match field {
        CardField::Name => cut_name(),
        CardField::Given => card.given.as_deref().is_some_and(cut),
        CardField::Surname => card.surname.as_deref().is_some_and(cut),
        CardField::Organization => card.organization.is_some(),
        // Une étiquette ne contient pas d'adresse : la chercher ouvrirait toutes les fiches
        CardField::Email => {
            card.emails.len() >= MAX_EMAILS
                || (!card.emails.is_empty() && words.addresses_are_in(texts))
        }
        _ => true,
    }
}

/// Textes d'un champ dans l'objet JSContact, pliés.
fn written(field: CardField, object: &Object) -> Vec<String> {
    let mut found = Texts::default();
    match field {
        CardField::Any => found.all(object),
        CardField::Name => found.name(object, None),
        CardField::Given => found.name(object, Some("given")),
        CardField::Surname => found.name(object, Some("surname")),
        CardField::Surname2 => found.name(object, Some("surname2")),
        CardField::Nickname => found.each(object, "nicknames", &["name"]),
        CardField::Organization => found.each(object, "organizations", &["name"]),
        CardField::Email => found.each(object, "emails", &["address", "label"]),
        CardField::Phone => {
            found.each(object, "phones", &["number", "label"]);
            found.digits(object);
        }
        CardField::OnlineService => {
            let fields = ["service", "uri", "user", "label"];
            found.each(object, "onlineServices", &fields);
        }
        CardField::Address => {
            found.each(object, "addresses", &["full"]);
            for address in elements(object, "addresses") {
                found.components(address, None);
            }
        }
        CardField::Note => found.each(object, "notes", &["note"]),
    }
    found.0
}

fn elements<'o>(object: &'o Object, collection: &str) -> impl Iterator<Item = &'o Object> {
    let elements = object.get(collection).and_then(Value::as_object);
    let elements = elements.into_iter().flat_map(Map::values);
    elements.filter_map(Value::as_object)
}

#[derive(Default)]
struct Texts(Vec<String>);

impl Texts {
    fn text(&mut self, value: Option<&Value>) {
        self.0.extend(value.and_then(Value::as_str).map(fold));
    }

    fn each(&mut self, object: &Object, collection: &str, fields: &[&str]) {
        for element in elements(object, collection) {
            for field in fields {
                self.text(element.get(*field));
            }
        }
    }

    /// Un numéro se cherche aussi sans ses espaces ni ses points.
    fn digits(&mut self, object: &Object) {
        for phone in elements(object, "phones") {
            let number = phone.get("number").and_then(Value::as_str);
            let digits = number.map(|number| {
                let kept = |c: &char| c.is_ascii_digit() || *c == '+';
                number.chars().filter(kept).collect()
            });
            self.0.extend(digits);
        }
    }

    fn components(&mut self, object: &Object, kind: Option<&str>) {
        let components = object.get("components").and_then(Value::as_array);
        for component in components.into_iter().flatten() {
            let is_wanted = kind.is_none() || component.get("kind").and_then(Value::as_str) == kind;
            if is_wanted {
                self.text(component.get("value"));
            }
        }
    }

    fn name(&mut self, object: &Object, kind: Option<&str>) {
        let Some(name) = object.get("name").and_then(Value::as_object) else {
            return;
        };
        if kind.is_none() {
            self.text(name.get("full"));
        }
        self.components(name, kind);
    }

    /// Ce que la fiche dit à une personne : ni identifiant, ni sorte, ni fichier.
    fn all(&mut self, object: &Object) {
        const SILENT: [&str; 11] = [
            "@type",
            "version",
            "uid",
            "prodId",
            "kind",
            "language",
            "created",
            "updated",
            "mediaType",
            "blobId",
            "phonetic",
        ];
        self.digits(object);
        let mut pending: Vec<&Value> = Vec::new();
        for (name, value) in object {
            match (name.as_str(), value) {
                ("keywords", Value::Object(words)) => {
                    self.0.extend(words.keys().map(|word| fold(word)));
                }
                // Les autres membres d'un groupe, et les liens, sont des identifiants
                ("members" | "relatedTo", _) => {}
                (name, value) if !SILENT.contains(&name) => pending.push(value),
                _ => {}
            }
        }
        while let Some(value) = pending.pop() {
            match value {
                Value::String(text) if !text.starts_with("data:") => self.0.push(fold(text)),
                Value::Array(items) => pending.extend(items),
                Value::Object(fields) => {
                    let spoken = |(name, _): &(&String, &Value)| !SILENT.contains(&name.as_str());
                    pending.extend(fields.iter().filter(spoken).map(|(_, value)| value));
                }
                _ => {}
            }
        }
    }
}
