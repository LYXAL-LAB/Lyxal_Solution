// SPDX-License-Identifier: AGPL-3.0-only

//! Adresse électronique d'un organisateur ou d'un participant (écrit pour Lyxal).

use super::{model::Entry, value::Value};
use crate::Address;

impl Entry {
    /// Adresse électronique d'un `ORGANIZER` ou d'un `ATTENDEE` : celle de `mailto:`, sinon celle
    /// du paramètre `EMAIL` (iCloud, Exchange), sinon une adresse écrite sans `mailto:`.
    pub fn address(&self) -> Option<Address> {
        let value = match self.values().first() {
            Some(Value::Uri(value) | Value::Text(value)) => value.as_str(),
            _ => "",
        };
        Address::from_mailto(value)
            .or_else(|| Address::new(self.param("EMAIL")?))
            .or_else(|| Address::new(value))
    }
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
        entry.address().map(|address| address.as_str().to_string())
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
