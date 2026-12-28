// SPDX-License-Identifier: AGPL-3.0-only

//! Octets écrits `%XX` dans une adresse (RFC 3986 §2.1 ; écrit pour Lyxal).

use std::fmt::{self, Write};

/// Décode les `%XX`, et dit si tous les `%` en commençaient un ; ceux qui n'en commencent pas sont
/// gardés. `None` si le résultat n'est pas de l'UTF-8.
pub(crate) fn decode(text: &str) -> Option<(String, bool)> {
    let mut bytes = Vec::with_capacity(text.len());
    let mut well_formed = true;
    let mut rest = text.as_bytes();
    while let Some((&byte, tail)) = rest.split_first() {
        let digit = |index: usize| tail.get(index).and_then(|&b| char::from(b).to_digit(16));
        match (byte, digit(0), digit(1)) {
            (b'%', Some(high), Some(low)) => {
                bytes.push(u8::try_from(high * 16 + low).ok()?);
                rest = tail.get(2..).unwrap_or_default();
            }
            _ => {
                well_formed &= byte != b'%';
                bytes.push(byte);
                rest = tail;
            }
        }
    }
    String::from_utf8(bytes)
        .ok()
        .map(|text| (text, well_formed))
}

/// Écrit un segment d'adresse : tout ce qui n'est pas « non réservé » (RFC 3986 §2.3) est codé.
pub(crate) fn encode_segment(out: &mut fmt::Formatter<'_>, segment: &str) -> fmt::Result {
    for byte in segment.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~') {
            out.write_char(char::from(byte))?;
        } else {
            write!(out, "%{byte:02X}")?;
        }
    }
    Ok(())
}

/// Texte écrit comme un segment d'adresse ; aussi la forme de `filename*` (RFC 8187 §3.2.1).
pub(crate) struct Encoded<'t>(pub(crate) &'t str);

impl fmt::Display for Encoded<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        encode_segment(f, self.0)
    }
}
