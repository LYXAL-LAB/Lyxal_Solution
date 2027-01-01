// SPDX-License-Identifier: AGPL-3.0-only

//! Écriture d'un message créé par `Email/set` (RFC 8621 §4.6), par `mail-builder`.

use std::borrow::Cow;
use std::collections::BTreeSet;
use std::fmt;
use std::io;

use mail_builder::headers::address::Address;
use mail_builder::headers::message_id::MessageId;
use mail_builder::headers::raw::Raw;
use mail_builder::headers::text::Text;
use mail_builder::headers::url::URL;
use mail_builder::headers::HeaderType;
use mail_builder::mime::{BodyPart, MimePart};
use mail_builder::MessageBuilder;
use serde_json::Value;
use time::OffsetDateTime;

use super::address::{EmailAddress, EmailAddressGroup};
use super::draft::{Draft, DraftContent, DraftHeader, DraftPart, MAX_PARTS};
use super::email::BLOB_NOT_FOUND;
use super::header::HeaderValue;
use lyxal_jmap::error::SetError;
use lyxal_jmap::types::Id;

/// Longueur d'une ligne au plus, en octets (RFC 5322 §2.1.1).
const MAX_LINE_BYTES: usize = 998;
/// Mémoire d'une écriture hors du message : tampon de `mail-builder` (64 Kio au plus) et en-têtes.
const BUFFER_MEMORY: u64 = 128 * 1024;
/// Mémoire d'une partie, à écrire puis relue : plus lourde que ses octets quand elle est petite.
const PART_MEMORY: u64 = 2 * 1024;
/// Ce que [`Draft::build_memory`] compte en plus du message et de sa structure, au plus.
pub const BUILD_OVERHEAD: u64 = BUFFER_MEMORY + (MAX_PARTS as u64) * PART_MEMORY;

/// Ce que l'appelant fournit pour écrire un message.
#[derive(Clone, Copy)]
pub struct BuildOptions<'a> {
    /// Identifiant du message sans `<>`, si le client n'en donne pas.
    pub message_id: &'a str,
    /// Date du message, si le client n'en donne pas.
    pub date: OffsetDateTime,
    /// Début des séparateurs de parties : lettres et chiffres, tirés au sort pour chaque message
    /// (128 bits au moins) afin qu'aucun contenu ne puisse les porter.
    pub boundary: &'a str,
    /// Taille du message au plus, en octets.
    pub max_bytes: usize,
}

impl fmt::Debug for BuildOptions<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("BuildOptions")
            .field("max_bytes", &self.max_bytes)
            .finish_non_exhaustive()
    }
}

impl Draft {
    /// Blobs dont [`Draft::build`] a besoin, chacun une fois.
    pub fn blob_ids(&self) -> BTreeSet<&Id> {
        let mut ids = BTreeSet::new();
        let mut parts: Vec<&DraftPart> = self.body.iter().collect();
        while let Some(part) = parts.pop() {
            match &part.content {
                DraftContent::Text(_) => {}
                DraftContent::Blob(id) => {
                    ids.insert(id);
                }
                DraftContent::Multipart(children) => parts.extend(children),
            }
        }
        ids
    }

    /// Taille du message que [`Draft::build`] écrira, par excès, et nombre de ses parties. `size` rend la taille d'un blob.
    fn written_size(&self, size: impl Fn(&Id) -> u64) -> (u64, u64) {
        // Base64 et ses fins de ligne : 1,37 octet par octet ; texte en `quoted-printable` : 3, et
        // ses coupures de ligne
        let mut written = 4 * self.headers.iter().map(DraftHeader::length).sum::<u64>() + 4_096;
        let mut parts: Vec<&DraftPart> = self.body.iter().collect();
        let mut count = 0;
        while let Some(part) = parts.pop() {
            count += 1;
            written += 1_024 + 4 * part.headers.iter().map(DraftHeader::length).sum::<u64>();
            match &part.content {
                DraftContent::Text(text) => written += 13 * (text.len() as u64) / 4,
                DraftContent::Blob(id) => {
                    written = written.saturating_add(size(id).saturating_mul(11) / 8);
                }
                DraftContent::Multipart(children) => parts.extend(children),
            }
        }
        (written, count)
    }

    /// Mémoire que [`Draft::build`] prend, puis celle du message écrit et de sa structure relue :
    /// au plus deux fois `max_bytes`, et [`BUILD_OVERHEAD`]. `size` rend la taille d'un blob.
    pub fn build_memory(&self, max_bytes: u64, size: impl Fn(&Id) -> u64) -> u64 {
        let (written, parts) = self.written_size(size);
        let message = written.min(max_bytes).saturating_mul(2);
        message.saturating_add(BUFFER_MEMORY + parts * PART_MEMORY)
    }

    /// Écrit le message. `blob` rend les octets d'un blob, `None` s'il est introuvable.
    ///
    /// # Errors
    ///
    /// `blobNotFound` avec les blobs introuvables, `tooLarge` au-delà de `max_bytes`.
    pub fn build<'a>(
        self,
        options: &BuildOptions<'a>,
        blob: impl Fn(&Id) -> Option<&'a [u8]>,
    ) -> Result<Vec<u8>, SetError> {
        let missing: Vec<Value> = self
            .blob_ids()
            .into_iter()
            .filter(|id| blob(id).is_none())
            .map(|id| id.as_str().into())
            .collect();
        if !missing.is_empty() {
            return Err(SetError::new(BLOB_NOT_FOUND).with("notFound", missing));
        }
        let max_bytes = options.max_bytes;
        let (written, _) = self.written_size(|id| blob(id).map_or(0, |bytes| bytes.len() as u64));
        let written = usize::try_from(written).unwrap_or(usize::MAX);
        let mut writer = PartWriter {
            blob,
            boundary: options.boundary,
            multiparts: 0,
            left: max_bytes,
        };
        let too_large = || SetError::new(SetError::TOO_LARGE).with("maxSize", max_bytes);
        let body = match self.body {
            Some(body) => writer.part(body).ok_or_else(too_large)?,
            None => MimePart::new("text/plain", ""),
        };

        let mut message = MessageBuilder::new().body(body);
        let has = |name: &str| self.headers.iter().any(|header| header.name == name);
        if !has("Date") {
            message = message.header("Date", Raw::new(rfc5322_date(options.date)));
        }
        if !has("Message-ID") {
            message = message.message_id(options.message_id);
        }
        for header in self.headers {
            message = message.header(header.name, header_type(header.value));
        }
        // La place entière d'abord : le tampon ne double pas en grandissant
        let mut raw = Bounded {
            bytes: Vec::with_capacity(written.min(max_bytes)),
            max_bytes,
        };
        message.write_to(&mut raw).map_err(|_| too_large())?;
        Ok(raw.bytes)
    }
}

/// Message écrit, arrêté à `max_bytes`.
struct Bounded {
    bytes: Vec<u8>,
    max_bytes: usize,
}

impl io::Write for Bounded {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        if bytes.len() > self.max_bytes - self.bytes.len() {
            return Err(io::ErrorKind::FileTooLarge.into());
        }
        self.bytes.extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

struct PartWriter<'a, F> {
    blob: F,
    boundary: &'a str,
    multiparts: usize,
    /// Octets de contenu encore permis : compté avant d'écrire, un même blob pouvant servir
    /// plusieurs fois.
    left: usize,
}

impl<'a, F: Fn(&Id) -> Option<&'a [u8]>> PartWriter<'a, F> {
    /// `None` si le contenu est trop grand. La récursion suit l'arbre du brouillon, dont la
    /// profondeur est bornée à la lecture.
    fn part(&mut self, part: DraftPart) -> Option<MimePart<'a>> {
        let mut content_type = part.content_type;
        let mut content_type_name = "Content-Type";
        let mut encoding = None;
        let contents = match part.content {
            DraftContent::Text(text) => {
                self.left = self.left.checked_sub(text.len())?;
                if content_type.is_text() {
                    BodyPart::Text(text.into())
                } else {
                    BodyPart::Binary(text.into_bytes().into())
                }
            }
            DraftContent::Blob(id) => {
                let bytes = (self.blob)(&id).unwrap_or_default();
                self.left = self.left.checked_sub(bytes.len())?;
                if content_type.c_type.starts_with("message/") {
                    // Un message joint ne s'encode pas (RFC 2046 §5.2.1), sauf s'il ne passerait
                    // pas tel quel
                    encoding = identity_encoding(bytes);
                } else if content_type.is_text() {
                    // `mail-builder` normalise les fins de ligne d'un `Content-Type: text/…` ;
                    // sous une autre casse il écrit les octets exacts, en base64
                    content_type_name = "Content-type";
                }
                BodyPart::Binary(bytes.into())
            }
            DraftContent::Multipart(children) => {
                let boundary = format!("{}_{}", self.boundary, self.multiparts);
                self.multiparts += 1;
                content_type = content_type.attribute("boundary", boundary);
                let children = children.into_iter().map(|child| self.part(child));
                BodyPart::Multipart(children.collect::<Option<_>>()?)
            }
        };
        let mut headers: Vec<(Cow<'a, str>, HeaderType<'a>)> =
            vec![(content_type_name.into(), content_type.into())];
        headers.extend(
            part.disposition
                .map(|value| ("Content-Disposition".into(), value.into())),
        );
        headers.extend(
            encoding.map(|value| ("Content-Transfer-Encoding".into(), Raw::new(value).into())),
        );
        headers.extend(
            part.headers
                .into_iter()
                .map(|header| (header.name, header_type(header.value))),
        );
        Some(MimePart { headers, contents })
    }
}

impl DraftHeader {
    /// Longueur du nom et de la valeur, avant encodage.
    fn length(&self) -> u64 {
        let texts = |texts: &[String]| texts.iter().map(|text| text.len() + 8).sum::<usize>();
        let addresses = |addresses: &[EmailAddress]| {
            addresses
                .iter()
                .map(|address| {
                    address.name.as_ref().map_or(0, String::len) + address.email.len() + 8
                })
                .sum::<usize>()
        };
        let value = match &self.value {
            HeaderValue::Raw(text) | HeaderValue::Text(text) => text.len(),
            HeaderValue::MessageIds(items) | HeaderValue::Urls(items) => texts(items),
            HeaderValue::Addresses(items) => addresses(items),
            HeaderValue::GroupedAddresses(groups) => groups
                .iter()
                .map(|group| {
                    group.name.as_ref().map_or(0, String::len) + 8 + addresses(&group.addresses)
                })
                .sum(),
            HeaderValue::Date(_) => 32,
        };
        (self.name.len() + value) as u64 + 16
    }
}

/// `7bit` ou `8bit` si ces octets s'écrivent tels quels dans un message : lignes de 998 octets au
/// plus finies par CRLF, sans octet nul.
fn identity_encoding(bytes: &[u8]) -> Option<&'static str> {
    let mut start = 0;
    for at in memchr::memchr3_iter(b'\r', b'\n', 0, bytes) {
        let is_end = match bytes.get(at) {
            Some(b'\r') => bytes.get(at + 1) == Some(&b'\n'),
            Some(b'\n') => at > 0 && bytes.get(at - 1) == Some(&b'\r'),
            _ => false,
        };
        if !is_end || at.saturating_sub(start) > MAX_LINE_BYTES + 1 {
            return None;
        }
        if bytes.get(at) == Some(&b'\n') {
            start = at + 1;
        }
    }
    (bytes.len() - start <= MAX_LINE_BYTES).then_some(if bytes.is_ascii() {
        "7bit"
    } else {
        "8bit"
    })
}

fn header_type(value: HeaderValue) -> HeaderType<'static> {
    match value {
        HeaderValue::Raw(raw) => Raw::new(raw.trim_start_matches([' ', '\t']).to_owned()).into(),
        HeaderValue::Text(text) => Text::new(text).into(),
        HeaderValue::Addresses(addresses) => address_list(addresses).into(),
        HeaderValue::GroupedAddresses(groups) => {
            Address::new_list(groups.into_iter().map(group).collect()).into()
        }
        HeaderValue::MessageIds(ids) => MessageId::new_list(ids.into_iter()).into(),
        HeaderValue::Urls(urls) => URL::new_list(urls.into_iter()).into(),
        HeaderValue::Date(date) => Raw::new(rfc5322_date(date.get())).into(),
    }
}

fn address_list(addresses: Vec<EmailAddress>) -> Address<'static> {
    Address::new_list(
        addresses
            .into_iter()
            .map(|EmailAddress { name, email }| Address::new_address(name, email))
            .collect(),
    )
}

fn group(EmailAddressGroup { name, addresses }: EmailAddressGroup) -> Address<'static> {
    let addresses = address_list(addresses);
    match name {
        Some(name) => Address::new_group(Some(name), vec![addresses]),
        None => addresses,
    }
}

/// Date au format de la RFC 5322 §3.3, dans son fuseau.
fn rfc5322_date(date: OffsetDateTime) -> String {
    let weekday = date.weekday().to_string();
    let month = date.month().to_string();
    let (hours, minutes, _) = date.offset().as_hms();
    let sign = if date.offset().is_negative() {
        '-'
    } else {
        '+'
    };
    format!(
        "{weekday:.3}, {} {month:.3} {:04} {:02}:{:02}:{:02} {sign}{:02}{:02}",
        date.day(),
        date.year(),
        date.hour(),
        date.minute(),
        date.second(),
        hours.unsigned_abs(),
        minutes.unsigned_abs(),
    )
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::super::blob::BlobRef;
    use super::super::body::{body_value, part_content, BodyStructure, RawPart};
    use super::super::draft::{EmailCreate, MAX_PART_DEPTH};
    use super::super::email::{BodyArguments, EmailProperty};
    use super::super::header::{HeaderFields, HeaderProperty};
    use super::*;
    use crate::mime::{self, MimeLimits, ParsedMessage};
    use lyxal_jmap::fields::{Fields, FromJson};
    use serde_json::json;
    use time::macros::datetime;

    const OPTIONS: BuildOptions<'_> = BuildOptions {
        message_id: "genere@lyxal.example",
        date: datetime!(2026-01-02 03:04:05 -9:30),
        boundary: "b0b0",
        max_bytes: 1_000_000,
    };

    fn draft(given: Value) -> Draft {
        let mut email = json!({"mailboxIds": {"2ea1ca41b38e": true}});
        let given = given.as_object().unwrap().clone();
        email.as_object_mut().unwrap().extend(given);
        let read = EmailCreate::read(Fields::from_json(email).unwrap());
        read.unwrap().draft
    }

    fn build(given: Value) -> String {
        let raw = draft(given).build(&OPTIONS, |id| match id.as_str() {
            "image" => Some(b"\x89PNG\0"),
            "texte" => Some(b"exact\nligne\r"),
            "message" => Some(b"Subject: joint\r\n\r\nbonjour\r\n"),
            "message-lf" => Some(b"Subject: joint\n\nbonjour"),
            _ => None,
        });
        String::from_utf8(raw.unwrap()).unwrap()
    }

    fn parse(raw: &str) -> ParsedMessage {
        mime::parse(raw.as_bytes(), &MimeLimits::default()).unwrap()
    }

    fn lines(raw: &str) -> Vec<&str> {
        raw.split("\r\n").collect()
    }

    #[test]
    fn rejoue_le_brouillon_en_texte_de_la_rfc() {
        // RFC 8621 §4.10, « k192 »
        let raw = build(json!({
            "keywords": {"$seen": true, "$draft": true},
            "from": [{"name": "Joe Bloggs", "email": "joe@example.com"}],
            "subject": "World domination",
            "receivedAt": "2018-07-10T01:03:11Z",
            "sentAt": "2018-07-10T11:03:11+10:00",
            "bodyStructure": {
                "type": "text/plain", "partId": "bd48", "header:Content-Language": "en"
            },
            "bodyValues": {"bd48": {
                "value": "I have the most brilliant plan.  What we do is, we",
                "isTruncated": false
            }}
        }));
        assert_eq!(
            lines(&raw),
            [
                "Message-ID: <genere@lyxal.example>",
                "Date: Tue, 10 Jul 2018 11:03:11 +1000",
                "From: \"Joe Bloggs\" <joe@example.com>",
                "Subject: World domination",
                "Content-Language: en",
                "MIME-Version: 1.0",
                "Content-Type: text/plain; charset=\"utf-8\"",
                "Content-Transfer-Encoding: 7bit",
                "",
                "I have the most brilliant plan.  What we do is, we",
            ]
        );
    }

    #[test]
    fn rejoue_le_brouillon_en_html_de_la_rfc() {
        // RFC 8621 §4.10, « k1546 »
        let html = "<!DOCTYPE html><html><body>\n<div>I have the most <b>brilliant</b> plan.\
            </div></body></html>";
        let raw = build(json!({
            "from": [{"name": "Joe Bloggs", "email": "joe@example.com"}],
            "to": [{"name": "John", "email": "john@example.com"}],
            "bodyStructure": {"type": "multipart/alternative", "subParts": [
                {"partId": "a49d", "type": "text/html", "header:Content-Language": "en"},
                {"partId": "bd48", "type": "text/plain", "header:Content-Language": "en"}
            ]},
            "bodyValues": {
                "bd48": {"value": "I have the most brilliant plan.", "isTruncated": false},
                "a49d": {"value": html, "isTruncated": false}
            }
        }));
        let message = parse(&raw);
        let mime::PartBody::Multipart(parts) = &message.structure.body else {
            unreachable!();
        };
        assert_eq!(message.structure.media_subtype, "alternative");
        assert_eq!(parts.len(), 2);
        let body = RawPart::of(raw.as_bytes(), &parts[0]).body.unwrap();
        assert_eq!(body_value(&parts[0], body, None).value, html);
    }

    #[test]
    fn ecrit_un_fichier_donne_en_texte() {
        let raw = build(json!({
            "textBody": [{"partId": "1"}],
            "attachments": [{"partId": "2", "type": "application/json", "name": "a.json"}],
            "bodyValues": {"1": {"value": "a"}, "2": {"value": "{\"é\":1}\n"}}
        }));
        assert!(!raw.contains("application/json; charset"), "{raw}");
        let message = parse(&raw);
        let mime::PartBody::Multipart(parts) = &message.structure.body else {
            unreachable!();
        };
        assert_eq!(parts[1].decoded_size, "{\"é\":1}\n".len() as u64);
        assert_eq!(parts[1].file_name.as_deref(), Some("a.json"));
        assert!(raw.contains("eyLDqSI6MX0K"), "{raw}");
    }

    /// Sortes des parties, un niveau par parenthèse.
    fn shape(part: &mime::BodyPart) -> String {
        match &part.body {
            mime::PartBody::Multipart(parts) => {
                let parts: Vec<String> = parts.iter().map(shape).collect();
                format!("{}({})", part.media_subtype, parts.join(" "))
            }
            _ => part.media_subtype.clone(),
        }
    }

    #[test]
    fn range_les_parties_donnees_a_part() {
        let text = json!([{"partId": "1"}]);
        let html = json!([{"partId": "2"}]);
        let image = json!({"blobId": "image", "type": "image/png", "cid": "i@x"});
        let file = json!({"blobId": "image", "disposition": "attachment", "name": "é.bin"});
        let values = json!({"1": {"value": "un"}, "2": {"value": "<p>deux"}});
        for (given, expected) in [
            (json!({}), "plain"),
            (json!({"textBody": text}), "plain"),
            (
                json!({"textBody": text, "htmlBody": html}),
                "alternative(plain html)",
            ),
            (
                json!({"textBody": text, "htmlBody": html, "attachments": [file, image]}),
                "mixed(alternative(plain related(html png)) octet-stream)",
            ),
            (
                json!({"textBody": text, "attachments": [image]}),
                "mixed(plain png)",
            ),
            (json!({"attachments": [file]}), "mixed(octet-stream)"),
        ] {
            let mut full = given.clone();
            full["bodyValues"] = values.clone();
            let raw = build(full);
            let message = parse(&raw);
            assert_eq!(shape(&message.structure), expected, "{given}");
        }
    }

    #[test]
    fn relit_les_proprietes_ecrites() {
        let part = json!({
            "blobId": "image", "type": "image/png", "name": "été, 1.png",
            "disposition": "inline", "cid": "i@x", "language": ["fr", "en"],
            "location": "https://example.com/i.png", "header:X-Partie:asText": "né"
        });
        let headers = json!({
            "from": [{"name": "Élise, \"L\"", "email": "elise@example.com"}],
            "subject": "Réunion d'été",
            "messageId": ["un@example.com"],
            "references": ["zero@example.com", "un@example.com"],
            "sentAt": "2026-01-02T03:04:05-09:30",
            "header:To:asGroupedAddresses": [
                {"name": null, "addresses": [{"name": null, "email": "a@example.com"}]},
                {"name": "Amis", "addresses": [{"name": "B", "email": "b@example.com"}]}
            ],
            "header:List-Post:asURLs": ["mailto:liste@example.com"],
            "header:X-A:asText:all": ["un", "deux"],
        });
        let mut given = headers.clone();
        given["bodyStructure"] = json!({ "subParts": [part] });
        let raw = build(given);
        let message = parse(&raw);
        let fields = HeaderFields::parse(raw.as_bytes());
        for (property, expected) in headers.as_object().unwrap() {
            let read = match EmailProperty::parse(property).unwrap() {
                EmailProperty::Header(header) => header.json(&fields),
                property => property.from_envelope(&message.envelope).unwrap(),
            };
            assert_eq!(&read, expected, "{property}");
        }
        // Une image « inline » hors d'un `related` est un morceau du corps (§4.1.4)
        let structure = BodyStructure::new(&message.structure).unwrap();
        let names = part
            .as_object()
            .unwrap()
            .keys()
            .filter(|name| *name != "blobId");
        let names: Vec<&str> = names.map(String::as_str).collect();
        let mut arguments = Fields::from_json(json!({ "bodyProperties": names })).unwrap();
        let arguments = BodyArguments::read(&mut arguments).unwrap();
        let blob = BlobRef::parse(&Id::new("Ma").unwrap()).unwrap();
        let read = structure
            .property(&EmailProperty::TextBody, &arguments, &blob, |part| {
                RawPart::of(raw.as_bytes(), part)
            })
            .unwrap()
            .unwrap();
        for name in names {
            assert_eq!(read[0][name], part[name], "{name}");
        }
    }

    #[test]
    fn garde_les_octets_des_blobs() {
        let content = |blob: &str, kind: &str| {
            let raw = build(json!({
                "bodyStructure": {"subParts": [{"blobId": blob, "type": kind}]}
            }));
            let message = parse(&raw);
            let path = BlobRef::parse(&Id::new("P1_Ma").unwrap()).unwrap().part;
            let limits = MimeLimits::default();
            let content = part_content(raw.as_bytes(), &message.structure, &path, &limits);
            (content.unwrap().into_owned(), raw)
        };
        assert_eq!(content("texte", "text/plain").0, b"exact\nligne\r");
        assert_eq!(content("image", "image/png").0, b"\x89PNG\0");
        let (joined, raw) = content("message", "message/rfc822");
        assert_eq!(joined, b"Subject: joint\r\n\r\nbonjour\r\n");
        assert!(raw.contains("Content-Transfer-Encoding: 7bit"));
        let (joined, raw) = content("message-lf", "message/rfc822");
        assert_eq!(joined, b"Subject: joint\n\nbonjour");
        assert!(raw.contains("Content-Transfer-Encoding: base64"));
    }

    #[test]
    fn choisit_l_encodage_d_un_message_joint() {
        let long = "a".repeat(MAX_LINE_BYTES);
        for (bytes, expected) in [
            (String::new(), Some("7bit")),
            ("é\r\n".to_owned(), Some("8bit")),
            (format!("{long}\r\n{long}"), Some("7bit")),
            (format!("{long}a\r\n"), None),
            (format!("{long}a"), None),
            ("a\rb".to_owned(), None),
            ("\n".to_owned(), None),
            ("a\0".to_owned(), None),
            ("a\r".to_owned(), None),
        ] {
            assert_eq!(identity_encoding(bytes.as_bytes()), expected);
        }
    }

    #[test]
    fn signale_les_blobs_absents_et_la_taille() {
        let given = json!({"attachments": [
            {"blobId": "b"}, {"blobId": "image"}, {"blobId": "a"}, {"blobId": "b"}
        ]});
        let error = draft(given.clone())
            .build(&OPTIONS, |id| (id.as_str() == "image").then_some(b"x"))
            .unwrap_err();
        assert_eq!(error.kind(), BLOB_NOT_FOUND);
        assert_eq!(error.detail("notFound"), Some(&json!(["a", "b"])));

        // Un blob compte à chaque emploi, avant toute copie
        let options = BuildOptions {
            max_bytes: 399,
            ..OPTIONS
        };
        let error = draft(given)
            .build(&options, |_| Some(&[0; 100]))
            .unwrap_err();
        assert_eq!(error.kind(), SetError::TOO_LARGE);
        let error = draft(json!({})).build(
            &BuildOptions {
                max_bytes: 50,
                ..OPTIONS
            },
            |_| None,
        );
        assert_eq!(error.unwrap_err().kind(), SetError::TOO_LARGE);
    }

    #[test]
    fn relit_le_message_le_plus_profond() {
        let part = (1..MAX_PART_DEPTH).fold(
            json!({"blobId": "image"}),
            |part, _| json!({ "subParts": [part] }),
        );
        let message = parse(&build(json!({ "bodyStructure": part })));
        assert!(shape(&message.structure).contains("octet-stream"));
    }

    #[test]
    fn ecrit_la_date_et_les_noms_usuels() {
        let raw = build(json!({"header:message-id": "<a@b>", "header:x-A": " brut"}));
        assert!(raw.starts_with("Date: Fri, 2 Jan 2026 03:04:05 -0930\r\nMessage-ID: <a@b>\r\n"));
        assert!(raw.contains("\r\nx-A: brut\r\n"));
        let header = HeaderProperty::parse("header:Message-ID:all").unwrap();
        assert_eq!(header.values(&HeaderFields::parse(raw.as_bytes())).len(), 1);
    }

    #[test]
    fn annonce_la_memoire_d_un_message_avant_de_l_ecrire() {
        const BLOB: &[u8] = &[0; 70_000];
        for given in [
            json!({"subject": "é".repeat(500), "keywords": {}}),
            json!({"bodyStructure": {"type": "text/plain", "partId": "a"},
                "bodyValues": {"a": {"value": "=é\n".repeat(20_000)}}}),
            json!({"bodyStructure": {"type": "text/plain", "partId": "a"},
                "bodyValues": {"a": {"value": "日".repeat(20_000)}}}),
            json!({"attachments": [{"blobId": "gros", "type": "image/png", "name": "é".repeat(80)},
                {"blobId": "gros", "type": "text/csv"}]}),
            json!({"to": (0..200).map(|i| json!({"name": "é à", "email": format!("a{i}@b.test")}))
                .collect::<Vec<_>>()}),
        ] {
            let draft = || draft(given.clone());
            let (written, parts) = draft().written_size(|_| BLOB.len() as u64);
            let options = BuildOptions {
                max_bytes: 10_000_000,
                ..OPTIONS
            };
            let raw = draft().build(&options, |_| Some(BLOB)).unwrap();
            let size = raw.len();
            assert!(written >= size as u64, "{written} < {size}");
            // Place prise en une fois, et message arrêté à la borne : un octet de moins ne passe pas
            assert_eq!(raw.capacity() as u64, written);
            let exact = |max_bytes| {
                let options = BuildOptions {
                    max_bytes,
                    ..OPTIONS
                };
                draft().build(&options, |_| Some(BLOB))
            };
            assert_eq!(exact(size).unwrap().capacity(), size);
            assert_eq!(exact(size - 1).unwrap_err().kind(), SetError::TOO_LARGE);
            assert_eq!(
                draft().build_memory(1_000, |_| BLOB.len() as u64),
                2_000 + BUFFER_MEMORY + parts * PART_MEMORY
            );
        }
    }
}
