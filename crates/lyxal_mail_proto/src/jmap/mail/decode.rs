// SPDX-License-Identifier: AGPL-3.0-only

//! Décodage en flux du corps d'une partie, pour un téléchargement : mêmes octets que
//! [`super::body::part_content`], sans tenir la partie entière en mémoire.

use encodify::base64;
use mail_parser::Encoding;

use crate::mime::BodyPart;

/// Ligne `quoted-printable` tenue au plus avant d'être coupée hors d'un échappement.
const MAX_LINE_BYTES: usize = 64 * 1024;

/// Décodeur des octets encodés d'une partie, remis dans l'ordre par morceaux quelconques.
pub struct PartDecoder(State);

enum State {
    Identity,
    Base64(base64::Decoder),
    /// Fin de la dernière ligne reçue, pas encore complète.
    QuotedPrintable(Vec<u8>),
}

impl PartDecoder {
    /// Décodeur du corps de `part`.
    pub fn new(part: &BodyPart) -> Self {
        Self(match part.encoding().0 {
            Encoding::None => State::Identity,
            Encoding::Base64 => State::Base64(base64::MIME.decoder()),
            Encoding::QuotedPrintable => State::QuotedPrintable(Vec::new()),
        })
    }

    /// Octets décodés de `chunk`, ou de ce qui en est déjà sûr.
    pub fn feed(&mut self, chunk: &[u8]) -> Vec<u8> {
        let mut out = Vec::new();
        match &mut self.0 {
            State::Identity => out.extend_from_slice(chunk),
            State::Base64(decoder) => {
                let mut rest = chunk;
                loop {
                    let read = decoder.decode_symbols(rest, &mut out);
                    match rest.get(read..).and_then(<[u8]>::split_first) {
                        None => break,
                        Some((b'=', tail)) => {
                            decoder.pad(&mut out);
                            rest = tail;
                        }
                        Some((_, tail)) => rest = tail,
                    }
                }
            }
            State::QuotedPrintable(line) => {
                line.extend_from_slice(chunk);
                let end = match memchr::memrchr(b'\n', line) {
                    Some(end) => end + 1,
                    None if line.len() > MAX_LINE_BYTES => cut(line),
                    None => return out,
                };
                let rest = line.split_off(end);
                Encoding::QuotedPrintable.decode_append(line, &mut out);
                *line = rest;
            }
        }
        out
    }

    /// Derniers octets, une fois tout reçu.
    pub fn finish(self) -> Vec<u8> {
        let mut out = Vec::new();
        match self.0 {
            State::Identity => {}
            State::Base64(decoder) => decoder.finish(&mut out),
            State::QuotedPrintable(line) => {
                Encoding::QuotedPrintable.decode_append(&line, &mut out);
            }
        }
        out
    }
}

/// Dernier endroit où couper une ligne sans changer sa lecture : ni dans un échappement, ni après
/// un blanc qui la finirait peut-être.
fn cut(line: &[u8]) -> usize {
    (2..=line.len())
        .rev()
        .find(|end| match line.get(end - 2..*end) {
            Some([before, last]) => *before != b'=' && !b"= \t\r".contains(last),
            _ => false,
        })
        .unwrap_or(line.len())
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use crate::mime::{parse, MimeLimits};

    fn check(encoding: &str, body: &[u8]) {
        let mut message = format!("Content-Transfer-Encoding: {encoding}\r\n\r\n").into_bytes();
        let start = message.len();
        message.extend_from_slice(body);
        let parsed = parse(&message, &MimeLimits::default()).unwrap();
        let part = &parsed.structure;
        let expected = part.encoding().0.decode(body).into_owned();
        for size in [1, 2, 3, 7, 4096, 70_000, body.len().max(1)] {
            let mut decoder = PartDecoder::new(part);
            let mut decoded = Vec::new();
            for chunk in message[start..].chunks(size) {
                decoded.extend(decoder.feed(chunk));
            }
            decoded.extend(decoder.finish());
            assert!(decoded == expected, "{encoding}, morceaux de {size}");
            assert_eq!(decoded.len() as u64, part.decoded_size, "{encoding}");
        }
    }

    #[test]
    fn same_bytes_as_whole_decoding() {
        check("7bit", b"un\r\ndeux =3D");
        check("base64", b"QUJD\r\nREVG\r\nRw==\r\n");
        check("base64", b"QUJD!RE VG=Rw==SA");
        check("base64", "QUJD".repeat(30_000).as_bytes());
        check(
            "quoted-printable",
            b"=C3=A9t=C3=A9 \t\r\nsuite=\r\nfin =zz= \r\n=",
        );
        check("quoted-printable", "a=C3=A9 b".repeat(20_000).as_bytes());
    }
}
