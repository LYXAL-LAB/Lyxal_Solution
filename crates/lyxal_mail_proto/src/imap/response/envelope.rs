// SPDX-License-Identifier: AGPL-3.0-only

//! `ENVELOPE` et `BODYSTRUCTURE` / `BODY` (RFC 9051 §7.5.2, grammaire §9) écrits depuis les
//! types de [`crate::mime`] (enveloppe et structure rangées en base par `lyxal_mail`, décision
//! I15 : sans lire le fichier du message).
//!
//! Écrit pour Lyxal OS d'après la grammaire de la RFC 9051 ; le portage de
//! `imap/src/op/fetch/structure.rs` de Stalwart, prévu par le plan pour `lyxal_mail::imap`
//! (8c), lit le message lui-même : ici, seuls les types neutres du crate sont écrits. Choix
//! repris de Stalwart (`imap-proto`, `quoted_or_literal_encoded_string`) : textes non ASCII en
//! mots encodés RFC 2047 pour une session sans UTF-8. L'écriture de la structure n'est pas
//! récursive (pile explicite) : sa pile d'appel ne dépend pas de la profondeur de la structure
//! reçue.

use super::{
    push_int, quoted_or_literal_encoded_string, quoted_or_literal_encoded_string_or_nil,
    quoted_or_literal_string, quoted_or_literal_string_or_nil,
};
use crate::mime::{AddressEntry, BodyPart, Envelope, MailAddress, Parameter, PartBody};

/// Écrit `(date subject from sender reply-to to cc bcc in-reply-to message-id)`. `Sender` et
/// `Reply-To` absents valent `From` (RFC 9051 §7.5.2).
pub fn write_envelope(buf: &mut Vec<u8>, envelope: &Envelope, is_utf8: bool) {
    buf.push(b'(');
    quoted_or_literal_string_or_nil(buf, envelope.date.as_deref());
    buf.push(b' ');
    quoted_or_literal_encoded_string_or_nil(buf, envelope.subject.as_deref(), is_utf8);
    buf.push(b' ');
    write_addresses(buf, &envelope.from, is_utf8);
    buf.push(b' ');
    let sender = if envelope.sender.is_empty() {
        &envelope.from
    } else {
        &envelope.sender
    };
    write_addresses(buf, sender, is_utf8);
    buf.push(b' ');
    let reply_to = if envelope.reply_to.is_empty() {
        &envelope.from
    } else {
        &envelope.reply_to
    };
    write_addresses(buf, reply_to, is_utf8);
    for list in [&envelope.to, &envelope.cc, &envelope.bcc] {
        buf.push(b' ');
        write_addresses(buf, list, is_utf8);
    }
    buf.push(b' ');
    if envelope.in_reply_to.is_empty() {
        buf.extend_from_slice(b"NIL");
    } else {
        let joined = envelope
            .in_reply_to
            .iter()
            .map(|id| format!("<{id}>"))
            .collect::<Vec<_>>()
            .join(" ");
        quoted_or_literal_string(buf, &joined);
    }
    buf.push(b' ');
    match &envelope.message_id {
        Some(id) => quoted_or_literal_string(buf, &format!("<{id}>")),
        None => buf.extend_from_slice(b"NIL"),
    }
    buf.push(b')');
}

fn write_addresses(buf: &mut Vec<u8>, entries: &[AddressEntry], is_utf8: bool) {
    if entries.is_empty() {
        buf.extend_from_slice(b"NIL");
        return;
    }
    buf.push(b'(');
    for entry in entries {
        match entry {
            AddressEntry::Mailbox(address) => write_address(buf, address, is_utf8),
            AddressEntry::Group { name, members } => {
                // Début de groupe : `(NIL NIL "nom" NIL)` ; fin : `(NIL NIL NIL NIL)`.
                buf.extend_from_slice(b"(NIL NIL ");
                quoted_or_literal_encoded_string(buf, name, is_utf8);
                buf.extend_from_slice(b" NIL)");
                for member in members {
                    write_address(buf, member, is_utf8);
                }
                buf.extend_from_slice(b"(NIL NIL NIL NIL)");
            }
        }
    }
    buf.push(b')');
}

/// `(nom route boîte hôte)` ; l'hôte est une chaîne vide plutôt que `NIL` (`NIL` marque un
/// groupe) ; route source obsolète (`<@route:boîte@hôte>`, RFC 5322 §4.4) rendue dans le champ
/// `adl` (RFC 9051 §7.5.2 ; script `fetch-envelope` d'`imaptest`, sous-lot 9f), `NIL` sinon.
fn write_address(buf: &mut Vec<u8>, address: &MailAddress, is_utf8: bool) {
    buf.push(b'(');
    quoted_or_literal_encoded_string_or_nil(buf, address.name.as_deref(), is_utf8);
    buf.push(b' ');
    let (route, address) = match address.address.as_deref() {
        Some(text) if text.starts_with('@') => match text.split_once(':') {
            Some((route, rest)) => (Some(route), Some(rest)),
            None => (None, Some(text)),
        },
        other => (None, other),
    };
    quoted_or_literal_string_or_nil(buf, route);
    buf.push(b' ');
    let (mailbox, host) = match address {
        Some(address) => match address.rsplit_once('@') {
            Some((local, domain)) => (Some(local), domain),
            None => (Some(address), ""),
        },
        None => (None, ""),
    };
    quoted_or_literal_string_or_nil(buf, mailbox);
    buf.push(b' ');
    quoted_or_literal_string(buf, host);
    buf.push(b')');
}

/// Travail de l'écriture de la structure (pile explicite).
enum Work<'a> {
    /// Partie à écrire.
    Part(&'a BodyPart),
    /// Fin d'un `multipart` : sous-type et extensions.
    MultipartTail(&'a BodyPart),
    /// Fin d'un message joint : lignes et extensions.
    MessageTail(&'a BodyPart),
    /// Octets fixes.
    Raw(&'static [u8]),
    /// Enveloppe d'un message joint.
    Envelope(&'a Envelope),
}

/// Partie vide écrite pour un `multipart` sans partie lisible ou un message joint illisible
/// (la grammaire exige au moins une partie).
const EMPTY_PART: &[u8] = b"(\"text\" \"plain\" NIL NIL NIL \"7bit\" 0 0)";
/// Enveloppe vide d'un message joint illisible.
const EMPTY_ENVELOPE: &[u8] = b"(NIL NIL NIL NIL NIL NIL NIL NIL NIL NIL)";

/// Écrit `BODYSTRUCTURE` (`extensible`) ou `BODY` de la partie racine.
pub fn write_body_structure(buf: &mut Vec<u8>, root: &BodyPart, extensible: bool, is_utf8: bool) {
    let mut stack = vec![Work::Part(root)];
    while let Some(work) = stack.pop() {
        match work {
            Work::Raw(bytes) => buf.extend_from_slice(bytes),
            Work::Envelope(envelope) => write_envelope(buf, envelope, is_utf8),
            Work::MultipartTail(part) => {
                buf.push(b' ');
                quoted_or_literal_string(buf, &part.media_subtype);
                if extensible {
                    buf.push(b' ');
                    write_parameters(buf, &part.parameters, is_utf8);
                    write_common_extensions(buf, part, is_utf8);
                }
                buf.push(b')');
            }
            Work::MessageTail(part) => {
                buf.push(b' ');
                push_int(buf, part.lines.unwrap_or(0));
                if extensible {
                    write_single_extensions(buf, part, is_utf8);
                }
                buf.push(b')');
            }
            Work::Part(part) => match &part.body {
                PartBody::Multipart(children) => {
                    buf.push(b'(');
                    stack.push(Work::MultipartTail(part));
                    if children.is_empty() {
                        stack.push(Work::Raw(EMPTY_PART));
                    }
                    stack.extend(children.iter().rev().map(Work::Part));
                }
                body if is_message(part) => {
                    buf.push(b'(');
                    write_body_fields(buf, part, is_utf8);
                    buf.push(b' ');
                    stack.push(Work::MessageTail(part));
                    match body {
                        PartBody::Message(message) => {
                            stack.push(Work::Part(&message.structure));
                            stack.push(Work::Raw(b" "));
                            stack.push(Work::Envelope(&message.envelope));
                        }
                        _ => {
                            stack.push(Work::Raw(EMPTY_PART));
                            stack.push(Work::Raw(b" "));
                            stack.push(Work::Raw(EMPTY_ENVELOPE));
                        }
                    }
                }
                _ => {
                    buf.push(b'(');
                    write_body_fields(buf, part, is_utf8);
                    if part.media_type == "text" {
                        buf.push(b' ');
                        push_int(buf, part.lines.unwrap_or(0));
                    }
                    if extensible {
                        write_single_extensions(buf, part, is_utf8);
                    }
                    buf.push(b')');
                }
            },
        }
    }
}

/// `message/rfc822` et `message/global` (forme `body-type-msg`).
fn is_message(part: &BodyPart) -> bool {
    part.media_type == "message"
        && (part.media_subtype == "rfc822" || part.media_subtype == "global")
}

/// `type SP sous-type SP body-fields`.
fn write_body_fields(buf: &mut Vec<u8>, part: &BodyPart, is_utf8: bool) {
    quoted_or_literal_string(buf, &part.media_type);
    buf.push(b' ');
    quoted_or_literal_string(buf, &part.media_subtype);
    buf.push(b' ');
    write_parameters(buf, &part.parameters, is_utf8);
    buf.push(b' ');
    match &part.content_id {
        Some(id) => quoted_or_literal_string(buf, &format!("<{id}>")),
        None => buf.extend_from_slice(b"NIL"),
    }
    buf.push(b' ');
    quoted_or_literal_encoded_string_or_nil(buf, part.description.as_deref(), is_utf8);
    buf.push(b' ');
    quoted_or_literal_string(buf, part.transfer_encoding.as_deref().unwrap_or("7bit"));
    buf.push(b' ');
    push_int(buf, part.size);
}

/// `body-fld-param` : `("nom" "valeur" …)` ou `NIL`.
fn write_parameters(buf: &mut Vec<u8>, parameters: &[Parameter], is_utf8: bool) {
    if parameters.is_empty() {
        buf.extend_from_slice(b"NIL");
        return;
    }
    buf.push(b'(');
    for (pos, parameter) in parameters.iter().enumerate() {
        if pos > 0 {
            buf.push(b' ');
        }
        quoted_or_literal_string(buf, &parameter.name);
        buf.push(b' ');
        quoted_or_literal_encoded_string(buf, &parameter.value, is_utf8);
    }
    buf.push(b')');
}

/// `SP body-fld-md5 SP dsp SP lang SP loc` d'une partie simple (empreinte MD5 jamais
/// calculée : `NIL`).
fn write_single_extensions(buf: &mut Vec<u8>, part: &BodyPart, is_utf8: bool) {
    buf.extend_from_slice(b" NIL");
    write_common_extensions(buf, part, is_utf8);
}

/// `SP body-fld-dsp SP body-fld-lang SP body-fld-loc`.
fn write_common_extensions(buf: &mut Vec<u8>, part: &BodyPart, is_utf8: bool) {
    buf.push(b' ');
    match &part.disposition {
        Some(disposition) => {
            buf.push(b'(');
            quoted_or_literal_string(buf, disposition);
            buf.push(b' ');
            write_parameters(buf, &part.disposition_parameters, is_utf8);
            buf.push(b')');
        }
        None => buf.extend_from_slice(b"NIL"),
    }
    buf.push(b' ');
    match part.languages.as_slice() {
        [] => buf.extend_from_slice(b"NIL"),
        [language] => quoted_or_literal_string(buf, language),
        languages => {
            buf.push(b'(');
            for (pos, language) in languages.iter().enumerate() {
                if pos > 0 {
                    buf.push(b' ');
                }
                quoted_or_literal_string(buf, language);
            }
            buf.push(b')');
        }
    }
    buf.push(b' ');
    quoted_or_literal_string_or_nil(buf, part.location.as_deref());
}
