// SPDX-License-Identifier: AGPL-3.0-only

//! Adresse électronique d'un participant, d'un organisateur ou d'un contact (écrit pour Lyxal).

use crate::percent;
use std::fmt;

/// Adresse électronique en minuscules, pour la comparaison. `Debug` ne l'écrit pas.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Address(String);

impl fmt::Debug for Address {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Address(..)")
    }
}

impl Address {
    /// `None` si le texte n'est pas une adresse.
    pub fn new(text: &str) -> Option<Self> {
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
            .then(|| Self::new(&percent::decode(address)?.0))?
    }

    /// Adresse, en minuscules.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}
