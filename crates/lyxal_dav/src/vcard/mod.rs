// SPDX-License-Identifier: AGPL-3.0-only

//! vCard 2.1, 3.0 (RFC 2426) et 4.0 (RFC 6350).
//!
//! [`parse_vcards`] lit un texte dans des bornes et rend des [`Vcard`] ; chacune garde son texte
//! reçu. [`Vcard::render`] la donne dans la version que l'appareil demande : le texte reçu si
//! c'est la sienne, sinon une conversion, jamais rangée. [`Vcard::apply`] modifie des lignes sans
//! toucher aux autres ; [`write_vcard`] n'écrit que des cartes créées par le serveur.

mod convert;
mod date;
mod encoding;
mod file;
mod media;
mod model;
mod names;
mod parse;
mod projection;
mod value;
mod write;

pub(crate) use convert::{downgrade, Surroundings, ANNIVERSARY_LABEL};
pub(crate) use date::{basic_offset, PartialDate};
pub(crate) use names::{Dialect, Shape, ValueType};
pub(crate) use value::is_uri;

pub use file::CardFile;
pub use model::{Entry, Vcard, VcardVersion};
pub use names::Property;
pub use parse::{parse_vcards, parse_vcards_import};
pub use projection::{CardKind, ContactProjection, MemberRef};
pub use value::{Binary, Value};
pub use write::write_vcard;
