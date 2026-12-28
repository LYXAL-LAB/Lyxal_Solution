// SPDX-License-Identifier: AGPL-3.0-only

//! Recherche dans un carnet et texte rendu (RFC 6352 §8.6, §10.4 et §10.5). Écrit pour Lyxal.
//!
//! Synchrone, et sur le [`Budget`] de la requête : épuisé, une recherche garde la fiche.

use super::{
    calendar::Rendered, error::DavRequestError, grammar::Body, report::result_limit,
    request::PropertyQuery, CardCondition,
};
use crate::{
    text::{unescape_text, Head},
    vcard::{parse_vcards, Entry, Vcard, VcardVersion},
    xml::{XmlNamespace, XmlNode, XmlValue},
    Budget, Limits,
};
use std::fmt;

type Result<T> = std::result::Result<T, DavRequestError>;

/// Éléments d'un filtre au plus.
const MAX_RULES: usize = 256;
/// Travail d'une comparaison de textes, par octet lu.
const BYTES_PER_UNIT: usize = 256;

/// Recherche dans un carnet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AddressbookQuery {
    /// Propriétés à rendre ; `allprop` si la requête n'en dit rien.
    pub properties: PropertyQuery,
    /// Fiches cherchées.
    pub filter: CardFilter,
    /// Résultats au plus.
    pub limit: Option<u32>,
}

/// Filtre d'une recherche.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CardFilter {
    /// Toutes les règles ; sinon une seule suffit.
    all: bool,
    properties: Vec<PropertyFilter>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct PropertyFilter {
    /// Groupe qui doit porter la propriété (`item1.EMAIL`).
    group: Option<String>,
    name: String,
    /// La propriété doit manquer.
    absent: bool,
    all: bool,
    texts: Vec<TextMatch>,
    params: Vec<ParamFilter>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct ParamFilter {
    name: String,
    absent: bool,
    text: Option<TextMatch>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Collation {
    Octet,
    Ascii,
    Unicode,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum MatchKind {
    Equals,
    Contains,
    StartsWith,
    EndsWith,
}

#[derive(Clone, PartialEq, Eq)]
struct TextMatch {
    /// Déjà replié selon `collation`.
    text: String,
    collation: Collation,
    kind: MatchKind,
    negate: bool,
}

impl fmt::Debug for TextMatch {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (collation, kind, negate) = (self.collation, self.kind, self.negate);
        write!(
            f,
            "{} octets, {collation:?}, {kind:?}, {negate}",
            self.text.len()
        )
    }
}

/// Partie du texte à rendre (`address-data`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CardData {
    /// Version rendue.
    pub version: VcardVersion,
    /// `None` : toutes. Vrai : le nom sans la valeur.
    properties: Option<Vec<(String, bool)>>,
}

impl Default for CardData {
    /// La fiche entière en 3.0 (RFC 6352 §10.4).
    fn default() -> Self {
        Self::whole(VcardVersion::V3)
    }
}

fn elements(value: &XmlValue) -> impl Iterator<Item = &XmlValue> {
    value.children.iter().filter_map(|child| match child {
        XmlNode::Element(child) => Some(child),
        XmlNode::Text(_) => None,
    })
}

/// Nom local d'un élément de CardDAV ; un autre n'est pas compris, donc pas ignoré.
fn local(value: &XmlValue) -> Result<&str> {
    match value.start.name.namespace() {
        XmlNamespace::CardDav => Ok(value.start.name.local()),
        _ => Err(unsupported()),
    }
}

fn unsupported() -> DavRequestError {
    CardCondition::SupportedFilter.into()
}

fn attribute<'v>(value: &'v XmlValue, name: &str) -> Option<&'v str> {
    value.start.attribute(&XmlNamespace::None, name)
}

/// Attribut `name`, et un élément de plus au compte.
fn named<'v>(value: &'v XmlValue, rules: &mut usize) -> Result<&'v str> {
    *rules += 1;
    let name = attribute(value, "name").filter(|name| !name.is_empty() && *rules <= MAX_RULES);
    name.ok_or_else(unsupported)
}

/// `test` : vrai pour `allof`.
fn test(value: &XmlValue) -> Result<bool> {
    match attribute(value, "test") {
        None | Some("anyof") => Ok(false),
        Some("allof") => Ok(true),
        Some(_) => Err(unsupported()),
    }
}

impl AddressbookQuery {
    /// Lit la requête, sa racine étant ouverte.
    pub(super) fn read(body: &mut Body<'_>) -> Result<Self> {
        let (mut properties, mut filter, mut limit) = (None, None, None);
        while let Some(start) = body.child()? {
            if start.name.is(&XmlNamespace::CardDav, "filter") {
                let value = body.value(start)?;
                body.once(&mut filter, CardFilter::read(&value)?)?;
            } else if start.name.is(&XmlNamespace::CardDav, "limit") {
                let results = result_limit(body, &XmlNamespace::CardDav)?;
                body.once(&mut limit, results)?;
            } else {
                PropertyQuery::read(body, &start, &mut properties)?;
            }
        }
        Ok(Self {
            properties: properties.unwrap_or(PropertyQuery::All(Vec::new())),
            filter: body.required(filter)?,
            limit,
        })
    }
}

impl CardFilter {
    fn read(value: &XmlValue) -> Result<Self> {
        let mut rules = 0;
        let mut properties = Vec::new();
        for child in elements(value) {
            match local(child)? {
                "prop-filter" => properties.push(PropertyFilter::read(child, &mut rules)?),
                _ => return Err(unsupported()),
            }
        }
        Ok(Self {
            all: test(value)?,
            properties,
        })
    }

    /// Un filtre vide garde toutes les fiches, sans lire leur texte.
    pub(super) fn needs_text(&self) -> bool {
        !self.properties.is_empty()
    }

    fn matches(&self, card: &Vcard, budget: &mut Budget) -> bool {
        let one = |filter: &PropertyFilter| filter.matches(card, budget);
        any_or_all(self.all, &self.properties, one)
    }
}

/// Vrai pour une liste vide.
fn any_or_all<T>(all: bool, rules: &[T], mut holds: impl FnMut(&T) -> bool) -> bool {
    rules.is_empty()
        || if all {
            rules.iter().all(&mut holds)
        } else {
            rules.iter().any(&mut holds)
        }
}

impl PropertyFilter {
    fn read(value: &XmlValue, rules: &mut usize) -> Result<Self> {
        let name = named(value, rules)?;
        let (group, name) = match name.split_once('.') {
            Some((group, name)) => (Some(group.to_string()), name),
            None => (None, name),
        };
        let mut filter = Self {
            group,
            name: name.to_string(),
            absent: false,
            all: test(value)?,
            texts: Vec::new(),
            params: Vec::new(),
        };
        for child in elements(value) {
            match local(child)? {
                "is-not-defined" => filter.absent = true,
                "text-match" => {
                    *rules += 1;
                    filter.texts.push(TextMatch::read(child)?);
                }
                "param-filter" => filter.params.push(ParamFilter::read(child, rules)?),
                _ => return Err(unsupported()),
            }
        }
        let alone = filter.texts.is_empty() && filter.params.is_empty();
        if *rules > MAX_RULES || (filter.absent && !alone) {
            return Err(unsupported());
        }
        Ok(filter)
    }

    fn matches(&self, card: &Vcard, budget: &mut Budget) -> bool {
        if !spend(budget, 8 * card.entries().len()) {
            return true;
        }
        let same = |one: &str, other: &str| one.eq_ignore_ascii_case(other);
        let mut found = card.entries().iter().filter(|entry| {
            let group = self.group.as_deref();
            same(entry.name().as_str(), &self.name)
                && group.is_none_or(|group| entry.group().is_some_and(|one| same(one, group)))
        });
        if self.absent {
            return found.next().is_none();
        }
        found.any(|entry| {
            if self.texts.is_empty() && self.params.is_empty() {
                return true;
            }
            let raw = raw_value(card, entry);
            if !spend(budget, raw.len() * (1 + self.texts.len())) {
                return true;
            }
            let text = |wanted: &TextMatch| wanted.holds(&raw);
            let param = |wanted: &ParamFilter| wanted.matches(entry);
            if self.all {
                self.texts.iter().all(text) && self.params.iter().all(param)
            } else {
                self.texts.iter().any(text) || self.params.iter().any(param)
            }
        })
    }
}

/// Vrai s'il reste de quoi comparer.
fn spend(budget: &mut Budget, bytes: usize) -> bool {
    budget.spend(u64::try_from(1 + bytes / BYTES_PER_UNIT).unwrap_or(u64::MAX))
}

fn raw_value(card: &Vcard, entry: &Entry) -> String {
    let line = entry.line().and_then(|line| card.source().unfolded(line));
    let line = line.unwrap_or_default();
    let head = Head::split(&line, &Limits::default()).ok().flatten();
    unescape_text(head.map_or("", |head| head.value()))
}

impl ParamFilter {
    fn read(value: &XmlValue, rules: &mut usize) -> Result<Self> {
        let name = named(value, rules)?.to_string();
        let (mut absent, mut text) = (false, None);
        for child in elements(value) {
            match local(child)? {
                "is-not-defined" => absent = true,
                "text-match" if text.is_none() => text = Some(TextMatch::read(child)?),
                _ => return Err(unsupported()),
            }
        }
        if absent && text.is_some() {
            return Err(unsupported());
        }
        Ok(Self { name, absent, text })
    }

    fn matches(&self, entry: &Entry) -> bool {
        let found = entry.params().iter().find(|param| param.is(&self.name));
        match (found, &self.text) {
            (found, None) => found.is_some() != self.absent,
            (None, Some(_)) => false,
            (Some(param), Some(wanted)) => {
                param.values().iter().any(|value| wanted.found(value)) != wanted.negate
            }
        }
    }
}

impl TextMatch {
    fn read(value: &XmlValue) -> Result<Self> {
        let collation = match attribute(value, "collation") {
            None | Some("i;unicode-casemap" | "default") => Collation::Unicode,
            Some("i;ascii-casemap") => Collation::Ascii,
            Some("i;octet") => Collation::Octet,
            Some(_) => return Err(CardCondition::SupportedCollation.into()),
        };
        let kind = match attribute(value, "match-type") {
            None | Some("contains") => MatchKind::Contains,
            Some("equals") => MatchKind::Equals,
            Some("starts-with") => MatchKind::StartsWith,
            Some("ends-with") => MatchKind::EndsWith,
            Some(_) => return Err(unsupported()),
        };
        let negate = match attribute(value, "negate-condition") {
            None | Some("no") => false,
            Some("yes") => true,
            Some(_) => return Err(unsupported()),
        };
        Ok(Self {
            text: collation.fold(&value.text()),
            collation,
            kind,
            negate,
        })
    }

    fn found(&self, text: &str) -> bool {
        let text = self.collation.fold(text);
        match self.kind {
            MatchKind::Equals => text == self.text,
            MatchKind::Contains => text.contains(&self.text),
            MatchKind::StartsWith => text.starts_with(&self.text),
            MatchKind::EndsWith => text.ends_with(&self.text),
        }
    }

    fn holds(&self, text: &str) -> bool {
        self.found(text) != self.negate
    }
}

impl Collation {
    fn fold(self, text: &str) -> String {
        match self {
            Self::Octet => text.to_string(),
            Self::Ascii => text.to_ascii_lowercase(),
            Self::Unicode => text.to_lowercase(),
        }
    }
}

impl CardData {
    /// La fiche entière, dans cette version.
    pub(super) fn whole(version: VcardVersion) -> Self {
        Self {
            version,
            properties: None,
        }
    }

    /// Lit l'élément `address-data` d'une demande.
    pub(super) fn read(value: &XmlValue) -> Result<Self> {
        let kind = attribute(value, "content-type").unwrap_or("text/vcard");
        let version = match attribute(value, "version") {
            None | Some("3.0") => VcardVersion::V3,
            Some("4.0") => VcardVersion::V4,
            Some(_) => return Err(CardCondition::SupportedAddressData.into()),
        };
        if !kind.eq_ignore_ascii_case("text/vcard") {
            return Err(CardCondition::SupportedAddressData.into());
        }
        let (mut named, mut all) = (Vec::new(), false);
        for child in elements(value) {
            if *child.start.name.namespace() != XmlNamespace::CardDav {
                continue;
            }
            match (child.start.name.local(), attribute(child, "name")) {
                ("allprop", _) => all = true,
                ("prop", Some(name)) => {
                    let bare = attribute(child, "novalue") == Some("yes");
                    named.push((name.to_string(), bare));
                }
                _ => {}
            }
        }
        Ok(Self {
            version,
            properties: (!all && !named.is_empty()).then_some(named),
        })
    }

    /// Version que préfère un en-tête `Accept` ; sans préférence nette pour la 4.0, la 3.0.
    pub(super) fn accepted(accept: &str) -> VcardVersion {
        let (mut v3, mut v4) = (None, None);
        for range in accept.split(',') {
            let mut parts = range.split(';').map(str::trim);
            let kind = parts.next().unwrap_or_default().to_ascii_lowercase();
            let (mut version, mut quality) = (None, 1000);
            for part in parts {
                let (name, value) = part.split_once('=').unwrap_or((part, ""));
                let value = value.trim().trim_matches('"');
                match name.trim().to_ascii_lowercase().as_str() {
                    "version" => version = Some(value.to_string()),
                    "q" => {
                        let read = value.parse::<f32>().unwrap_or(0.0);
                        quality = (read.clamp(0.0, 1.0) * 1000.0) as u32;
                    }
                    _ => {}
                }
            }
            let slot = match (kind.as_str(), version.as_deref()) {
                ("text/vcard", Some("4.0")) => &mut v4,
                ("text/vcard", None | Some("3.0")) | ("text/x-vcard" | "text/directory", _) => {
                    &mut v3
                }
                _ => continue,
            };
            *slot = (*slot).max(Some(quality));
        }
        match v4.filter(|quality| *quality > 0) {
            // À égalité, le logiciel qui nomme la 4.0 la comprend
            Some(quality) if v3.is_none_or(|other| quality >= other) => VcardVersion::V4,
            _ => VcardVersion::V3,
        }
    }

    /// Juge `text` et écrit ce que demande `data`. Un texte illisible, que le dépôt aurait refusé,
    /// est rendu tel quel : il se voit au lieu de manquer.
    pub(super) fn render(
        text: String,
        filter: Option<&CardFilter>,
        data: Option<&Self>,
        budget: &mut Budget,
    ) -> Rendered {
        let read = |text: &str| {
            let cards = parse_vcards(text.as_bytes(), &Limits::default()).ok()?;
            cards.value.into_iter().next()
        };
        let Some(card) = read(&text) else {
            return Rendered::Text(text);
        };
        if filter.is_some_and(|filter| !filter.matches(&card, budget)) {
            return Rendered::Unmatched;
        }
        let Some(data) = data else {
            return Rendered::Text(text);
        };
        let whole = card.render(data.version).into_owned();
        let Some(named) = &data.properties else {
            return Rendered::Text(whole);
        };
        match read(&whole) {
            Some(card) => Rendered::Text(selected(&card, named)),
            None => Rendered::Text(whole),
        }
    }
}

/// Propriétés nommées, `VERSION` toujours : sans elle, le texte n'est pas une fiche.
fn selected(card: &Vcard, named: &[(String, bool)]) -> String {
    let mut out = String::from("BEGIN:VCARD\r\n");
    for entry in card.entries() {
        let name = entry.name().as_str();
        let version = name.eq_ignore_ascii_case("VERSION").then_some(false);
        let mut wanted = named.iter();
        let wanted = wanted.find(|(wanted, _)| wanted.eq_ignore_ascii_case(name));
        match version.or(wanted.map(|(_, bare)| *bare)) {
            Some(false) => {
                let lines = entry
                    .lines()
                    .and_then(|(first, last)| card.source().raw_lines(first, last));
                out.push_str(lines.unwrap_or_default().trim_end_matches(['\r', '\n']));
            }
            Some(true) => {
                out.push_str(name);
                out.push(':');
            }
            None => continue,
        }
        out.push_str("\r\n");
    }
    out.push_str("END:VCARD\r\n");
    out
}
