// SPDX-License-Identifier: AGPL-3.0-only

//! Places, par excès, des valeurs JSON d'un message : l'appelant les réserve avant que la valeur
//! ne soit écrite. Jamais moins que ce que compte `lyxal_jmap::service::weight`.

use crate::mime::{AddressEntry, Envelope, MailAddress};

/// Valeur, sans son texte.
pub(super) const VALUE: u64 = 80;
/// Objet, sans sa valeur ni ses membres.
pub(super) const OBJECT: u64 = 640;
/// `EmailAddress`, sans ses textes.
pub(super) const ADDRESS: u64 = OBJECT + 3 * VALUE + 16;

/// Place d'un texte facultatif.
pub(super) fn text(text: Option<&str>) -> u64 {
    VALUE + text.map_or(0, |text| text.len() as u64)
}

/// Place des propriétés tirées d'une enveloppe, chacune rendue une fois.
pub fn envelope_bound(envelope: &Envelope) -> u64 {
    // Forme NFC : trois fois le texte au plus
    let address = |one: &MailAddress| {
        ADDRESS + 3 * (text(one.name.as_deref()) + text(one.address.as_deref()))
    };
    let people = [
        &envelope.from,
        &envelope.sender,
        &envelope.reply_to,
        &envelope.to,
        &envelope.cc,
        &envelope.bcc,
    ];
    let people = people.into_iter().flatten().map(|entry| match entry {
        AddressEntry::Mailbox(one) => address(one),
        AddressEntry::Group { members, .. } => members.iter().map(address).sum(),
    });
    let ids = envelope.in_reply_to.iter().chain(&envelope.references);
    let ids = ids.map(|id| text(Some(id)));
    people.chain(ids).sum::<u64>()
        + 3 * text(envelope.subject.as_deref())
        + text(envelope.message_id.as_deref())
        + 12 * VALUE
}
