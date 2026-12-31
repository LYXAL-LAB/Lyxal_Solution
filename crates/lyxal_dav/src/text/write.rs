// SPDX-License-Identifier: AGPL-3.0-only

//! Écriture d'une ligne : paramètres (RFC 6868), contrôle et repli à 75 octets.
//!
//! Le repli suit Stalwart `crates/calcard/src/common/writer.rs` ; réécrit sans son tampon.

use super::{Caret, Newline, Param};
use crate::{DavFormatError, Limit, Limits};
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
        caret: Caret,
    ) -> Result<Self, DavFormatError> {
        if !is_token(name) {
            return Err(DavFormatError::Unwritable);
        }
        for param in params {
            check_param(param, caret)?;
        }
        let line = assemble(name, params, value, caret);
        if line.chars().any(is_forbidden) {
            return Err(DavFormatError::Unwritable);
        }
        Ok(Self(line))
    }

    /// Ligne faite d'une ligne reçue, dans une autre version du format : jamais refusée. Les noms
    /// passent tels quels ; les caractères de contrôle, que la norme interdit, sont retirés.
    pub(crate) fn converted(name: &str, params: &[Param], value: &str, caret: Caret) -> Self {
        let mut line = assemble(name, params, value, caret);
        if line.bytes().any(|byte| is_forbidden(char::from(byte))) {
            line.retain(|c| !is_forbidden(c));
        }
        Self(line)
    }

    /// Ligne précédée d'un nom de groupe (`item1.TEL`, vCard).
    pub(crate) fn in_group(self, group: &str) -> Result<Self, DavFormatError> {
        if !is_token(group) {
            return Err(DavFormatError::Unwritable);
        }
        Ok(Self(format!("{group}.{}", self.0)))
    }

    /// Ligne reçue dont seul un paramètre a changé : ses autres caractères de contrôle, déjà
    /// présents, sont rendus tels quels. Un `CR` isolé pourrait tomber à un repli et s'y perdre :
    /// la ligne est refusée.
    pub(crate) fn received(line: String) -> Result<Self, DavFormatError> {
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

/// Ajoute une ligne et sa fin (`CRLF`) à un texte créé, dans la borne de taille.
pub(crate) fn push_line(
    out: &mut String,
    line: &ContentLine,
    limits: &Limits,
) -> Result<(), DavFormatError> {
    line.fold_into(out, Newline::CrLf);
    out.push_str(Newline::CrLf.as_str());
    if out.len() > limits.max_input_bytes {
        return Err(DavFormatError::too_large(Limit::InputBytes));
    }
    Ok(())
}

/// Caractère de contrôle interdit dans une ligne.
fn is_forbidden(c: char) -> bool {
    c.is_ascii_control() && c != '\t'
}

fn assemble(name: &str, params: &[Param], value: &str, caret: Caret) -> String {
    let mut line = String::with_capacity(name.len() + value.len() + 1);
    line.push_str(name);
    for param in params {
        line.push(';');
        push_param(&mut line, param, caret);
    }
    line.push(':');
    line.push_str(value);
    line
}

/// Refuse ce qu'un paramètre ne peut pas porter : nom invalide, caractère de contrôle, et, sans
/// accent circonflexe, guillemet ou saut de ligne.
fn check_param(param: &Param, caret: Caret) -> Result<(), DavFormatError> {
    let writable = |c: char| match c {
        '"' | '\n' => caret == Caret::Encoded,
        c => !is_forbidden(c),
    };
    let values = param.values();
    if is_token(param.name()) && values.iter().all(|value| value.chars().all(writable)) {
        Ok(())
    } else {
        Err(DavFormatError::Unwritable)
    }
}

/// Écrit `NOM=valeur,valeur` avec les guillemets et l'accent circonflexe nécessaires.
pub(crate) fn is_writable(param: &Param, caret: Caret) -> bool {
    render_param(param, caret).is_ok()
}

pub(crate) fn render_param(param: &Param, caret: Caret) -> Result<String, DavFormatError> {
    check_param(param, caret)?;
    let mut out = String::new();
    push_param(&mut out, param, caret);
    Ok(out)
}

/// Sans accent circonflexe, un guillemet devient une apostrophe et un saut de ligne une espace :
/// la vCard 3.0 n'a aucun moyen de les écrire.
fn push_param(out: &mut String, param: &Param, caret: Caret) {
    out.push_str(param.name());
    for (index, value) in param.values().iter().enumerate() {
        out.push(if index == 0 { '=' } else { ',' });
        let quoted = value.contains([',', ':', ';', '=', ' ']);
        if quoted {
            out.push('"');
        }
        for c in value.chars() {
            match (c, caret) {
                ('^', Caret::Encoded) => out.push_str("^^"),
                ('"', Caret::Encoded) => out.push_str("^'"),
                ('\n', Caret::Encoded) => out.push_str("^n"),
                ('"', Caret::Literal) => out.push('\''),
                ('\n', Caret::Literal) => out.push(' '),
                _ => out.push(c),
            }
        }
        if quoted {
            out.push('"');
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn long_lines_are_folded_between_characters() {
        let line = ContentLine::compose("SUMMARY", &[], &"é".repeat(100), Caret::Encoded).unwrap();
        let mut out = String::new();
        line.fold_into(&mut out, Newline::CrLf);
        assert!(out.split("\r\n").all(|part| part.len() <= 75));
        assert!(out.split("\r\n").skip(1).all(|part| part.starts_with(' ')));
        assert_eq!(out.replace("\r\n ", ""), line.0);
    }

    #[test]
    fn parameters_are_quoted_and_encoded() {
        let render = |value: &str| render_param(&Param::new("CN", value), Caret::Encoded).unwrap();
        assert_eq!(render("Alice"), "CN=Alice");
        assert_eq!(render("Martin, Alice"), "CN=\"Martin, Alice\"");
        assert_eq!(render("a\"b\nc^"), "CN=a^'b^nc^^");
        let refused = |name: &str, value: &str, caret| {
            render_param(&Param::new(name, value), caret) == Err(DavFormatError::Unwritable)
        };
        assert!(refused("CN", "a\u{0}", Caret::Encoded));
        assert!(refused("C N", "a", Caret::Encoded));
        assert!(refused("CN", "a\"b", Caret::Literal));
        assert!(refused("CN", "a\nb", Caret::Literal));
        assert!(!refused("CN", "a^nb", Caret::Literal));
    }

    #[test]
    fn a_converted_line_is_never_refused() {
        let params = [Param::new("X_Y", "a\"b\nc^")];
        let line = |caret| ContentLine::converted("X_Z", &params, "v\r\u{0}w\t", caret).0;
        assert_eq!(line(Caret::Literal), "X_Z;X_Y=a'b c^:vw\t");
        assert_eq!(line(Caret::Encoded), "X_Z;X_Y=a^'b^nc^^:vw\t");
    }

    #[test]
    fn a_line_cannot_be_injected() {
        for value in ["x\r\nATTENDEE:y", "x\ny", "x\u{7f}"] {
            assert_eq!(
                ContentLine::compose("URL", &[], value, Caret::Encoded),
                Err(DavFormatError::Unwritable)
            );
        }
        assert!(ContentLine::compose("U:RL", &[], "x", Caret::Encoded).is_err());
    }
}
