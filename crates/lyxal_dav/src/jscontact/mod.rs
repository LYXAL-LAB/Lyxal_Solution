// SPDX-License-Identifier: AGPL-3.0-only

//! JSContact (RFC 9553) et vCard, selon la RFC 9555 (écrit pour Lyxal).
//!
//! Le texte vCard fait foi : une carte modifiée en JSON garde toutes les lignes que la modification
//! ne vise pas. Toute écriture est relue ; elle n'est rendue que si le texte dit l'objet voulu.

mod components;
mod derive;
mod element;
mod jcard;
mod normal;
mod orphans;
mod photos;
mod read;
mod render;
mod spec;
mod validate;
mod write;

use crate::{
    json::{
        self, check_received, widened, ConvertError, JsonLimits, Object, ReadOptions, Shape,
        WriteOptions,
    },
    text::Edit,
    vcard::{parse_vcards, Binary, Vcard, ANNIVERSARY_LABEL},
    Limits, Parsed,
};
use normal::{additions, normal};
pub use photos::{image_type, CardPhotos, PhotoError, PhotoId, MAX_PHOTO_BYTES};
use read::{Reading, Role, NAME};
use serde_json::{json, Value};
use std::{borrow::Cow, collections::HashSet};
use write::{Plan, Planner};

/// Carte vue en JSContact.
pub struct CardView<'a> {
    card: Vcard,
    reading: Reading,
    options: ReadOptions<'a>,
}

impl std::fmt::Debug for CardView<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CardView")
            .field("card", &self.card)
            .finish_non_exhaustive()
    }
}

/// Propriétés qui décrivent le texte vCard plutôt que le contact.
const VCARD_PROPERTIES: [&str; 3] = ["vCardProps", "vCardParams", "vCardName"];

/// Conversions d'une carte avant de pouvoir l'éditer ligne à ligne.
const REWRITES: usize = 3;

/// Un client peut-il demander cette propriété d'une carte ? Celles de la norme, ou celle d'un
/// éditeur, dont le nom commence par son domaine (`exemple.fr:service`).
pub fn is_card_property(name: &str) -> bool {
    name == "@type" || validate::CARD.field(name).is_some() || name.contains(':')
}

/// Bornes d'un texte à modifier ou produit.
fn text_limits() -> Limits {
    Limits::default()
}

/// Ce qui est remis de ce que le client n'a pas vu.
#[derive(PartialEq)]
enum Unseen {
    /// Les lignes sans équivalent et les paramètres de tous les éléments gardés.
    All,
    /// Les paramètres des seuls éléments inchangés.
    OfUnchanged,
    /// Aucun paramètre.
    Lines,
}

impl<'a> CardView<'a> {
    /// Lit une carte. Jusqu'à 0,1 s pour une très grosse : au-delà de 64 Kio, à appeler hors de la
    /// boucle asynchrone.
    pub fn read(card: &Vcard, options: &ReadOptions<'a>) -> Result<Parsed<Self>, ConvertError> {
        let mut diagnostics = Vec::new();
        let options = *options;
        let card = current(card)?.into_owned();
        let reading = read::read(&card, &options, &mut diagnostics)?;
        Ok(Parsed {
            value: Self {
                card,
                reading,
                options,
            },
            diagnostics,
        })
    }

    /// Carte sur laquelle portent les éditions : celle lue, ou sa conversion en 4.0 si elle est en
    /// 2.1, si une valeur y continue sur des lignes non repliées, ou si un nom y contient un
    /// caractère de contrôle.
    pub fn card(&self) -> &Vcard {
        &self.card
    }

    /// Objet `Card` complet.
    pub fn object(&self) -> &Object {
        &self.reading.object
    }

    /// Objet sans ce qui ne décrit que le texte vCard.
    pub fn public_object(&self) -> Object {
        let object = self.object().iter();
        let object = object.filter(|(name, _)| !VCARD_PROPERTIES.contains(&name.as_str()));
        object
            .map(|(name, value)| {
                let shape = Shape::Object(&validate::CARD).child(name, value);
                (name.clone(), shape.without(value, &VCARD_PROPERTIES))
            })
            .collect()
    }

    /// Éditions de [`Self::card`] qui lui font dire `wanted`, l'objet complet modifié. Vide si rien
    /// ne change. L'objet doit se relire à l'identique dans le texte produit ; sinon la propriété
    /// en cause est refusée.
    ///
    /// Le texte produit peut dire moins que `wanted`, et l'appelant doit alors relire la carte : une
    /// traduction que la modification prive de ce qu'elle traduit est retirée, comme les lignes qui
    /// répètent une propriété retirée. Une traduction sans objet écrite par le client est refusée.
    ///
    /// Une très grosse carte demande jusqu'à 0,4 s : au-delà de 64 Kio, à appeler hors de la boucle
    /// asynchrone.
    pub fn edits(&self, wanted: &Object) -> Result<Vec<Edit>, ConvertError> {
        check_received(wanted, &widened(self.options.limits, self.object()))?;
        let mut wanted = wanted.clone();
        let received = wanted.get("localizations").cloned();
        orphans::remove(self.object(), &mut wanted, self.options.limits);
        // Des traductions que le client n'a pas touchées ne sont pas rejugées.
        let is_same = received.as_ref() == self.object().get("localizations");
        validate::validate(&wanted, self.object(), is_same, self.options.limits)?;
        // Les paramètres d'un `N` disparaissent avec lui.
        if let Some(Value::Object(name)) = wanted.get_mut(NAME) {
            if name.get("components").is_none() {
                name.remove("vCardParams");
            }
        }
        if normal(&wanted) == normal(self.object()) {
            return Ok(Vec::new());
        }
        let mut result = self.attempt(&wanted, false);
        if matches!(result, Err(ConvertError::Unwritable(_))) && self.remove_repeated(&mut wanted) {
            result = self.attempt(&wanted, false);
        }
        match result {
            // Un ensemble de `JSPROP` cassé ne dit rien, mais pourrait se remettre à dire autre
            // chose, ou casser les nouveaux.
            Err(ConvertError::Unwritable(_)) if !self.reading.broken_extensions.is_empty() => {
                self.attempt(&wanted, true)
            }
            result => result,
        }
    }

    /// Comme [`Self::edits`], pour `wanted` tiré de [`Self::public_object`] par un client. Ce qu'il n'a
    /// pas pu voir est gardé : les lignes sans équivalent, et les paramètres des éléments laissés sous
    /// leur clé. Sans cela, renvoyer une collection entière les effacerait du texte. Des paramètres ne
    /// sont perdus que s'ils ne peuvent plus s'écrire.
    pub fn public_edits(&self, wanted: &Object) -> Result<Vec<Edit>, ConvertError> {
        let edits = self.edits(&self.restored(wanted, Unseen::All));
        edits
            .or_else(|_| self.edits(&self.restored(wanted, Unseen::OfUnchanged)))
            .or_else(|_| self.edits(&self.restored(wanted, Unseen::Lines)))
    }

    fn restored(&self, wanted: &Object, unseen: Unseen) -> Object {
        let mut wanted = wanted.clone();
        for (name, read) in self.object() {
            if VCARD_PROPERTIES.contains(&name.as_str()) {
                wanted.entry(name).or_insert_with(|| read.clone());
            } else if let Some(wanted) = wanted.get_mut(name).filter(|_| unseen != Unseen::Lines) {
                let shape = Shape::Object(&validate::CARD).child(name, read);
                let changed = unseen == Unseen::All;
                shape.restore(read, wanted, &VCARD_PROPERTIES, changed);
            }
        }
        wanted
    }

    /// Une propriété simple, un lien ou un anniversaire de mariage retiré emporte les lignes qui le
    /// répètent, si l'une d'elles prenait sa place. Vrai si une ligne est ainsi retirée.
    fn remove_repeated(&self, wanted: &mut Object) -> bool {
        let mut names: Vec<&str> = Vec::new();
        for (name, property) in &read::SCALARS {
            let path: &[&str] = match *name {
                "grammaticalGender" => &["speakToAs", name],
                _ => &[name],
            };
            if json::find(self.object(), path).is_some() && json::find(wanted, path).is_none() {
                names.push(property.as_str());
                if *name == "kind" {
                    names.extend(["X-ADDRESSBOOKSERVER-KIND", "X-ABSHOWAS"]);
                }
            }
        }
        let has_wedding = |object: &Object| {
            let all = object.get("anniversaries").and_then(Value::as_object);
            let mut all = all.into_iter().flat_map(Object::values);
            all.any(|one| one.get("kind").is_some_and(|kind| kind == "wedding"))
        };
        if has_wedding(self.object()) && !has_wedding(wanted) {
            names.extend(["ANNIVERSARY", "X-ANNIVERSARY", "X-ABDATE"]);
        }
        let related = |object: &Object| -> HashSet<String> {
            let keys = object.get("relatedTo").and_then(Value::as_object);
            keys.into_iter().flat_map(Object::keys).cloned().collect()
        };
        let kept = related(wanted);
        let mut unlinked = related(self.object());
        unlinked.retain(|uid| !kept.contains(uid));
        let Some(Value::Array(lines)) = wanted.get_mut("vCardProps") else {
            return false;
        };
        let count = lines.len();
        let name = |line: &Value| line.get(0)?.as_str().map(str::to_ascii_uppercase);
        let group = |line: &Value| line.pointer("/1/group")?.as_str().map(str::to_string);
        // Groupes que leur libellé d'Apple dit être un anniversaire de mariage.
        let is_label = |line: &&Value| {
            name(line).as_deref() == Some("X-ABLABEL")
                && line.get(3).is_some_and(|text| text == ANNIVERSARY_LABEL)
        };
        let labeled = lines.iter().filter(is_label).filter_map(group);
        let labeled: HashSet<String> = labeled.collect();
        lines.retain(|line| {
            let name = name(line).unwrap_or_default();
            let in_group = || group(line).is_some_and(|group| labeled.contains(&group));
            let uid = || line.get(3).and_then(Value::as_str);
            let is_unlinked = name == "RELATED" && uid().is_some_and(|uid| unlinked.contains(uid));
            let is_repeated = names.contains(&name.as_str()) || is_unlinked;
            !is_repeated || (name == "X-ABDATE" && !in_group())
        });
        lines.len() < count
    }

    fn attempt(&self, wanted: &Object, drop_broken: bool) -> Result<Vec<Edit>, ConvertError> {
        let mut target = wanted.clone();
        let mut dropped = Vec::new();
        for (place, path, value) in &self.reading.extensions {
            if json::find(wanted, path) == Some(value) {
                let base = json::find(&self.reading.lines_object, path);
                json::set(&mut target, path, base.unwrap_or(&Value::Null));
            } else {
                dropped.push(*place);
            }
        }
        if drop_broken {
            dropped.extend(&self.reading.broken_extensions);
        }
        let planner = Planner::new(&self.card, &self.reading, &self.options, &target);
        let mut plan = planner.plan()?;
        plan.remove(dropped);
        let (edits, read) = self.reread(&plan, wanted)?;
        let missing = self.missing(wanted, &read)?;
        if missing.is_empty() {
            return Ok(edits);
        }
        if !read.broken_extensions.is_empty() && !drop_broken {
            return Err(ConvertError::unwritable(""));
        }
        self.identify(&mut plan, &missing);
        plan.extend(&missing);
        let (edits, read) = self.reread(&plan, wanted)?;
        match self.missing(wanted, &read)?.first() {
            None => Ok(edits),
            Some((path, _)) => Err(ConvertError::unwritable(&json::first_token(path))),
        }
    }

    /// Fixe la clé des éléments dont parlent des `JSPROP`.
    fn identify(&self, plan: &mut Plan, additions: &[(String, Value)]) {
        for (path, _) in additions {
            let path = json::parse_pointer(path, self.options.limits).unwrap_or_default();
            let tokens: Vec<&str> = path.iter().map(String::as_str).collect();
            let element = match tokens.as_slice() {
                ["speakToAs", "pronouns", key, ..] => (spec::PRONOUNS, *key),
                [collection, key, ..] => match spec::Spec::of_collection(collection).next() {
                    Some(spec) if spec.collection != "relatedTo" => (spec.collection, *key),
                    _ => continue,
                },
                _ => continue,
            };
            let lines = self
                .reading
                .elements
                .get(&(element.0, element.1.to_string()));
            let main = lines.and_then(|lines| {
                let roles = [Role::Main, Role::Geo, Role::TimeZone];
                roles.iter().find_map(|role| lines.roles.get(role))
            });
            if let Some(place) = main {
                plan.identify(*place, element.1);
            }
        }
    }

    /// Ce que la relecture ne dit pas de l'objet voulu.
    fn missing(
        &self,
        wanted: &Object,
        read: &Reading,
    ) -> Result<Vec<(String, Value)>, ConvertError> {
        let (mut wanted, read) = settle(wanted, read);
        self.name_files(&mut wanted);
        additions(&wanted, &read).map_err(|name| ConvertError::unwritable(&name))
    }

    /// Un fichier donné en adresse `data:`, ou sous un autre identifiant, se relit sous celui que le
    /// magasin donne à ses octets, avec le type qu'il y reconnaît.
    fn name_files(&self, wanted: &mut Object) {
        let blobs = self.options.blobs;
        for collection in ["media", "cryptoKeys"] {
            let elements = wanted.get_mut(collection).and_then(Value::as_object_mut);
            let elements = elements.into_iter().flat_map(Object::values_mut);
            for element in elements.filter_map(Value::as_object_mut) {
                let text = |name: &str| element.get(name).and_then(Value::as_str);
                let binary = match (text("uri"), text("blobId")) {
                    (Some(uri), _) => Binary::from_data_uri(uri),
                    (None, Some(id)) => json::write_content(blobs, id, text("mediaType")),
                    (None, None) => None,
                };
                let Some((id, media_type)) = binary.and_then(|one| json::read_content(blobs, &one))
                else {
                    continue;
                };
                element.remove("uri");
                element.insert("blobId".into(), id.into());
                if let Some(media_type) = media_type {
                    element.insert("mediaType".into(), media_type.into());
                }
            }
        }
    }

    fn reread(&self, plan: &Plan, wanted: &Object) -> Result<(Vec<Edit>, Reading), ConvertError> {
        let edits = if plan.is_empty() {
            Vec::new()
        } else {
            plan.edits(&self.card, &self.reading)?
        };
        let card = self.card.apply(edits.clone(), &text_limits())?.value;
        let options = ReadOptions {
            fallback_uid: wanted.get("uid").and_then(Value::as_str),
            ..self.options
        };
        Ok((edits, read::read(&card, &options, &mut Vec::new())?))
    }
}

/// Carte que lit une vue, voir [`CardView::card`].
fn current(card: &Vcard) -> Result<Cow<'_, Vcard>, ConvertError> {
    let mut card = Cow::Borrowed(card);
    // La conversion retire les caractères de contrôle : une ligne qu'ils cachaient peut à son tour
    // demander une conversion.
    for _ in 0..REWRITES {
        if !card.needs_rewriting() && !card.has_hidden_names() {
            break;
        }
        card = Cow::Owned(single(&card.rewritten())?);
    }
    Ok(card)
}

fn single(text: &str) -> Result<Vcard, ConvertError> {
    let mut cards = parse_vcards(text.as_bytes(), &text_limits())?.value;
    match (cards.pop(), cards.pop()) {
        (Some(card), None) => Ok(card),
        _ => Err(crate::DavFormatError::NotVcard.into()),
    }
}

/// Met d'accord les deux objets sur ce que le voisinage d'une ligne change, et non elle : nom de
/// groupe dit ou non, organisation d'un titre, libellé d'un groupe où il ne reste qu'un élément.
fn settle(wanted: &Object, reading: &Reading) -> (Object, Object) {
    let (mut wanted, mut read) = (wanted.clone(), reading.object.clone());
    for ((collection, key), lines) in &reading.elements {
        if *collection == NAME {
            continue;
        }
        let path = spec::path_of(collection, key);
        let at = |object: &Object, names: &[&str]| {
            let path = path.iter().map(String::as_str).chain(names.iter().copied());
            json::find(object, &path.collect::<Vec<_>>()).cloned()
        };
        let place = lines
            .roles
            .get(&Role::Main)
            .or_else(|| lines.roles.values().next());
        let entry = place.and_then(|place| reading.entries.get(*place));
        let Some(group) = entry.and_then(|entry| entry.group()) else {
            continue;
        };
        let group_path: Vec<&str> = path
            .iter()
            .map(String::as_str)
            .chain(["vCardParams", "group"])
            .collect();
        let said = at(&wanted, &["vCardParams", "group"]);
        let is_own = |said: &Value| said.as_str().is_some_and(|s| s.eq_ignore_ascii_case(group));
        if said.as_ref().is_none_or(is_own) {
            json::set(&mut read, &group_path, &Value::Null);
            json::set(&mut wanted, &group_path, &Value::Null);
        }
        let put = |object: &mut Object, name: &str, value: &Value| {
            let path = path.iter().map(String::as_str).chain([name]);
            json::set(object, &path.collect::<Vec<_>>(), value);
        };
        if at(&wanted, &["organizationId"]).is_none() {
            put(&mut read, "organizationId", &Value::Null);
        }
        let label = at(&read, &["label"]).filter(|_| at(&wanted, &["label"]).is_none());
        if let Some(label) = label {
            // Le libellé était dit à part : plusieurs éléments partageaient son groupe.
            let Some(Value::Array(others)) = wanted.get_mut("vCardProps") else {
                continue;
            };
            let is_label = |line: &Value| {
                let own = line.pointer("/1/group").is_some_and(is_own);
                own && line.get(0) == Some(&json!("x-ablabel"))
            };
            if let Some(place) = others.iter().position(is_label) {
                others.remove(place);
                put(&mut wanted, "label", &label);
            }
        }
    }
    (wanted, read)
}

/// Texte d'une carte 4.0 neuve qui dit cet objet `Card`. Même durée que [`CardView::edits`] : hors de
/// la boucle asynchrone au-delà de 64 Kio.
pub fn write_card(wanted: &Object, options: &WriteOptions) -> Result<String, ConvertError> {
    let empty = single("BEGIN:VCARD\r\nVERSION:4.0\r\nEND:VCARD\r\n")?;
    let options = ReadOptions {
        fallback_uid: Some(""),
        blobs: options.blobs,
        limits: options.limits,
    };
    let view = CardView::read(&empty, &options)?.value;
    let edits = view.edits(wanted)?;
    let card = view.card.apply(edits, &text_limits())?.value;
    Ok(card.source().as_str().to_string())
}

/// Applique un `PatchObject` à un objet complet : tout ou rien.
pub fn apply_patch(object: &mut Object, patch: &Object) -> Result<(), ConvertError> {
    json::apply_patch(object, patch, &JsonLimits::default())
}
