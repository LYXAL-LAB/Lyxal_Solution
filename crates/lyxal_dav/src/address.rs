// SPDX-License-Identifier: AGPL-3.0-only

//! Adresse électronique d'un participant, d'un organisateur ou d'un contact (écrit pour Lyxal).

use std::fmt;

/// Adresse électronique en minuscules, pour la comparaison. `Debug` ne l'écrit pas.
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct Address(String);

impl fmt::Debug for Address {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Address(..)")
    }
}

impl Address {
    /// `None` si le texte n'est pas une adresse.
    pub(crate) fn new(text: &str) -> Option<Self> {
        let text = text.trim();
        let (local, domain) = text.rsplit_once('@')?;
        let valid = !local.is_empty()
            && !domain.is_empty()
            && !text
                .chars()
                .any(|c| c.is_whitespace() || c.is_control() || matches!(c, ':' | '/' | ','));
        valid.then(|| Self(text.to_lowercase()))
    }

    /// Adresse d'un `mailto:` (RFC 6068), sans ce qui suit `?`.
    pub(crate) fn from_mailto(uri: &str) -> Option<Self> {
        let (scheme, address) = uri.trim().split_at_checked(7)?;
        let address = address.split('?').next()?;
        scheme
            .eq_ignore_ascii_case("mailto:")
            .then(|| Self::new(&percent_decode(address)?))?
    }

    /// Adresse, en minuscules.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Décode les `%XX` d'un `mailto:` (RFC 6068) ; `None` si le résultat n'est pas de l'UTF-8.
fn percent_decode(text: &str) -> Option<String> {
    let mut bytes = Vec::with_capacity(text.len());
    let mut rest = text.as_bytes();
    while let Some((&byte, tail)) = rest.split_first() {
        let digit = |index: usize| tail.get(index).and_then(|&b| char::from(b).to_digit(16));
        match (byte, digit(0), digit(1)) {
            (b'%', Some(high), Some(low)) => {
                bytes.push(u8::try_from(high * 16 + low).ok()?);
                rest = tail.get(2..).unwrap_or_default();
            }
            _ => {
                bytes.push(byte);
                rest = tail;
            }
        }
    }
    String::from_utf8(bytes).ok()
}
