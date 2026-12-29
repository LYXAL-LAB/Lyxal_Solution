// SPDX-License-Identifier: AGPL-3.0-only
//
// Modèle : Stalwart 1.1.1 (commit 3adead9), crates/dav-proto/src/parser/{tokenizer,mod}.rs
// (découpage par quick-xml, noms résolus par espace, texte et CDATA réunis). Réécrit pour Lyxal :
// bornes, refus des entités et du DOCTYPE, fin de document exigée, espaces de noms résolus ici.

//! Lecture bornée d'un document venu d'Internet.

use super::{
    error::{XmlError, XmlErrorKind, XmlLimit},
    names::{is_allowed, is_local_name, XmlName, XmlNamespace},
    value::{XmlAttribute, XmlNode, XmlStart, XmlValue},
};
use quick_xml::{
    escape::EscapeError,
    events::{attributes::Attributes, BytesDecl, BytesRef, BytesStart, Event},
    reader::Reader,
    XmlVersion,
};
use std::borrow::Cow;

const MAX_LANGUAGE_BYTES: usize = 100;
const MAX_NAMESPACE_BYTES: usize = 1024;

/// Bornes d'une lecture, appliquées pendant qu'elle se fait.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct XmlLimits {
    /// Taille du document, en octets.
    pub max_input_bytes: usize,
    /// Imbrication des éléments.
    pub max_depth: usize,
    /// Nombre d'éléments.
    pub max_elements: usize,
    /// Attributs d'un élément, déclarations d'espaces de noms comprises.
    pub max_attributes: usize,
    /// Attributs de tout le document, sans ces déclarations : c'est cette borne, avec
    /// `max_elements`, qui tient la mémoire d'un arbre.
    pub max_total_attributes: usize,
    /// Espaces de noms déclarés à la fois, tous parents compris.
    pub max_namespaces: usize,
    /// Texte d'un élément, sans celui de ses enfants, en octets.
    pub max_text_bytes: usize,
}

impl Default for XmlLimits {
    fn default() -> Self {
        Self {
            max_input_bytes: 1024 * 1024,
            max_depth: 32,
            max_elements: 20_000,
            max_attributes: 64,
            max_total_attributes: 50_000,
            max_namespaces: 64,
            max_text_bytes: 256 * 1024,
        }
    }
}

/// Ce que rend le lecteur.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum XmlEvent<'x> {
    /// Début d'un élément. `<a/>` donne un début, puis une fin.
    Start(XmlStart),
    /// Texte entre deux balises, en un seul morceau, sans échappement, espaces compris.
    Text(Cow<'x, str>),
    /// Fin de l'élément ouvert en dernier.
    End,
}

/// Lecteur d'un document. Après une erreur, il rend toujours la même.
pub struct XmlReader<'x> {
    text: &'x str,
    xml: Reader<&'x [u8]>,
    limits: XmlLimits,
    open: Vec<Open>,
    bindings: Vec<Binding>,
    elements: usize,
    attributes: usize,
    /// Événement lu après un texte, à traiter au prochain appel.
    pending: Option<Event<'x>>,
    failed: Option<XmlError>,
}

/// Élément ouvert.
struct Open {
    /// Nombre d'espaces déclarés avant lui.
    bindings: usize,
    /// Texte déjà lu.
    text_bytes: usize,
    /// `xml:lang` en vigueur.
    language: Option<String>,
}

/// Préfixe (vide : espace par défaut) et son espace.
struct Binding {
    prefix: String,
    namespace: XmlNamespace,
}

impl<'x> XmlReader<'x> {
    /// Contrôle la taille, l'encodage et les caractères du document entier.
    pub fn new(input: &'x [u8], limits: XmlLimits) -> Result<Self, XmlError> {
        let refuse = |kind, before: &[u8]| XmlError {
            kind,
            line: line_after(before),
        };
        if input.len() > limits.max_input_bytes {
            let kind = XmlErrorKind::TooLarge(XmlLimit::InputBytes);
            return Err(refuse(kind, &[]));
        }
        let text = std::str::from_utf8(input).map_err(|error| {
            let before = input.get(..error.valid_up_to()).unwrap_or_default();
            refuse(XmlErrorKind::Encoding, before)
        })?;
        let text = text.strip_prefix('\u{feff}').unwrap_or(text);
        // `quick-xml` en retirerait une seconde sans rien dire.
        if text.starts_with('\u{feff}') {
            return Err(refuse(XmlErrorKind::Malformed, &[]));
        }
        if let Some((position, _)) = text.char_indices().find(|(_, c)| !is_allowed(*c)) {
            let before = text.as_bytes().get(..position).unwrap_or_default();
            return Err(refuse(XmlErrorKind::ForbiddenCharacter, before));
        }
        let mut xml = Reader::from_reader(text.as_bytes());
        xml.config_mut().expand_empty_elements = true;
        xml.config_mut().check_comments = true;
        Ok(Self {
            text,
            xml,
            limits,
            open: Vec::new(),
            bindings: Vec::new(),
            elements: 0,
            attributes: 0,
            pending: None,
            failed: None,
        })
    }

    /// Événement suivant ; `None` après la fin de l'élément racine et du document.
    #[allow(
        clippy::should_implement_trait,
        reason = "un `Result<Option<…>>`, qui s'arrête à la première erreur avec `?`"
    )]
    pub fn next(&mut self) -> Result<Option<XmlEvent<'x>>, XmlError> {
        if let Some(error) = self.failed {
            return Err(error);
        }
        self.read().map_err(|kind| {
            let error = XmlError {
                kind,
                line: self.line(),
            };
            self.failed = Some(error);
            error
        })
    }

    /// Ligne atteinte, comptée depuis 1 ; recalculée depuis le début du document.
    pub(crate) fn line(&self) -> u32 {
        let position = usize::try_from(self.xml.buffer_position()).unwrap_or(usize::MAX);
        let before = self.text.as_bytes().get(..position);
        line_after(before.unwrap_or(self.text.as_bytes()))
    }

    /// Passe le reste de l'élément ouvert en dernier, fin comprise. Son contenu est contrôlé comme
    /// le reste.
    pub fn skip_element(&mut self) -> Result<(), XmlError> {
        let depth = self.open.len();
        while self.open.len() >= depth && self.next()?.is_some() {}
        Ok(())
    }

    /// Garde l'élément dont `start` est le début, le dernier rendu : son contenu est lu, fin
    /// comprise.
    pub fn read_value(&mut self, mut start: XmlStart) -> Result<XmlValue, XmlError> {
        let language = self.open.last().and_then(|open| open.language.as_ref());
        let declared = start.attribute(&XmlNamespace::Xml, "lang").is_some();
        if let Some(language) = language.filter(|_| !declared) {
            start.attributes.push(XmlAttribute {
                name: XmlName::new(XmlNamespace::Xml, "lang"),
                value: language.clone(),
            });
        }
        let mut value = XmlValue {
            start,
            children: Vec::new(),
        };
        let mut parents: Vec<XmlValue> = Vec::new();
        while let Some(event) = self.next()? {
            match event {
                XmlEvent::Start(start) => {
                    let child = XmlValue {
                        start,
                        children: Vec::new(),
                    };
                    parents.push(std::mem::replace(&mut value, child));
                }
                XmlEvent::Text(text) => value.children.push(XmlNode::Text(text.into_owned())),
                XmlEvent::End => {
                    // Une liste réserve quatre places dès la première : beaucoup, multiplié par
                    // vingt mille éléments.
                    value.children.shrink_to_fit();
                    let Some(parent) = parents.pop() else {
                        break;
                    };
                    let child = std::mem::replace(&mut value, parent);
                    value.children.push(XmlNode::Element(child));
                }
            }
        }
        Ok(value)
    }

    fn read(&mut self) -> Result<Option<XmlEvent<'x>>, XmlErrorKind> {
        let mut text: Option<Cow<'x, str>> = None;
        loop {
            let event = match self.pending.take() {
                Some(event) => event,
                None => self.xml.read_event().map_err(|_| XmlErrorKind::Malformed)?,
            };
            let piece = match event {
                // Interdit dans un texte (XML 1.0 §2.4).
                Event::Text(piece) if piece.contains("]]>") => return Err(XmlErrorKind::Malformed),
                Event::Text(piece) => piece.xml_content(XmlVersion::Implicit1_0),
                Event::CData(piece) if !self.open.is_empty() => {
                    piece.xml_content(XmlVersion::Implicit1_0)
                }
                Event::GeneralRef(reference) if !self.open.is_empty() => resolve(&reference)?,
                Event::Comment(_) => continue,
                Event::PI(instruction) => {
                    let target = instruction.target();
                    if !is_local_name(target) || target.eq_ignore_ascii_case("xml") {
                        return Err(XmlErrorKind::Malformed);
                    }
                    continue;
                }
                Event::DocType(_) => return Err(XmlErrorKind::DocumentType),
                Event::Decl(declaration) => {
                    self.check_declaration(&declaration)?;
                    continue;
                }
                Event::CData(_) | Event::GeneralRef(_) => return Err(XmlErrorKind::Malformed),
                event @ (Event::Start(_) | Event::Empty(_) | Event::End(_) | Event::Eof) => {
                    if let Some(text) = text.filter(|text| !text.is_empty()) {
                        self.pending = Some(event);
                        return Ok(Some(XmlEvent::Text(text)));
                    }
                    return match event {
                        Event::Start(tag) | Event::Empty(tag) => self.start(&tag).map(Some),
                        Event::End(_) => {
                            let open = self.open.pop().ok_or(XmlErrorKind::Malformed)?;
                            self.bindings.truncate(open.bindings);
                            Ok(Some(XmlEvent::End))
                        }
                        _ if self.open.is_empty() && self.elements > 0 => Ok(None),
                        _ => Err(XmlErrorKind::Malformed),
                    };
                }
            };
            let Some(open) = self.open.last_mut() else {
                // Hors de la racine, seuls des espaces sont permis.
                if piece.bytes().all(|byte| byte.is_ascii_whitespace()) {
                    continue;
                }
                return Err(XmlErrorKind::Malformed);
            };
            open.text_bytes += piece.len();
            if open.text_bytes > self.limits.max_text_bytes {
                return Err(XmlErrorKind::TooLarge(XmlLimit::TextBytes));
            }
            text = Some(match text {
                Some(text) => text + piece,
                None => piece,
            });
        }
    }

    /// Permise en tête seulement ; l'encodage annoncé est celui du document.
    fn check_declaration(&self, declaration: &BytesDecl<'_>) -> Result<(), XmlErrorKind> {
        if !self.text.starts_with("<?xml")
            || self.xml.buffer_position() != declaration_end(self.text)
        {
            return Err(XmlErrorKind::Malformed);
        }
        if !is_spaced(declaration) {
            return Err(XmlErrorKind::Malformed);
        }
        // Dans cet ordre, le premier obligatoire (production `XMLDecl`).
        let mut expected = ["version", "encoding", "standalone"].into_iter();
        for (index, attribute) in Attributes::new(declaration, "xml".len()).enumerate() {
            let attribute = attribute.map_err(|_| XmlErrorKind::Malformed)?;
            let name = attribute.key.into_inner();
            let value = &*attribute.value;
            if !expected.any(|known| known == name) || (index == 0 && name != "version") {
                return Err(XmlErrorKind::Malformed);
            }
            match name {
                "encoding"
                    if !value.eq_ignore_ascii_case("UTF-8")
                        && !value.eq_ignore_ascii_case("US-ASCII") =>
                {
                    return Err(XmlErrorKind::Encoding)
                }
                "encoding" => {}
                "standalone" if matches!(value, "yes" | "no") => {}
                "version" if is_version(value) => {}
                _ => return Err(XmlErrorKind::Malformed),
            }
        }
        Ok(())
    }

    fn start(&mut self, tag: &BytesStart<'_>) -> Result<XmlEvent<'x>, XmlErrorKind> {
        if self.open.is_empty() && self.elements > 0 {
            return Err(XmlErrorKind::Malformed);
        }
        self.elements += 1;
        if self.elements > self.limits.max_elements {
            return Err(XmlErrorKind::TooLarge(XmlLimit::Elements));
        }
        if self.open.len() >= self.limits.max_depth {
            return Err(XmlErrorKind::TooLarge(XmlLimit::Depth));
        }
        if !is_spaced(tag.attributes_raw()) {
            return Err(XmlErrorKind::Malformed);
        }
        let bindings = self.bindings.len();
        // Les déclarations d'un élément valent pour son nom et tous ses attributs : lues d'abord.
        let mut raw: Vec<(String, String)> = Vec::new();
        // Doublons contrôlés ici, sur les noms résolus et dans la borne.
        for attribute in tag.attributes().with_checks(false) {
            let attribute = attribute.map_err(|_| XmlErrorKind::Malformed)?;
            if raw.len() + self.bindings.len() - bindings >= self.limits.max_attributes {
                return Err(XmlErrorKind::TooLarge(XmlLimit::Attributes));
            }
            if attribute.value.contains('<') {
                return Err(XmlErrorKind::Malformed);
            }
            let value = attribute
                .normalized_value(XmlVersion::Implicit1_0)
                .map_err(|error| match error {
                    quick_xml::Error::Escape(EscapeError::UnrecognizedEntity(..)) => {
                        XmlErrorKind::Entity
                    }
                    _ => XmlErrorKind::Malformed,
                })?;
            if !value.chars().all(is_allowed) {
                return Err(XmlErrorKind::ForbiddenCharacter);
            }
            let name: &str = attribute.key.into_inner();
            match name.split_once(':') {
                None if name == "xmlns" => self.bind("", &value, bindings)?,
                Some(("xmlns", prefix)) if !prefix.is_empty() => {
                    self.bind(prefix, &value, bindings)?
                }
                _ => {
                    self.attributes += 1;
                    if self.attributes > self.limits.max_total_attributes {
                        return Err(XmlErrorKind::TooLarge(XmlLimit::Attributes));
                    }
                    raw.push((name.to_string(), value.into_owned()));
                }
            }
        }
        let tag_name = tag.name();
        let name = self.resolve_name(tag_name.into_inner(), true)?;
        let mut attributes: Vec<XmlAttribute> = Vec::with_capacity(raw.len());
        for (name, value) in raw {
            let name = self.resolve_name(&name, false)?;
            if attributes
                .iter()
                .any(|other| other.name.is(name.namespace(), name.local()))
            {
                return Err(XmlErrorKind::DuplicateAttribute);
            }
            attributes.push(XmlAttribute { name, value });
        }
        let start = XmlStart { name, attributes };
        let language = match start.attribute(&XmlNamespace::Xml, "lang") {
            Some(language) => Some(language.to_string()),
            None => self.open.last().and_then(|parent| parent.language.clone()),
        };
        if language
            .as_ref()
            .is_some_and(|text| text.len() > MAX_LANGUAGE_BYTES)
        {
            return Err(XmlErrorKind::TooLarge(XmlLimit::LabelBytes));
        }
        self.open.push(Open {
            bindings,
            text_bytes: 0,
            // Vide : la langue du parent ne vaut plus (XML 1.0 §2.12).
            language: language.filter(|language| !language.is_empty()),
        });
        Ok(XmlEvent::Start(start))
    }

    /// Déclare un espace de noms ; `own` est le début de ceux de l'élément.
    fn bind(&mut self, prefix: &str, uri: &str, own: usize) -> Result<(), XmlErrorKind> {
        if uri.len() > MAX_NAMESPACE_BYTES {
            return Err(XmlErrorKind::TooLarge(XmlLimit::LabelBytes));
        }
        let namespace = XmlNamespace::from_uri(uri);
        // `xml` ne désigne que son espace, qu'aucun autre préfixe ne désigne ; `xmlns`, jamais.
        let valid = match prefix {
            "xml" => namespace == XmlNamespace::Xml,
            "xmlns" => false,
            _ if namespace == XmlNamespace::Xml || uri == "http://www.w3.org/2000/xmlns/" => false,
            "" => true,
            _ => is_local_name(prefix) && namespace != XmlNamespace::None,
        };
        if !valid {
            return Err(XmlErrorKind::Prefix);
        }
        let mut declared = self.bindings.iter().skip(own);
        if declared.any(|binding| binding.prefix == prefix) {
            return Err(XmlErrorKind::DuplicateAttribute);
        }
        if self.bindings.len() >= self.limits.max_namespaces {
            return Err(XmlErrorKind::TooLarge(XmlLimit::Namespaces));
        }
        self.bindings.push(Binding {
            prefix: prefix.to_string(),
            namespace,
        });
        Ok(())
    }

    /// L'espace par défaut vaut pour les éléments, jamais pour les attributs.
    fn resolve_name(&self, name: &str, element: bool) -> Result<XmlName, XmlErrorKind> {
        let (prefix, local) = name.split_once(':').unwrap_or(("", name));
        if !is_local_name(local) || (prefix.is_empty() && local.len() != name.len()) {
            return Err(XmlErrorKind::Malformed);
        }
        let bound = || {
            let mut inner_first = self.bindings.iter().rev();
            let binding = inner_first.find(|binding| binding.prefix == prefix)?;
            Some(binding.namespace.clone())
        };
        let namespace = match prefix {
            "" if !element => XmlNamespace::None,
            "" => bound().unwrap_or(XmlNamespace::None),
            "xml" => XmlNamespace::Xml,
            _ => bound().ok_or(XmlErrorKind::Prefix)?,
        };
        Ok(XmlName::new(namespace, local.to_string()))
    }
}

/// Position qui suit la déclaration placée en tête.
fn declaration_end(text: &str) -> u64 {
    let end = text.find("?>").map_or(0, |position| position + 2);
    u64::try_from(end).unwrap_or(0)
}

/// Version 1.x, lue comme 1.0 (XML 1.0 §2.8).
fn is_version(version: &str) -> bool {
    version
        .strip_prefix("1.")
        .is_some_and(|minor| !minor.is_empty() && minor.bytes().all(|byte| byte.is_ascii_digit()))
}

/// Un espace suit chaque valeur d'attribut, sauf la dernière ; `quick-xml` ne l'exige pas.
fn is_spaced(attributes: &str) -> bool {
    let mut quote = None;
    let mut closed = false;
    for byte in attributes.bytes() {
        if closed && !byte.is_ascii_whitespace() {
            return false;
        }
        closed = quote == Some(byte);
        match quote {
            None if matches!(byte, b'"' | b'\'') => quote = Some(byte),
            _ if closed => quote = None,
            _ => {}
        }
    }
    true
}

/// Texte d'une entité de la norme ou d'une référence de caractère.
fn resolve<'x>(reference: &BytesRef<'x>) -> Result<Cow<'x, str>, XmlErrorKind> {
    let known = match &**reference {
        "lt" => "<",
        "gt" => ">",
        "amp" => "&",
        "apos" => "'",
        "quot" => "\"",
        _ => {
            return match reference.resolve_char_ref() {
                Ok(Some(c)) if is_allowed(c) => Ok(Cow::Owned(c.to_string())),
                Ok(Some(_)) | Err(_) => Err(XmlErrorKind::ForbiddenCharacter),
                Ok(None) => Err(XmlErrorKind::Entity),
            }
        }
    };
    Ok(Cow::Borrowed(known))
}

/// Ligne où finit ce texte, comptée depuis 1.
fn line_after(before: &[u8]) -> u32 {
    let lines = memchr::memchr_iter(b'\n', before).count();
    u32::try_from(lines + 1).unwrap_or(u32::MAX)
}
