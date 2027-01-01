// SPDX-License-Identifier: AGPL-3.0-only

//! Parties d'un message (`EmailBodyPart`), découpage en `textBody`, `htmlBody` et `attachments`,
//! et texte des parties (RFC 8621 §4.1.4).
//!
//! Le `partId` est le numéro de section d'IMAP, écrit avec des tirets (`2-1`). La structure rangée
//! avec le message suffit à tout sauf à ce qui se lit dans ses octets : champs d'en-tête
//! et texte.

use std::borrow::Cow;
use std::collections::BTreeSet;
use std::ops::Range;

use mail_parser::Charset;
use serde::Serialize;
use serde_json::{json, Map, Value};

use super::blob::{BlobRef, PartPath};
use super::bound::{text, OBJECT, VALUE};
use super::email::{BodyArguments, BodyProperty, EmailProperty};
use super::header::{header_bound, HeaderFields};
use crate::mime::{self, BodyPart, MimeLimits, PartBody};

/// Octets d'une partie, lus par l'appelant dans le message brut aux positions de la structure.
#[derive(Clone, Copy, Default)]
pub struct RawPart<'a> {
    /// Champs d'en-tête.
    pub header: Option<&'a [u8]>,
    /// Corps, encore encodé.
    pub body: Option<&'a [u8]>,
}

impl<'a> RawPart<'a> {
    /// Octets de `part` dans le message brut entier.
    pub fn of(message: &'a [u8], part: &BodyPart) -> Self {
        let slice = |start: u64, end: u64| {
            message.get(usize::try_from(start).ok()?..usize::try_from(end).ok()?)
        };
        let Some(position) = part.position else {
            return Self::default();
        };
        Self {
            header: slice(position.header_offset, position.body_offset),
            body: slice(position.body_offset, position.end_offset),
        }
    }
}

/// Des octets nécessaires à une propriété demandée n'ont pas été donnés.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ContentNeeded;

/// Place d'un `blobId` et d'un `partId`.
const BLOB_ID: u64 = 512;

/// Partie d'un arbre à plat.
struct Node<'a> {
    part: &'a BodyPart,
    path: PartPath,
    children: Vec<usize>,
}

/// Parties d'un message, en profondeur d'abord, sans entrer dans les messages joints.
pub struct BodyStructure<'a> {
    nodes: Vec<Node<'a>>,
    text: Vec<usize>,
    html: Vec<usize>,
    attachments: Vec<usize>,
}

impl<'a> BodyStructure<'a> {
    /// Met à plat une structure et la découpe. `None` au-delà de
    /// [`super::blob::MAX_PART_PATH`] niveaux ou de 65 535 parties sœurs, ce que
    /// [`MimeLimits`] exclut.
    pub fn new(root: &'a BodyPart) -> Option<Self> {
        let mut nodes: Vec<Node<'a>> = Vec::new();
        // Parties à ranger : elle, son chemin, le rang de sa mère
        let mut pending = vec![(root, PartPath::default(), None)];
        while let Some((part, path, parent)) = pending.pop() {
            let index = nodes.len();
            if let Some(parent) = parent.and_then(|parent: usize| nodes.get_mut(parent)) {
                parent.children.push(index);
            }
            let path = if let PartBody::Multipart(children) = &part.body {
                for (number, child) in children.iter().enumerate().rev() {
                    let number = u16::try_from(number + 1).ok()?;
                    pending.push((child, path.child(number)?, Some(index)));
                }
                path
            } else if index == 0 {
                path.child(1)?
            } else {
                path
            };
            nodes.push(Node {
                part,
                path,
                children: Vec::new(),
            });
        }
        let mut structure = Self {
            nodes,
            text: Vec::new(),
            html: Vec::new(),
            attachments: Vec::new(),
        };
        structure.decompose();
        Some(structure)
    }

    /// Algorithme proposé par la RFC, sans récursion. Un seul écart : dans une alternative où la
    /// RFC ajouterait une partie à une liste déjà fermée (`null`, ce qui arrêterait son code), la
    /// partie va dans les pièces jointes plutôt que de disparaître.
    fn decompose(&mut self) {
        let mut stack = vec![Frame {
            // La racine est lue comme la seule partie d'un `multipart/mixed`
            parts: vec![0],
            next: 0,
            kind: Kind::Other,
            in_alternative: false,
            text: Some(0),
            html: Some(0),
        }];
        while let Some(frame) = stack.last_mut() {
            let position = frame.next;
            let Some(&index) = frame.parts.get(position) else {
                self.close_alternative(frame);
                stack.pop();
                continue;
            };
            frame.next += 1;
            let Some(node) = self.nodes.get(index) else {
                continue;
            };
            let part = node.part;
            if part.media_type == "multipart" {
                let kind = match part.media_subtype.as_str() {
                    "alternative" => Kind::Alternative,
                    "related" => Kind::Related,
                    _ => Kind::Other,
                };
                let child = Frame {
                    parts: node.children.clone(),
                    next: 0,
                    kind,
                    in_alternative: frame.in_alternative || kind == Kind::Alternative,
                    text: frame.text.map(|_| self.text.len()),
                    html: frame.html.map(|_| self.html.len()),
                };
                stack.push(child);
                continue;
            }
            let content = Content::of(part);
            let inline = part.disposition.as_deref() != Some("attachment")
                && content != Content::Other
                && (position == 0
                    || frame.kind != Kind::Related
                        && (content == Content::Media || part.file_name.is_none()));
            if !inline {
                self.attachments.push(index);
                continue;
            }
            if frame.kind == Kind::Alternative {
                match content {
                    Content::Text if frame.text.is_some() => self.text.push(index),
                    Content::Html if frame.html.is_some() => self.html.push(index),
                    _ => self.attachments.push(index),
                }
                continue;
            }
            if frame.in_alternative {
                match content {
                    Content::Text => frame.html = None,
                    Content::Html => frame.text = None,
                    Content::Media | Content::Other => {}
                }
            }
            if frame.text.is_some() {
                self.text.push(index);
            }
            if frame.html.is_some() {
                self.html.push(index);
            }
            // Une partie qui n'est dans aucune liste resterait invisible : même règle que l'image
            let hidden = frame.text.is_none() && frame.html.is_none();
            let partial = frame.text.is_none() || frame.html.is_none();
            if hidden || partial && content == Content::Media {
                self.attachments.push(index);
            }
        }
    }

    /// Fin d'une alternative : la seule version trouvée sert aux deux listes.
    fn close_alternative(&mut self, frame: &Frame) {
        let (Kind::Alternative, Some(text), Some(html)) = (frame.kind, frame.text, frame.html)
        else {
            return;
        };
        let new_text = self.text.get(text..).unwrap_or_default();
        let new_html = self.html.get(html..).unwrap_or_default();
        match (new_text.is_empty(), new_html.is_empty()) {
            (true, false) => self.text.extend_from_slice(new_html),
            (false, true) => self.html.extend_from_slice(new_text),
            _ => {}
        }
    }

    /// Propriété du corps (`bodyStructure`, `textBody`, `htmlBody`, `attachments`,
    /// `bodyValues`) ; `None` pour toute autre.
    ///
    /// `container` : message qui porte ces parties, pour leur `blobId`. `read` : octets d'une
    /// partie, si l'appelant les a.
    ///
    /// # Errors
    ///
    /// [`ContentNeeded`] si `read` ne donne pas des octets nécessaires.
    pub fn property<'r>(
        &self,
        property: &EmailProperty,
        arguments: &BodyArguments,
        container: &BlobRef,
        read: impl Fn(&BodyPart) -> RawPart<'r>,
    ) -> Result<Option<Value>, ContentNeeded> {
        let list = |indexes: &[usize]| {
            indexes
                .iter()
                .filter_map(|index| self.nodes.get(*index))
                .map(|node| {
                    let raw = read(node.part);
                    part_json(node, &arguments.properties, container, raw)
                })
                .collect::<Result<Value, _>>()
        };
        Ok(Some(match property {
            EmailProperty::TextBody => list(&self.text)?,
            EmailProperty::HtmlBody => list(&self.html)?,
            EmailProperty::Attachments => list(&self.attachments)?,
            EmailProperty::BodyStructure => self.tree_json(arguments, container, read)?,
            EmailProperty::BodyValues => self.values_json(arguments, read)?,
            _ => return Ok(None),
        }))
    }

    /// Place, par excès, de la valeur que [`Self::property`] rendrait, calculs compris. Des octets
    /// que `read` ne donne pas comptent pour rien.
    pub fn bound<'r>(
        &self,
        property: &EmailProperty,
        arguments: &BodyArguments,
        read: impl Fn(&BodyPart) -> RawPart<'r>,
    ) -> u64 {
        let list = |indexes: &[usize]| -> u64 {
            indexes
                .iter()
                .filter_map(|index| self.nodes.get(*index))
                .map(|node| part_bound(node.part, &arguments.properties, read(node.part)))
                .sum()
        };
        VALUE
            + match property {
                EmailProperty::TextBody => list(&self.text),
                EmailProperty::HtmlBody => list(&self.html),
                EmailProperty::Attachments => list(&self.attachments),
                EmailProperty::BodyStructure => {
                    let parts = self.nodes.iter();
                    parts
                        .map(|node| {
                            // `subParts` et la place de la partie dans l'arbre
                            part_bound(node.part, &arguments.properties, read(node.part))
                                + 3 * VALUE
                        })
                        .sum()
                }
                EmailProperty::BodyValues => {
                    let parts = self.value_nodes(arguments);
                    parts
                        .filter_map(|node| Some(value_bound(node.part, read(node.part).body?)))
                        .sum::<u64>()
                        + OBJECT
                }
                _ => 0,
            }
    }

    /// Plages du message brut à lire pour rendre `properties` : en-têtes et corps, dans l'ordre
    /// des parties, avec des recouvrements possibles.
    pub fn ranges(
        &self,
        properties: &[EmailProperty],
        arguments: &BodyArguments,
    ) -> Vec<Range<u64>> {
        let in_headers = arguments
            .properties
            .iter()
            .any(|property| matches!(property, BodyProperty::Headers | BodyProperty::Header(_)));
        let mut headers = BTreeSet::new();
        let mut ranges = Vec::new();
        for property in properties {
            match property {
                EmailProperty::Headers | EmailProperty::Header(_) => {
                    headers.insert(0);
                }
                EmailProperty::TextBody if in_headers => headers.extend(&self.text),
                EmailProperty::HtmlBody if in_headers => headers.extend(&self.html),
                EmailProperty::Attachments if in_headers => headers.extend(&self.attachments),
                EmailProperty::BodyStructure if in_headers => headers.extend(0..self.nodes.len()),
                EmailProperty::BodyValues => ranges.extend(
                    self.value_nodes(arguments)
                        .filter_map(|node| node.part.position)
                        .map(|position| position.body_offset..position.end_offset),
                ),
                _ => {}
            }
        }
        ranges.extend(
            headers
                .into_iter()
                .filter_map(|index: usize| self.nodes.get(index)?.part.position)
                .map(|position| position.header_offset..position.body_offset),
        );
        ranges
    }

    /// Partie dont le début sert d'aperçu : le premier texte non vide de `textBody`, sinon de
    /// `htmlBody`.
    pub fn preview_part(&self) -> Option<&'a BodyPart> {
        self.texts(&self.text).chain(self.texts(&self.html)).next()
    }

    /// Parties `text/*` non vides de `textBody`, à défaut de `htmlBody`, dans l'ordre.
    pub fn text_parts(&self) -> Vec<&'a BodyPart> {
        let text: Vec<_> = self.texts(&self.text).collect();
        if text.is_empty() {
            self.texts(&self.html).collect()
        } else {
            text
        }
    }

    fn texts<'s>(&'s self, list: &'s [usize]) -> impl Iterator<Item = &'a BodyPart> + 's {
        list.iter()
            .filter_map(|index| self.nodes.get(*index))
            .map(|node| node.part)
            .filter(|part| part.media_type == "text" && part.decoded_size > 0)
    }

    /// Arbre des parties. Une partie est rangée avant ses descendantes : parcourues à l'envers,
    /// les filles sont prêtes avant leur mère.
    fn tree_json<'r>(
        &self,
        arguments: &BodyArguments,
        container: &BlobRef,
        read: impl Fn(&BodyPart) -> RawPart<'r>,
    ) -> Result<Value, ContentNeeded> {
        let mut built = vec![Value::Null; self.nodes.len()];
        for (index, node) in self.nodes.iter().enumerate().rev() {
            let raw = read(node.part);
            let mut value = part_json(node, &arguments.properties, container, raw)?;
            if arguments.with_sub_parts && node.part.media_type == "multipart" {
                let children = node.children.iter();
                value["subParts"] = children
                    .filter_map(|child| built.get_mut(*child).map(Value::take))
                    .collect();
            }
            if let Some(slot) = built.get_mut(index) {
                *slot = value;
            }
        }
        Ok(built.into_iter().next().unwrap_or_default())
    }

    fn values_json<'r>(
        &self,
        arguments: &BodyArguments,
        read: impl Fn(&BodyPart) -> RawPart<'r>,
    ) -> Result<Value, ContentNeeded> {
        let mut values = Map::new();
        for node in self.value_nodes(arguments) {
            let body = read(node.part).body.ok_or(ContentNeeded)?;
            let value = body_value(node.part, body, arguments.max_value_bytes);
            values.insert(
                node.path.to_string(),
                json!({
                    "value": value.value,
                    "isEncodingProblem": value.is_encoding_problem,
                    "isTruncated": value.is_truncated,
                }),
            );
        }
        Ok(Value::Object(values))
    }

    /// Parties dont le texte est demandé, sans doublon.
    fn value_nodes(&self, arguments: &BodyArguments) -> impl Iterator<Item = &Node<'a>> {
        let mut indexes = BTreeSet::new();
        if arguments.fetch_text {
            indexes.extend(&self.text);
        }
        if arguments.fetch_html {
            indexes.extend(&self.html);
        }
        if arguments.fetch_all {
            indexes.extend(0..self.nodes.len());
        }
        indexes
            .into_iter()
            .filter_map(|index| self.nodes.get(index))
            .filter(|node| node.part.media_type == "text")
    }
}

/// `multipart` en cours de lecture.
struct Frame {
    parts: Vec<usize>,
    next: usize,
    kind: Kind,
    in_alternative: bool,
    /// Longueur de `textBody` à l'entrée ; `None` : liste fermée.
    text: Option<usize>,
    /// Longueur de `htmlBody` à l'entrée ; `None` : liste fermée.
    html: Option<usize>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Alternative,
    Related,
    Other,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Content {
    Text,
    Html,
    Media,
    Other,
}

impl Content {
    fn of(part: &BodyPart) -> Self {
        match (part.media_type.as_str(), part.media_subtype.as_str()) {
            ("text", "plain") => Self::Text,
            ("text", "html") => Self::Html,
            ("image" | "audio" | "video", _) => Self::Media,
            _ => Self::Other,
        }
    }
}

fn part_json(
    node: &Node<'_>,
    properties: &[BodyProperty],
    container: &BlobRef,
    raw: RawPart<'_>,
) -> Result<Value, ContentNeeded> {
    let part = node.part;
    let is_multipart = part.media_type == "multipart";
    let mut object = Map::with_capacity(properties.len());
    // Découpé une fois, quel que soit le nombre de propriétés `header:…`
    let mut parsed: Option<HeaderFields<'_>> = None;
    for property in properties {
        let value = match property {
            BodyProperty::PartId => (!is_multipart).then(|| node.path.to_string()).into(),
            BodyProperty::BlobId => (!is_multipart)
                .then(|| part_blob(container, &node.path))
                .flatten()
                .into(),
            BodyProperty::Size => part.decoded_size.into(),
            BodyProperty::Name => part.file_name.clone().into(),
            BodyProperty::Type => format!("{}/{}", part.media_type, part.media_subtype).into(),
            BodyProperty::Charset => charset(part).map(Cow::into_owned).into(),
            BodyProperty::Disposition => part.disposition.clone().into(),
            BodyProperty::Cid => part.content_id.clone().into(),
            BodyProperty::Language => (!part.languages.is_empty())
                .then(|| part.languages.clone())
                .into(),
            BodyProperty::Location => part.location.clone().into(),
            // Posé par `tree_json` sur un `multipart`
            BodyProperty::SubParts => Value::Null,
            BodyProperty::Headers | BodyProperty::Header(_) => {
                let fields = match &mut parsed {
                    Some(fields) => fields,
                    None => parsed.insert(HeaderFields::parse(raw.header.ok_or(ContentNeeded)?)),
                };
                match property {
                    BodyProperty::Header(header) => header.json(fields),
                    _ => fields.json(),
                }
            }
        };
        object.insert(property.name().to_owned(), value);
    }
    Ok(Value::Object(object))
}

/// Place, par excès, de ce que rend [`part_json`].
fn part_bound(part: &BodyPart, properties: &[BodyProperty], raw: RawPart<'_>) -> u64 {
    // Une partie porte ses textes une fois, quel que soit le nombre de propriétés
    let texts = [
        &part.file_name,
        &part.disposition,
        &part.content_id,
        &part.location,
    ];
    let texts = texts
        .into_iter()
        .map(|one| text(one.as_deref()))
        .sum::<u64>()
        + part
            .languages
            .iter()
            .map(|one| text(Some(one)))
            .sum::<u64>()
        + text(charset(part).as_deref())
        + (part.media_type.len() + part.media_subtype.len()) as u64;
    let names: u64 = properties
        .iter()
        .map(|p| VALUE + p.name().len() as u64)
        .sum();
    let headers = properties.iter().filter_map(|property| match property {
        BodyProperty::Header(header) => Some(header),
        _ => None,
    });
    let whole = properties.contains(&BodyProperty::Headers);
    let fields = match raw.header {
        Some(header) if whole || headers.clone().next().is_some() => {
            header_bound(header, whole, headers)
        }
        _ => 0,
    };
    OBJECT + VALUE + BLOB_ID + texts + names + fields
}

/// Place, par excès, du texte d'une partie et de son décodage.
fn value_bound(part: &BodyPart, body: &[u8]) -> u64 {
    let length = body.len() as u64;
    // Un octet fait trois octets d'UTF-8 au plus ; un octet ASCII, un seul, sauf dans un charset à
    // plusieurs octets
    let ascii = if maybe_utf8(part) { 1 } else { 2 };
    let text = if part.transfer_encoding.as_deref() == Some("base64") {
        length / 4 * 9
    } else {
        let high = body.iter().filter(|byte| !byte.is_ascii()).count() as u64;
        ascii * (length - high) + 3 * high
    };
    // Octets décodés, texte, et sa copie en fins de ligne LF
    OBJECT + 4 * VALUE + 128 + length + 2 * text
}

/// `blobId` d'une partie de `container`, lui-même partie d'un message le cas échéant.
fn part_blob(container: &BlobRef, path: &PartPath) -> Option<String> {
    let blob = BlobRef {
        source: container.source.clone(),
        part: container.part.join(path)?,
    };
    Some(blob.id()?.into_string())
}

/// Charset déclaré, ou celui de la norme pour un texte.
fn charset(part: &BodyPart) -> Option<Cow<'_, str>> {
    match part.parameters.iter().find(|p| p.name == "charset") {
        Some(charset) => Some(Cow::Borrowed(&charset.value)),
        None => (part.media_type == "text").then_some(Cow::Borrowed("us-ascii")),
    }
}

/// Partie que désigne un `blobId` de partie, messages joints traversés ; `None` si le message n'a
/// pas cette partie, ou si c'est un `multipart`. Sans position, elle est dans un message joint
/// encodé : [`part_content`] la lit dans le message entier.
pub fn blob_part<'p>(structure: &'p BodyPart, path: &PartPath) -> Option<&'p BodyPart> {
    find(structure, path.numbers()).filter(|part| part.media_type != "multipart")
}

/// Contenu décodé de la partie `path` d'un message : ce que désigne un `blobId` de partie. `None`
/// si le message n'a pas cette partie, ou si c'est un `multipart`.
///
/// Les parties d'un message joint encodé n'ont pas de position dans le message brut : il est
/// d'abord décodé et relu, sous `limits`.
pub fn part_content<'m>(
    message: &'m [u8],
    structure: &BodyPart,
    path: &PartPath,
    limits: &MimeLimits,
) -> Option<Cow<'m, [u8]>> {
    let part = blob_part(structure, path)?;
    if part.position.is_some() {
        return Some(part.encoding().0.decode(RawPart::of(message, part).body?));
    }
    let mut numbers = path.numbers();
    let mut content: Option<Vec<u8>> = None;
    let mut reread: Option<BodyPart> = None;
    loop {
        // Partie la plus profonde du chemin qui se lit dans les octets tenus
        let root = reread.as_ref().unwrap_or(structure);
        let (part, length) = (1..=numbers.len()).rev().find_map(|length| {
            let part = find(root, numbers.get(..length)?)?;
            part.position.is_some().then_some((part, length))
        })?;
        let held = content.as_deref().unwrap_or(message);
        let decoded = part
            .encoding()
            .0
            .decode(RawPart::of(held, part).body?)
            .into_owned();
        numbers = numbers.get(length..)?;
        if numbers.is_empty() {
            return Some(Cow::Owned(decoded));
        }
        reread = Some(mime::parse(&decoded, limits).ok()?.structure);
        content = Some(decoded);
    }
}

/// Partie d'un numéro de section, messages joints traversés.
fn find<'p>(root: &'p BodyPart, numbers: &[u16]) -> Option<&'p BodyPart> {
    let (first, rest) = numbers.split_first()?;
    let mut part = child(root, *first)?;
    for number in rest {
        part = match &part.body {
            PartBody::Multipart(children) => children.get(usize::from(*number).checked_sub(1)?)?,
            PartBody::Message(message) => child(&message.structure, *number)?,
            PartBody::Single => return None,
        };
    }
    Some(part)
}

/// Partie `number` d'un message : lui-même s'il n'est pas un `multipart`.
fn child(root: &BodyPart, number: u16) -> Option<&BodyPart> {
    match &root.body {
        PartBody::Multipart(children) => children.get(usize::from(number).checked_sub(1)?),
        _ => (number == 1).then_some(root),
    }
}

/// Texte d'une partie (`EmailBodyValue`).
#[derive(Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BodyValue {
    /// Texte décodé, fins de ligne en LF.
    pub value: String,
    /// Encodage ou charset inconnu, ou octets faux.
    pub is_encoding_problem: bool,
    /// Texte coupé.
    pub is_truncated: bool,
}

impl std::fmt::Debug for BodyValue {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BodyValue")
            .field("is_encoding_problem", &self.is_encoding_problem)
            .field("is_truncated", &self.is_truncated)
            .finish_non_exhaustive()
    }
}

/// Décode le texte d'une partie `text/*` et le coupe à `max` octets.
pub fn body_value(part: &BodyPart, body: &[u8], max: Option<u64>) -> BodyValue {
    let (encoding, known) = part.encoding();
    let (bytes, malformed) = encoding.decode_checked(body);
    let (text, misread) = decode_text(part, &bytes);
    let mut value = if text.contains("\r\n") {
        text.replace("\r\n", "\n")
    } else {
        text.into_owned()
    };
    let max = max.and_then(|max| usize::try_from(max).ok());
    let is_truncated = max.is_some_and(|max| value.len() > max);
    if let Some(max) = max.filter(|_| is_truncated) {
        truncate(&mut value, max, part.media_subtype == "html");
    }
    BodyValue {
        value,
        is_encoding_problem: !known || malformed || misread,
        is_truncated,
    }
}

/// Vrai si le texte de `part` peut être lu comme de l'UTF-8 ([`decode_text`]) : UTF-8 ou ASCII
/// déclaré, charset absent ou inconnu.
pub(super) fn maybe_utf8(part: &BodyPart) -> bool {
    charset(part).is_none_or(|label| {
        let label = label.trim();
        let ascii_or_utf8 = ["us-ascii", "utf-8", "utf8"];
        ascii_or_utf8
            .iter()
            .any(|name| label.eq_ignore_ascii_case(name))
            || Charset::from_label(label.as_bytes()).is_none()
    })
}

/// Texte des octets décodés d'une partie `text/*`, et vrai si son charset est inconnu ou faux.
pub(super) fn decode_text<'b>(part: &BodyPart, bytes: &'b [u8]) -> (Cow<'b, str>, bool) {
    let declared = charset(part).unwrap_or(Cow::Borrowed("us-ascii"));
    let is_ascii = declared.trim().eq_ignore_ascii_case("us-ascii");
    let charset = Charset::from_label(declared.trim().as_bytes());
    let is_unknown = charset.is_none();
    match charset {
        // Texte dit ASCII qui ne l'est pas : presque toujours de l'UTF-8
        Some(charset) if !is_ascii || bytes.is_ascii() => charset.decode_checked(bytes),
        _ => match std::str::from_utf8(bytes) {
            Ok(text) => (Cow::Borrowed(text), is_unknown || !bytes.is_ascii()),
            Err(_) => match Charset::from_label(b"windows-1252") {
                Some(latin) => (latin.decode(bytes), true),
                None => (String::from_utf8_lossy(bytes), true),
            },
        },
    }
}

/// Coupe sur un caractère entier et, en HTML, avant une balise entamée.
pub(super) fn truncate(value: &mut String, max: usize, is_html: bool) {
    let mut end = max;
    while !value.is_char_boundary(end) {
        end -= 1;
    }
    if is_html {
        let kept = value.get(..end).unwrap_or_default();
        if let Some(open) = kept.rfind('<') {
            let after = value.get(open + 1..).unwrap_or_default();
            let is_tag = after.starts_with(|c: char| c.is_ascii_alphabetic() || "/!?".contains(c));
            if is_tag && !kept.get(open..).unwrap_or_default().contains('>') {
                end = open;
            }
        }
    }
    value.truncate(end);
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use crate::jmap::mail::blob::BlobSource;
    use lyxal_jmap::fields::{Fields, FromJson};
    use lyxal_jmap::types::Id;

    fn part(kind: &str, name: &str, children: Vec<BodyPart>) -> BodyPart {
        let (kind, disposition) = match kind.split_once(';') {
            Some((kind, disposition)) => (kind, Some(disposition.to_owned())),
            None => (kind, None),
        };
        let (media_type, media_subtype) = kind.split_once('/').unwrap();
        BodyPart {
            media_type: media_type.into(),
            media_subtype: media_subtype.into(),
            parameters: vec![],
            disposition,
            disposition_parameters: vec![],
            file_name: None,
            content_id: Some(name.into()),
            description: None,
            languages: vec![],
            location: None,
            transfer_encoding: None,
            position: None,
            size: 0,
            decoded_size: 0,
            lines: None,
            is_attachment: false,
            malformed: false,
            body: if media_type == "multipart" {
                PartBody::Multipart(children)
            } else {
                PartBody::Single
            },
        }
    }

    fn names(structure: &BodyStructure<'_>, list: &[usize]) -> String {
        list.iter()
            .map(|index| structure.nodes[*index].part.content_id.clone().unwrap())
            .collect()
    }

    fn lists(root: &BodyPart) -> [String; 3] {
        let structure = BodyStructure::new(root).unwrap();
        [&structure.text, &structure.html, &structure.attachments]
            .map(|list| names(&structure, list))
    }

    #[test]
    fn rejoue_le_decoupage_de_la_rfc() {
        // RFC 8621 §4.1.4
        let leaf = |kind, name| part(kind, name, vec![]);
        let root = part(
            "multipart/mixed",
            "",
            vec![
                leaf("text/plain;inline", "A"),
                part(
                    "multipart/mixed",
                    "",
                    vec![
                        part(
                            "multipart/alternative",
                            "",
                            vec![
                                part(
                                    "multipart/mixed",
                                    "",
                                    vec![
                                        leaf("text/plain;inline", "B"),
                                        leaf("image/jpeg;inline", "C"),
                                        leaf("text/plain;inline", "D"),
                                    ],
                                ),
                                part(
                                    "multipart/related",
                                    "",
                                    vec![leaf("text/html", "E"), leaf("image/jpeg", "F")],
                                ),
                            ],
                        ),
                        leaf("image/jpeg;attachment", "G"),
                        leaf("application/x-excel", "H"),
                        leaf("message/rfc822", "J"),
                    ],
                ),
                leaf("text/plain;inline", "K"),
            ],
        );
        assert_eq!(lists(&root), ["ABCDK", "AEK", "CFGHJ"]);
        let structure = BodyStructure::new(&root).unwrap();
        let ids: Vec<String> = structure
            .nodes
            .iter()
            .filter(|node| node.part.media_type != "multipart")
            .map(|node| node.path.to_string())
            .collect();
        assert_eq!(
            ids,
            [
                "1", "2-1-1-1", "2-1-1-2", "2-1-1-3", "2-1-2-1", "2-1-2-2", "2-2", "2-3", "2-4",
                "3"
            ]
        );
    }

    #[test]
    fn decoupe_les_formes_courantes() {
        let leaf = |kind, name| part(kind, name, vec![]);
        for (root, expected) in [
            (leaf("text/html", "A"), ["A", "A", ""]),
            (leaf("application/pdf", "A"), ["", "", "A"]),
            (
                part("multipart/alternative", "", vec![leaf("text/html", "A")]),
                ["A", "A", ""],
            ),
            (
                part(
                    "multipart/alternative",
                    "",
                    vec![
                        leaf("text/plain", "A"),
                        leaf("text/html", "B"),
                        leaf("text/calendar", "C"),
                    ],
                ),
                ["A", "B", "C"],
            ),
            (part("multipart/mixed", "", vec![]), ["", "", ""]),
            // Cas où le code de la RFC s'arrête : liste HTML fermée, puis nouvelle alternative
            (
                part(
                    "multipart/alternative",
                    "",
                    vec![part(
                        "multipart/mixed",
                        "",
                        vec![
                            leaf("text/plain", "A"),
                            part(
                                "multipart/alternative",
                                "",
                                vec![leaf("text/plain", "B"), leaf("text/html", "C")],
                            ),
                        ],
                    )],
                ),
                ["AB", "AB", "C"],
            ),
            // Texte puis HTML dans la même branche : aucune partie ne disparaît
            (
                part(
                    "multipart/alternative",
                    "",
                    vec![part(
                        "multipart/mixed",
                        "",
                        vec![
                            leaf("text/plain", "A"),
                            leaf("text/html", "B"),
                            leaf("image/png", "C"),
                        ],
                    )],
                ),
                ["A", "A", "BC"],
            ),
        ] {
            assert_eq!(lists(&root), expected);
        }
    }

    /// Transposition récursive et littérale du code de la RFC, liste fermée comprise ; `false`
    /// quand il s'arrêterait.
    fn reference(
        parts: &[(usize, &BodyPart)],
        kind: &str,
        in_alternative: bool,
        lists: &mut [Vec<usize>; 3],
        next: &mut usize,
        (mut html, mut text): (bool, bool),
    ) -> bool {
        let (text_length, html_length) = (lists[0].len(), lists[1].len());
        for (i, (_, part)) in parts.iter().enumerate() {
            let index = *next;
            *next += 1;
            let media = matches!(part.media_type.as_str(), "image" | "audio" | "video");
            let full = format!("{}/{}", part.media_type, part.media_subtype);
            let inline = part.disposition.as_deref() != Some("attachment")
                && (full == "text/plain" || full == "text/html" || media)
                && (i == 0 || kind != "related" && (media || part.file_name.is_none()));
            if let PartBody::Multipart(children) = &part.body {
                let children: Vec<_> = children.iter().enumerate().collect();
                let sub = part.media_subtype.as_str();
                let alternative = in_alternative || sub == "alternative";
                if !reference(&children, sub, alternative, lists, next, (html, text)) {
                    return false;
                }
            } else if inline {
                if kind == "alternative" {
                    match full.as_str() {
                        "text/plain" if text => lists[0].push(index),
                        "text/html" if html => lists[1].push(index),
                        "text/plain" | "text/html" => return false,
                        _ => lists[2].push(index),
                    }
                    continue;
                } else if in_alternative {
                    if full == "text/plain" {
                        html = false;
                    }
                    if full == "text/html" {
                        text = false;
                    }
                }
                if text {
                    lists[0].push(index);
                }
                if html {
                    lists[1].push(index);
                }
                if !text && !html && !media {
                    // Le code de la RFC perd cette partie
                    return false;
                }
                if (!text || !html) && media {
                    lists[2].push(index);
                }
            } else {
                lists[2].push(index);
            }
        }
        if kind == "alternative" && text && html {
            if text_length == lists[0].len() && html_length != lists[1].len() {
                let copied = lists[1][html_length..].to_vec();
                lists[0].extend(copied);
            }
            if html_length == lists[1].len() && text_length != lists[0].len() {
                let copied = lists[0][text_length..].to_vec();
                lists[1].extend(copied);
            }
        }
        true
    }

    fn any_part() -> impl proptest::strategy::Strategy<Value = BodyPart> {
        use proptest::prelude::*;
        let leaf = (
            prop::sample::select(vec![
                "text/plain",
                "text/html",
                "image/png",
                "application/pdf",
                "text/plain;attachment",
                "text/html;inline",
            ]),
            any::<bool>(),
        )
            .prop_map(|(kind, named)| {
                let mut leaf = part(kind, "", vec![]);
                leaf.file_name = named.then(|| "a".to_owned());
                leaf
            });
        leaf.prop_recursive(5, 40, 4, |inner| {
            (
                prop::sample::select(vec![
                    "multipart/mixed",
                    "multipart/alternative",
                    "multipart/related",
                ]),
                prop::collection::vec(inner, 0..4),
            )
                .prop_map(|(kind, children)| part(kind, "", children))
        })
    }

    proptest::proptest! {
        #[test]
        fn decoupe_comme_le_code_de_la_rfc(root in any_part()) {
            let structure = BodyStructure::new(&root).unwrap();
            let mut expected = [vec![], vec![], vec![]];
            let complete =
                reference(&[(0, &root)], "mixed", false, &mut expected, &mut 0, (true, true));
            if complete {
                proptest::prop_assert_eq!(&structure.text, &expected[0]);
                proptest::prop_assert_eq!(&structure.html, &expected[1]);
                proptest::prop_assert_eq!(&structure.attachments, &expected[2]);
            }
            // Aucune partie ne disparaît, même là où le code de la RFC s'arrête
            for (index, node) in structure.nodes.iter().enumerate() {
                let listed = [&structure.text, &structure.html, &structure.attachments]
                    .iter()
                    .any(|list| list.contains(&index));
                proptest::prop_assert_eq!(listed, node.part.media_type != "multipart");
            }
        }
    }

    const MESSAGE: &str = "Content-Type: multipart/mixed; boundary=a\r\n\r\n\
        --a\r\nContent-Type: text/html; charset=utf-8\r\nContent-Transfer-Encoding: base64\r\n\r\n\
        PGI+w6k8L2I+DQo8aSBjbGFzcz0ieCI+\r\n\
        --a\r\nContent-Type: message/rfc822\r\n\r\n\
        Subject: x\r\nX-A: 1\r\n\r\ncorps\r\n\
        --a--\r\n";

    fn arguments(value: Value) -> BodyArguments {
        BodyArguments::read(&mut Fields::from_json(value).unwrap()).unwrap()
    }

    fn property(name: &str, asked: Value, raw: bool) -> Result<Value, ContentNeeded> {
        let message = mime::parse(MESSAGE.as_bytes(), &MimeLimits::default()).unwrap();
        let container = BlobRef::whole(BlobSource::Email(Id::new("7").unwrap()));
        BodyStructure::new(&message.structure)
            .unwrap()
            .property(
                &EmailProperty::parse(name).unwrap(),
                &arguments(asked),
                &container,
                |part| {
                    if raw {
                        RawPart::of(MESSAGE.as_bytes(), part)
                    } else {
                        RawPart::default()
                    }
                },
            )
            .map(Option::unwrap)
    }

    #[test]
    fn ecrit_les_parties() {
        let asked = json!({"bodyProperties": [
            "partId", "blobId", "size", "type", "charset", "header:Content-Type:asText", "subParts"
        ]});
        assert_eq!(
            property("bodyStructure", asked.clone(), true).unwrap(),
            json!({
                "partId": null, "blobId": null, "size": 189, "type": "multipart/mixed",
                "charset": null, "header:Content-Type:asText": "multipart/mixed; boundary=a",
                "subParts": [
                    {
                        "partId": "1", "blobId": "P1_M7", "size": 24, "type": "text/html",
                        "charset": "utf-8",
                        "header:Content-Type:asText": "text/html; charset=utf-8",
                        "subParts": null
                    },
                    {
                        "partId": "2", "blobId": "P2_M7", "size": 27, "type": "message/rfc822",
                        "charset": null, "header:Content-Type:asText": "message/rfc822",
                        "subParts": null
                    }
                ]
            })
        );
        assert_eq!(property("bodyStructure", asked, false), Err(ContentNeeded));
        // L'arbre est rendu si rien n'est demandé, jamais hors de ce qui est demandé
        let tree = property("bodyStructure", json!({}), false).unwrap();
        assert_eq!(tree["subParts"][1]["partId"], "2");
        assert!(tree["subParts"][1].get("subParts").is_none());
        let asked = json!({"bodyProperties": ["type"]});
        assert_eq!(
            property("bodyStructure", asked, false).unwrap(),
            json!({"type": "multipart/mixed"})
        );
        // Sans champ d'en-tête, la structure rangée suffit, taille décodée comprise
        let light = json!({"bodyProperties": ["partId", "name", "cid", "language", "size"]});
        assert_eq!(
            property("attachments", light, false).unwrap(),
            json!([{"partId": "2", "name": null, "cid": null, "language": null, "size": 27}])
        );
        assert_eq!(
            property("htmlBody", json!({"bodyProperties": ["size"]}), false).unwrap(),
            json!([{"size": 24}])
        );
    }

    #[test]
    fn rend_le_texte_demande() {
        assert_eq!(property("bodyValues", json!({}), false).unwrap(), json!({}));
        let full = json!({"1": {
            "value": "<b>é</b>\n<i class=\"x\">", "isEncodingProblem": false, "isTruncated": false
        }});
        for flag in [
            "fetchTextBodyValues",
            "fetchHTMLBodyValues",
            "fetchAllBodyValues",
        ] {
            assert_eq!(
                property("bodyValues", json!({ flag: true }), true).unwrap(),
                full
            );
        }
        // Coupé avant la balise entamée
        let cut = json!({"fetchAllBodyValues": true, "maxBodyValueBytes": 15});
        assert_eq!(
            property("bodyValues", cut, true).unwrap(),
            json!({"1": {
                "value": "<b>é</b>\n", "isEncodingProblem": false, "isTruncated": true
            }})
        );
    }

    #[test]
    fn decode_les_textes_mal_declares() {
        let value = |charset: Option<&str>, encoding: Option<&str>, body: &[u8], max| {
            let mut text = part("text/plain", "", vec![]);
            text.parameters
                .extend(charset.map(|charset| mime::Parameter {
                    name: "charset".into(),
                    value: charset.into(),
                }));
            text.transfer_encoding = encoding.map(str::to_owned);
            let value = body_value(&text, body, max);
            (value.value, value.is_encoding_problem, value.is_truncated)
        };
        let some = |text: &str, problem, cut| (text.to_owned(), problem, cut);
        assert_eq!(
            value(None, None, b"a\r\nb\rc", None),
            some("a\nb\rc", false, false)
        );
        assert_eq!(
            value(None, None, "é".as_bytes(), None),
            some("é", true, false)
        );
        assert_eq!(
            value(Some("iso-8859-1"), None, b"\xe9", None),
            some("é", false, false)
        );
        assert_eq!(
            value(Some("inconnu"), None, b"a", None),
            some("a", true, false)
        );
        assert_eq!(
            value(Some("utf-8"), None, b"a\xff", None),
            some("a\u{fffd}", true, false)
        );
        assert_eq!(
            value(None, Some("x-uu"), b"a", None),
            some("a", true, false)
        );
        assert_eq!(
            value(Some("utf-8"), None, "aé".as_bytes(), Some(2)),
            some("a", false, true)
        );
    }

    #[test]
    fn retrouve_le_contenu_d_une_partie() {
        let content = |raw: &[u8], numbers: &[u16]| {
            let message = mime::parse(raw, &MimeLimits::default()).unwrap();
            let path = numbers.iter().fold(PartPath::default(), |path, number| {
                path.child(*number).unwrap()
            });
            part_content(raw, &message.structure, &path, &MimeLimits::default())
                .map(|content| String::from_utf8(content.into_owned()).unwrap())
        };
        let raw = MESSAGE.as_bytes();
        assert_eq!(content(raw, &[1]).unwrap(), "<b>é</b>\r\n<i class=\"x\">");
        assert_eq!(
            content(raw, &[2]).unwrap(),
            "Subject: x\r\nX-A: 1\r\n\r\ncorps"
        );
        assert_eq!(content(raw, &[2, 1]).unwrap(), "corps");
        assert_eq!(content(raw, &[2, 2]), None);
        assert_eq!(content(raw, &[3]), None);
        assert_eq!(content(raw, &[1, 1]), None);
        // Message joint encodé : décodé puis relu
        use base64::prelude::{Engine, BASE64_STANDARD};
        let wrapped = format!(
            "Content-Type: message/rfc822\r\nContent-Transfer-Encoding: base64\r\n\r\n{}\r\n",
            BASE64_STANDARD.encode(MESSAGE)
        );
        assert_eq!(content(wrapped.as_bytes(), &[1]).unwrap(), MESSAGE);
        assert_eq!(content(wrapped.as_bytes(), &[1, 2, 1]).unwrap(), "corps");
        assert_eq!(content(wrapped.as_bytes(), &[1, 4]), None);
    }
}
