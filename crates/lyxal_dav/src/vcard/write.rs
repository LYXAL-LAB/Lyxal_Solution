// SPDX-License-Identifier: AGPL-3.0-only

//! Écriture d'une carte créée par le serveur, en 3.0 ou en 4.0 (écrit pour Lyxal). Une carte reçue
//! n'est jamais réécrite : elle se modifie par [`crate::text::Edit`].

use super::{
    media,
    model::{Entry, VcardVersion},
    names::{Dialect, Property, Shape, ValueType},
    parse::caret,
    value::{Binary, Value},
};
use crate::{
    text::{push_line, ContentLine, Param},
    DavFormatError, Limits,
};

impl Entry {
    /// Ligne de contenu dans cette version, pour une édition ou une carte neuve. `VALUE`,
    /// `ENCODING` et le type d'un fichier sont ajoutés quand la version les demande. Refusée si la
    /// valeur ne peut pas s'écrire : caractère de contrôle, liste là où la propriété n'en a pas.
    pub fn to_line(&self, version: VcardVersion) -> Result<ContentLine, DavFormatError> {
        let dialect = version.dialect();
        let shape = self.name.shape(dialect);
        let compatible = match &self.value {
            _ if self.name.is_extension() => true,
            Value::List(_) => shape == Shape::List,
            Value::Fields(fields) => match shape {
                Shape::FieldsOfLists => true,
                Shape::Fields => fields.iter().all(|items| items.len() == 1),
                Shape::Single | Shape::List => false,
            },
            _ => true,
        };
        if !compatible {
            return Err(DavFormatError::Unwritable);
        }
        let mut params = self.params.clone();
        let kind = match &self.value {
            Value::Text(_) | Value::List(_) | Value::Fields(_) => Some(ValueType::Text),
            Value::Uri(_) => Some(ValueType::Uri),
            Value::Raw(_) => None,
            Value::Binary(binary) => {
                params.retain(|param| !is_media_param(param));
                binary_params(&self.name, binary, dialect, &mut params);
                None
            }
        };
        if !params.iter().any(|param| param.is("VALUE")) {
            let kind = kind.and_then(|kind| declared_type(&self.name, kind, dialect));
            params.extend(kind.map(value_param));
        }
        let name = self.name.as_str();
        let line = ContentLine::compose(name, &params, &self.value.write(dialect), caret(dialect))?;
        match &self.group {
            Some(group) => line.in_group(group),
            None => Ok(line),
        }
    }
}

/// Paramètre que l'écriture d'un fichier calcule elle-même.
pub(super) fn is_media_param(param: &Param) -> bool {
    ["ENCODING", "VALUE", "MEDIATYPE"]
        .iter()
        .any(|name| param.is(name))
}

/// Paramètres d'un fichier inclus : `ENCODING=b;TYPE=JPEG` en 3.0, aucun en 4.0, où `data:` dit
/// tout.
pub(super) fn binary_params(
    name: &Property,
    binary: &Binary,
    dialect: Dialect,
    params: &mut Vec<Param>,
) {
    if dialect == Dialect::V4 {
        params.extend(declared_type(name, ValueType::Uri, dialect).map(value_param));
        return;
    }
    params.push(Param::new("ENCODING", "b"));
    if let Some(media_type) = binary.media_type() {
        params.push(Param::new("TYPE", media::to_token(name, media_type)));
    }
}

/// `VALUE` à écrire pour une valeur de ce type ; `None` quand la propriété l'a déjà par défaut.
pub(super) fn declared_type(
    name: &Property,
    kind: ValueType,
    dialect: Dialect,
) -> Option<ValueType> {
    let default = name.default_type(dialect);
    let is_text = |kind| {
        matches!(
            kind,
            ValueType::Text | ValueType::PhoneNumber | ValueType::LanguageTag
        )
    };
    let same = kind == default
        || (is_text(kind) && is_text(default))
        // L'`UID` de la 3.0 est un texte, même quand ce texte est une adresse (RFC 2426 §3.6.7).
        || (*name == Property::Uid && dialect != Dialect::V4);
    (!same).then_some(kind)
}

pub(super) fn value_param(kind: ValueType) -> Param {
    Param::new("VALUE", kind.as_str().to_ascii_lowercase())
}

/// Écrit une carte : `CRLF`, lignes repliées à 75 octets, `VERSION` en tête. `entries` porte au
/// moins `FN`, et `N` en 3.0 ; jamais `VERSION`.
pub fn write_vcard(
    version: VcardVersion,
    entries: &[Entry],
    limits: &Limits,
) -> Result<String, DavFormatError> {
    let has = |name: &Property| entries.iter().any(|entry| entry.name == *name);
    let complete = has(&Property::Fn) && (version == VcardVersion::V4 || has(&Property::N));
    if !complete || has(&Property::Version) {
        return Err(DavFormatError::Unwritable);
    }
    let caret = caret(version.dialect());
    let mut out = String::new();
    let fixed = |out: &mut String, name, value| {
        push_line(out, &ContentLine::compose(name, &[], value, caret)?, limits)
    };
    fixed(&mut out, "BEGIN", "VCARD")?;
    fixed(&mut out, "VERSION", version.as_str())?;
    for entry in entries {
        push_line(&mut out, &entry.to_line(version)?, limits)?;
    }
    fixed(&mut out, "END", "VCARD")?;
    Ok(out)
}
