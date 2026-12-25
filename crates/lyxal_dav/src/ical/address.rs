// SPDX-License-Identifier: AGPL-3.0-only

//! Adresse électronique d'un organisateur ou d'un participant (écrit pour Lyxal).

use super::{model::Entry, value::Value};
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
    fn new(text: &str) -> Option<Self> {
        let text = text.trim();
        let (local, domain) = text.rsplit_once('@')?;
        let valid = !local.is_empty()
            && !domain.is_empty()
            && !text
                .chars()
                .any(|c| c.is_whitespace() || c.is_control() || matches!(c, ':' | '/' | ','));
        valid.then(|| Self(text.to_lowercase()))
    }

    /// Adresse, en minuscules.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl Entry {
    /// Adresse électronique d'un `ORGANIZER` ou d'un `ATTENDEE` : celle de `mailto:`, sinon celle
    /// du paramètre `EMAIL` (iCloud, Exchange), sinon une adresse écrite sans `mailto:`.
    pub fn address(&self) -> Option<Address> {
        let value = match self.values().first() {
            Some(Value::Uri(value) | Value::Text(value)) => value.trim(),
            _ => "",
        };
        let mailto = value
            .split_at_checked(7)
            .filter(|(scheme, _)| scheme.eq_ignore_ascii_case("mailto:"))
            .map(|(_, address)| address.split('?').next().unwrap_or_default());
        mailto
            .and_then(|address| Address::new(&percent_decode(address)?))
            .or_else(|| Address::new(self.param("EMAIL")?))
            .or_else(|| Address::new(value))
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{ical::Property, text::Param};

    fn address(value: &str, email: Option<&str>) -> Option<String> {
        let mut entry = Entry::new(Property::Attendee, Value::Uri(value.into()));
        if let Some(email) = email {
            entry = entry.with_param(Param::new("EMAIL", email));
        }
        entry.address().map(|address| address.0)
    }

    #[test]
    fn the_address_is_found_where_clients_write_it() {
        let expected = Some("alice@example.org".to_string());
        assert_eq!(address("MAILTO:Alice@Example.org", None), expected);
        assert_eq!(
            address("mailto:alice%40example.org?subject=x", None),
            expected
        );
        assert_eq!(address("alice@example.org", None), expected);
        assert_eq!(
            address("/1234/principal/", Some("Alice@example.org")),
            expected
        );
        assert_eq!(
            address("mailto:alice@example.org", Some("autre@example.org")),
            expected
        );
        for value in ["invalid:nomail", "", "https://user@example.org/x", "a@"] {
            assert_eq!(address(value, None), None, "{value}");
        }
    }
}
