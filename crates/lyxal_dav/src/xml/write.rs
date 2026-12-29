// SPDX-License-Identifier: AGPL-3.0-only

//! Écriture d'un document ou d'un fragment (écrit pour Lyxal).

use super::{
    names::{is_allowed, is_local_name, XmlName, XmlNamespace},
    value::{XmlAttribute, XmlNode, XmlValue},
};
use std::fmt;

/// Écrivain. Un nom invalide, un attribut répété, un élément fermé en trop ou laissé ouvert, un texte hors d'un élément
/// donnent [`fmt::Error`], comme un échec de la sortie.
///
/// Les caractères interdits en XML 1.0 sont retirés des textes : un seul rendrait toute la réponse
/// illisible. `CR` s'écrit `&#13;`, pour que le texte d'un agenda garde ses fins de ligne.
pub struct XmlWriter<W> {
    out: W,
    open: Vec<Frame>,
    /// Espaces à déclarer sur la racine.
    root: Vec<XmlNamespace>,
    /// La dernière balise ouverte attend son `>`.
    pending: bool,
    /// La racine est fermée.
    done: bool,
}

/// Élément ouvert.
struct Frame {
    tag: String,
    /// Espace par défaut.
    default: XmlNamespace,
    /// Espaces dont le préfixe est déclaré, parents compris.
    declared: Vec<XmlNamespace>,
}

impl<W: fmt::Write> XmlWriter<W> {
    /// Document : déclaration XML, puis une racine qui déclare ces espaces de noms.
    pub fn document(mut out: W, namespaces: &[XmlNamespace]) -> Result<Self, fmt::Error> {
        out.write_str("<?xml version=\"1.0\" encoding=\"utf-8\"?>\n")?;
        let mut writer = Self::fragment(out);
        writer.root = namespaces.to_vec();
        Ok(writer)
    }

    /// Fragment, lisible seul : aucun en-tête, espaces déclarés là où ils servent.
    pub fn fragment(out: W) -> Self {
        Self {
            out,
            open: Vec::new(),
            root: Vec::new(),
            pending: false,
            done: false,
        }
    }

    /// Ouvre un élément.
    pub fn start(&mut self, name: &XmlName, attributes: &[XmlAttribute]) -> fmt::Result {
        if self.done || !is_local_name(name.local()) {
            return Err(fmt::Error);
        }
        self.close_tag()?;
        let (mut default, mut declared) = match self.open.last() {
            Some(parent) => (parent.default.clone(), parent.declared.clone()),
            None => (XmlNamespace::None, Vec::new()),
        };
        let mut new: Vec<XmlNamespace> = std::mem::take(&mut self.root);
        let namespace = name.namespace();
        let tag = match namespace.prefix() {
            Some(prefix) => {
                new.push(namespace.clone());
                format!("{prefix}:{}", name.local())
            }
            None => name.local().to_string(),
        };
        self.out.write_char('<')?;
        self.out.write_str(&tag)?;
        if namespace.prefix().is_none() && default != *namespace {
            default = namespace.clone();
            self.attribute("xmlns", namespace.uri())?;
        }
        new.extend(
            attributes
                .iter()
                .map(|other| other.name.namespace().clone()),
        );
        for namespace in new {
            if namespace == XmlNamespace::Xml || declared.contains(&namespace) {
                continue;
            }
            if let Some(prefix) = namespace.prefix() {
                self.attribute(&format!("xmlns:{prefix}"), namespace.uri())?;
                declared.push(namespace);
            }
        }
        // Un attribut d'un espace inconnu a besoin d'un préfixe : déclaré sur son élément.
        let mut unknown: Vec<&XmlNamespace> = Vec::new();
        for (index, XmlAttribute { name, value }) in attributes.iter().enumerate() {
            let mut before = attributes.iter().take(index);
            let repeated = before.any(|other| other.name == *name);
            let reserved = name.is(&XmlNamespace::None, "xmlns");
            if repeated || reserved || !is_local_name(name.local()) {
                return Err(fmt::Error);
            }
            let namespace = name.namespace();
            let prefix = match (namespace, namespace.prefix()) {
                (XmlNamespace::None, _) => {
                    self.attribute(name.local(), value)?;
                    continue;
                }
                (_, Some(prefix)) => prefix.to_string(),
                (_, None) => match unknown.iter().position(|other| *other == namespace) {
                    Some(index) => format!("n{index}"),
                    None => {
                        let prefix = format!("n{}", unknown.len());
                        self.attribute(&format!("xmlns:{prefix}"), namespace.uri())?;
                        unknown.push(namespace);
                        prefix
                    }
                },
            };
            self.attribute(&format!("{prefix}:{}", name.local()), value)?;
        }
        self.pending = true;
        self.open.push(Frame {
            tag,
            default,
            declared,
        });
        Ok(())
    }

    /// Ajoute du texte à l'élément ouvert en dernier.
    pub fn text(&mut self, text: &str) -> fmt::Result {
        if self.open.is_empty() {
            return Err(fmt::Error);
        }
        if !text.is_empty() {
            self.close_tag()?;
        }
        escape(&mut self.out, text, false)
    }

    /// Ferme l'élément ouvert en dernier.
    pub fn end(&mut self) -> fmt::Result {
        let frame = self.open.pop().ok_or(fmt::Error)?;
        self.done = self.open.is_empty();
        if std::mem::take(&mut self.pending) {
            return self.out.write_str("/>");
        }
        self.out.write_str("</")?;
        self.out.write_str(&frame.tag)?;
        self.out.write_char('>')
    }

    /// Écrit un élément conservé, avec tout son contenu.
    pub fn value(&mut self, value: &XmlValue) -> fmt::Result {
        self.start(&value.start.name, &value.start.attributes)?;
        for child in &value.children {
            match child {
                XmlNode::Element(child) => self.value(child)?,
                XmlNode::Text(text) => self.text(text)?,
            }
        }
        self.end()
    }

    /// Rend la sortie, quand la racine est fermée.
    pub fn finish(self) -> Result<W, fmt::Error> {
        if self.done {
            Ok(self.out)
        } else {
            Err(fmt::Error)
        }
    }

    /// Éléments ouverts.
    pub(crate) fn depth(&self) -> usize {
        self.open.len()
    }

    /// Sortie, pour en retirer ce qui est déjà écrit.
    pub(crate) fn output(&mut self) -> &mut W {
        &mut self.out
    }

    fn close_tag(&mut self) -> fmt::Result {
        if std::mem::take(&mut self.pending) {
            self.out.write_char('>')?;
        }
        Ok(())
    }

    fn attribute(&mut self, name: &str, value: &str) -> fmt::Result {
        self.out.write_char(' ')?;
        self.out.write_str(name)?;
        self.out.write_str("=\"")?;
        escape(&mut self.out, value, true)?;
        self.out.write_char('"')
    }
}

/// Écrit un texte par morceaux, entre les caractères à remplacer ou à retirer.
fn escape(out: &mut impl fmt::Write, text: &str, attribute: bool) -> fmt::Result {
    let mut start = 0;
    for (position, c) in text.char_indices() {
        let replacement = match c {
            '&' => "&amp;",
            '<' => "&lt;",
            '>' => "&gt;",
            '\r' => "&#13;",
            '"' if attribute => "&quot;",
            // Un lecteur change en espaces ceux d'un attribut.
            '\n' if attribute => "&#10;",
            '\t' if attribute => "&#9;",
            c if is_allowed(c) => continue,
            _ => "",
        };
        out.write_str(text.get(start..position).unwrap_or_default())?;
        out.write_str(replacement)?;
        start = position + c.len_utf8();
    }
    out.write_str(text.get(start..).unwrap_or_default())
}
