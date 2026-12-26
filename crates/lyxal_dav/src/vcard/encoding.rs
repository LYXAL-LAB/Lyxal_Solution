// SPDX-License-Identifier: AGPL-3.0-only
//
// Modèle : Stalwart 1.1.1 (commit 3adead9), crates/calcard/src/common/decode.rs (jeu de caractères
// supposé : UTF-8, sinon Windows-1252). Réécrit pour Lyxal.

//! QUOTED-PRINTABLE et jeux de caractères des cartes anciennes.

use crate::{Diagnostic, DiagnosticKind};
use encoding_rs::{Encoding, UTF_8, WINDOWS_1252};
use std::borrow::Cow;

/// Décode un texte QUOTED-PRINTABLE dont les coupures de ligne ont été retirées. Un `=` qui n'est
/// suivi de deux chiffres hexadécimaux est gardé, et signalé par `false`.
pub(super) fn quoted_printable(text: &str) -> (Vec<u8>, bool) {
    let mut bytes = Vec::with_capacity(text.len());
    let mut valid = true;
    let mut rest = text.as_bytes();
    while let Some((&byte, tail)) = rest.split_first() {
        let digit = |index: usize| tail.get(index).and_then(|&b| char::from(b).to_digit(16));
        let code = match (byte, digit(0), digit(1)) {
            (b'=', Some(high), Some(low)) => u8::try_from(high * 16 + low).ok(),
            _ => None,
        };
        valid &= byte != b'=' || code.is_some();
        bytes.push(code.unwrap_or(byte));
        rest = if code.is_some() {
            tail.get(2..).unwrap_or_default()
        } else {
            tail
        };
    }
    (bytes, valid)
}

/// Texte de ces octets, et vrai si le jeu de caractères a été deviné : absent ou inconnu, c'est
/// l'UTF-8 si les octets en sont, sinon Windows-1252. Des octets impossibles dans le jeu annoncé
/// deviennent U+FFFD, et comptent aussi pour une anomalie.
pub(super) fn text_of(bytes: Vec<u8>, charset: Option<&str>) -> (String, bool) {
    let declared = charset.and_then(|label| Encoding::for_label(label.trim().as_bytes()));
    if let Some(encoding) = declared.filter(|encoding| encoding.is_ascii_compatible()) {
        let (text, replaced) = encoding.decode_without_bom_handling(&bytes);
        return (text.into_owned(), replaced);
    }
    match String::from_utf8(bytes) {
        // De l'ASCII n'a rien à deviner.
        Ok(text) => {
            let guessed = !text.is_ascii();
            (text, guessed)
        }
        Err(error) => {
            let (text, _) = WINDOWS_1252.decode_without_bom_handling(error.as_bytes());
            (text.into_owned(), true)
        }
    }
}

/// Convertit en UTF-8 les lignes d'un import qui n'en sont pas et dont la propriété nomme son jeu
/// de caractères. Les autres lignes gardent leurs octets.
pub(super) fn transcode<'x>(input: &'x [u8], diagnostics: &mut Vec<Diagnostic>) -> Cow<'x, [u8]> {
    if std::str::from_utf8(input).is_ok() {
        return Cow::Borrowed(input);
    }
    let mut out = Vec::with_capacity(input.len());
    let mut charset = None;
    for (index, line) in input.split_inclusive(|&byte| byte == b'\n').enumerate() {
        // Une ligne repliée garde le jeu de la propriété qu'elle continue.
        if !matches!(line.first(), Some(b' ' | b'\t')) {
            charset = declared_charset(line);
        }
        match charset.filter(|_| std::str::from_utf8(line).is_err()) {
            Some(encoding) => {
                let (text, _) = encoding.decode_without_bom_handling(line);
                out.extend_from_slice(text.as_bytes());
                diagnostics.push(Diagnostic {
                    kind: DiagnosticKind::CharsetConverted,
                    line: u32::try_from(index + 1).unwrap_or(u32::MAX),
                });
            }
            None => out.extend_from_slice(line),
        }
    }
    Cow::Owned(out)
}

/// Jeu nommé par le `CHARSET` d'une ligne, autre que l'UTF-8.
fn declared_charset(line: &[u8]) -> Option<&'static Encoding> {
    let head = line.split(|&byte| byte == b':').next()?;
    let label = head.split(|&byte| byte == b';').skip(1).find_map(|param| {
        let (name, value) = param.split_at_checked(8)?;
        name.eq_ignore_ascii_case(b"CHARSET=").then_some(value)
    })?;
    let label = label.strip_prefix(b"\"").unwrap_or(label);
    let label = label.strip_suffix(b"\"").unwrap_or(label);
    Encoding::for_label(label)
        .filter(|encoding| encoding.is_ascii_compatible() && *encoding != UTF_8)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quoted_printable_keeps_what_it_cannot_read() {
        assert_eq!(quoted_printable("a=C3=a9=0D=0Ab"), ("aé\r\nb".into(), true));
        assert_eq!(quoted_printable("1=2, =4"), (b"1=2, =4".to_vec(), false));
        assert_eq!(quoted_printable("="), (b"=".to_vec(), false));
    }

    #[test]
    fn the_character_set_is_the_declared_one_or_a_guess() {
        let text = |bytes: &[u8], charset| text_of(bytes.to_vec(), charset);
        assert_eq!(text(b"\xe9", Some("ISO-8859-1")), ("é".into(), false));
        assert_eq!(text(b"\xce", Some("iso-8859-7")), ("Ξ".into(), false));
        assert_eq!(text("é".as_bytes(), Some("UTF-8")), ("é".into(), false));
        assert_eq!(text("é".as_bytes(), None), ("é".into(), true));
        assert_eq!(text(b"\xe9", None), ("é".into(), true));
        assert_eq!(text(b"\xe9", Some("inconnu")), ("é".into(), true));
        assert_eq!(text(b"\xe9", Some("UTF-8")), ("\u{fffd}".into(), true));
        assert_eq!(text(b"abc", None), ("abc".into(), false));
        assert_eq!(text(b"abc", Some("UTF-16")), ("abc".into(), false));
    }

    #[test]
    fn only_lines_that_name_their_character_set_are_converted() {
        let input =
            b"FN;CHARSET=ISO-8859-1:\xe9\r\n \xe8\r\nNOTE:\xe9\r\nORG;charset=\"utf-8\":\xe9";
        let mut diagnostics = Vec::new();
        assert_eq!(
            transcode(input, &mut diagnostics).as_ref(),
            b"FN;CHARSET=ISO-8859-1:\xc3\xa9\r\n \xc3\xa8\r\nNOTE:\xe9\r\nORG;charset=\"utf-8\":\xe9"
        );
        let lines: Vec<_> = diagnostics.iter().map(|d| d.line).collect();
        assert_eq!(lines, [1, 2]);
    }
}
