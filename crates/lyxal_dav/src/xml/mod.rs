// SPDX-License-Identifier: AGPL-3.0-only

//! Lecture et écriture bornées du XML de WebDAV, CalDAV et CardDAV (XML 1.0, Namespaces in XML).
//!
//! [`XmlReader`] refuse tout ce qui irait chercher ou multiplier du contenu : `DOCTYPE`,
//! déclarations et entités autres que les cinq de la norme. Rien n'est lu hors du document. La
//! grammaire des requêtes appartient au socle WebDAV (lot 15) : ici, seulement des éléments, des
//! attributs et du texte.
//!
//! [`XmlValue`] garde une propriété que le serveur ne connaît pas ; elle se range en texte par
//! [`XmlWriter::fragment`] et se relit par [`XmlReader::read_value`].

mod error;
mod names;
mod read;
mod value;
mod write;

pub use error::{XmlError, XmlErrorKind, XmlLimit};
pub use names::{XmlName, XmlNamespace};
pub use read::{XmlEvent, XmlLimits, XmlReader};
pub use value::{XmlAttribute, XmlNode, XmlStart, XmlValue};
pub use write::XmlWriter;
