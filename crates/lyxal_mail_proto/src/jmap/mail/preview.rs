// SPDX-License-Identifier: AGPL-3.0-only

//! Aperçu d'un message (`preview`, RFC 8621 §4.1.4) : le début de son texte sur une ligne, tiré
//! des premiers octets de la partie que désigne [`super::body::BodyStructure::preview_part`].

use mail_parser::html_to_text;

use super::body::{decode_text, maybe_utf8, truncate};
use crate::mime::BodyPart;

/// Longueur d'un aperçu au plus, en caractères (borne de la RFC).
pub const MAX_PREVIEW_CHARS: usize = 256;
/// Octets lus au début d'un texte.
const TEXT_BYTES: u64 = 4 * 1024;
/// Octets lus au début d'un HTML, dont les premiers sont souvent des styles.
const HTML_BYTES: u64 = 16 * 1024;

/// Octets encodés à lire au début du corps de `part`.
pub fn preview_bytes(part: &BodyPart) -> u64 {
    if part.media_subtype == "html" {
        HTML_BYTES
    } else {
        TEXT_BYTES
    }
}

/// Aperçu tiré de `head`, début du corps encodé de `part`.
pub fn preview(part: &BodyPart, head: &[u8]) -> String {
    one_line(&plain_text(part, head))
}

/// Texte de `head`, début du corps encodé de la partie `text/*` `part` ; HTML ramené au texte.
pub fn plain_text(part: &BodyPart, head: &[u8]) -> String {
    let decoded = part.encoding().0.decode(head);
    // Le début lu peut couper le dernier caractère : retiré d'un texte UTF-8, déclaré ou non
    let cut = part.position.is_some_and(|position| {
        (head.len() as u64) < position.end_offset.saturating_sub(position.body_offset)
    });
    let bytes = match std::str::from_utf8(&decoded) {
        Err(error) if cut && error.error_len().is_none() && maybe_utf8(part) => {
            decoded.get(..error.valid_up_to()).unwrap_or_default()
        }
        _ => &decoded,
    };
    let text = decode_text(part, bytes).0;
    if part.media_subtype != "html" {
        return text.into_owned();
    }
    let mut html = text.into_owned();
    let length = html.len();
    truncate(&mut html, length, true);
    html_to_text(&html)
}

/// Mots séparés par une seule espace, sans caractère de commande, dans la borne.
fn one_line(text: &str) -> String {
    let mut line = String::new();
    let mut room = MAX_PREVIEW_CHARS;
    for word in text.split_whitespace() {
        if !line.is_empty() && room > 1 {
            line.push(' ');
            room -= 1;
        }
        for c in word.chars().filter(|c| !c.is_control()) {
            if room == 0 {
                return line;
            }
            line.push(c);
            room -= 1;
        }
    }
    line
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use crate::jmap::mail::body::BodyStructure;
    use crate::mime::{parse, MimeLimits};

    fn preview_of(message: &str, bytes: usize) -> String {
        let parsed = parse(message.as_bytes(), &MimeLimits::default()).unwrap();
        let structure = BodyStructure::new(&parsed.structure).unwrap();
        let part = structure.preview_part().unwrap();
        let position = part.position.unwrap();
        let [start, end] = [position.body_offset, position.end_offset]
            .map(|offset| usize::try_from(offset).unwrap());
        let body = &message.as_bytes()[start..end];
        preview(part, &body[..body.len().min(bytes)])
    }

    #[test]
    fn text_is_one_bounded_line() {
        let message = "Subject: a\r\nContent-Type: text/plain; charset=utf-8\r\n\r\nBonjour,\r\n\r\n  c'est\tl'été.\r\n";
        assert_eq!(preview_of(message, 4096), "Bonjour, c'est l'été.");
        // Caractère coupé par la lecture
        let cut = message.find('é').unwrap() - message.find("Bonjour").unwrap() + 1;
        assert_eq!(preview_of(message, cut), "Bonjour, c'est l'");
        let long = format!("Subject: a\r\n\r\n{}", "é ".repeat(3_000));
        assert_eq!(preview_of(&long, 4096).chars().count(), MAX_PREVIEW_CHARS);
    }

    #[test]
    fn last_character_of_another_charset_is_kept() {
        for charset in ["; charset=iso-8859-1", "; charset=windows-1252", ""] {
            let message = format!("Subject: a\r\nContent-Type: text/plain{charset}\r\nContent-Transfer-Encoding: quoted-printable\r\n\r\ncaf=E9 noir");
            assert_eq!(preview_of(&message, 4096), "café noir");
            let whole = message.trim_end_matches(" noir");
            assert_eq!(preview_of(whole, 4096), "café");
        }
        let cut = "Subject: a\r\nContent-Type: text/plain; charset=iso-8859-1\r\nContent-Transfer-Encoding: quoted-printable\r\n\r\ncaf=E9 noir";
        assert_eq!(preview_of(cut, "caf=E9".len()), "café");
    }

    #[test]
    fn html_gives_its_text() {
        let message = "Subject: a\r\nContent-Type: text/html; charset=utf-8\r\nContent-Transfer-Encoding: quoted-printable\r\n\r\n<style>p { color: red }</style><p>Un =C3=A9t=C3=A9</p><p>&amp; plus</p><a href=3D\"http://x\">lien</a>";
        assert_eq!(preview_of(message, 16_384), "Un été & plus lien");
        // Balise coupée : jamais rendue
        let cut = message.find("http").unwrap() - message.find("<style>").unwrap();
        assert_eq!(preview_of(message, cut), "Un été & plus");
    }

    #[test]
    fn first_text_wins_over_empty_one() {
        let message = "Subject: a\r\nContent-Type: multipart/alternative; boundary=b\r\n\r\n--b\r\n\r\n\r\n--b\r\nContent-Type: text/html\r\n\r\n<b>gras</b>\r\n--b--\r\n";
        assert_eq!(preview_of(message, 4096), "gras");
    }
}
