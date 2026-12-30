// SPDX-License-Identifier: AGPL-3.0-only

//! `EmailAddress` et `EmailAddressGroup` (RFC 8621 §4.1.2.3 et §4.1.2.4).

use std::fmt;

use serde::Serialize;
use serde_json::{json, Value};

use super::header::clean_text;
use crate::jmap::core::fields::{Fields, FromJson};
use crate::mime::{AddressEntry, MailAddress};

/// Adresse et nom affiché.
#[derive(Clone, PartialEq, Eq, Serialize)]
pub struct EmailAddress {
    /// Nom affiché.
    pub name: Option<String>,
    /// Adresse telle qu'écrite ; un message mal formé ou un brouillon peut en porter une fausse.
    pub email: String,
}

/// Groupe d'adresses ; `name` nul pour les adresses hors d'un groupe.
#[derive(Clone, PartialEq, Eq)]
pub struct EmailAddressGroup {
    /// Nom du groupe.
    pub name: Option<String>,
    /// Membres.
    pub addresses: Vec<EmailAddress>,
}

impl fmt::Debug for EmailAddress {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("EmailAddress").finish_non_exhaustive()
    }
}

impl fmt::Debug for EmailAddressGroup {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("EmailAddressGroup")
            .field("addresses", &self.addresses.len())
            .finish_non_exhaustive()
    }
}

impl From<&MailAddress> for EmailAddress {
    fn from(address: &MailAddress) -> Self {
        let name = address.name.as_deref().map(display_name);
        Self {
            name: name.filter(|name| !name.is_empty()),
            email: address.address.clone().unwrap_or_default(),
        }
    }
}

impl From<EmailAddress> for Value {
    fn from(EmailAddress { name, email }: EmailAddress) -> Self {
        json!({ "name": name, "email": email })
    }
}

impl From<EmailAddressGroup> for Value {
    fn from(EmailAddressGroup { name, addresses }: EmailAddressGroup) -> Self {
        json!({ "name": name, "addresses": Value::from(addresses) })
    }
}

impl FromJson for EmailAddress {
    fn from_json(value: Value) -> Option<Self> {
        let mut fields = Fields::from_json(value)?;
        let name = fields.nullable("name");
        let email = fields.required("email");
        fields
            .object(email.map(|email| Self { name, email }))
            .ok()
            .filter(Self::is_writable)
    }
}

impl FromJson for EmailAddressGroup {
    fn from_json(value: Value) -> Option<Self> {
        let mut fields = Fields::from_json(value)?;
        let name: Option<String> = fields.nullable("name");
        let addresses = fields.required("addresses");
        fields
            .object(addresses.map(|addresses| Self { name, addresses }))
            .ok()
            .filter(|group| group.name.as_deref().is_none_or(is_one_line))
    }
}

impl EmailAddress {
    /// Vrai si l'adresse s'écrit dans un champ d'en-tête sans en changer la structure. Un
    /// brouillon peut porter une adresse incomplète (RFC 8621 §4.6).
    fn is_writable(&self) -> bool {
        self.name.as_deref().is_none_or(is_one_line)
            && !self.email.is_empty()
            && !self
                .email
                .contains(|c: char| c.is_control() || matches!(c, '<' | '>'))
    }
}

fn display_name(name: &str) -> String {
    clean_text(name.trim())
}

/// Vrai pour un texte sans caractère de commande.
pub(super) fn is_one_line(text: &str) -> bool {
    !text.contains(char::is_control)
}

/// Adresses d'un champ, groupes défaits (forme `Addresses`).
pub fn addresses(entries: &[AddressEntry]) -> Vec<EmailAddress> {
    let mut addresses = Vec::with_capacity(entries.len());
    for entry in entries {
        match entry {
            AddressEntry::Mailbox(address) => addresses.push(address.into()),
            AddressEntry::Group { members, .. } => {
                addresses.extend(members.iter().map(EmailAddress::from));
            }
        }
    }
    addresses
}

/// Adresses d'un champ, groupes gardés (forme `GroupedAddresses`) : les adresses hors d'un groupe
/// qui se suivent forment un groupe sans nom.
pub fn grouped_addresses(entries: &[AddressEntry]) -> Vec<EmailAddressGroup> {
    let mut groups: Vec<EmailAddressGroup> = Vec::new();
    // Vrai si le dernier groupe réunit des adresses hors groupe
    let mut loose = false;
    for entry in entries {
        match entry {
            AddressEntry::Mailbox(address) => {
                let address = EmailAddress::from(address);
                match groups.last_mut().filter(|_| loose) {
                    Some(group) => group.addresses.push(address),
                    None => groups.push(EmailAddressGroup {
                        name: None,
                        addresses: vec![address],
                    }),
                }
                loose = true;
            }
            AddressEntry::Group { name, members } => {
                groups.push(EmailAddressGroup {
                    name: Some(display_name(name)),
                    addresses: members.iter().map(EmailAddress::from).collect(),
                });
                loose = false;
            }
        }
    }
    groups
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn refuse_ce_qui_casse_l_en_tete() {
        for (value, valid) in [
            (json!({"name": "Joe", "email": "joe@example.com"}), true),
            (json!({"email": "joe"}), true),
            (json!({"name": "Joe\r\nBcc: x", "email": "joe@x"}), false),
            (json!({"name": null, "email": "a@b>, <c@d"}), false),
            (json!({"name": null, "email": ""}), false),
            (json!({"name": "Joe"}), false),
            (json!({"email": "joe@x", "autre": 1}), false),
        ] {
            assert_eq!(
                EmailAddress::from_json(value.clone()).is_some(),
                valid,
                "{value}"
            );
        }
        assert!(EmailAddressGroup::from_json(json!({"name": "a\nb", "addresses": []})).is_none());
    }

    #[test]
    fn ne_trace_ni_nom_ni_adresse() {
        let group =
            EmailAddressGroup::from_json(json!({"name": "Amis", "addresses": [{"email": "a@b"}]}))
                .unwrap();
        let written = format!("{group:?} {:?}", group.addresses);
        assert!(
            !written.contains("Amis") && !written.contains("a@b"),
            "{written}"
        );
    }
}
