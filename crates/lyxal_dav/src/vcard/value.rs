// SPDX-License-Identifier: AGPL-3.0-only

//! Valeurs d'une carte (écrit pour Lyxal).

use super::names::{Dialect, Shape};
use crate::text::{escape_text, split_values, unescape_text};
use std::{borrow::Cow, fmt};

/// Valeur d'une propriété, décodée. `Debug` n'écrit que des tailles.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Value {
    /// Texte, sans échappement.
    Text(String),
    /// Textes d'une liste (`NICKNAME`, `CATEGORIES`).
    List(Vec<String>),
    /// Champs d'une valeur composée (`N`, `ADR`, `ORG`…), chacun fait d'un texte ou plus.
    Fields(Vec<Vec<String>>),
    /// Adresse (URI), telle qu'écrite.
    Uri(String),
    /// Fichier inclus dans la carte (photo, logo, son, clé).
    Binary(Binary),
    /// Autre valeur (date, nombre, décalage, type inconnu), telle qu'écrite.
    Raw(String),
}

impl fmt::Debug for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (name, size) = match self {
            Self::Text(text) => ("Text", text.len()),
            Self::List(items) => ("List", items.len()),
            Self::Fields(fields) => ("Fields", fields.len()),
            Self::Uri(uri) => ("Uri", uri.len()),
            Self::Binary(binary) => ("Binary", binary.byte_len()),
            Self::Raw(raw) => ("Raw", raw.len()),
        };
        f.debug_tuple(name).field(&size).finish()
    }
}

impl Value {
    /// Texte, adresse ou valeur brute, telle quelle.
    pub fn as_str(&self) -> Option<&str> {
        match self {
            Self::Text(text) | Self::Uri(text) | Self::Raw(text) => Some(text),
            Self::List(_) | Self::Fields(_) | Self::Binary(_) => None,
        }
    }

    /// Lit un texte selon sa forme. `count` reçoit le nombre de valeurs avant qu'elles soient
    /// gardées.
    pub(super) fn read_text<E>(
        raw: &str,
        shape: Shape,
        dialect: Dialect,
        mut count: impl FnMut(usize) -> Result<(), E>,
    ) -> Result<Self, E> {
        let text = |raw: &str| match dialect {
            Dialect::Legacy => raw.replace("\\;", ";"),
            Dialect::V3 | Dialect::V4 => unescape_text(raw),
        };
        Ok(match shape {
            Shape::Single => {
                count(1)?;
                Self::Text(text(raw))
            }
            Shape::List => {
                let mut items = Vec::new();
                for item in split_values(raw, ',') {
                    count(1)?;
                    items.push(text(item));
                }
                Self::List(items)
            }
            Shape::Fields | Shape::FieldsOfLists => {
                let mut fields = Vec::new();
                let mut add = |raw: &str| {
                    let mut items = Vec::with_capacity(1);
                    if shape == Shape::Fields {
                        count(1)?;
                        items.push(text(raw));
                    } else {
                        for item in split_values(raw, ',') {
                            count(1)?;
                            items.push(text(item));
                        }
                    }
                    fields.push(items);
                    Ok(())
                };
                if dialect == Dialect::Legacy {
                    split_legacy(raw).try_for_each(&mut add)?;
                } else {
                    split_values(raw, ';').try_for_each(&mut add)?;
                }
                Self::Fields(fields)
            }
        })
    }

    /// Écrit la valeur en forme de la 3.0 et de la 4.0, identiques pour tout sauf un fichier.
    pub(crate) fn write(&self, dialect: Dialect) -> String {
        let mut out = String::new();
        let list = |items: &[String], out: &mut String| {
            for (index, item) in items.iter().enumerate() {
                if index > 0 {
                    out.push(',');
                }
                escape_text(out, item);
            }
        };
        match self {
            Self::Text(text) => escape_text(&mut out, text),
            Self::List(items) => list(items, &mut out),
            Self::Fields(fields) => {
                for (index, items) in fields.iter().enumerate() {
                    if index > 0 {
                        out.push(';');
                    }
                    list(items, &mut out);
                }
            }
            Self::Uri(raw) | Self::Raw(raw) => out.push_str(raw),
            Self::Binary(binary) if dialect == Dialect::V4 => out = binary.to_data_uri(),
            Self::Binary(binary) => out.push_str(&binary.base64),
        }
        out
    }
}

/// Champs d'une valeur composée de la 2.1 : seul `\;` y est un échappement.
fn split_legacy(raw: &str) -> impl Iterator<Item = &str> {
    let mut previous = None;
    raw.split(move |c: char| {
        let before = previous.replace(c);
        c == ';' && before != Some('\\')
    })
}

/// Le texte commence par un nom de schéma (`http:`, `urn:`…, RFC 3986 §3.1).
pub(crate) fn is_uri(text: &str) -> bool {
    text.split_once(':').is_some_and(|(scheme, _)| {
        scheme.starts_with(|c: char| c.is_ascii_alphabetic())
            && scheme
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'+' | b'-' | b'.'))
    })
}

/// Adresse sans les échappements d'un texte : Google et d'anciens carnets écrivent `http\://`. Une
/// barre oblique inverse n'est jamais permise dans une adresse (RFC 3986).
pub(super) fn unescape_uri(raw: &str) -> Cow<'_, str> {
    if !raw.contains('\\') {
        return raw.into();
    }
    let mut text = raw.replace("\\:", ":");
    for (escaped, plain) in [("\\,", ","), ("\\;", ";")] {
        text = text.replace(escaped, plain);
    }
    text.into()
}

/// Fichier inclus dans une carte, gardé en base64 : ni décodé, ni lu, ni recompressé.
#[derive(Clone, PartialEq, Eq)]
pub struct Binary {
    pub(super) media_type: Option<String>,
    pub(super) base64: String,
}

impl fmt::Debug for Binary {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Binary")
            .field("bytes", &self.byte_len())
            .finish()
    }
}

impl Binary {
    /// Contenu en base64 et type (`image/jpeg`). `None` si ce n'est pas du base64 ; les espaces et
    /// les sauts de ligne sont retirés.
    pub fn new(media_type: Option<&str>, base64: &str) -> Option<Self> {
        let mut text = String::with_capacity(base64.len());
        text.extend(base64.split_ascii_whitespace());
        let data = text.trim_end_matches('=');
        let valid = data
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'+' | b'/'))
            && data.len() % 4 != 1
            && text.len() - data.len() <= 2;
        let media_type = media_type.map(|text| text.trim().to_ascii_lowercase());
        valid.then(|| Self {
            media_type: media_type.filter(|text| !text.is_empty() && text != UNKNOWN_MEDIA),
            base64: text,
        })
    }

    /// Lit une adresse `data:` en base64 (RFC 2397). Des barres obliques inverses devant le `;` et
    /// la `,` sont tolérées. Un type à paramètres (`;charset=…`) n'est pas lu : la carte 3.0 ne
    /// saurait pas les garder.
    pub(crate) fn from_data_uri(uri: &str) -> Option<Self> {
        let (scheme, rest) = uri.split_at_checked(5)?;
        if !scheme.eq_ignore_ascii_case("data:") {
            return None;
        }
        let (header, data) = rest.split_once(',')?;
        let mut params = header.split(';');
        let (media_type, encoding) = (params.next(), params.next()?);
        let plain = encoding.eq_ignore_ascii_case("base64") && params.next().is_none();
        plain.then(|| Self::new(media_type, data))?
    }

    pub(crate) fn to_data_uri(&self) -> String {
        let media_type = self.media_type.as_deref().unwrap_or(UNKNOWN_MEDIA);
        format!("data:{media_type};base64,{}", self.base64)
    }

    /// Type annoncé, en minuscules ; jamais vérifié.
    pub fn media_type(&self) -> Option<&str> {
        self.media_type.as_deref()
    }

    /// Contenu en base64, sans espace.
    pub fn base64(&self) -> &str {
        &self.base64
    }

    /// Taille du contenu décodé.
    pub fn byte_len(&self) -> usize {
        self.base64.trim_end_matches('=').len() * 3 / 4
    }
}

/// Type d'un fichier dont la carte ne dit rien.
pub(super) const UNKNOWN_MEDIA: &str = "application/octet-stream";

#[cfg(test)]
mod tests {
    use super::*;

    fn read(raw: &str, shape: Shape, dialect: Dialect) -> Value {
        Value::read_text(raw, shape, dialect, |_| Ok::<_, ()>(())).unwrap()
    }

    fn fields(value: &[&[&str]]) -> Value {
        let list = |items: &&[&str]| items.iter().map(ToString::to_string).collect();
        Value::Fields(value.iter().map(list).collect())
    }

    #[test]
    fn compound_values_are_split_then_unescaped() {
        let raw = r"Stevenson;John;Philip,Paul;Dr\;.;Jr.,M\,D.";
        let expected = fields(&[
            &["Stevenson"],
            &["John"],
            &["Philip", "Paul"],
            &["Dr;."],
            &["Jr.", "M,D."],
        ]);
        let value = read(raw, Shape::FieldsOfLists, Dialect::V4);
        assert_eq!(value, expected);
        assert_eq!(value.write(Dialect::V3), raw);
        assert_eq!(
            read("ABC\\, Inc.;Nord,Est", Shape::Fields, Dialect::V3),
            fields(&[&["ABC, Inc."], &["Nord,Est"]])
        );
    }

    /// Dans la 2.1, seul le point-virgule s'échappe.
    #[test]
    fn a_backslash_of_the_old_version_is_a_backslash() {
        let value = read(r"C:\new\;x;a,b", Shape::Fields, Dialect::Legacy);
        assert_eq!(value, fields(&[&[r"C:\new;x"], &["a,b"]]));
        assert_eq!(value.write(Dialect::V3), r"C:\\new\;x;a\,b");
    }

    #[test]
    fn files_stay_in_base64() {
        let binary = Binary::new(Some("image/JPEG"), "Zm9v\r\n YmE=").unwrap();
        assert_eq!(binary.base64(), "Zm9vYmE=");
        assert_eq!(binary.byte_len(), 5);
        assert_eq!(binary.to_data_uri(), "data:image/jpeg;base64,Zm9vYmE=");
        for uri in [
            "data:image/jpeg;base64,Zm9vYmE=",
            r"DATA:image/jpeg\;base64\,Zm9vYmE=",
        ] {
            assert_eq!(
                Binary::from_data_uri(&unescape_uri(uri)),
                Some(binary.clone()),
                "{uri}"
            );
        }
        assert_eq!(
            Binary::from_data_uri("data:;base64,Zm9v")
                .unwrap()
                .media_type(),
            None
        );
        for uri in [
            "data:image/gif,foo",
            "data:a/b;c=d;base64,Zm9v",
            "http://a/;base64,Zm9v",
            "data:",
            "é",
        ] {
            assert_eq!(Binary::from_data_uri(uri), None, "{uri}");
        }
        for text in ["Zm9v!", "Z", "Zm9v====", "=Zm9"] {
            assert_eq!(Binary::new(None, text), None, "{text}");
        }
    }

    #[test]
    fn a_scheme_makes_an_address() {
        assert!(is_uri("urn:uuid:1") && is_uri("HTTP://a"));
        assert!(!is_uri("1:2") && !is_uri("abc") && !is_uri("a b:c") && !is_uri(":x"));
    }
}
