// SPDX-License-Identifier: AGPL-3.0-only

//! Valeurs composées de `N` (sept places) et d'`ADR` (dix-huit places, RFC 9554), leur ordre
//! (`JSCOMPS`, RFC 9555 §3.3.1) et leur prononciation.

use crate::{
    json::{ConvertError, Object},
    text::{split_values, unescape_text},
};
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Layout {
    Name,
    Address,
}

const NAME_KINDS: [&str; 7] = [
    "surname",
    "given",
    "given2",
    "title",
    "credential",
    "surname2",
    "generation",
];

const ADDRESS_KINDS: [&str; 18] = [
    "postOfficeBox",
    "apartment",
    "name",
    "locality",
    "region",
    "postcode",
    "country",
    "room",
    "apartment",
    "floor",
    "number",
    "name",
    "building",
    "block",
    "subdistrict",
    "district",
    "landmark",
    "direction",
];

/// Composants que l'ancienne forme réunit dans la deuxième et la troisième place d'une adresse,
/// dans l'ordre de la RFC 9555 §2.6.1.
const EXTENDED: [&str; 4] = ["room", "floor", "apartment", "building"];
const STREET: [&str; 7] = [
    "number",
    "name",
    "block",
    "direction",
    "landmark",
    "subdistrict",
    "district",
];

/// Place d'un composant : champ, rang dans le champ.
pub(super) type Place = (usize, usize);

/// Composants lus.
pub(super) struct Components {
    /// Sorte, valeur ; `None` pour la place d'un séparateur.
    items: Vec<(&'static str, String, Option<Place>)>,
    ordered: bool,
    default_separator: Option<String>,
}

impl Layout {
    pub fn kinds(self) -> &'static [&'static str] {
        match self {
            Self::Name => &NAME_KINDS,
            Self::Address => &ADDRESS_KINDS,
        }
    }

    /// Places de la forme d'avant la RFC 9554.
    fn short(self) -> usize {
        match self {
            Self::Name => 5,
            Self::Address => 7,
        }
    }
}

/// Lit les champs d'une ligne. `None` si une place inconnue est remplie.
pub(super) fn read(
    layout: Layout,
    fields: &[Vec<String>],
    order: Option<&str>,
) -> Option<Components> {
    let kinds = layout.kinds();
    let filled = |field: usize| {
        let items = fields.get(field).map(Vec::as_slice).unwrap_or_default();
        let items = items.iter().enumerate();
        items
            .filter(|(_, item)| !item.is_empty())
            .map(move |(at, item)| ((field, at), item))
    };
    if (kinds.len()..fields.len()).any(|field| filled(field).next().is_some()) {
        return None;
    }
    let mut hidden: HashSet<Place> = HashSet::new();
    match layout {
        // Le second nom et la génération sont répétés dans les places d'avant la RFC 9554. Un seul
        // exemplaire est ôté : deux noms égaux (« García García ») restent deux.
        Layout::Name => {
            let (surnames, suffixes) = (filled(0).rev(), filled(4));
            hide_repeated(&mut hidden, surnames, filled(5).map(|(_, item)| item));
            hide_repeated(&mut hidden, suffixes, filled(6).map(|(_, item)| item));
        }
        Layout::Address => {
            if (layout.short()..kinds.len()).any(|field| filled(field).next().is_some()) {
                hidden.extend([1, 2].into_iter().flat_map(filled).map(|(place, _)| place));
            }
        }
    }
    let mut items = Vec::new();
    for (field, kind) in kinds.iter().enumerate() {
        for (place, item) in filled(field).filter(|(place, _)| !hidden.contains(place)) {
            items.push((*kind, item.clone(), Some(place)));
        }
    }
    let ordered = order.and_then(|order| arrange(&items, order));
    Some(match ordered {
        Some((items, default_separator)) => Components {
            items,
            ordered: true,
            default_separator,
        },
        None => Components {
            items,
            ordered: false,
            default_separator: None,
        },
    })
}

fn hide_repeated<'i>(
    hidden: &mut HashSet<Place>,
    places: impl Iterator<Item = (Place, &'i String)>,
    repeated: impl Iterator<Item = &'i String>,
) {
    let mut counts: HashMap<&String, usize> = HashMap::new();
    for item in repeated {
        *counts.entry(item).or_default() += 1;
    }
    for (place, item) in places {
        if let Some(count) = counts.get_mut(item).filter(|count| **count > 0) {
            *count -= 1;
            hidden.insert(place);
        }
    }
}

type Arranged = (Vec<(&'static str, String, Option<Place>)>, Option<String>);

/// Met les composants dans l'ordre de `JSCOMPS` ; `None` s'il ne les nomme pas tous une fois.
fn arrange(items: &[(&'static str, String, Option<Place>)], order: &str) -> Option<Arranged> {
    let mut places: HashMap<Place, &(&'static str, String, Option<Place>)> = items
        .iter()
        .filter_map(|item| Some((item.2?, item)))
        .collect();
    let mut entries = split_values(order, ';');
    let first = entries.next()?;
    let default_separator = match first {
        "" => None,
        text => Some(unescape_text(text.strip_prefix("s,")?)),
    };
    let mut arranged = Vec::with_capacity(items.len());
    for entry in entries {
        if let Some(separator) = entry.strip_prefix("s,") {
            arranged.push(("separator", unescape_text(separator), None));
            continue;
        }
        let (field, rank) = entry.split_once(',').unwrap_or((entry, "0"));
        let place = (field.parse().ok()?, rank.parse().ok()?);
        arranged.push(places.remove(&place)?.clone());
    }
    (places.is_empty() && !items.is_empty()).then_some((arranged, default_separator))
}

impl Components {
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    /// Pose `components`, `isOrdered` et `defaultSeparator`.
    pub fn store(&self, object: &mut Object) {
        if self.items.is_empty() {
            return;
        }
        let items = self.items.iter();
        let items = items.map(|(kind, value, _)| json!({ "kind": kind, "value": value }));
        object.insert("components".into(), items.collect());
        if self.ordered {
            object.insert("isOrdered".into(), true.into());
        }
        if let Some(separator) = &self.default_separator {
            object.insert("defaultSeparator".into(), separator.as_str().into());
        }
    }

    /// Prononciation de chaque composant, dans leur ordre ; `None` si `fields` en a une de trop,
    /// ou aucune.
    pub fn phonetics(&self, fields: &[Vec<String>]) -> Option<Vec<Option<String>>> {
        let filled = |fields: &[Vec<String>]| {
            let items = fields.iter().flatten();
            items.filter(|item| !item.is_empty()).count()
        };
        let found: Vec<Option<String>> = self
            .items
            .iter()
            .map(|(_, _, place)| {
                let (field, rank) = (*place)?;
                let item = fields.get(field)?.get(rank)?;
                (!item.is_empty()).then(|| item.clone())
            })
            .collect();
        let used = found.iter().flatten().count();
        (used > 0 && used == filled(fields)).then_some(found)
    }
}

/// Valeur composée à écrire.
pub(super) struct Written {
    pub fields: Vec<Vec<String>>,
    /// Valeur de `JSCOMPS`.
    pub order: Option<String>,
    /// Prononciations, aux mêmes places ; vide sans aucune.
    pub phonetics: Vec<Vec<String>>,
}

/// Écrit les composants d'un objet ; `None` s'il n'en a pas. Les places de la RFC 9554 ne sont
/// écrites que si l'une d'elles sert.
pub(super) fn write(
    layout: Layout,
    object: &Object,
    property: &str,
) -> Result<Option<Written>, ConvertError> {
    let invalid = || ConvertError::invalid(property);
    let unwritable = || ConvertError::unwritable(property);
    let Some(items) = object.get("components") else {
        return Ok(None);
    };
    let items = items.as_array().ok_or_else(invalid)?;
    let ordered = match object.get("isOrdered") {
        None => false,
        Some(ordered) => ordered.as_bool().ok_or_else(invalid)?,
    };
    let kinds = layout.kinds();
    let short = layout.short();
    let mut read = Vec::with_capacity(items.len());
    for item in items {
        let item = item.as_object().ok_or_else(invalid)?;
        let text = |name: &str| item.get(name).and_then(Value::as_str);
        let (kind, value) = (text("kind"), text("value"));
        let (kind, value) = kind.zip(value).ok_or_else(invalid)?;
        let field = if kind == "separator" {
            None
        } else {
            // La dernière place d'une sorte est la nouvelle.
            Some(
                kinds
                    .iter()
                    .rposition(|other| *other == kind)
                    .ok_or_else(unwritable)?,
            )
        };
        if (field.is_none() && !ordered) || item.get("phonetic").is_some_and(|p| !p.is_string()) {
            return Err(invalid());
        }
        if field.is_some() && value.is_empty() {
            return Err(unwritable());
        }
        read.push((kind, value, field, text("phonetic")));
    }
    let old_field = |kind: &str| kinds.iter().position(|other| *other == kind);
    // En forme courte, l'appartement et la rue vont dans leur ancienne place.
    let long = read.iter().any(|(kind, _, field, _)| {
        field.is_some_and(|field| field >= short) && old_field(kind) >= Some(short)
    });
    let count = if long { kinds.len() } else { short };
    let mut fields: Vec<Vec<String>> = vec![Vec::new(); count];
    if layout == Layout::Name {
        // La génération précède les titres dans l'ancienne place, comme dans la norme.
        let generations = read.iter().filter(|(kind, ..)| *kind == "generation");
        for (_, value, ..) in generations {
            push(&mut fields, 4, value);
        }
    }
    let mut phonetics: Vec<(Place, &str)> = Vec::new();
    let mut order = match object.get("defaultSeparator") {
        None => String::new(),
        Some(separator) if ordered => {
            let separator = separator.as_str().ok_or_else(invalid)?;
            format!("s,{}", escape_separator(separator))
        }
        Some(_) => return Err(invalid()),
    };
    for (kind, value, field, phonetic) in &read {
        order.push(';');
        let Some(field) = field else {
            order.push_str("s,");
            order.push_str(&escape_separator(value));
            continue;
        };
        let field = if long { Some(*field) } else { old_field(kind) };
        let place = push(&mut fields, field.ok_or_else(unwritable)?, value);
        order.push_str(&place.0.to_string());
        if place.1 > 0 {
            order.push_str(&format!(",{}", place.1));
        }
        if let Some(phonetic) = phonetic {
            phonetics.push((place, phonetic));
        }
    }
    match layout {
        Layout::Name => {
            for (_, value, ..) in read.iter().filter(|(kind, ..)| *kind == "surname2") {
                push(&mut fields, 0, value);
            }
        }
        Layout::Address if long => {
            for (field, kinds) in [(1, &EXTENDED[..]), (2, &STREET[..])] {
                let mut parts: Vec<(usize, &str)> = read
                    .iter()
                    .filter_map(|(kind, value, ..)| {
                        Some((kinds.iter().position(|other| other == kind)?, *value))
                    })
                    .collect();
                if !ordered {
                    parts.sort_by_key(|(rank, _)| *rank);
                }
                let parts: Vec<&str> = parts.into_iter().map(|(_, value)| value).collect();
                push(&mut fields, field, &parts.join(" "));
            }
        }
        Layout::Address => {}
    }
    let mut spoken = Vec::new();
    if !phonetics.is_empty() {
        spoken = fields
            .iter()
            .map(|items| vec![String::new(); items.len()])
            .collect::<Vec<_>>();
        for ((field, rank), phonetic) in phonetics {
            if let Some(item) = spoken.get_mut(field).and_then(|items| items.get_mut(rank)) {
                item.push_str(phonetic);
            }
        }
        fill(&mut spoken);
    }
    fill(&mut fields);
    Ok(Some(Written {
        fields,
        order: (ordered && !read.is_empty()).then_some(order),
        phonetics: spoken,
    }))
}

fn push(fields: &mut [Vec<String>], field: usize, value: &str) -> Place {
    let Some(items) = fields.get_mut(field) else {
        return (field, 0);
    };
    items.push(value.to_string());
    (field, items.len() - 1)
}

/// Un champ sans valeur est un texte vide.
fn fill(fields: &mut [Vec<String>]) {
    for items in fields.iter_mut().filter(|items| items.is_empty()) {
        items.push(String::new());
    }
}

fn escape_separator(text: &str) -> String {
    text.replace('\\', "\\\\")
        .replace(',', "\\,")
        .replace(';', "\\;")
}

/// Rang d'une sorte dans la forme sans ordre, pour comparer deux listes dont l'ordre ne compte pas.
pub(super) fn rank(layout: Layout, kind: &str) -> usize {
    let kinds = layout.kinds();
    let place = kinds.iter().rposition(|other| *other == kind);
    place.unwrap_or(kinds.len())
}
