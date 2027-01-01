// SPDX-License-Identifier: AGPL-3.0-only

//! Message à créer par `Email/set` (RFC 8621 §4.6) : contraintes de la RFC contrôlées, corps
//! rangé en un seul arbre de parties, prêt pour [`Draft::build`].

use std::borrow::Cow;
use std::collections::{HashMap, HashSet};
use std::fmt;

use mail_builder::headers::content_type::ContentType;
use serde_json::{Map, Value};

use super::email::{read_keywords, read_mailbox};
use super::header::{HeaderForm, HeaderProperty, HeaderValue};
use crate::imap::Flag;
use lyxal_jmap::error::SetError;
use lyxal_jmap::fields::{Fields, FromJson};
use lyxal_jmap::types::{Id, IdRef, UtcDate};

/// Niveaux d'imbrication des parties au plus, ceux de [`crate::mime::MimeLimits`].
pub const MAX_PART_DEPTH: usize = 20;
/// Parties d'un message au plus, niveaux ajoutés par le serveur compris.
pub const MAX_PARTS: usize = 1_000;

/// Niveaux ajoutés au plus autour d'une pièce jointe ou d'un corps donnés à part :
/// `multipart/mixed`, puis `multipart/alternative` ou `multipart/related`.
const WRAPPERS: usize = 3;
/// Longueur d'un type, d'un sous-type ou d'un paramètre au plus (RFC 6838 §4.2).
const MAX_TOKEN_BYTES: usize = 127;

/// Propriétés simples d'un message qui désignent un champ d'en-tête (§4.1.2.3 et §4.1.3).
const EMAIL_HEADERS: [(&str, &str, HeaderForm); 11] = [
    ("sentAt", "Date", HeaderForm::Date),
    ("from", "From", HeaderForm::Addresses),
    ("sender", "Sender", HeaderForm::Addresses),
    ("replyTo", "Reply-To", HeaderForm::Addresses),
    ("to", "To", HeaderForm::Addresses),
    ("cc", "Cc", HeaderForm::Addresses),
    ("bcc", "Bcc", HeaderForm::Addresses),
    ("subject", "Subject", HeaderForm::Text),
    ("messageId", "Message-ID", HeaderForm::MessageIds),
    ("inReplyTo", "In-Reply-To", HeaderForm::MessageIds),
    ("references", "References", HeaderForm::MessageIds),
];

/// Message à créer.
#[derive(Debug)]
pub struct EmailCreate {
    /// Dossier.
    pub mailbox: IdRef,
    /// Mots-clés.
    pub keywords: Vec<Flag>,
    /// Date de réception ; `None` : maintenant.
    pub received_at: Option<UtcDate>,
    /// Contenu du message.
    pub draft: Draft,
}

/// Contenu d'un message à créer.
pub struct Draft {
    pub(super) headers: Vec<DraftHeader>,
    pub(super) body: Option<DraftPart>,
}

impl fmt::Debug for Draft {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Draft")
            .field("headers", &self.headers.len())
            .finish_non_exhaustive()
    }
}

/// Champ d'en-tête à écrire.
pub(super) struct DraftHeader {
    pub(super) name: Cow<'static, str>,
    pub(super) value: HeaderValue,
}

/// Partie à écrire.
pub(super) struct DraftPart {
    pub(super) content_type: ContentType<'static>,
    pub(super) disposition: Option<ContentType<'static>>,
    pub(super) headers: Vec<DraftHeader>,
    pub(super) content: DraftContent,
}

/// Contenu d'une partie.
pub(super) enum DraftContent {
    /// Texte donné dans `bodyValues`, fins de ligne en LF ; d'un type autre que `text/*`, ses
    /// octets en UTF-8.
    Text(String),
    /// Octets d'un blob.
    Blob(Id),
    /// Parties d'un `multipart`.
    Multipart(Vec<DraftPart>),
}

impl DraftPart {
    fn multipart(subtype: &'static str, parts: Vec<DraftPart>) -> Self {
        Self {
            content_type: ContentType::new(subtype),
            disposition: None,
            headers: Vec::new(),
            content: DraftContent::Multipart(parts),
        }
    }

    /// Vrai pour une image ou un fichier montré dans le corps HTML.
    fn is_embedded(&self) -> bool {
        self.headers
            .iter()
            .any(|header| header.name.eq_ignore_ascii_case("content-id"))
            && !self
                .disposition
                .as_ref()
                .is_some_and(ContentType::is_attachment)
    }
}

impl EmailCreate {
    /// Lit un objet de `create`.
    ///
    /// # Errors
    ///
    /// `invalidProperties` avec les propriétés en cause, `tooManyKeywords` ou `tooManyMailboxes`.
    pub fn read(mut fields: Fields) -> Result<Self, SetError> {
        let mailbox = read_mailbox(&mut fields)?;
        let keywords = read_keywords(&mut fields)?.unwrap_or_default();
        let received_at = fields.nullable("receivedAt");
        let mut reason = None;
        let mut refuse = |fields: &mut Fields, name: &str, why: &'static str| {
            fields.reject(name);
            reason.get_or_insert(why);
        };

        let mut headers = Headers::default();
        for (property, name, form) in EMAIL_HEADERS {
            if let Some(Some(value)) = fields.change::<Value>(property) {
                let value = form.from_json(value).filter(|value| match value {
                    HeaderValue::MessageIds(ids) => name != "Message-ID" || ids.len() <= 1,
                    _ => true,
                });
                if !value.is_some_and(|value| headers.add(name.into(), vec![value])) {
                    refuse(&mut fields, property, "Invalid header value.");
                }
            }
        }

        let mut reader = PartReader {
            values: HashMap::new(),
            parts: WRAPPERS,
        };
        match body_values(&mut fields) {
            Ok(values) => reader.values = values,
            Err(why) => refuse(&mut fields, "bodyValues", why),
        }
        let structure = fields.value::<Value>("bodyStructure");
        let has_structure = structure.is_some();
        let mut body = None;
        if let Some(structure) = structure {
            match reader.read(structure, None, 1) {
                Ok(part) => body = Some(part),
                Err(why) => refuse(&mut fields, "bodyStructure", why),
            }
        }
        let mut lists = [Vec::new(), Vec::new(), Vec::new()];
        for ((name, only), list) in [
            ("textBody", Some("text/plain")),
            ("htmlBody", Some("text/html")),
            ("attachments", None),
        ]
        .into_iter()
        .zip(&mut lists)
        {
            let Some(parts) = fields.value::<Vec<Value>>(name) else {
                continue;
            };
            if has_structure {
                refuse(&mut fields, name, "Not allowed with bodyStructure.");
            } else if only.is_some() && parts.len() != 1 {
                refuse(&mut fields, name, "Exactly one part is required.");
            } else {
                let parts = parts
                    .into_iter()
                    .map(|part| reader.read(part, only, 1 + WRAPPERS));
                match parts.collect() {
                    Ok(parts) => *list = parts,
                    Err(why) => refuse(&mut fields, name, why),
                }
            }
        }
        if !has_structure {
            let [text, html, attachments] = lists;
            body = assemble(text, html, attachments);
        }

        headers.read(&mut fields, |name| !name.starts_with("content-"));
        // Les champs de la partie racine s'écrivent à côté de ceux du message
        for header in body.iter_mut().flat_map(|root| root.headers.drain(..)) {
            if !headers.add(header.name, vec![header.value]) {
                let name = if has_structure {
                    "bodyStructure"
                } else {
                    "textBody"
                };
                refuse(&mut fields, name, "This header field is already given.");
            }
        }

        let email = mailbox.map(|mailbox| Self {
            mailbox,
            keywords,
            received_at,
            draft: Draft {
                headers: headers.sorted(),
                body,
            },
        });
        fields.object(email).map_err(|error| match reason {
            Some(why) => error.describe(why),
            None => error,
        })
    }
}

/// Champs d'en-tête d'un message ou d'une partie, chacun donné une fois.
#[derive(Default)]
struct Headers {
    list: Vec<DraftHeader>,
    names: HashSet<String>,
}

impl Headers {
    /// Ajoute un champ, une occurrence par valeur ; `false` s'il est déjà donné. Une liste vide
    /// vaut absence.
    fn add(&mut self, name: Cow<'static, str>, values: Vec<HeaderValue>) -> bool {
        let is_new = self.names.insert(name.to_ascii_lowercase());
        let present = values.into_iter().filter(|value| match value {
            HeaderValue::Addresses(list) => !list.is_empty(),
            HeaderValue::GroupedAddresses(list) => !list.is_empty(),
            HeaderValue::MessageIds(list) | HeaderValue::Urls(list) => !list.is_empty(),
            _ => true,
        });
        self.list.extend(present.map(|value| DraftHeader {
            name: name.clone(),
            value,
        }));
        is_new
    }

    /// Lit les propriétés `header:…` restantes ; toute autre est refusée.
    fn read(&mut self, fields: &mut Fields, is_allowed: fn(&str) -> bool) {
        for (property, value) in fields.take_rest() {
            let read = HeaderProperty::parse(&property)
                .filter(|header| header.name() != "mime-version" && is_allowed(header.name()))
                .and_then(|header| {
                    let form = header.form();
                    let values = match value {
                        Value::Null => return Some(true),
                        Value::Array(values) if header.is_all() => values
                            .into_iter()
                            .map(|value| form.from_json(value))
                            .collect::<Option<Vec<_>>>()?,
                        _ if header.is_all() => return None,
                        value => vec![form.from_json(value)?],
                    };
                    Some(self.add(written(&header), values))
                });
            if read != Some(true) {
                fields.reject(property);
            }
        }
    }

    /// Champs usuels d'abord, dans leur ordre habituel.
    fn sorted(mut self) -> Vec<DraftHeader> {
        self.list.sort_by_key(|header| {
            EMAIL_HEADERS
                .iter()
                .position(|(_, name, _)| header.name.eq_ignore_ascii_case(name))
                .unwrap_or(EMAIL_HEADERS.len())
        });
        self.list
    }
}

/// Nom à écrire : celui du client, sauf pour les champs usuels, écrits dans leur casse habituelle
/// (`mail-builder` compare `Date` et `Message-ID` à la casse près).
fn written(header: &HeaderProperty) -> Cow<'static, str> {
    EMAIL_HEADERS
        .iter()
        .find(|(_, name, _)| name.eq_ignore_ascii_case(header.name()))
        .map_or_else(
            || Cow::Owned(header.written_name().to_owned()),
            |(_, name, _)| Cow::Borrowed(*name),
        )
}

/// Lit `bodyValues` : textes par `partId`, fins de ligne en LF.
fn body_values(fields: &mut Fields) -> Result<HashMap<String, String>, &'static str> {
    let Some(values) = fields.value::<Map<String, Value>>("bodyValues") else {
        return Ok(HashMap::new());
    };
    values
        .into_iter()
        .map(|(id, value)| {
            let mut fields = Fields::from_json(value).ok_or("Invalid body value.")?;
            let text: Option<String> = fields.required("value");
            for name in ["isEncodingProblem", "isTruncated"] {
                if fields.value(name) == Some(true) {
                    fields.reject(name);
                }
            }
            let text = fields.object(text).map_err(|_| "Invalid body value.")?;
            if text.contains('\0') {
                return Err("A body value contains a NUL character.");
            }
            let text = if text.contains('\r') {
                text.replace("\r\n", "\n").replace('\r', "\n")
            } else {
                text
            };
            Ok((id, text))
        })
        .collect()
}

/// Lecture des parties (`EmailBodyPart`, §4.1.4).
struct PartReader {
    /// Textes pas encore employés : un `partId` désigne une seule partie.
    values: HashMap<String, String>,
    parts: usize,
}

impl PartReader {
    /// Lit une partie et celles qu'elle contient. `only` : type exigé. La récursion s'arrête à
    /// [`MAX_PART_DEPTH`].
    fn read(
        &mut self,
        part: Value,
        only: Option<&'static str>,
        depth: usize,
    ) -> Result<DraftPart, &'static str> {
        self.parts += 1;
        if depth > MAX_PART_DEPTH || self.parts > MAX_PARTS {
            return Err("Too many body parts.");
        }
        let mut fields = Fields::from_json(part).ok_or("Malformed body part.")?;
        let part_id: Option<String> = fields.nullable("partId");
        let blob_id: Option<Id> = fields.nullable("blobId");
        let children: Option<Vec<Value>> = fields.nullable("subParts");
        let given: Option<String> = fields.nullable("type");
        let charset: Option<String> = fields.nullable("charset");
        // La taille est celle du blob, quoi que dise le client
        let has_size = fields.nullable::<u64>("size").is_some();

        let default = only.unwrap_or(match (&part_id, &children) {
            (Some(_), _) => "text/plain",
            (_, Some(_)) => "multipart/mixed",
            _ => "application/octet-stream",
        });
        let media_type = given.map_or_else(|| default.to_owned(), |given| given.to_lowercase());
        if !is_media_type(&media_type) || only.is_some_and(|only| only != media_type) {
            return Err("Invalid body part type.");
        }
        let mut content_type = ContentType::new(media_type.clone());
        let content = match (part_id, blob_id, children) {
            (Some(id), None, None) if charset.is_none() && !has_size => {
                if media_type.starts_with("multipart/") || media_type.starts_with("message/") {
                    return Err("partId cannot give a multipart nor a message.");
                }
                if media_type.starts_with("text/") {
                    content_type = content_type.attribute("charset", "utf-8");
                }
                let text = self.values.remove(&id);
                DraftContent::Text(text.ok_or("partId is not in bodyValues, or is used twice.")?)
            }
            (None, Some(id), None) if !media_type.starts_with("multipart/") => {
                if let Some(charset) = charset {
                    if !is_token(&charset) {
                        return Err("Invalid charset.");
                    }
                    content_type = content_type.attribute("charset", charset);
                }
                DraftContent::Blob(id)
            }
            (None, None, Some(children))
                if media_type.starts_with("multipart/")
                    && charset.is_none()
                    && !children.is_empty() =>
            {
                let children = children
                    .into_iter()
                    .map(|child| self.read(child, None, depth + 1));
                DraftContent::Multipart(children.collect::<Result<_, _>>()?)
            }
            _ => return Err("Incompatible partId, blobId, subParts, type, charset or size."),
        };

        let mut headers = Headers::default();
        let name: Option<String> = fields.nullable("name");
        let disposition: Option<String> = fields.nullable("disposition");
        if disposition.as_deref().is_some_and(|value| !is_token(value)) {
            fields.reject("disposition");
        }
        let mut disposition = disposition.map(|value| ContentType::new(value.to_ascii_lowercase()));
        if let Some(name) = name {
            if name.contains(char::is_control) {
                fields.reject("name");
            }
            // Sans disposition, l'écrire dans `Content-Disposition` en imposerait une
            match &mut disposition {
                Some(value) => value.attributes.push(("filename".into(), name.into())),
                None => content_type.attributes.push(("name".into(), name.into())),
            }
        }
        if disposition.is_some() {
            headers.names.insert("content-disposition".to_owned());
        }
        let language: Option<Vec<String>> = fields.nullable("language");
        for (property, name, form, value) in [
            (
                "cid",
                "Content-ID",
                HeaderForm::MessageIds,
                fields.nullable("cid").map(|cid: String| vec![cid].into()),
            ),
            (
                "language",
                "Content-Language",
                HeaderForm::Raw,
                language
                    .filter(|tags| !tags.is_empty())
                    .map(|tags| tags.join(", ").into()),
            ),
            (
                "location",
                "Content-Location",
                HeaderForm::Raw,
                fields.nullable::<String>("location").map(Value::from),
            ),
        ] {
            if let Some(value) = value {
                match form.from_json(value) {
                    Some(value) => {
                        headers.add(name.into(), vec![value]);
                    }
                    None => fields.reject(property),
                }
            }
        }
        headers.read(&mut fields, |name| {
            !matches!(name, "content-type" | "content-transfer-encoding")
        });
        fields
            .object(Some(DraftPart {
                content_type,
                disposition,
                headers: headers.list,
                content,
            }))
            .map_err(|_| "Invalid or unknown body part property.")
    }
}

/// Range le texte, le HTML et les pièces jointes : `mixed(alternative(texte, related(html,
/// images)), pièces)`, sans les niveaux inutiles.
fn assemble(
    mut text: Vec<DraftPart>,
    mut html: Vec<DraftPart>,
    attachments: Vec<DraftPart>,
) -> Option<DraftPart> {
    let (embedded, mut attached): (Vec<_>, Vec<_>) = attachments
        .into_iter()
        .partition(|part| !html.is_empty() && part.is_embedded());
    if !embedded.is_empty() {
        html.extend(embedded);
        html = vec![DraftPart::multipart("multipart/related", html)];
    }
    text.append(&mut html);
    if text.len() > 1 {
        text = vec![DraftPart::multipart("multipart/alternative", text)];
    }
    if attached.is_empty() {
        return text.pop();
    }
    text.append(&mut attached);
    Some(DraftPart::multipart("multipart/mixed", text))
}

/// Vrai pour `type/sous-type`, sans paramètre.
fn is_media_type(value: &str) -> bool {
    value
        .split_once('/')
        .is_some_and(|(kind, subtype)| is_token(kind) && is_token(subtype))
}

/// Vrai pour un jeton MIME (RFC 2045 §5.1).
fn is_token(value: &str) -> bool {
    (1..=MAX_TOKEN_BYTES).contains(&value.len())
        && value
            .bytes()
            .all(|byte| byte.is_ascii_graphic() && !b"()<>@,;:\\\"/[]?=".contains(&byte))
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use serde_json::json;

    /// Message minimal complété par `given`.
    fn read(given: Value) -> Result<EmailCreate, SetError> {
        let mut email = Map::from_iter([("mailboxIds".to_owned(), json!({"a": true}))]);
        email.extend(Map::from_json(given).unwrap());
        EmailCreate::read(Fields::new(email))
    }

    fn values() -> Value {
        json!({"1": {"value": "un"}, "2": {"value": "deux"}})
    }

    #[test]
    fn lit_les_metadonnees() {
        let email = read(json!({
            "mailboxIds": {"#k1": true},
            "keywords": {"$draft": true},
            "receivedAt": "2018-07-10T01:03:11Z"
        }))
        .unwrap();
        assert_eq!(email.mailbox, IdRef::new("#k1").unwrap());
        assert_eq!(email.keywords, [Flag::Draft]);
        assert_eq!(email.received_at, UtcDate::parse("2018-07-10T01:03:11Z"));
        assert!(email.draft.headers.is_empty() && email.draft.body.is_none());
        assert_eq!(
            read(json!({"mailboxIds": {"a": true, "b": true}}))
                .unwrap_err()
                .kind(),
            super::super::email::TOO_MANY_MAILBOXES
        );
    }

    #[test]
    fn refuse_les_champs_ambigus_ou_interdits() {
        // RFC 8621 §4.6, chaque contrainte sur l'en-tête
        for (given, property) in [
            (json!({"headers": []}), "headers"),
            (json!({"id": "a"}), "id"),
            (json!({"size": 1}), "size"),
            (
                json!({"subject": "a", "header:SUBJECT:asText": "b"}),
                "header:SUBJECT:asText",
            ),
            (
                json!({"header:X-A": "a", "header:x-a:asText": "b"}),
                "header:x-a:asText",
            ),
            (
                json!({"header:From:asDate": "2018-07-10T01:03:11Z"}),
                "header:From:asDate",
            ),
            (
                json!({"header:Content-Type": "text/plain"}),
                "header:Content-Type",
            ),
            (json!({"header:MIME-Version": "1.0"}), "header:MIME-Version"),
            (json!({"header:X-A": "a\r\nBcc: b"}), "header:X-A"),
            (json!({"header:X-A:all": "a"}), "header:X-A:all"),
            (json!({"header:X-A:all": [null]}), "header:X-A:all"),
            (json!({"subject": "a\nb"}), "subject"),
            (json!({"messageId": ["a@b", "c@d"]}), "messageId"),
            (json!({"from": [{"email": "a@b>\r\nX: <c"}]}), "from"),
        ] {
            let error = read(given.clone()).unwrap_err();
            assert_eq!(error.kind(), SetError::INVALID_PROPERTIES);
            assert_eq!(
                error.detail("properties"),
                Some(&json!([property])),
                "{given}"
            );
        }
        // `null` et liste vide : champ absent
        let email = read(json!({"subject": null, "to": [], "header:X-A:all": []})).unwrap();
        assert!(email.draft.headers.is_empty());
    }

    #[test]
    fn refuse_les_corps_faux() {
        for (given, property) in [
            (
                json!({"bodyStructure": {"partId": "1"}, "textBody": [{"partId": "2"}]}),
                "textBody",
            ),
            (json!({"textBody": []}), "textBody"),
            (
                json!({"textBody": [{"partId": "1"}, {"partId": "2"}]}),
                "textBody",
            ),
            (
                json!({"textBody": [{"partId": "1", "type": "text/html"}]}),
                "textBody",
            ),
            (
                json!({"htmlBody": [{"partId": "1", "type": "text/plain"}]}),
                "htmlBody",
            ),
            (json!({"bodyStructure": {"partId": "3"}}), "bodyStructure"),
            (
                json!({"bodyStructure": {"partId": "1", "blobId": "b"}}),
                "bodyStructure",
            ),
            (
                json!({"bodyStructure": {"partId": "1", "charset": "utf-8"}}),
                "bodyStructure",
            ),
            (
                json!({"bodyStructure": {"partId": "1", "size": 2}}),
                "bodyStructure",
            ),
            (
                json!({"bodyStructure": {"partId": "1", "type": "multipart/mixed"}}),
                "bodyStructure",
            ),
            (
                json!({"bodyStructure": {"partId": "1", "type": "message/rfc822"}}),
                "bodyStructure",
            ),
            (
                json!({"bodyStructure": {"blobId": "b", "type": "multipart/mixed"}}),
                "bodyStructure",
            ),
            (
                json!({"bodyStructure": {"blobId": "b", "type": "a/b; c=d"}}),
                "bodyStructure",
            ),
            (
                json!({"bodyStructure": {"type": "text/plain"}}),
                "bodyStructure",
            ),
            (json!({"bodyStructure": {"subParts": []}}), "bodyStructure"),
            (
                json!({"bodyStructure": {"subParts": [{"partId": "1"}, {"partId": "1"}]}}),
                "bodyStructure",
            ),
            (
                json!({"bodyStructure": {
                    "partId": "1", "header:Content-Transfer-Encoding": "8bit"
                }}),
                "bodyStructure",
            ),
            (
                json!({"bodyStructure": {"partId": "1", "headers": []}}),
                "bodyStructure",
            ),
            (
                json!({"bodyStructure": {
                    "partId": "1", "cid": "a", "header:Content-ID": "<b>"
                }}),
                "bodyStructure",
            ),
            (
                json!({"subject": "a", "bodyStructure": {
                    "partId": "1", "header:Subject:asText": "b"
                }}),
                "bodyStructure",
            ),
            (
                json!({"bodyValues": {"1": {"value": "a", "isTruncated": true}}}),
                "bodyValues",
            ),
            (json!({"bodyValues": {"1": {"value": "a\0"}}}), "bodyValues"),
        ] {
            let mut full = json!({ "bodyValues": values() });
            full.as_object_mut()
                .unwrap()
                .extend(Map::from_json(given.clone()).unwrap());
            let error = read(full).unwrap_err();
            assert_eq!(
                error.detail("properties"),
                Some(&json!([property])),
                "{given}"
            );
        }
    }

    #[test]
    fn borne_l_arbre() {
        let nested = |levels: usize| {
            (1..levels).fold(
                json!({"blobId": "b"}),
                |part, _| json!({ "subParts": [part] }),
            )
        };
        assert!(read(json!({ "bodyStructure": nested(MAX_PART_DEPTH) })).is_ok());
        assert!(read(json!({ "bodyStructure": nested(MAX_PART_DEPTH + 1) })).is_err());
        let attached = |count| json!({ "attachments": vec![json!({"blobId": "b"}); count] });
        assert!(read(attached(MAX_PARTS - WRAPPERS)).is_ok());
        assert!(read(attached(MAX_PARTS)).is_err());
    }
}
