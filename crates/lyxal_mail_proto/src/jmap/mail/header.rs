// SPDX-License-Identifier: AGPL-3.0-only

//! Champs d'en-tête : propriétés `header:<nom>:as<Forme>:all`, formes lues et écrites (RFC 8621
//! §4.1.2 et §4.1.3).

use std::fmt;

use mail_parser::HeaderForm as ParserForm;
use serde_json::Value;
use time::OffsetDateTime;
use unicode_normalization::{is_nfc, UnicodeNormalization};

use super::address::{addresses, grouped_addresses, is_one_line, EmailAddress, EmailAddressGroup};
use super::bound::{ADDRESS, OBJECT, VALUE};
use crate::mime::{identifiers, parse_addresses, to_offset_date_time};
use lyxal_jmap::fields::FromJson;
use lyxal_jmap::types::Date;

/// Longueur d'une ligne écrite au plus, en octets (RFC 5322 §2.1.1).
const MAX_LINE_BYTES: usize = 998;
/// Longueur d'un identifiant de message ou d'une adresse web écrits au plus.
const MAX_TOKEN_BYTES: usize = 900;

/// Place d'un champ découpé, tableau qui grandit compris.
const FIELD: u64 = 128;
/// Place d'un groupe d'adresses, sans ses membres.
const GROUP: u64 = OBJECT + 3 * VALUE + 32;

/// Forme d'une valeur de champ.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum HeaderForm {
    /// Octets du champ.
    Raw,
    /// Texte décodé.
    Text,
    /// Adresses, groupes défaits.
    Addresses,
    /// Adresses par groupe.
    GroupedAddresses,
    /// Identifiants de messages.
    MessageIds,
    /// Date.
    Date,
    /// Adresses web.
    Urls,
}

impl HeaderForm {
    fn parse(suffix: &str) -> Option<Self> {
        Some(match suffix {
            "asRaw" => Self::Raw,
            "asText" => Self::Text,
            "asAddresses" => Self::Addresses,
            "asGroupedAddresses" => Self::GroupedAddresses,
            "asMessageIds" => Self::MessageIds,
            "asDate" => Self::Date,
            "asURLs" => Self::Urls,
            _ => return None,
        })
    }

    /// Vrai si la forme est permise pour ce champ, donné en minuscules (§4.1.2) : un champ que ni
    /// la RFC 5322 ni la RFC 2369 ne définissent les admet toutes.
    fn is_allowed(self, name: &str) -> bool {
        match name {
            "subject" | "comments" | "keywords" => matches!(self, Self::Raw | Self::Text),
            "from" | "sender" | "reply-to" | "to" | "cc" | "bcc" | "resent-from"
            | "resent-sender" | "resent-reply-to" | "resent-to" | "resent-cc" | "resent-bcc" => {
                matches!(self, Self::Raw | Self::Addresses | Self::GroupedAddresses)
            }
            "message-id" | "in-reply-to" | "references" | "resent-message-id" => {
                matches!(self, Self::Raw | Self::MessageIds)
            }
            "date" | "resent-date" => matches!(self, Self::Raw | Self::Date),
            "list-help" | "list-unsubscribe" | "list-subscribe" | "list-post" | "list-owner"
            | "list-archive" => matches!(self, Self::Raw | Self::Urls),
            "return-path" | "received" => self == Self::Raw,
            _ => true,
        }
    }

    /// Lit une valeur brute, telle que [`HeaderFields`] la rend. `None` si elle ne se lit pas
    /// dans cette forme.
    pub fn read(self, raw: &[u8]) -> Option<HeaderValue> {
        Some(match self {
            Self::Raw => HeaderValue::Raw(raw_text(raw)),
            Self::Text => {
                let parsed = ParserForm::Text.parse(raw);
                HeaderValue::Text(clean_text(parsed.value().as_text().unwrap_or_default()))
            }
            Self::Addresses => HeaderValue::Addresses(addresses(&parse_addresses(raw))),
            Self::GroupedAddresses => {
                HeaderValue::GroupedAddresses(grouped_addresses(&parse_addresses(raw)))
            }
            Self::MessageIds => {
                let parsed = ParserForm::MessageIds.parse(raw);
                let list = parsed.value().as_text_list()?;
                let ids = identifiers(list.iter());
                HeaderValue::MessageIds((!ids.is_empty()).then_some(ids)?)
            }
            Self::Date => {
                let parsed = ParserForm::Date.parse(raw);
                let date = to_offset_date_time(&parsed.value().as_datetime()?)?;
                HeaderValue::Date(Date::new(date)?)
            }
            Self::Urls => HeaderValue::Urls(urls(&String::from_utf8_lossy(raw))?),
        })
    }

    /// Place, par excès, de la valeur JSON que [`Self::read`] tire de `raw`.
    fn bound(self, raw: &[u8]) -> u64 {
        let length = raw.len() as u64;
        // Chaque élément d'une liste a au moins un de ces octets
        let items = || {
            1 + raw
                .iter()
                .filter(|byte| b",;:<> \t\n".contains(byte))
                .count() as u64
        };
        match self {
            Self::Raw => VALUE + 3 * length,
            Self::Text => VALUE + 4 * length,
            Self::Addresses => VALUE + items() * ADDRESS + 4 * length,
            Self::GroupedAddresses => VALUE + items() * (ADDRESS + GROUP) + 4 * length,
            Self::MessageIds | Self::Urls => VALUE + items() * VALUE + 4 * length,
            Self::Date => VALUE + 64,
        }
    }

    /// Lit une valeur donnée par le client pour écrire un message. `None` si elle est du mauvais
    /// type, ou si l'écrire changerait la structure de l'en-tête.
    pub fn from_json(self, value: Value) -> Option<HeaderValue> {
        let token = |token: &String| {
            (1..=MAX_TOKEN_BYTES).contains(&token.len())
                && token
                    .bytes()
                    .all(|byte| byte.is_ascii_graphic() && !matches!(byte, b'<' | b'>'))
        };
        let tokens =
            |value| Vec::<String>::from_json(value).filter(|tokens| tokens.iter().all(token));
        Some(match self {
            Self::Raw => {
                HeaderValue::Raw(String::from_json(value).filter(|text| is_foldable(text))?)
            }
            Self::Text => {
                HeaderValue::Text(String::from_json(value).filter(|text| is_one_line(text))?)
            }
            Self::Addresses => HeaderValue::Addresses(Vec::from_json(value)?),
            Self::GroupedAddresses => HeaderValue::GroupedAddresses(Vec::from_json(value)?),
            Self::MessageIds => HeaderValue::MessageIds(tokens(value)?),
            Self::Date => HeaderValue::Date(Date::from_json(value)?),
            Self::Urls => HeaderValue::Urls(tokens(value)?),
        })
    }
}

/// Vrai si une valeur brute s'écrit telle quelle après `Nom:` : ASCII imprimable, lignes repliées
/// par CRLF et un blanc, aucune vide.
fn is_foldable(value: &str) -> bool {
    value.split("\r\n").enumerate().all(|(index, line)| {
        line.len() < MAX_LINE_BYTES - MAX_NAME_BYTES
            && line
                .bytes()
                .all(|byte| byte.is_ascii_graphic() || matches!(byte, b' ' | b'\t'))
            && (index == 0
                || line.starts_with([' ', '\t']) && !line.trim_matches([' ', '\t']).is_empty())
    })
}

/// Valeur brute en texte : octets nuls retirés, octets hors d'UTF-8 remplacés.
fn raw_text(raw: &[u8]) -> String {
    let text = String::from_utf8_lossy(raw);
    if text.contains('\0') {
        text.replace('\0', "")
    } else {
        text.into_owned()
    }
}

/// Texte décodé : sans blanc de tête ni caractère de commande, en forme NFC.
pub(super) fn clean_text(text: &str) -> String {
    let text = text.trim_start_matches([' ', '\t']);
    let kept = text.chars().filter(|c| !c.is_control() || *c == '\t');
    if is_nfc(text) {
        kept.collect()
    } else {
        kept.nfc().collect()
    }
}

/// Adresses web entre `<` et `>`, hors commentaires (RFC 2369 §2). La liste s'arrête à la première
/// chose qui n'en est pas une ; `None` si elle est vide (`List-Post: NO`).
fn urls(value: &str) -> Option<Vec<String>> {
    let mut urls = Vec::new();
    let mut rest = value;
    loop {
        rest = rest.trim_start_matches([' ', '\t', '\r', '\n', ',']);
        if let Some(after) = rest.strip_prefix('<') {
            let Some((url, after)) = after.split_once('>') else {
                break;
            };
            let url: String = url
                .chars()
                .filter(|c| !c.is_whitespace() && !c.is_control())
                .collect();
            if !url.is_empty() {
                urls.push(url);
            }
            rest = after;
        } else if rest.starts_with('(') {
            let Some(after) = after_comment(rest) else {
                break;
            };
            rest = after;
        } else {
            break;
        }
    }
    (!urls.is_empty()).then_some(urls)
}

/// Suite d'un texte après son commentaire de tête, commentaires imbriqués compris.
fn after_comment(text: &str) -> Option<&str> {
    let mut depth = 0_usize;
    let mut chars = text.char_indices();
    while let Some((at, c)) = chars.next() {
        match c {
            '\\' => {
                chars.next();
            }
            '(' => depth += 1,
            ')' => {
                depth = depth.checked_sub(1)?;
                if depth == 0 {
                    return text.get(at + 1..);
                }
            }
            _ => {}
        }
    }
    None
}

/// Valeur d'un champ.
#[derive(Clone, PartialEq, Eq)]
pub enum HeaderValue {
    /// Octets du champ.
    Raw(String),
    /// Texte.
    Text(String),
    /// Adresses.
    Addresses(Vec<EmailAddress>),
    /// Adresses par groupe.
    GroupedAddresses(Vec<EmailAddressGroup>),
    /// Identifiants de messages, sans `<>`.
    MessageIds(Vec<String>),
    /// Date.
    Date(Date),
    /// Adresses web, sans `<>`.
    Urls(Vec<String>),
}

impl From<HeaderValue> for Value {
    fn from(value: HeaderValue) -> Self {
        match value {
            HeaderValue::Raw(text) | HeaderValue::Text(text) => text.into(),
            HeaderValue::Addresses(addresses) => addresses.into(),
            HeaderValue::GroupedAddresses(groups) => groups.into(),
            HeaderValue::MessageIds(tokens) | HeaderValue::Urls(tokens) => tokens.into(),
            HeaderValue::Date(date) => date.to_string().into(),
        }
    }
}

impl fmt::Debug for HeaderValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("HeaderValue").finish_non_exhaustive()
    }
}

/// Longueur d'un nom de champ demandé au plus, en octets.
pub const MAX_NAME_BYTES: usize = 128;

/// Propriété `header:<nom>[:as<Forme>][:all]`.
#[derive(Clone, PartialEq, Eq)]
pub struct HeaderProperty {
    requested: String,
    name: String,
    form: HeaderForm,
    all: bool,
}

impl fmt::Debug for HeaderProperty {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.requested)
    }
}

impl HeaderProperty {
    /// Lit une propriété ; `None` si elle est mal écrite ou si la forme est interdite pour ce
    /// champ.
    pub fn parse(property: &str) -> Option<Self> {
        let mut parts = property.strip_prefix("header:")?.split(':');
        let name = parts.next()?;
        let valid = (1..=MAX_NAME_BYTES).contains(&name.len())
            && name.bytes().all(|byte| byte.is_ascii_graphic());
        let mut next = parts.next();
        let mut form = HeaderForm::Raw;
        if let Some(given) = next.and_then(HeaderForm::parse) {
            form = given;
            next = parts.next();
        }
        let all = match next {
            None => false,
            Some("all") => true,
            Some(_) => return None,
        };
        let name = name.to_ascii_lowercase();
        (valid && parts.next().is_none() && form.is_allowed(&name)).then(|| Self {
            requested: property.to_owned(),
            name,
            form,
            all,
        })
    }

    /// Propriété telle que demandée : le nom à rendre.
    pub fn requested(&self) -> &str {
        &self.requested
    }

    /// Nom du champ, en minuscules.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Nom du champ, dans la casse demandée.
    pub(super) fn written_name(&self) -> &str {
        let start = "header:".len();
        self.requested
            .get(start..start + self.name.len())
            .unwrap_or(&self.name)
    }

    /// Forme demandée.
    pub fn form(&self) -> HeaderForm {
        self.form
    }

    /// Vrai si toutes les occurrences du champ sont demandées.
    pub fn is_all(&self) -> bool {
        self.all
    }

    /// Valeurs de la propriété : toutes avec `:all`, sinon la dernière. `None` pour une valeur
    /// illisible.
    pub fn values(&self, fields: &HeaderFields<'_>) -> Vec<Option<HeaderValue>> {
        let mut found = fields
            .iter()
            .filter(|field| field.name.eq_ignore_ascii_case(&self.name))
            .map(|field| field.value);
        if self.all {
            found.map(|raw| self.form.read(raw)).collect()
        } else {
            found
                .next_back()
                .map(|raw| self.form.read(raw))
                .into_iter()
                .collect()
        }
    }

    /// Valeur JSON de la propriété.
    pub fn json(&self, fields: &HeaderFields<'_>) -> Value {
        let mut values = self.values(fields);
        if self.all {
            values.into()
        } else {
            values.pop().flatten().into()
        }
    }
}

/// Champ d'en-tête tel qu'écrit dans le message.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct HeaderField<'a> {
    /// Nom, dans la casse du message.
    pub name: &'a str,
    /// Valeur : tout ce qui suit `:`, sans la fin de ligne du champ.
    pub value: &'a [u8],
}

/// Champs d'un en-tête, lus au fil de l'eau ([`HeaderFields::parse`]).
fn fields(header: &[u8]) -> impl Iterator<Item = HeaderField<'_>> {
    let mut rest = header;
    std::iter::from_fn(move || loop {
        if rest.is_empty() {
            return None;
        }
        let (field, after) = rest.split_at(field_length(rest));
        rest = after;
        let field = field.strip_suffix(b"\n").unwrap_or(field);
        let field = field.strip_suffix(b"\r").unwrap_or(field);
        if field.is_empty() {
            return None;
        }
        let Some(colon) = memchr::memchr(b':', field) else {
            continue;
        };
        let (name, value) = field.split_at(colon);
        // Blancs permis avant `:` par l'ancienne syntaxe (RFC 5322 §4.5)
        let name = name.trim_ascii_end();
        if let (Ok(name), Some(value)) = (std::str::from_utf8(name), value.get(1..)) {
            if !name.is_empty() && name.bytes().all(|byte| byte.is_ascii_graphic()) {
                return Some(HeaderField { name, value });
            }
        }
    })
}

/// Place, par excès, des champs d'un en-tête et des valeurs qui en sont tirées : `headers` si
/// `whole`, et chacune de `properties`. Rien n'est gardé pour la calculer.
pub fn header_bound<'p>(
    header: &[u8],
    whole: bool,
    properties: impl Iterator<Item = &'p HeaderProperty> + Clone,
) -> u64 {
    fields(header)
        .map(|field| {
            let value = field.value.len() as u64;
            let listed = if whole {
                OBJECT + 2 * VALUE + 16 + field.name.len() as u64 + 3 * value
            } else {
                0
            };
            let asked: u64 = properties
                .clone()
                .filter(|property| field.name.eq_ignore_ascii_case(&property.name))
                .map(|property| property.form.bound(field.value))
                .sum();
            FIELD + listed + asked
        })
        .sum()
}

/// Champs d'en-tête d'un message ou d'une partie, dans l'ordre.
#[derive(Clone, Default)]
pub struct HeaderFields<'a>(Vec<HeaderField<'a>>);

impl fmt::Debug for HeaderFields<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("HeaderFields")
            .field("count", &self.0.len())
            .finish_non_exhaustive()
    }
}

impl<'a> HeaderFields<'a> {
    /// Découpe un en-tête jusqu'à la première ligne vide, en une passe. Une ligne qui n'est ni un
    /// champ ni la suite d'un champ est sautée.
    pub fn parse(header: &'a [u8]) -> Self {
        Self(fields(header).collect())
    }

    /// Champs, dans l'ordre du message.
    pub fn iter(&self) -> impl DoubleEndedIterator<Item = HeaderField<'a>> + '_ {
        self.0.iter().copied()
    }

    /// Propriété `headers` : chaque champ en forme brute.
    pub fn json(&self) -> Value {
        self.iter()
            .map(|field| serde_json::json!({ "name": field.name, "value": raw_text(field.value) }))
            .collect()
    }
}

/// Date de réception d'un message : celle de son premier champ `Received`, le dernier ajouté
/// (RFC 8621 §4.8). `None` s'il n'y en a pas, ou si sa date ne se lit pas.
pub fn received_at(message: &[u8]) -> Option<OffsetDateTime> {
    let fields = HeaderFields::parse(message);
    let trace = fields
        .iter()
        .find(|field| field.name.eq_ignore_ascii_case("received"))?;
    let date = trace.value.get(memchr::memrchr(b';', trace.value)? + 1..)?;
    match HeaderForm::Date.read(date)? {
        HeaderValue::Date(date) => Some(date.get()),
        _ => None,
    }
}

/// Longueur du champ de tête, lignes de suite et fin de ligne comprises.
fn field_length(field: &[u8]) -> usize {
    let blank = field.starts_with(b"\n") || field.starts_with(b"\r\n");
    for at in memchr::memchr_iter(b'\n', field) {
        if blank || !matches!(field.get(at + 1), Some(b' ' | b'\t')) {
            return at + 1;
        }
    }
    field.len()
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use serde_json::json;

    fn read(property: &str, header: &str) -> Value {
        HeaderProperty::parse(property)
            .unwrap()
            .json(&HeaderFields::parse(header.as_bytes()))
    }

    const ADDRESSES: &str = "To: \"  James Smythe\" <james@example.com>, Friends:\r\n  \
        jane@example.com, =?UTF-8?Q?John_Sm=C3=AEth?=\r\n  <john@example.com>;\r\n\r\n";

    #[test]
    fn rejoue_les_adresses_de_la_rfc() {
        // RFC 8621 §4.1.2.3 et §4.1.2.4 (« John Smith » y est écrit sans accent : =C3=AE est « î »)
        assert_eq!(
            read("header:to:asAddresses", ADDRESSES),
            json!([
                {"name": "James Smythe", "email": "james@example.com"},
                {"name": null, "email": "jane@example.com"},
                {"name": "John Smîth", "email": "john@example.com"}
            ])
        );
        assert_eq!(
            read("header:To:asGroupedAddresses", ADDRESSES),
            json!([
                {"name": null, "addresses": [
                    {"name": "James Smythe", "email": "james@example.com"}
                ]},
                {"name": "Friends", "addresses": [
                    {"name": null, "email": "jane@example.com"},
                    {"name": "John Smîth", "email": "john@example.com"}
                ]}
            ])
        );
    }

    #[test]
    fn rend_la_derniere_occurrence_ou_toutes() {
        let header =
            "Subject: un\r\nX-A: 1\r\nsubject : deux\r\n suite\r\nSUBJECT:\r\n\r\nX-A: corps";
        assert_eq!(read("header:subject", header), json!(""));
        assert_eq!(
            read("header:Subject:all", header),
            json!([" un", " deux\r\n suite", ""])
        );
        assert_eq!(
            read("header:Subject:asText:all", header),
            json!(["un", "deux suite", ""])
        );
        assert_eq!(read("header:X-A:all", header), json!([" 1"]));
        assert_eq!(read("header:X-B:asText", header), json!(null));
        assert_eq!(read("header:X-B:all", header), json!([]));
        assert_eq!(
            HeaderFields::parse(b"A: 1\nmauvaise ligne\nB:\x00\xff\n").json(),
            json!([{"name": "A", "value": " 1"}, {"name": "B", "value": "\u{fffd}"}])
        );
    }

    #[test]
    fn lit_chaque_forme() {
        let header = "Subject: =?utf-8?Q?e=CC=81t=00e=07?=\r\n\
            Message-ID: <a@b>\r\nReferences: <a@b> (texte)\r\n <c@d>\r\n\
            Date: Tue, 1 Jul 2003 10:52:37 +0200\r\nX-Date: demain\r\n\
            List-Post: (c1 \\) (c2)) <mailto:a@b> , <https://\r\n x.test/>(fin)\r\n\
            List-Help: NO (rien)\r\n\r\n";
        for (property, expected) in [
            ("header:Subject:asText", json!("éte")),
            ("header:Message-ID:asMessageIds", json!(["a@b"])),
            ("header:References:asMessageIds", json!(["a@b", "c@d"])),
            ("header:Date:asDate", json!("2003-07-01T10:52:37+02:00")),
            ("header:X-Date:asDate", json!(null)),
            (
                "header:List-Post:asURLs",
                json!(["mailto:a@b", "https://x.test/"]),
            ),
            ("header:List-Help:asURLs", json!(null)),
        ] {
            assert_eq!(read(property, header), expected, "{property}");
        }
    }

    #[test]
    fn refuse_les_proprietes_interdites() {
        for property in [
            "header:From:asDate",
            "header:Subject:asAddresses",
            "header:List-Post:asText",
            "header:Received:asText",
            "header::asText",
            "header:a b",
            "header:é",
            "header:From:all:asAddresses",
            "header:From:asaddresses",
            "header:From:all:all",
            "header:From:",
            "header",
            "From",
        ] {
            assert_eq!(HeaderProperty::parse(property), None, "{property}");
        }
        for property in [
            "header:List-Id:asText",
            "header:X-Autre:asURLs:all",
            "header:Content-Type",
            "header:From:asRaw",
        ] {
            let parsed = HeaderProperty::parse(property).unwrap();
            assert_eq!(parsed.requested(), property);
        }
    }

    #[test]
    fn refuse_une_valeur_qui_injecte_un_champ() {
        for (form, value, valid) in [
            (HeaderForm::Raw, json!(" a\r\n b"), true),
            (HeaderForm::Raw, json!(" a\r\nBcc: b"), false),
            (HeaderForm::Raw, json!(" a\r\n \r\n b"), false),
            (HeaderForm::Raw, json!(" a\n b"), false),
            (HeaderForm::Raw, json!("é"), false),
            (HeaderForm::Text, json!("été"), true),
            (HeaderForm::Text, json!("a\r\n b"), false),
            (HeaderForm::MessageIds, json!(["a@b"]), true),
            (HeaderForm::MessageIds, json!(["<a@b>"]), false),
            (HeaderForm::MessageIds, json!(["a b"]), false),
            (HeaderForm::Urls, json!(["https://x/> , <y"]), false),
            (HeaderForm::Date, json!("2026-01-01T00:00:00Z"), true),
            (HeaderForm::Addresses, json!([{"email": "a@b"}]), true),
            (HeaderForm::Addresses, json!("a@b"), false),
        ] {
            assert_eq!(
                form.from_json(value.clone()).is_some(),
                valid,
                "{form:?} {value}"
            );
        }
    }

    #[test]
    fn date_la_reception_par_le_dernier_serveur() {
        let message = b"Return-Path: <a@b.test>\r\n\
            Received: from x (y [192.0.2.1]) by z; Tue, 1 Jul 2003\r\n 10:52:37 +0200 (CEST)\r\n\
            Received: from a by b; Tue, 1 Jul 2003 08:00:00 +0000\r\n\r\nReceived: from corps; non";
        let date = received_at(message).unwrap();
        assert_eq!(date.unix_timestamp(), 1_057_049_557);
        for message in [
            &b"Subject: a\r\n\r\nReceived: b; Tue, 1 Jul 2003 08:00:00 +0000"[..],
            b"Received: sans date\r\n\r\n",
            b"Received: by b; demain\r\n\r\n",
        ] {
            assert_eq!(received_at(message), None);
        }
    }
}
