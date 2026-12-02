// SPDX-License-Identifier: AGPL-3.0-only

//! Clés de tri d'un message (`SORT` d'IMAP, RFC 5256 §3 ; `SORT=DISPLAY`, RFC 5957), calculées
//! une fois à la lecture et rangées avec le message (plan du lot 9, §5.2, décision R6).
//!
//! * `FROM`, `TO`, `CC` : partie locale (`addr-mailbox`) de la première adresse du champ, en
//!   minuscules ASCII (comparaison `i;ascii-casemap`) ;
//! * `DISPLAYFROM`, `DISPLAYTO` : nom affiché de la première adresse, sinon l'adresse entière,
//!   en minuscules Unicode simples (approche de `i;unicode-casemap`, RFC 5051) ;
//! * chaque clé coupée à [`MAX_SORT_KEY_BYTES`] octets, à une limite de caractère : deux clés
//!   égales sur leurs 64 premiers octets sont égales pour le tri (départagées par le numéro de
//!   séquence, RFC 5256 §3) ;
//! * première adresse : la première qui porte une adresse (membres des groupes compris, groupes
//!   vides passés) ; aucune : clé absente, triée comme la chaîne vide.
//!
//! Écrit pour Lyxal OS, sans code repris.

use super::{AddressEntry, Envelope, MailAddress};

/// Longueur maximale d'une clé de tri, en octets.
pub const MAX_SORT_KEY_BYTES: usize = 64;

/// Clés de tri d'un message ; une clé absente se trie comme la chaîne vide.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SortKeys {
    /// `FROM` : partie locale de la première adresse de `From`.
    pub from: Option<String>,
    /// `TO` : partie locale de la première adresse de `To`.
    pub to: Option<String>,
    /// `CC` : partie locale de la première adresse de `Cc`.
    pub cc: Option<String>,
    /// `DISPLAYFROM` : nom affiché de la première adresse de `From`, sinon l'adresse.
    pub display_from: Option<String>,
    /// `DISPLAYTO` : nom affiché de la première adresse de `To`, sinon l'adresse.
    pub display_to: Option<String>,
}

impl SortKeys {
    /// Clés d'une enveloppe.
    pub fn from_envelope(envelope: &Envelope) -> Self {
        let from = first_address(&envelope.from);
        let to = first_address(&envelope.to);
        Self {
            from: from.and_then(mailbox_key),
            to: to.and_then(mailbox_key),
            cc: first_address(&envelope.cc).and_then(mailbox_key),
            display_from: from.and_then(display_key),
            display_to: to.and_then(display_key),
        }
    }
}

/// Première adresse d'un champ qui porte une adresse.
fn first_address(entries: &[AddressEntry]) -> Option<&MailAddress> {
    entries
        .iter()
        .flat_map(|entry| match entry {
            AddressEntry::Mailbox(mailbox) => std::slice::from_ref(mailbox),
            AddressEntry::Group { members, .. } => members.as_slice(),
        })
        .find(|address| {
            address
                .address
                .as_deref()
                .is_some_and(|text| !text.trim().is_empty())
        })
}

/// `addr-mailbox` : texte avant le dernier `@` (l'adresse entière sans `@`), minuscules ASCII.
fn mailbox_key(address: &MailAddress) -> Option<String> {
    let text = address.address.as_deref()?.trim();
    let local = text.rsplit_once('@').map_or(text, |(local, _)| local);
    let key = cut(local, MAX_SORT_KEY_BYTES).to_ascii_lowercase();
    (!key.is_empty()).then_some(key)
}

/// Nom affiché (blancs ramenés à une espace), sinon l'adresse ; minuscules Unicode.
fn display_key(address: &MailAddress) -> Option<String> {
    let name = address
        .name
        .as_deref()
        .map(|name| name.split_whitespace().collect::<Vec<_>>().join(" "))
        .filter(|name| !name.is_empty());
    let text = name.or_else(|| {
        address
            .address
            .as_deref()
            .map(|text| text.trim().to_string())
    })?;
    // Minuscules d'abord (un caractère peut s'allonger), coupe ensuite
    let key = cut(&text.to_lowercase(), MAX_SORT_KEY_BYTES).to_string();
    (!key.is_empty()).then_some(key)
}

/// `text` coupé à `max` octets au plus, à une limite de caractère.
fn cut(text: &str, max: usize) -> &str {
    if text.len() <= max {
        return text;
    }
    let mut end = max;
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    &text[..end]
}

#[cfg(test)]
#[allow(clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;

    fn mailbox(name: Option<&str>, address: Option<&str>) -> MailAddress {
        MailAddress {
            name: name.map(str::to_string),
            address: address.map(str::to_string),
        }
    }

    #[test]
    fn keys_follow_rfc_5256_and_5957() {
        let envelope = Envelope {
            from: vec![AddressEntry::Mailbox(mailbox(
                Some("  Élodie   Martin "),
                Some("Elodie.Martin@Alpha.test"),
            ))],
            to: vec![
                AddressEntry::Group {
                    name: "Vide".into(),
                    members: Vec::new(),
                },
                AddressEntry::Group {
                    name: "Equipe".into(),
                    members: vec![mailbox(None, Some("PAUL@alpha.test"))],
                },
            ],
            cc: vec![AddressEntry::Mailbox(mailbox(Some("Sans adresse"), None))],
            ..Envelope::default()
        };
        let keys = SortKeys::from_envelope(&envelope);
        assert_eq!(keys.from.as_deref(), Some("elodie.martin"));
        assert_eq!(keys.display_from.as_deref(), Some("élodie martin"));
        assert_eq!(keys.to.as_deref(), Some("paul"));
        assert_eq!(keys.display_to.as_deref(), Some("paul@alpha.test"));
        assert_eq!(keys.cc, None);
        assert_eq!(
            SortKeys::from_envelope(&Envelope::default()),
            SortKeys::default()
        );
    }

    #[test]
    fn keys_are_cut_at_a_character_boundary() {
        let long = format!("{}@x.test", "é".repeat(40));
        let envelope = Envelope {
            from: vec![AddressEntry::Mailbox(mailbox(
                Some(&"Ж".repeat(50)),
                Some(&long),
            ))],
            ..Envelope::default()
        };
        let keys = SortKeys::from_envelope(&envelope);
        let display = keys.display_from.expect("nom");
        assert_eq!(display.len(), MAX_SORT_KEY_BYTES);
        assert_eq!(display.chars().count(), 32);
        // Partie locale non ASCII : coupée au caractère, minuscules ASCII seules
        let from = keys.from.expect("adresse");
        assert!(from.len() <= MAX_SORT_KEY_BYTES && from.len() >= MAX_SORT_KEY_BYTES - 1);
        assert!(from.chars().all(|c| c == 'é'));
        // Adresse sans @ : l'adresse entière
        let bare = Envelope {
            to: vec![AddressEntry::Mailbox(mailbox(None, Some("Postmaster")))],
            ..Envelope::default()
        };
        assert_eq!(
            SortKeys::from_envelope(&bare).to.as_deref(),
            Some("postmaster")
        );
    }
}
