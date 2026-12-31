// SPDX-License-Identifier: AGPL-3.0-only

//! Contrôle d'une carte JSContact donnée par un client : types et identifiants de la RFC 9553. Une
//! propriété inconnue est permise.

use super::element::is_utc;
use crate::json::{
    apply_patch, parse_pointer, types, ConvertError, JsonLimit, JsonLimits, Kind, Object, Shape,
    Type,
};
use serde_json::Value;

types! {
    /// Carte.
    CARD = "Card" ["uid"] {
        "version": Kind::Text, "created": Kind::Matches(is_utc), "kind": Kind::Text, "language": Kind::Text,
        "members": Kind::Set, "prodId": Kind::Text, "relatedTo": Kind::Named(&RELATION),
        "uid": Kind::Text, "updated": Kind::Matches(is_utc), "name": Kind::Is(&NAME),
        "nicknames": Kind::Map(&NICKNAME), "organizations": Kind::Map(&ORGANIZATION),
        "speakToAs": Kind::Is(&SPEAK_TO_AS), "titles": Kind::Map(&TITLE),
        "emails": Kind::Map(&EMAIL), "onlineServices": Kind::Map(&SERVICE),
        "phones": Kind::Map(&PHONE), "preferredLanguages": Kind::Map(&LANGUAGE),
        "calendars": Kind::Map(&CALENDAR), "schedulingAddresses": Kind::Map(&SCHEDULING),
        "addresses": Kind::Map(&ADDRESS), "cryptoKeys": Kind::Map(&KEY),
        "directories": Kind::Map(&DIRECTORY), "links": Kind::Map(&LINK), "media": Kind::Map(&MEDIA),
        "localizations": Kind::Patches(&CARD, Value::is_object), "anniversaries": Kind::Map(&ANNIVERSARY),
        "keywords": Kind::Set, "notes": Kind::Map(&NOTE), "personalInfo": Kind::Map(&PERSONAL),
        "vCardProps": Kind::Array,
    }
    RELATION = "Relation" [] { "relation": Kind::Set, "vCardParams": Kind::Object }
    NAME = "Name" [] {
        "components": Kind::List(&COMPONENT), "isOrdered": Kind::Flag,
        "defaultSeparator": Kind::Text, "full": Kind::Text, "sortAs": Kind::Texts,
        "phoneticScript": Kind::Text, "phoneticSystem": Kind::Text, "vCardParams": Kind::Object,
    }
    COMPONENT = "NameComponent" ["kind", "value"] {
        "kind": Kind::Text, "value": Kind::Text, "phonetic": Kind::Text,
    }
    ADDRESS_COMPONENT = "AddressComponent" ["kind", "value"] {
        "kind": Kind::Text, "value": Kind::Text, "phonetic": Kind::Text,
    }
    NICKNAME = "Nickname" ["name"] {
        "name": Kind::Text, "contexts": Kind::Set, "pref": Kind::Between(1, 100),
        "vCardParams": Kind::Object,
    }
    ORGANIZATION = "Organization" [] {
        "name": Kind::Text, "units": Kind::List(&UNIT), "sortAs": Kind::Text,
        "contexts": Kind::Set, "vCardParams": Kind::Object,
    }
    UNIT = "OrgUnit" ["name"] { "name": Kind::Text, "sortAs": Kind::Text }
    SPEAK_TO_AS = "SpeakToAs" [] {
        "grammaticalGender": Kind::Text, "pronouns": Kind::Map(&PRONOUNS),
    }
    PRONOUNS = "Pronouns" ["pronouns"] {
        "pronouns": Kind::Text, "contexts": Kind::Set, "pref": Kind::Between(1, 100),
        "vCardParams": Kind::Object,
    }
    TITLE = "Title" ["name"] {
        "name": Kind::Text, "kind": Kind::Text, "organizationId": Kind::Text,
        "vCardParams": Kind::Object,
    }
    EMAIL = "EmailAddress" ["address"] {
        "address": Kind::Text, "contexts": Kind::Set, "pref": Kind::Between(1, 100),
        "label": Kind::Text, "vCardParams": Kind::Object,
    }
    SERVICE = "OnlineService" [] {
        "service": Kind::Text, "uri": Kind::Text, "user": Kind::Text, "contexts": Kind::Set,
        "pref": Kind::Between(1, 100), "label": Kind::Text, "vCardParams": Kind::Object,
        "vCardName": Kind::Text,
    }
    PHONE = "Phone" ["number"] {
        "number": Kind::Text, "features": Kind::Set, "contexts": Kind::Set,
        "pref": Kind::Between(1, 100), "label": Kind::Text, "vCardParams": Kind::Object,
    }
    LANGUAGE = "LanguagePref" ["language"] {
        "language": Kind::Text, "contexts": Kind::Set, "pref": Kind::Between(1, 100),
        "vCardParams": Kind::Object,
    }
    CALENDAR = "Calendar" ["kind"] {
        "kind": Kind::Text, "uri": Kind::Text, "blobId": Kind::Text, "mediaType": Kind::Text,
        "contexts": Kind::Set, "pref": Kind::Between(1, 100), "label": Kind::Text,
        "vCardParams": Kind::Object,
    }
    SCHEDULING = "SchedulingAddress" ["uri"] {
        "uri": Kind::Text, "contexts": Kind::Set, "pref": Kind::Between(1, 100), "label": Kind::Text,
        "vCardParams": Kind::Object,
    }
    ADDRESS = "Address" [] {
        "components": Kind::List(&ADDRESS_COMPONENT), "isOrdered": Kind::Flag,
        "countryCode": Kind::Text, "coordinates": Kind::Text, "timeZone": Kind::Text,
        "contexts": Kind::Set, "full": Kind::Text, "defaultSeparator": Kind::Text,
        "pref": Kind::Between(1, 100), "phoneticScript": Kind::Text, "phoneticSystem": Kind::Text,
        "vCardParams": Kind::Object,
    }
    KEY = "CryptoKey" [] {
        "kind": Kind::Text, "uri": Kind::Text, "blobId": Kind::Text, "mediaType": Kind::Text,
        "contexts": Kind::Set, "pref": Kind::Between(1, 100), "label": Kind::Text,
        "vCardParams": Kind::Object,
    }
    DIRECTORY = "Directory" ["kind"] {
        "kind": Kind::Text, "uri": Kind::Text, "blobId": Kind::Text, "mediaType": Kind::Text,
        "contexts": Kind::Set, "pref": Kind::Between(1, 100), "label": Kind::Text,
        "listAs": Kind::Number, "vCardParams": Kind::Object,
    }
    LINK = "Link" [] {
        "kind": Kind::Text, "uri": Kind::Text, "blobId": Kind::Text, "mediaType": Kind::Text,
        "contexts": Kind::Set, "pref": Kind::Between(1, 100), "label": Kind::Text,
        "vCardParams": Kind::Object,
    }
    MEDIA = "Media" ["kind"] {
        "kind": Kind::Text, "uri": Kind::Text, "blobId": Kind::Text, "mediaType": Kind::Text,
        "contexts": Kind::Set, "pref": Kind::Between(1, 100), "label": Kind::Text,
        "vCardParams": Kind::Object,
    }
    ANNIVERSARY = "Anniversary" ["kind", "date"] {
        "kind": Kind::Text, "date": Kind::OneOf(date_type), "place": Kind::Is(&ADDRESS),
        "vCardParams": Kind::Object,
    }
    PARTIAL_DATE = "PartialDate" [] {
        "year": Kind::Number, "month": Kind::Number, "day": Kind::Number,
        "calendarScale": Kind::Text,
    }
    TIMESTAMP = "Timestamp" ["utc"] { "utc": Kind::Matches(is_utc) }
    NOTE = "Note" ["note"] {
        "note": Kind::Text, "created": Kind::Matches(is_utc), "author": Kind::Is(&AUTHOR),
        "vCardParams": Kind::Object,
    }
    AUTHOR = "Author" [] { "name": Kind::Text, "uri": Kind::Text }
    PERSONAL = "PersonalInfo" ["kind", "value"] {
        "kind": Kind::Text, "value": Kind::Text, "level": Kind::Text, "listAs": Kind::Number,
        "label": Kind::Text, "vCardParams": Kind::Object,
    }
}

/// Contrôle ce qui change entre `read` et `card` : ce que le texte disait déjà n'est pas en cause.
/// L'erreur nomme la propriété de premier niveau. `same_localizations` : le client n'a pas touché
/// aux traductions.
pub(super) fn validate(
    card: &Object,
    read: &Object,
    same_localizations: bool,
    limits: &JsonLimits,
) -> Result<(), ConvertError> {
    for name in CARD.mandatory {
        let filled = card.get(*name).and_then(Value::as_str);
        if filled.is_none_or(str::is_empty) {
            return Err(ConvertError::invalid(name));
        }
    }
    for (name, value) in card
        .iter()
        .filter(|(name, value)| read.get(*name) != Some(value))
    {
        let valid = match name.as_str() {
            "@type" => value == CARD.name,
            "version" => value == "1.0",
            _ => CARD.accepts(name, value),
        };
        if !valid {
            return Err(ConvertError::invalid(name));
        }
    }
    if same_localizations {
        return Ok(());
    }
    localizations(card, limits)
}

/// Chaque traduction doit s'appliquer à la carte, et en donner une juste.
fn localizations(card: &Object, limits: &JsonLimits) -> Result<(), ConvertError> {
    let invalid = || ConvertError::invalid("localizations");
    let Some(languages) = card.get("localizations").and_then(Value::as_object) else {
        return Ok(());
    };
    let mut copied = 0usize;
    for (language, patch) in languages {
        let patch = patch.as_object().ok_or_else(invalid)?;
        let tag = language
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-');
        let forbidden = patch.keys().any(|path| path.starts_with("localizations"));
        if language.is_empty() || !tag || forbidden {
            return Err(invalid());
        }
        let mut translated = touched(card, patch, limits);
        // Mille langues d'un très long nom feraient mille copies.
        copied += translated.values().map(size).sum::<usize>();
        if copied > 4 * limits.max_nodes {
            return Err(ConvertError::TooLarge {
                limit: JsonLimit::Nodes,
            });
        }
        apply_patch(&mut translated, patch, limits).map_err(|_| invalid())?;
        let mut translated = translated.iter();
        if !translated.all(|(name, value)| CARD.accepts(name, value)) {
            return Err(invalid());
        }
    }
    Ok(())
}

/// Seules propriétés que le patch touche : une carte de mille éléments n'est pas recopiée pour
/// chaque langue.
fn touched(card: &Object, patch: &Object, limits: &JsonLimits) -> Object {
    let mut part = Object::new();
    for path in patch.keys() {
        let path = parse_pointer(path, limits).unwrap_or_default();
        let [name, key, ..] = path.as_slice() else {
            continue;
        };
        let Some(value) = card.get(name) else {
            continue;
        };
        let element = value
            .as_object()
            .filter(|_| is_map(name))
            .map(|map| map.get(key));
        match element {
            Some(element) => {
                let map = part.entry(name).or_insert_with(|| Object::new().into());
                if let (Some(map), Some(element)) = (map.as_object_mut(), element) {
                    map.entry(key).or_insert_with(|| element.clone());
                }
            }
            None => {
                part.entry(name).or_insert_with(|| value.clone());
            }
        }
    }
    part
}

/// Nombre de valeurs. L'imbrication est déjà bornée.
fn size(value: &Value) -> usize {
    1 + match value {
        Value::Object(fields) => fields.values().map(size).sum(),
        Value::Array(items) => items.iter().map(size).sum(),
        _ => 0,
    }
}

fn is_map(name: &str) -> bool {
    matches!(CARD.field(name), Some(Kind::Map(_)))
}

/// `PartialDate` ou `Timestamp`.
fn date_type(value: &Value) -> Option<&'static Type> {
    let named = value.get("@type").and_then(Value::as_str);
    let is_instant =
        named == Some(TIMESTAMP.name) || (named.is_none() && value.get("utc").is_some());
    Some(if is_instant {
        &TIMESTAMP
    } else {
        &PARTIAL_DATE
    })
}

/// Forme d'un élément d'une collection (`speakToAs/pronouns`), ou d'un objet seul (`name`).
pub(super) fn element_shape(collection: &str) -> Shape {
    let shape = collection
        .split('/')
        .fold(Shape::Object(&CARD), |shape, name| {
            shape.child(name, &Value::Null)
        });
    match shape {
        Shape::Many(kind) => Shape::Object(kind),
        shape => shape,
    }
}
