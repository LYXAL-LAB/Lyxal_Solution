// SPDX-License-Identifier: AGPL-3.0-only
//
// Modèle : Stalwart 1.1.1 (commit 3adead9), crates/dav-proto/src/parser/value.rs (valeur d'une
// propriété inconnue, langue héritée). Réécrit pour Lyxal en arbre.

//! Élément conservé avec son contenu : valeur d'une propriété que le serveur ne connaît pas.

use super::names::{XmlName, XmlNamespace};
use std::{borrow::Cow, fmt};

/// Attribut. `Debug` n'écrit pas sa valeur.
#[derive(Clone, PartialEq, Eq)]
pub struct XmlAttribute {
    /// Nom ; sans préfixe, il n'a pas d'espace.
    pub name: XmlName,
    /// Valeur, sans échappement.
    pub value: String,
}

impl fmt::Debug for XmlAttribute {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}={} octets", self.name, self.value.len())
    }
}

/// Début d'un élément : nom et attributs, sans les déclarations d'espaces de noms.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct XmlStart {
    /// Nom.
    pub name: XmlName,
    /// Attributs, dans l'ordre du document.
    pub attributes: Vec<XmlAttribute>,
}

impl XmlStart {
    /// Valeur d'un attribut.
    pub fn attribute(&self, namespace: &XmlNamespace, local: &str) -> Option<&str> {
        self.attributes
            .iter()
            .find(|attribute| attribute.name.is(namespace, local))
            .map(|attribute| attribute.value.as_str())
    }
}

/// Élément et tout son contenu. Les préfixes, les commentaires et les instructions de traitement
/// du document ne sont pas gardés. `Debug` n'écrit aucun texte.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct XmlValue {
    /// Nom et attributs. `xml:lang` y est, même hérité d'un parent (RFC 4918 §4.3).
    pub start: XmlStart,
    /// Contenu, dans l'ordre.
    pub children: Vec<XmlNode>,
}

/// Contenu d'un élément.
#[derive(Clone, PartialEq, Eq)]
pub enum XmlNode {
    /// Élément.
    Element(XmlValue),
    /// Texte, espaces compris.
    Text(String),
}

impl fmt::Debug for XmlNode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Element(value) => value.fmt(f),
            Self::Text(text) => write!(f, "Text({} octets)", text.len()),
        }
    }
}

impl XmlValue {
    /// Texte de l'élément, sans celui de ses enfants, espaces compris.
    pub fn text(&self) -> Cow<'_, str> {
        let mut texts = self.children.iter().filter_map(|child| match child {
            XmlNode::Text(text) => Some(text.as_str()),
            XmlNode::Element(_) => None,
        });
        let first = Cow::Borrowed(texts.next().unwrap_or_default());
        texts.fold(first, |all, text| all + text)
    }

    /// Langue du texte (`xml:lang`), si elle est connue.
    pub fn language(&self) -> Option<&str> {
        self.start
            .attribute(&XmlNamespace::Xml, "lang")
            .filter(|language| !language.is_empty())
    }
}
