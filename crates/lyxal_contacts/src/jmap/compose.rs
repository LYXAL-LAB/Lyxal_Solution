// SPDX-License-Identifier: AGPL-3.0-only

//! Texte d'une fiche écrite en JSContact. Une fiche existante n'est touchée que sur les lignes en
//! cause, dans sa version ; ce que le client n'a pas pu voir y reste. Tout ici est synchrone et peut
//! durer : à exécuter hors de la boucle asynchrone.

use super::{
    cards::{parsed, read_options},
    set::{not_found, Failure},
};
use crate::text::CardText;
use jiff::Timestamp;
use lyxal_dav::{
    jscontact::{write_card, CardPhotos, CardView, PhotoError},
    json::{ConvertError, WriteOptions},
    text::reading_weight,
    webdav::CardCondition,
    DavFormatError, Limits,
};
use lyxal_jmap::{error::SetError, patch::PatchObject, service::weight, types::Id};
use serde_json::{Map, Value};
use std::collections::BTreeSet;
use uuid::Uuid;

/// Propriétés qui décrivent le texte vCard : jamais montrées, donc jamais reçues.
const VCARD_PROPERTIES: [&str; 3] = ["vCardProps", "vCardParams", "vCardName"];

/// Fiche rangée.
pub(super) struct Source {
    pub(super) id: Id,
    pub(super) text: Vec<u8>,
}

/// Fiche à écrire.
pub(super) struct Composing {
    /// Identifiant sous lequel elle sera rangée.
    pub(super) id: Id,
    /// Fiche modifiée ou copiée ; absente : fiche neuve.
    pub(super) source: Option<Source>,
    /// Propriétés voulues, chacune entière ; `null` : ôtée.
    pub(super) changes: Map<String, Value>,
    /// Images nommées par `changes` et venues d'ailleurs.
    pub(super) photos: Vec<(Id, Vec<u8>)>,
    /// Dater la modification, et la création d'une fiche neuve, si le client ne le fait pas.
    pub(super) dated: bool,
}

pub(super) struct Composed {
    pub(super) text: CardText,
    /// Propriétés rangées autrement que demandé ; `null` : absente.
    pub(super) answer: Map<String, Value>,
}

impl Composing {
    /// Place du travail, par excès : la fiche d'avant et celle d'après, lues et en JSON.
    pub(super) fn weight(&self) -> u64 {
        let source = self.source.as_ref();
        let text = source.map_or(0, |source| reading_weight(&source.text));
        let changes: u64 = self.changes.values().map(weight).sum();
        let photos: usize = self.photos.iter().map(|(_, content)| content.len()).sum();
        2 * text + 4 * changes + 6 * photos as u64 + 16 * 1024
    }
}

/// Images que ces propriétés nomment par `blobId`.
pub(super) fn blobs(changes: &Map<String, Value>) -> BTreeSet<Id> {
    let media = changes.get("media").and_then(Value::as_object);
    let media = media.into_iter().flat_map(Map::values);
    media
        .filter_map(|one| Id::new(one.get("blobId")?.as_str()?))
        .collect()
}

/// Propriétés de premier niveau que `patch` change dans la fiche, qui est dans le carnet `book`.
pub(super) fn patch(
    source: &Source,
    patch: &PatchObject,
    book: &Id,
) -> Result<Map<String, Value>, SetError> {
    let names_vcard = |path: &[String]| {
        let mut names = path.iter();
        names.any(|name| VCARD_PROPERTIES.contains(&name.as_str()))
    };
    if let Some((path, _)) = patch.iter().find(|(path, _)| names_vcard(path)) {
        return Err(SetError::invalid_properties(path.first()));
    }
    let card = parsed(&source.text).ok_or_else(not_found)?;
    let photos = CardPhotos::new(source.id.as_str(), None);
    let view = CardView::read(&card, &read_options(&photos)).map_err(|_| not_found())?;
    let mut current = view.value.public_object();
    current.insert("id".into(), source.id.as_str().into());
    let books = Map::from_iter([(book.as_str().to_string(), true.into())]);
    current.insert("addressBookIds".into(), books.into());
    patch.changes(&current, &["id", "uid"])
}

pub(super) fn compose(card: Composing) -> Result<Composed, Failure> {
    let Composing {
        id,
        source,
        mut changes,
        photos: offered,
        dated,
    } = card;
    let describing = changes
        .iter()
        .filter(|(name, value)| describes_vcard(name, value));
    let describing: Vec<&str> = describing.map(|(name, _)| name.as_str()).collect();
    if !describing.is_empty() {
        return Err(SetError::invalid_properties(describing).into());
    }
    let read = match &source {
        Some(source) => Some((&source.id, parsed(&source.text).ok_or_else(not_found)?)),
        None => None,
    };
    let mut photos = match &read {
        Some((id, card)) => CardPhotos::new(id.as_str(), Some(card)),
        None => CardPhotos::new(id.as_str(), None),
    };
    for (id, content) in offered {
        photos
            .offer(id.as_str(), content)
            .map_err(|error| match error {
                PhotoError::TooLarge => SetError::new(SetError::TOO_LARGE),
                PhotoError::NotImage => SetError::invalid_properties(["media"])
                    .describe("A blob is not an image this server knows."),
            })?;
    }
    let now = || -> Option<Value> {
        let now = Timestamp::from_second(Timestamp::now().as_second()).ok()?;
        Some(now.to_string().into())
    };
    let (text, asked) = match read {
        Some((_, card)) => {
            let options = read_options(&photos);
            let view = CardView::read(&card, &options).map_err(|_| not_found())?;
            let view = view.value;
            let mut asked = view.public_object();
            for (name, value) in std::mem::take(&mut changes) {
                // `updated` ôtée ou changée par le client : sa volonté vaut
                if value.is_null() {
                    asked.remove(&name);
                } else {
                    asked.insert(name, value);
                }
            }
            let mut wanted = asked.clone();
            let before = view.object().get("updated");
            if dated && wanted.get("updated") == before {
                wanted.extend(now().map(|now| ("updated".to_string(), now)));
            }
            let edits = view.public_edits(&wanted).map_err(refused)?;
            let text = if edits.is_empty() {
                source.map(|source| source.text).unwrap_or_default()
            } else {
                let edited = view.card().apply(edits, &Limits::default());
                let edited = edited.map_err(|error| refused(error.into()))?.value;
                edited.source().as_str().as_bytes().to_vec()
            };
            (text, asked)
        }
        None => {
            changes.retain(|_, value| !value.is_null());
            let mut wanted = changes.clone();
            let mut default = |name: &str, value: Option<Value>| {
                if let Some(value) = value.filter(|_| !wanted.contains_key(name)) {
                    wanted.insert(name.to_string(), value);
                }
            };
            default("@type", Some("Card".into()));
            default("version", Some("1.0".into()));
            default("uid", Some(format!("urn:uuid:{}", Uuid::now_v7()).into()));
            if dated {
                let now = now();
                default("created", now.clone());
                default("updated", now);
            }
            let options = WriteOptions {
                blobs: &photos,
                ..WriteOptions::default()
            };
            let text = write_card(&wanted, &options).map_err(refused)?;
            (text.into_bytes(), changes)
        }
    };
    drop(photos);
    // Le texte vient d'être produit : il ne reste que les bornes de la base
    let text = CardText::parse(text).map_err(|condition| match condition {
        CardCondition::MaxResourceSize => SetError::new(SetError::TOO_LARGE),
        _ => SetError::invalid_properties(["uid"]),
    })?;
    let unreadable = || Failure::Method(super::unreadable("fiche écrite"));
    let card = parsed(&text.text).ok_or_else(unreadable)?;
    let photos = CardPhotos::new(id.as_str(), None);
    let view = CardView::read(&card, &read_options(&photos)).map_err(|_| unreadable())?;
    Ok(Composed {
        text,
        answer: differences(view.value.public_object(), &asked),
    })
}

/// Propriétés de `stored` qui ne sont pas comme dans `asked`.
pub(super) fn differences(
    stored: Map<String, Value>,
    asked: &Map<String, Value>,
) -> Map<String, Value> {
    let lost = asked
        .iter()
        .filter(|(name, value)| !value.is_null() && !stored.contains_key(name.as_str()));
    let lost: Vec<_> = lost.map(|(name, _)| (name.clone(), Value::Null)).collect();
    let changed = stored
        .into_iter()
        .filter(|(name, value)| asked.get(name) != Some(value));
    changed.chain(lost).collect()
}

fn refused(error: ConvertError) -> Failure {
    let refused = match error {
        ConvertError::TooLarge { .. } | ConvertError::Format(DavFormatError::TooLarge { .. }) => {
            SetError::new(SetError::TOO_LARGE)
        }
        ConvertError::Invalid(name)
        | ConvertError::Unwritable(name)
        | ConvertError::UnknownBlob(name) => SetError::invalid_properties([name.property()]),
        _ => return Failure::Method(super::unreadable("conversion d'une fiche")),
    };
    refused.into()
}

/// Ces propriétés n'ont de sens qu'avec le texte vCard, que le client ne voit pas. Sans récursion : la
/// profondeur vient de lui.
fn describes_vcard(name: &str, value: &Value) -> bool {
    let is_vcard = |name: &str| VCARD_PROPERTIES.contains(&name);
    if is_vcard(name) {
        return true;
    }
    let mut pending = vec![value];
    while let Some(value) = pending.pop() {
        match value {
            Value::Array(items) => pending.extend(items),
            Value::Object(members) => {
                if members.keys().any(|name| is_vcard(name)) {
                    return true;
                }
                pending.extend(members.values());
            }
            _ => {}
        }
    }
    false
}
