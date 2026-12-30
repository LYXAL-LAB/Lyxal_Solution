// SPDX-License-Identifier: AGPL-3.0-only

//! Ce que `FETCH` lit sans ouvrir le fichier, et ce qu'il fait des octets lus (plan du lot 8,
//! §9.2 à §9.4) :
//!
//! * `ENVELOPE` et `BODYSTRUCTURE` rebâtis depuis l'enveloppe et la structure rangées en base
//!   (décision M8) ; l'écriture est celle de `lyxal_mail_proto::imap::response::envelope`
//!   (portée de Stalwart) ;
//! * plage d'octets d'une section (`BODY[1.2]`, `BODY[HEADER]`, `BODY[2.MIME]`…) d'après les
//!   positions des parties, pour ne déchiffrer que les segments utiles ;
//! * champs choisis d'un en-tête (`HEADER.FIELDS`, `.NOT`) ;
//! * décodage `BINARY` (Base64, quoted-printable).
//!
//! Écrit pour Lyxal OS sur le modèle de Stalwart (`imap/src/op/fetch/section.rs`) et de la RFC
//! 9051 §6.4.5 ; les types de Stalwart (`email::message::metadata`) n'ont pas d'équivalent ici,
//! la navigation est donc écrite sur `lyxal_mail_proto::mime`.

use base64::Engine as _;
use lyxal_mail_proto::imap::response::fetch::Section;
use lyxal_mail_proto::mime::{
    AddressEntry, BodyPart, EmbeddedMessage, Envelope, MailAddress, Parameter, PartBody,
    PartPosition,
};
use lyxal_surreal::Value;
use std::ops::Range;
use time::{OffsetDateTime, UtcOffset};

use crate::models::{EnvelopeAddress, MessageEnvelope};

fn text(object: &surrealdb::types::Object, key: &str) -> Option<String> {
    match object.get(key) {
        Some(Value::String(value)) => Some(value.clone()),
        _ => None,
    }
}

fn number(object: &surrealdb::types::Object, key: &str) -> Option<u64> {
    match object.get(key) {
        Some(Value::Number(value)) => value.to_int().and_then(|n| u64::try_from(n).ok()),
        _ => None,
    }
}

fn flag(object: &surrealdb::types::Object, key: &str) -> bool {
    matches!(object.get(key), Some(Value::Bool(true)))
}

fn strings(object: &surrealdb::types::Object, key: &str) -> Vec<String> {
    match object.get(key) {
        Some(Value::Array(items)) => items
            .iter()
            .filter_map(|item| match item {
                Value::String(value) => Some(value.clone()),
                _ => None,
            })
            .collect(),
        _ => Vec::new(),
    }
}

fn parameters(object: &surrealdb::types::Object, key: &str) -> Vec<Parameter> {
    match object.get(key) {
        Some(Value::Array(items)) => items
            .iter()
            .filter_map(|item| match item {
                Value::Object(parameter) => Some(Parameter {
                    name: text(parameter, "name")?,
                    value: text(parameter, "value").unwrap_or_default(),
                }),
                _ => None,
            })
            .collect(),
        _ => Vec::new(),
    }
}

/// Adresses à plat de la base → liste d'IMAP : les membres consécutifs d'un même groupe sont
/// regroupés ; un groupe sans membre n'a que son nom.
fn address_entries(list: &[EnvelopeAddress]) -> Vec<AddressEntry> {
    let mut entries: Vec<AddressEntry> = Vec::new();
    for address in list {
        let mailbox = MailAddress {
            name: address.name.clone(),
            address: address.address.clone(),
        };
        let is_member = mailbox.name.is_some() || mailbox.address.is_some();
        match &address.group {
            None => entries.push(AddressEntry::Mailbox(mailbox)),
            Some(group) => {
                if let Some(AddressEntry::Group { name, members }) = entries.last_mut() {
                    if name == group {
                        if is_member {
                            members.push(mailbox);
                        }
                        continue;
                    }
                }
                entries.push(AddressEntry::Group {
                    name: group.clone(),
                    members: if is_member { vec![mailbox] } else { Vec::new() },
                });
            }
        }
    }
    entries
}

fn addresses_value(object: &surrealdb::types::Object, key: &str) -> Vec<AddressEntry> {
    let Some(Value::Array(items)) = object.get(key) else {
        return Vec::new();
    };
    let flat: Vec<EnvelopeAddress> = items
        .iter()
        .filter_map(|item| match item {
            Value::Object(address) => Some(EnvelopeAddress {
                name: text(address, "name"),
                address: text(address, "address"),
                group: text(address, "group"),
            }),
            _ => None,
        })
        .collect();
    address_entries(&flat)
}

/// Date de l'en-tête `Date` (rangée en date) écrite comme un champ RFC 5322, dans le fuseau de
/// l'en-tête (`offset`, en minutes ; sous-lot 9d, question Q6), en UTC sans décalage connu.
fn date_text(date: &crate::models::MailDatetime, offset: Option<i64>) -> Option<String> {
    let minutes = offset.unwrap_or(0);
    let zone = i32::try_from(minutes.checked_mul(60)?)
        .ok()
        .and_then(|seconds| UtcOffset::from_whole_seconds(seconds).ok())?;
    let local = OffsetDateTime::from_unix_timestamp(date.timestamp())
        .ok()?
        .to_offset(zone);
    const WEEKDAYS: [&str; 7] = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
    const MONTHS: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    let weekday = WEEKDAYS[usize::from(local.weekday().number_days_from_monday())];
    let month = MONTHS[usize::from(u8::from(local.month()) - 1)];
    let sign = if minutes < 0 { '-' } else { '+' };
    let absolute = minutes.unsigned_abs();
    Some(format!(
        "{weekday}, {} {month} {} {:02}:{:02}:{:02} {sign}{:02}{:02}",
        local.day(),
        local.year(),
        local.hour(),
        local.minute(),
        local.second(),
        absolute / 60,
        absolute % 60
    ))
}

/// Enveloppe d'IMAP depuis l'enveloppe rangée ; `offset` : décalage horaire de `Date`, en
/// minutes (`sent_offset`).
pub(crate) fn envelope(stored: &MessageEnvelope, offset: Option<i64>) -> Envelope {
    let list = |value: &Option<Vec<EnvelopeAddress>>| {
        address_entries(value.as_deref().unwrap_or_default())
    };
    Envelope {
        date: stored
            .date
            .as_ref()
            .and_then(|date| date_text(date, offset)),
        subject: stored.subject.clone(),
        from: list(&stored.from),
        sender: list(&stored.sender),
        reply_to: list(&stored.reply_to),
        to: list(&stored.to),
        cc: list(&stored.cc),
        bcc: list(&stored.bcc),
        message_id: stored.message_id.clone(),
        in_reply_to: stored.in_reply_to.clone().unwrap_or_default(),
        references: stored.references.clone().unwrap_or_default(),
    }
}

fn embedded_envelope(object: &surrealdb::types::Object) -> Envelope {
    Envelope {
        date: text(object, "date"),
        subject: text(object, "subject"),
        from: addresses_value(object, "from"),
        sender: addresses_value(object, "sender"),
        reply_to: addresses_value(object, "reply_to"),
        to: addresses_value(object, "to"),
        cc: addresses_value(object, "cc"),
        bcc: addresses_value(object, "bcc"),
        message_id: text(object, "message_id"),
        in_reply_to: strings(object, "in_reply_to"),
        references: strings(object, "references"),
    }
}

/// Profondeur maximale relue (celle de la lecture MIME : 20 niveaux).
const MAX_DEPTH: usize = 32;

/// Structure d'IMAP depuis la structure rangée (`crate::mime::structure`) ; `None` si elle
/// est illisible.
pub(crate) fn body_part(value: &Value) -> Option<BodyPart> {
    part_at(value, 0)
}

fn part_at(value: &Value, depth: usize) -> Option<BodyPart> {
    let Value::Object(object) = value else {
        return None;
    };
    if depth > MAX_DEPTH {
        return None;
    }
    let position = match object.get("position") {
        Some(Value::Object(offsets)) => Some(PartPosition {
            header_offset: number(offsets, "header")?,
            body_offset: number(offsets, "body")?,
            end_offset: number(offsets, "end")?,
        }),
        _ => None,
    };
    let media_type = text(object, "type")?;
    let body = if let Some(Value::Array(children)) = object.get("parts") {
        PartBody::Multipart(
            children
                .iter()
                .map(|child| part_at(child, depth + 1))
                .collect::<Option<Vec<_>>>()?,
        )
    } else if let Some(Value::Object(message)) = object.get("message") {
        let envelope = match message.get("envelope") {
            Some(Value::Object(envelope)) => embedded_envelope(envelope),
            _ => Envelope::default(),
        };
        let structure = part_at(message.get("structure")?, depth + 1)?;
        PartBody::Message(Box::new(EmbeddedMessage {
            envelope,
            structure,
        }))
    } else if media_type == "multipart" {
        PartBody::Multipart(Vec::new())
    } else {
        PartBody::Single
    };
    let size = number(object, "size").unwrap_or(0);
    Some(BodyPart {
        media_type,
        media_subtype: text(object, "subtype").unwrap_or_default(),
        parameters: parameters(object, "parameters"),
        disposition: text(object, "disposition"),
        disposition_parameters: parameters(object, "disposition_parameters"),
        file_name: text(object, "file_name"),
        content_id: text(object, "content_id"),
        description: text(object, "description"),
        languages: strings(object, "languages"),
        location: text(object, "location"),
        transfer_encoding: text(object, "transfer_encoding"),
        position,
        size,
        decoded_size: number(object, "decoded_size").unwrap_or(size),
        lines: number(object, "lines"),
        is_attachment: flag(object, "attachment"),
        malformed: flag(object, "malformed"),
        body,
    })
}

/// Ce que désigne une section.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum SectionTarget {
    /// Plage d'octets du message brut.
    Range(Range<u64>),
    /// Champs choisis d'un en-tête (plage de l'en-tête).
    HeaderFields {
        range: Range<u64>,
        not: bool,
        fields: Vec<String>,
    },
}

/// Partie désignée par des numéros (RFC 9051 §6.4.5) ; `None` si elle n'existe pas.
///
/// Chaque numéro choisit un enfant d'une multipartie, à toute profondeur. Le corps d'un
/// message (la racine, ou une partie `message/rfc822`) est numéroté comme un message : ses
/// parties si c'est une multipartie, sinon `1` pour le corps entier (`3.1` d'un message joint
/// d'une seule partie). Une partie simple autre que ce corps n'a pas de sous-partie.
pub(crate) fn locate<'a>(root: &'a BodyPart, numbers: &[u32]) -> Option<&'a BodyPart> {
    let mut node = root;
    let mut at_message_root = true;
    for &number in numbers {
        let index = usize::try_from(number.checked_sub(1)?).ok()?;
        // Contenant des numéros suivants : la partie elle-même, ou la structure du message
        // qu'elle porte ; seule la structure d'un message a un `1` sans être une multipartie
        let (container, message_body) = match &node.body {
            PartBody::Message(message) if !at_message_root => (&message.structure, true),
            _ => (node, at_message_root),
        };
        node = match &container.body {
            PartBody::Multipart(parts) => parts.get(index)?,
            _ if message_body && index == 0 => container,
            _ => return None,
        };
        at_message_root = false;
    }
    Some(node)
}

fn body_range(position: PartPosition) -> Range<u64> {
    position.body_offset..position.end_offset
}

/// Plage d'une section dans un message de `size` octets ; `None` si la partie n'existe pas,
/// si la section ne s'y applique pas (`HEADER` d'une partie qui n'est pas un message joint) ou
/// si ses positions sont inconnues (partie d'un message joint encodé) : la section est alors
/// rendue `NIL`.
pub(crate) fn section_target(
    root: Option<&BodyPart>,
    size: u64,
    sections: &[Section],
) -> Option<SectionTarget> {
    let numbers: Vec<u32> = sections
        .iter()
        .filter_map(|section| match section {
            Section::Part { num } => Some(*num),
            _ => None,
        })
        .collect();
    let specifier = sections
        .iter()
        .find(|section| !matches!(section, Section::Part { .. }));
    if numbers.is_empty() && specifier.is_none() {
        return Some(SectionTarget::Range(0..size));
    }
    let root = root?;
    // Message visé par HEADER, TEXT et HEADER.FIELDS : le message entier, ou le message joint
    // d'une partie message/rfc822
    let message_root = |numbers: &[u32]| -> Option<(Range<u64>, Range<u64>)> {
        if numbers.is_empty() {
            let position = root.position?;
            return Some((
                0..position.body_offset,
                position.body_offset..position.end_offset,
            ));
        }
        let part = locate(root, numbers)?;
        let PartBody::Message(message) = &part.body else {
            return None;
        };
        let position = message.structure.position?;
        Some((
            position.header_offset..position.body_offset,
            body_range(position),
        ))
    };
    let target = match specifier {
        None => SectionTarget::Range(body_range(locate(root, &numbers)?.position?)),
        Some(Section::Header) => SectionTarget::Range(message_root(&numbers)?.0),
        Some(Section::Text) => SectionTarget::Range(message_root(&numbers)?.1),
        Some(Section::HeaderFields { not, fields }) => SectionTarget::HeaderFields {
            range: message_root(&numbers)?.0,
            not: *not,
            fields: fields.clone(),
        },
        Some(Section::Mime) => {
            let position = locate(root, &numbers)?.position?;
            SectionTarget::Range(position.header_offset..position.body_offset)
        }
        Some(Section::Part { .. }) => return None,
    };
    // Positions incohérentes avec la taille : rien n'est lu au-delà du message
    match &target {
        SectionTarget::Range(range) | SectionTarget::HeaderFields { range, .. }
            if range.start > range.end || range.end > size =>
        {
            None
        }
        _ => Some(target),
    }
}

/// Taille maximale des champs choisis d'un en-tête de `len` octets : l'en-tête, la fin de
/// ligne ajoutée à une dernière ligne qui n'en a pas et la ligne vide de fin.
pub(crate) fn header_fields_capacity(len: usize) -> usize {
    len.saturating_add(4)
}

/// Champs d'un en-tête choisis par nom, sans égard à la casse (`HEADER.FIELDS`), ou tous sauf
/// ceux-là (`HEADER.FIELDS.NOT`) ; la ligne vide de fin est ajoutée (RFC 9051 §6.4.5).
///
/// Le tampon rendu est alloué une fois à [`header_fields_capacity`] octets.
pub(crate) fn header_fields(header: &[u8], not: bool, fields: &[String]) -> Vec<u8> {
    let mut out = Vec::with_capacity(header_fields_capacity(header.len()));
    let mut keep = false;
    for line in header.split_inclusive(|&byte| byte == b'\n') {
        let blank = line == b"\r\n" || line == b"\n";
        if blank {
            break;
        }
        if !matches!(line.first(), Some(b' ' | b'\t')) {
            let name = line
                .iter()
                .position(|&byte| byte == b':')
                .map(|end| line[..end].trim_ascii())
                .unwrap_or_default();
            let listed = fields
                .iter()
                .any(|field| field.as_bytes().eq_ignore_ascii_case(name));
            keep = !name.is_empty() && listed != not;
        }
        if keep {
            out.extend_from_slice(line);
            if !line.ends_with(b"\n") {
                out.extend_from_slice(b"\r\n");
            }
        }
    }
    out.extend_from_slice(b"\r\n");
    out
}

/// Encodage de transfert d'une partie pour `BINARY`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TransferEncoding {
    Identity,
    Base64,
    QuotedPrintable,
}

impl TransferEncoding {
    /// Encodage déclaré ; `None` pour un encodage inconnu (`NO [UNKNOWN-CTE]`).
    pub(crate) fn of(part: &BodyPart) -> Option<Self> {
        Self::named(part.transfer_encoding.as_deref())
    }

    /// Encodage d'un nom en minuscules.
    pub(crate) fn named(name: Option<&str>) -> Option<Self> {
        match name {
            None | Some("7bit" | "8bit" | "binary") => Some(Self::Identity),
            Some("base64") => Some(Self::Base64),
            Some("quoted-printable") => Some(Self::QuotedPrintable),
            Some(_) => None,
        }
    }

    /// Mémoire du décodage de `body` : capacité du tampon rendu par [`Self::decode`], alloué
    /// une fois à cette taille (aucune autre copie), à réserver avant de décoder.
    pub(crate) fn decoded_capacity(self, body: &[u8]) -> usize {
        match self {
            Self::Identity => body.len(),
            Self::Base64 => base64_capacity(body.len()),
            Self::QuotedPrintable => quoted_printable_capacity(body),
        }
    }

    /// Corps décodé (Base64 lu sans tenir compte des blancs ni du remplissage ; octets
    /// invalides ignorés, comme les lecteurs de courrier), dans un tampon de
    /// [`Self::decoded_capacity`] octets.
    pub(crate) fn decode(self, body: &[u8]) -> Vec<u8> {
        match self {
            Self::Identity => body.to_vec(),
            Self::Base64 => decode_base64(body),
            Self::QuotedPrintable => decode_quoted_printable(body),
        }
    }
}

/// Caractères Base64 décodés par morceau (multiple de 4).
const BASE64_CHUNK: usize = 4096;

/// Taille maximale du décodage Base64 de `len` octets.
fn base64_capacity(len: usize) -> usize {
    (len / 4).saturating_mul(3).saturating_add(3)
}

/// Base64 décodé par morceaux, sans copie nettoyée du corps entier : le seul grand tampon
/// est le résultat.
fn decode_base64(body: &[u8]) -> Vec<u8> {
    let engine = base64::engine::general_purpose::STANDARD_NO_PAD;
    let mut out = Vec::with_capacity(base64_capacity(body.len()));
    let mut chunk = Vec::with_capacity(BASE64_CHUNK);
    for &byte in body {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'+' | b'/') {
            chunk.push(byte);
            if chunk.len() == BASE64_CHUNK {
                if engine.decode_vec(&chunk, &mut out).is_err() {
                    return Vec::new();
                }
                chunk.clear();
            }
        }
    }
    // Reste impossible (un seul caractère de trop) : retiré
    if chunk.len() % 4 == 1 {
        chunk.pop();
    }
    if engine.decode_vec(&chunk, &mut out).is_err() {
        return Vec::new();
    }
    out
}

fn hex(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        _ => None,
    }
}

/// Taille maximale du décodage quoted-printable : le corps, plus un `\r` par fin de ligne
/// `\n` seule (écrite `\r\n`).
fn quoted_printable_capacity(body: &[u8]) -> usize {
    body.len()
        .saturating_add(body.iter().filter(|&&byte| byte == b'\n').count())
}

/// Quoted-printable (RFC 2045 §6.7) : `=XX`, fins de ligne douces `=\r\n` retirées, blancs de
/// fin de ligne retirés.
fn decode_quoted_printable(body: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(quoted_printable_capacity(body));
    for line in body.split_inclusive(|&byte| byte == b'\n') {
        let (content, eol) = match line.strip_suffix(b"\r\n") {
            Some(content) => (content, true),
            None => match line.strip_suffix(b"\n") {
                Some(content) => (content, true),
                None => (line, false),
            },
        };
        let content = content.trim_ascii_end();
        let (content, soft) = match content.strip_suffix(b"=") {
            Some(content) => (content, true),
            None => (content, false),
        };
        let mut index = 0;
        while index < content.len() {
            let byte = content[index];
            if byte == b'=' {
                if let (Some(high), Some(low)) = (
                    content.get(index + 1).copied().and_then(hex),
                    content.get(index + 2).copied().and_then(hex),
                ) {
                    out.push(high << 4 | low);
                    index += 3;
                    continue;
                }
            }
            out.push(byte);
            index += 1;
        }
        if eol && !soft {
            out.extend_from_slice(b"\r\n");
        }
    }
    out
}

#[cfg(test)]
#[allow(clippy::expect_used, clippy::unwrap_used, clippy::panic)]
mod tests {
    use super::*;
    use lyxal_mail_proto::mime::{parse, MimeLimits};

    const MESSAGE: &[u8] = b"From: Jean <jean@alpha.test>\r\n\
To: Equipe: marie@alpha.test, paul@alpha.test;, Vide:;\r\n\
Subject: Devis\r\n\
Date: Tue, 3 Nov 2026 10:00:00 +0100\r\n\
Message-ID: <m2@alpha.test>\r\n\
MIME-Version: 1.0\r\n\
Content-Type: multipart/mixed; boundary=b\r\n\
\r\n\
--b\r\n\
Content-Type: text/plain; charset=utf-8\r\n\
Content-Transfer-Encoding: quoted-printable\r\n\
\r\n\
Caf=C3=A9 =\r\n\
noir\r\n\
--b\r\n\
Content-Type: application/pdf; name=devis.pdf\r\n\
Content-Transfer-Encoding: base64\r\n\
Content-Disposition: attachment; filename=devis.pdf\r\n\
\r\n\
JVBERi0x\r\n\
--b\r\n\
Content-Type: message/rfc822\r\n\
\r\n\
From: Paul <paul@alpha.test>\r\n\
Subject: Joint\r\n\
\r\n\
Corps joint\r\n\
--b--\r\n";

    fn stored() -> (BodyPart, BodyPart) {
        let parsed = parse(MESSAGE, &MimeLimits::default()).expect("message");
        let value = crate::mime::structure(&parsed.structure);
        (
            parsed.structure,
            body_part(&value).expect("structure relue"),
        )
    }

    fn slice(target: Option<SectionTarget>) -> &'static [u8] {
        match target {
            Some(SectionTarget::Range(range)) => &MESSAGE[range.start as usize..range.end as usize],
            other => panic!("plage attendue : {other:?}"),
        }
    }

    #[test]
    fn the_stored_structure_reads_back_as_parsed() {
        let (parsed, read) = stored();
        assert_eq!(parsed, read);
    }

    #[test]
    fn sections_designate_the_bytes_of_rfc_9051() {
        let (_, root) = stored();
        let size = MESSAGE.len() as u64;
        let part = |num| Section::Part { num };
        assert_eq!(slice(section_target(Some(&root), size, &[])), MESSAGE);
        assert!(
            slice(section_target(Some(&root), size, &[Section::Header])).starts_with(b"From: Jean")
        );
        assert!(slice(section_target(Some(&root), size, &[Section::Header]))
            .ends_with(b"boundary=b\r\n\r\n"));
        assert_eq!(
            slice(section_target(Some(&root), size, &[part(1)])),
            b"Caf=C3=A9 =\r\nnoir"
        );
        assert!(
            slice(section_target(Some(&root), size, &[part(2), Section::Mime]))
                .starts_with(b"Content-Type: application/pdf")
        );
        assert!(slice(section_target(
            Some(&root),
            size,
            &[part(3), Section::Header]
        ))
        .starts_with(b"From: Paul"));
        assert_eq!(
            slice(section_target(Some(&root), size, &[part(3), Section::Text])),
            b"Corps joint"
        );
        assert_eq!(
            slice(section_target(Some(&root), size, &[part(3), part(1)])),
            b"Corps joint"
        );
        assert_eq!(section_target(Some(&root), size, &[part(9)]), None);
        assert_eq!(
            section_target(Some(&root), size, &[part(1), Section::Header]),
            None
        );
    }

    /// Multiparties imbriquées (mixed > alternative, related > alternative), message joint
    /// dans une multipartie, message joint qui contient une multipartie.
    const NESTED: &[u8] = b"From: Jean <jean@alpha.test>\r\n\
Subject: Imbrique\r\n\
MIME-Version: 1.0\r\n\
Content-Type: multipart/mixed; boundary=m\r\n\
\r\n\
--m\r\n\
Content-Type: multipart/alternative; boundary=a\r\n\
\r\n\
--a\r\n\
Content-Type: text/plain; charset=utf-8\r\n\
\r\n\
Texte\r\n\
--a\r\n\
Content-Type: text/html; charset=utf-8\r\n\
\r\n\
<p>Html</p>\r\n\
--a--\r\n\
--m\r\n\
Content-Type: application/pdf; name=devis.pdf\r\n\
Content-Transfer-Encoding: base64\r\n\
\r\n\
JVBERi0x\r\n\
--m\r\n\
Content-Type: multipart/related; boundary=r\r\n\
\r\n\
--r\r\n\
Content-Type: multipart/alternative; boundary=r2\r\n\
\r\n\
--r2\r\n\
Content-Type: text/plain\r\n\
\r\n\
Profond\r\n\
--r2--\r\n\
--r\r\n\
Content-Type: message/rfc822\r\n\
\r\n\
From: Marie <marie@alpha.test>\r\n\
Subject: Niche\r\n\
\r\n\
Corps niche\r\n\
--r--\r\n\
--m\r\n\
Content-Type: message/rfc822\r\n\
\r\n\
From: Paul <paul@alpha.test>\r\n\
Subject: Joint\r\n\
MIME-Version: 1.0\r\n\
Content-Type: multipart/mixed; boundary=j\r\n\
\r\n\
--j\r\n\
Content-Type: text/plain\r\n\
\r\n\
Texte joint\r\n\
--j\r\n\
Content-Type: application/octet-stream\r\n\
Content-Transfer-Encoding: base64\r\n\
\r\n\
YQ==\r\n\
--j--\r\n\
--m--\r\n";

    fn nested() -> BodyPart {
        let parsed = parse(NESTED, &MimeLimits::default()).expect("message");
        let value = crate::mime::structure(&parsed.structure);
        let read = body_part(&value).expect("structure relue");
        assert_eq!(parsed.structure, read);
        read
    }

    fn nested_slice(root: &BodyPart, sections: &[Section]) -> &'static [u8] {
        match section_target(Some(root), NESTED.len() as u64, sections) {
            Some(SectionTarget::Range(range)) => &NESTED[range.start as usize..range.end as usize],
            other => panic!("plage attendue pour {sections:?} : {other:?}"),
        }
    }

    fn path(numbers: &[u32], specifier: Option<Section>) -> Vec<Section> {
        numbers
            .iter()
            .map(|&num| Section::Part { num })
            .chain(specifier)
            .collect()
    }

    #[test]
    fn nested_multiparts_are_numbered_at_every_depth() {
        let root = nested();
        let body = |numbers: &[u32]| nested_slice(&root, &path(numbers, None));
        assert_eq!(body(&[1, 1]), b"Texte");
        assert_eq!(body(&[1, 2]), b"<p>Html</p>");
        assert_eq!(body(&[2]), b"JVBERi0x");
        // Profondeur 3
        assert_eq!(body(&[3, 1, 1]), b"Profond");
        // Message joint dans une multipartie imbriquée : HEADER, TEXT, n.1
        assert!(
            nested_slice(&root, &path(&[3, 2], Some(Section::Header))).starts_with(b"From: Marie")
        );
        assert_eq!(
            nested_slice(&root, &path(&[3, 2], Some(Section::Text))),
            b"Corps niche"
        );
        assert_eq!(body(&[3, 2, 1]), b"Corps niche");
        // Message joint qui contient une multipartie
        assert!(nested_slice(&root, &path(&[4], Some(Section::Header))).starts_with(b"From: Paul"));
        assert!(nested_slice(&root, &path(&[4], Some(Section::Text))).starts_with(b"--j\r\n"));
        assert_eq!(body(&[4, 1]), b"Texte joint");
        assert_eq!(body(&[4, 2]), b"YQ==");
        // MIME des parties imbriquées
        assert_eq!(
            nested_slice(&root, &path(&[1, 2], Some(Section::Mime))),
            b"Content-Type: text/html; charset=utf-8\r\n\r\n"
        );
        assert_eq!(
            nested_slice(&root, &path(&[3, 1, 1], Some(Section::Mime))),
            b"Content-Type: text/plain\r\n\r\n"
        );
        assert!(nested_slice(&root, &path(&[4, 2], Some(Section::Mime)))
            .starts_with(b"Content-Type: application/octet-stream"));
        assert!(nested_slice(&root, &path(&[1], Some(Section::Mime)))
            .starts_with(b"Content-Type: multipart/alternative"));
        // Décodage BINARY d'une partie imbriquée
        let attachment = locate(&root, &[4, 2]).expect("partie 4.2");
        assert_eq!(
            TransferEncoding::of(attachment).map(|encoding| encoding.decode(body(&[4, 2]))),
            Some(b"a".to_vec())
        );
    }

    #[test]
    fn nested_paths_out_of_range_are_nil() {
        let root = nested();
        let size = NESTED.len() as u64;
        for numbers in [
            &[1, 3][..],
            &[1, 1, 1],
            &[2, 1],
            &[3, 1, 2],
            &[3, 2, 2],
            &[4, 3],
            &[4, 1, 1],
            &[5],
            &[0],
            &[1, 0],
        ] {
            assert_eq!(
                section_target(Some(&root), size, &path(numbers, None)),
                None,
                "{numbers:?}"
            );
            assert_eq!(locate(&root, numbers), None, "{numbers:?}");
        }
        // HEADER et TEXT d'une partie qui n'est pas un message joint
        for specifier in [Section::Header, Section::Text] {
            assert_eq!(
                section_target(Some(&root), size, &path(&[1, 1], Some(specifier))),
                None
            );
        }
    }

    /// Numéros de chaque partie, écrits d'après la RFC 9051 §6.4.5 indépendamment de
    /// `locate` : enfants d'une multipartie numérotés à partir de 1 ; corps d'un message
    /// joint numéroté comme la racine d'un message.
    fn numbering<'a>(part: &'a BodyPart, prefix: &[u32], out: &mut Vec<(Vec<u32>, &'a BodyPart)>) {
        let PartBody::Multipart(children) = &part.body else {
            return;
        };
        for (index, child) in children.iter().enumerate() {
            let mut numbers = prefix.to_vec();
            numbers.push(u32::try_from(index + 1).expect("numéro"));
            out.push((numbers.clone(), child));
            match &child.body {
                PartBody::Message(message)
                    if matches!(message.structure.body, PartBody::Multipart(_)) =>
                {
                    numbering(&message.structure, &numbers, out)
                }
                PartBody::Message(message) => {
                    numbers.push(1);
                    out.push((numbers, &message.structure));
                }
                _ => numbering(child, &numbers, out),
            }
        }
    }

    #[test]
    fn numbers_follow_the_bodystructure() {
        let root = nested();
        let mut parts = Vec::new();
        numbering(&root, &[], &mut parts);
        let found: Vec<Vec<u32>> = parts.iter().map(|(numbers, _)| numbers.clone()).collect();
        assert_eq!(
            found,
            vec![
                vec![1],
                vec![1, 1],
                vec![1, 2],
                vec![2],
                vec![3],
                vec![3, 1],
                vec![3, 1, 1],
                vec![3, 2],
                vec![3, 2, 1],
                vec![4],
                vec![4, 1],
                vec![4, 2],
            ]
        );
        for (numbers, part) in &parts {
            let located = locate(&root, numbers).unwrap_or_else(|| panic!("{numbers:?}"));
            assert!(std::ptr::eq(located, *part), "{numbers:?}");
        }
        // BODYSTRUCTURE : les feuilles y sont écrites dans l'ordre des numéros (le sous-type
        // d'une multipartie suit ses enfants)
        let mut buf = Vec::new();
        lyxal_mail_proto::imap::response::fetch::DataItem::BodyStructure {
            part: &root,
            extensible: true,
            is_utf8: false,
        }
        .serialize(&mut buf);
        let text = String::from_utf8(buf).expect("UTF-8");
        // 1.1, 1.2, 2, 3.1.1 (7 octets), 3.2, 4, 4.2
        let order = [
            "\"plain\" (\"charset\"",
            "\"html\"",
            "\"pdf\"",
            "\"7bit\" 7 1",
            "\"Niche\"",
            "\"Joint\"",
            "\"octet-stream\"",
        ];
        let positions: Vec<usize> = order
            .iter()
            .map(|needle| {
                text.find(needle)
                    .unwrap_or_else(|| panic!("{needle} : {text}"))
            })
            .collect();
        assert!(positions.windows(2).all(|pair| pair[0] < pair[1]), "{text}");
    }

    #[test]
    fn header_fields_are_chosen_without_case() {
        let header = b"From: a\r\nSubject: un\r\n deux\r\nTo: b\r\n\r\n";
        let fields = vec!["subject".to_string(), "TO".to_string()];
        assert_eq!(
            header_fields(header, false, &fields),
            b"Subject: un\r\n deux\r\nTo: b\r\n\r\n"
        );
        assert_eq!(header_fields(header, true, &fields), b"From: a\r\n\r\n");
    }

    #[test]
    fn binary_decoding_of_base64_and_quoted_printable() {
        assert_eq!(decode_base64(b"JVBE\r\nRi0x"), b"%PDF-1");
        assert_eq!(decode_base64(b"YQ=="), b"a");
        assert_eq!(
            decode_quoted_printable(b"Caf=C3=A9 =\r\nnoir\r\n"),
            "Café noir\r\n".as_bytes()
        );
        let (_, root) = stored();
        let pdf = locate(&root, &[2]).expect("partie 2");
        assert_eq!(TransferEncoding::of(pdf), Some(TransferEncoding::Base64));
        let mut unknown = pdf.clone();
        unknown.transfer_encoding = Some("x-uuencode".into());
        assert_eq!(TransferEncoding::of(&unknown), None);
    }

    #[test]
    fn decoding_stays_within_its_announced_capacity() {
        // Base64 de plusieurs morceaux, lignes de 76 caractères
        let data: Vec<u8> = (0..20_000u32).map(|i| (i % 251) as u8).collect();
        let encoded = base64::engine::general_purpose::STANDARD.encode(&data);
        let mut wrapped = Vec::new();
        for line in encoded.as_bytes().chunks(76) {
            wrapped.extend_from_slice(line);
            wrapped.extend_from_slice(b"\r\n");
        }
        let decoded = TransferEncoding::Base64.decode(&wrapped);
        assert_eq!(decoded, data);
        assert_eq!(
            decoded.capacity(),
            TransferEncoding::Base64.decoded_capacity(&wrapped)
        );
        // Dernier symbole invalide : rien, comme avant le découpage en morceaux
        assert_eq!(decode_base64(b"YR"), b"");
        // Fins de ligne `\n` seules écrites `\r\n`
        let body = b"a\nb\nc=\n";
        let decoded = TransferEncoding::QuotedPrintable.decode(body);
        assert_eq!(decoded, b"a\r\nb\r\nc");
        assert!(decoded.capacity() <= TransferEncoding::QuotedPrintable.decoded_capacity(body));
        let header = b"Subject: x";
        let chosen = header_fields(header, false, &["subject".to_string()]);
        assert_eq!(chosen, b"Subject: x\r\n\r\n");
        assert_eq!(chosen.capacity(), header_fields_capacity(header.len()));
    }

    #[test]
    fn envelope_date_keeps_the_offset_of_the_header() {
        let date = crate::models::MailDatetime::from_timestamp(1_793_696_400, 0).expect("date");
        assert_eq!(
            date_text(&date, Some(60)).as_deref(),
            Some("Tue, 3 Nov 2026 10:00:00 +0100")
        );
        assert_eq!(
            date_text(&date, Some(-330)).as_deref(),
            Some("Tue, 3 Nov 2026 03:30:00 -0530")
        );
        assert_eq!(
            date_text(&date, None).as_deref(),
            Some("Tue, 3 Nov 2026 09:00:00 +0000")
        );
        // Jour changé par le fuseau
        assert_eq!(
            date_text(&date, Some(-660)).as_deref(),
            Some("Mon, 2 Nov 2026 22:00:00 -1100")
        );
    }

    #[test]
    fn envelope_groups_are_rebuilt() {
        let parsed = parse(MESSAGE, &MimeLimits::default()).expect("message");
        let stored = crate::mime::envelope(&parsed.envelope, None);
        let rebuilt = envelope(&stored, None);
        assert_eq!(rebuilt.to, parsed.envelope.to);
        assert_eq!(rebuilt.from, parsed.envelope.from);
        assert_eq!(rebuilt.subject.as_deref(), Some("Devis"));
    }
}
