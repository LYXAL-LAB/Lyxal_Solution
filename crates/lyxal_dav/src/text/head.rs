// SPDX-License-Identifier: AGPL-3.0-only

//! Nom et paramètres d'une ligne logique dépliée (RFC 5545 §3.1 et §3.2, RFC 6868).
//!
//! Écrit pour Lyxal ; l'accent circonflexe et la tolérance aux guillemets suivent Stalwart
//! `crates/calcard/src/common/tokenizer.rs`.

use crate::{DavFormatError, Limit, Limits};
use std::fmt;

/// Paramètre d'une propriété : nom tel qu'écrit, valeurs sans guillemets et décodées (RFC 6868).
/// Un paramètre sans `=` n'a aucune valeur.
#[derive(Clone, PartialEq, Eq)]
pub struct Param {
    name: String,
    values: Vec<String>,
}

impl fmt::Debug for Param {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let lengths: Vec<usize> = self.values.iter().map(String::len).collect();
        f.debug_struct("Param")
            .field("name_bytes", &self.name.len())
            .field("value_bytes", &lengths)
            .finish()
    }
}

impl Param {
    /// Paramètre à une valeur, pour une écriture. Le nom et la valeur sont contrôlés à l'écriture.
    pub fn new(name: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            values: vec![value.into()],
        }
    }

    /// Paramètre à plusieurs valeurs, ou sans aucune.
    pub(crate) fn with_values(name: impl Into<String>, values: Vec<String>) -> Self {
        Self {
            name: name.into(),
            values,
        }
    }

    /// Nom tel qu'écrit.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Compare le nom, sans casse.
    pub fn is(&self, name: &str) -> bool {
        self.name.eq_ignore_ascii_case(name)
    }

    /// Valeurs, dans l'ordre.
    pub fn values(&self) -> &[String] {
        &self.values
    }
}

/// Sens de `^` dans la valeur d'un paramètre.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Caret {
    /// `^n`, `^'` et `^^` codent un saut de ligne, un guillemet et `^` (RFC 6868) : iCalendar et
    /// vCard 4.0.
    Encoded,
    /// Caractère ordinaire : vCard 2.1 et 3.0.
    Literal,
}

/// Position d'un paramètre dans la ligne dépliée : du `;` compris à la fin de ses valeurs.
struct RawParam {
    start: usize,
    end: usize,
}

/// Découpage d'une ligne logique : nom, paramètres, valeur.
pub(crate) struct Head<'l> {
    line: &'l str,
    name_end: usize,
    params: Vec<RawParam>,
    /// Position du `:`.
    colon: usize,
}

fn is_name(name: &str) -> bool {
    !name.is_empty()
        && name
            .bytes()
            .all(|byte| byte.is_ascii_graphic() && !matches!(byte, b'"' | b',' | b'='))
}

impl<'l> Head<'l> {
    /// Rend `None` si la ligne n'a pas de nom valide ou pas de `:` hors des guillemets.
    pub(crate) fn split(line: &'l str, limits: &Limits) -> Result<Option<Self>, DavFormatError> {
        let bytes = line.as_bytes();
        let Some(name_end) = memchr::memchr2(b';', b':', bytes) else {
            return Ok(None);
        };
        if !line.get(..name_end).is_some_and(is_name) {
            return Ok(None);
        }
        let mut params = Vec::new();
        let mut start = name_end;
        while bytes.get(start) == Some(&b';') {
            let mut quoted = false;
            let length = bytes
                .get(start + 1..)
                .unwrap_or_default()
                .iter()
                .position(|&byte| {
                    quoted ^= byte == b'"';
                    !quoted && matches!(byte, b';' | b':')
                });
            let Some(length) = length else {
                return Ok(None);
            };
            if params.len() >= limits.max_params_per_entry {
                return Err(DavFormatError::too_large(Limit::ParamsPerEntry));
            }
            let end = start + 1 + length;
            params.push(RawParam { start, end });
            start = end;
        }
        Ok(Some(Self {
            line,
            name_end,
            params,
            colon: start,
        }))
    }

    pub(crate) fn name(&self) -> &'l str {
        self.line.get(..self.name_end).unwrap_or_default()
    }

    /// Valeur, sans aucun décodage.
    pub(crate) fn value(&self) -> &'l str {
        self.line.get(self.colon + 1..).unwrap_or_default()
    }

    /// Paramètres décodés.
    pub(crate) fn params(
        &self,
        limits: &Limits,
        caret: Caret,
    ) -> Result<Vec<Param>, DavFormatError> {
        self.params
            .iter()
            .map(|raw| {
                let (name, values) = self.name_and_values(raw);
                let values =
                    values.map_or(Ok(Vec::new()), |raw| decode_values(raw, limits, caret))?;
                Ok(Param {
                    name: name.to_string(),
                    values,
                })
            })
            .collect()
    }

    fn name_and_values(&self, raw: &RawParam) -> (&'l str, Option<&'l str>) {
        let text = self.line.get(raw.start + 1..raw.end).unwrap_or_default();
        match text.split_once('=') {
            Some((name, values)) => (name.trim(), Some(values)),
            None => (text.trim(), None),
        }
    }

    /// Ligne où le paramètre `name` vaut `rendered` (forme `NOM=valeur`), ou n'existe plus si
    /// `rendered` est absent. Le reste de la ligne garde ses octets.
    pub(crate) fn with_param(&self, name: &str, rendered: Option<&str>) -> String {
        let extra = rendered.map_or(0, |text| text.len() + 1);
        let mut line = String::with_capacity(self.line.len() + extra);
        let mut pending = rendered;
        let mut write = |line: &mut String| {
            if let Some(text) = pending.take() {
                line.push(';');
                line.push_str(text);
            }
        };
        line.push_str(self.name());
        for raw in &self.params {
            if self.name_and_values(raw).0.eq_ignore_ascii_case(name) {
                write(&mut line);
            } else {
                line.push_str(self.line.get(raw.start..raw.end).unwrap_or_default());
            }
        }
        write(&mut line);
        line.push_str(self.line.get(self.colon..).unwrap_or_default());
        line
    }
}

/// Sépare les valeurs aux virgules hors des guillemets, puis les décode.
fn decode_values(raw: &str, limits: &Limits, caret: Caret) -> Result<Vec<String>, DavFormatError> {
    let mut values = Vec::new();
    let mut quoted = false;
    for value in raw.split(|c: char| {
        quoted ^= c == '"';
        c == ',' && !quoted
    }) {
        if values.len() >= limits.max_values_per_entry {
            return Err(DavFormatError::too_large(Limit::ValuesPerEntry));
        }
        values.push(decode_value(value, caret));
    }
    Ok(values)
}

/// Retire les guillemets et décode `^n`, `^'` et `^^` ; un autre `^` reste tel quel.
pub(crate) fn decode_value(raw: &str, caret: Caret) -> String {
    if caret == Caret::Literal {
        return raw.replace('"', "");
    }
    let mut value = String::with_capacity(raw.len());
    let mut chars = raw.chars().peekable();
    while let Some(c) = chars.next() {
        let decoded = match (c, chars.peek()) {
            ('"', _) => continue,
            ('^', Some('n')) => '\n',
            ('^', Some('\'')) => '"',
            ('^', Some('^')) => '^',
            _ => {
                value.push(c);
                continue;
            }
        };
        chars.next();
        value.push(decoded);
    }
    value
}

#[cfg(test)]
mod tests {
    use super::*;

    fn params(line: &str) -> Vec<(String, Vec<String>)> {
        let limits = Limits::default();
        let head = Head::split(line, &limits).unwrap().unwrap();
        head.params(&limits, Caret::Encoded)
            .unwrap()
            .into_iter()
            .map(|p| (p.name, p.values))
            .collect()
    }

    fn value(line: &str) -> Option<&str> {
        Head::split(line, &Limits::default())
            .unwrap()
            .map(|head| head.value())
    }

    #[test]
    fn quoted_values_protect_separators() {
        let line = "ATTENDEE;MEMBER=\"mailto:a@example.org\",\"mailto:b@example.org\";CN=A;X:v:w";
        assert_eq!(
            params(line),
            [
                (
                    "MEMBER".into(),
                    vec!["mailto:a@example.org".into(), "mailto:b@example.org".into()]
                ),
                ("CN".into(), vec!["A".into()]),
                ("X".into(), vec![]),
            ]
        );
        assert_eq!(value(line), Some("v:w"));
    }

    /// RFC 6868 §3.2.
    #[test]
    fn caret_encoding_is_decoded() {
        let line = "ATTENDEE;CN=George Herman ^'Babe^' Ruth^n^^^x:mailto:babe@example.com";
        assert_eq!(params(line)[0].1, ["George Herman \"Babe\" Ruth\n^^x"]);
    }

    #[test]
    fn lines_without_a_name_or_a_colon_are_not_split() {
        for line in ["SUMMARY", ":x", "du texte: suite", "X;CN=\"a:b", "é:x", ""] {
            assert_eq!(value(line), None, "{line}");
        }
        assert_eq!(value("X;CN=\"a:b\":"), Some(""));
    }

    #[test]
    fn a_parameter_is_replaced_in_place_and_once() {
        let limits = Limits::default();
        let head = Head::split("A;X=1;p=\"a;b\";Y=2;P=c:v", &limits)
            .unwrap()
            .unwrap();
        assert_eq!(head.with_param("P", Some("P=z")), "A;X=1;P=z;Y=2:v");
        assert_eq!(head.with_param("P", None), "A;X=1;Y=2:v");
        assert_eq!(
            head.with_param("Q", Some("Q=z")),
            "A;X=1;p=\"a;b\";Y=2;P=c;Q=z:v"
        );
    }

    #[test]
    fn parameters_are_bounded() {
        let line = format!("A{}:v", ";X=1".repeat(65));
        assert!(Head::split(&line, &Limits::default()).is_err());
        let line = format!("A;X={}:v", ",".repeat(5_000));
        let limits = Limits::default();
        let head = Head::split(&line, &limits).unwrap().unwrap();
        assert!(head.params(&limits, Caret::Encoded).is_err());
    }
}
