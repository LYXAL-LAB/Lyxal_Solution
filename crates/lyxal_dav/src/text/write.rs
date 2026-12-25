// SPDX-License-Identifier: AGPL-3.0-only

//! Écriture d'une ligne : paramètres (RFC 6868), contrôle et repli à 75 octets.
//!
//! Le repli suit Stalwart `crates/calcard/src/common/writer.rs` ; réécrit sans son tampon.

use super::{Newline, Param};
use crate::DavFormatError;
use std::fmt;

const MAX_LINE_BYTES: usize = 75;

/// Ligne de contenu prête à écrire, dépliée, contrôlée : aucun saut de ligne ne peut s'y glisser.
#[derive(Clone, PartialEq, Eq)]
pub struct ContentLine(String);

impl fmt::Debug for ContentLine {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ContentLine")
            .field("bytes", &self.0.len())
            .finish()
    }
}

/// Nom de propriété, de composant ou de paramètre permis à l'écriture (RFC 5545 §3.1).
pub(crate) fn is_token(name: &str) -> bool {
    !name.is_empty()
        && name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
}

impl ContentLine {
    /// Compose `nom;paramètres:valeur`. `value` est déjà encodée ; un caractère de contrôle
    /// autre que la tabulation est refusé.
    pub(crate) fn compose(
        name: &str,
        params: &[Param],
        value: &str,
    ) -> Result<Self, DavFormatError> {
        if !is_token(name) {
            return Err(DavFormatError::Unwritable);
        }
        let mut line = String::with_capacity(name.len() + value.len() + 1);
        line.push_str(name);
        for param in params {
            line.push(';');
            line.push_str(&render_param(param)?);
        }
        line.push(':');
        line.push_str(value);
        if line.chars().any(|c| c.is_ascii_control() && c != '\t') {
            return Err(DavFormatError::Unwritable);
        }
        Ok(Self(line))
    }

    /// Ligne reçue dont seul un paramètre a changé : ses autres caractères de contrôle, déjà
    /// présents, sont rendus tels quels. Un `CR` isolé pourrait tomber à un repli et s'y perdre :
    /// la ligne est refusée.
    pub(super) fn received(line: String) -> Result<Self, DavFormatError> {
        if line.contains(['\r', '\n']) {
            return Err(DavFormatError::Unwritable);
        }
        Ok(Self(line))
    }

    /// Ajoute la ligne repliée, sans fin de ligne finale ; jamais coupée dans un caractère.
    pub(crate) fn fold_into(&self, out: &mut String, newline: Newline) {
        let mut rest = self.0.as_str();
        let mut room = MAX_LINE_BYTES;
        while rest.len() > room {
            let (head, tail) = rest
                .split_at_checked(rest.floor_char_boundary(room))
                .unwrap_or((rest, ""));
            out.push_str(head);
            out.push_str(newline.as_str());
            out.push(' ');
            rest = tail;
            room = MAX_LINE_BYTES - 1;
        }
        out.push_str(rest);
    }
}

/// Écrit `NOM=valeur,valeur` avec les guillemets et l'accent circonflexe nécessaires.
pub(crate) fn render_param(param: &Param) -> Result<String, DavFormatError> {
    if !is_token(param.name()) {
        return Err(DavFormatError::Unwritable);
    }
    let mut out = param.name().to_string();
    for (index, value) in param.values().iter().enumerate() {
        out.push(if index == 0 { '=' } else { ',' });
        let quoted = value.contains([',', ':', ';', '=', ' ']);
        if quoted {
            out.push('"');
        }
        for c in value.chars() {
            match c {
                '^' => out.push_str("^^"),
                '"' => out.push_str("^'"),
                '\n' => out.push_str("^n"),
                c if c.is_ascii_control() && c != '\t' => return Err(DavFormatError::Unwritable),
                c => out.push(c),
            }
        }
        if quoted {
            out.push('"');
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn long_lines_are_folded_between_characters() {
        let line = ContentLine::compose("SUMMARY", &[], &"é".repeat(100)).unwrap();
        let mut out = String::new();
        line.fold_into(&mut out, Newline::CrLf);
        assert!(out.split("\r\n").all(|part| part.len() <= 75));
        assert!(out.split("\r\n").skip(1).all(|part| part.starts_with(' ')));
        assert_eq!(out.replace("\r\n ", ""), line.0);
    }

    #[test]
    fn parameters_are_quoted_and_encoded() {
        let render = |value: &str| render_param(&Param::new("CN", value)).unwrap();
        assert_eq!(render("Alice"), "CN=Alice");
        assert_eq!(render("Martin, Alice"), "CN=\"Martin, Alice\"");
        assert_eq!(render("a\"b\nc^"), "CN=a^'b^nc^^");
        assert!(render_param(&Param::new("CN", "a\u{0}")).is_err());
        assert!(render_param(&Param::new("C N", "a")).is_err());
    }

    #[test]
    fn a_line_cannot_be_injected() {
        for value in ["x\r\nATTENDEE:y", "x\ny", "x\u{7f}"] {
            assert_eq!(
                ContentLine::compose("URL", &[], value),
                Err(DavFormatError::Unwritable)
            );
        }
        assert!(ContentLine::compose("U:RL", &[], "x").is_err());
    }
}
