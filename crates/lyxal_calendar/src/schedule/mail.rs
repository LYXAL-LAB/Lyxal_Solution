// SPDX-License-Identifier: AGPL-3.0-only

//! Courrier d'une invitation (iMIP, RFC 6047) : un texte lisible, le même en HTML, l'iCalendar, et
//! la pièce `invite.ics` que lisent les logiciels qui ne regardent pas l'alternative. Déposé dans la file
//! de `lyxal_mail` au nom de l'auteur ; rien ici ne parle à un serveur.

use super::notice::{self, Answer, Moment, Notice};
use crate::{models::ClaimedMessage, CalendarError};
use base64::{engine::general_purpose::STANDARD, Engine};
use bytes::Bytes;
use jiff::Timestamp;
use lyxal_dav::{
    itip::{Message, Method},
    Address,
};
use lyxal_i18n::{
    format::{DateStyle, FormatError, Formatter, Length, MessageArgs},
    TranslateError, TranslateRequest, Translator,
};
use lyxal_mail::{
    models::{SubmissionBeginParams, SubmissionOrigin, SubmissionRecipient},
    MailError, MailIngest, MailStore,
};
use lyxal_surreal::ToSql;
use std::{fmt::Write, sync::Arc};
use surrealdb::types::RecordIdKey;

/// Octets d'un mot encodé d'en-tête : 75 caractères au plus (RFC 2047 §2).
const WORD: usize = 42;
/// Caractères d'une ligne en Base64.
const LINE: usize = 76;

/// Ce qu'annonce un courrier, choisi quand il est rangé : l'iCalendar seul ne le dit pas.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    Invitation,
    Moved,
    Updated,
    Cancellation,
    Reply,
    /// Contre-proposition d'un invité.
    Countered,
    /// Contre-proposition refusée : la date ne change pas.
    Kept,
}

impl Kind {
    const ALL: [Self; 7] = [
        Self::Invitation,
        Self::Moved,
        Self::Updated,
        Self::Cancellation,
        Self::Reply,
        Self::Countered,
        Self::Kept,
    ];

    pub(super) fn of(message: &Message) -> Self {
        match message.method {
            Method::Reply => Self::Reply,
            Method::Cancel => Self::Cancellation,
            Method::Counter => Self::Countered,
            Method::DeclineCounter => Self::Kept,
            Method::Request if message.first => Self::Invitation,
            Method::Request if message.significant => Self::Moved,
            Method::Request => Self::Updated,
        }
    }

    fn as_str(self) -> &'static str {
        match self {
            Self::Invitation => "invitation",
            Self::Moved => "moved",
            Self::Updated => "updated",
            Self::Cancellation => "cancelled",
            Self::Reply => "reply",
            Self::Countered => "countered",
            Self::Kept => "kept",
        }
    }

    /// Fin des clés de l'objet et de la première phrase.
    fn wording(self, answer: Answer) -> &'static str {
        match (self, answer) {
            (Self::Reply, Answer::Accepted) => "accepted",
            (Self::Reply, Answer::Tentative) => "tentative",
            (Self::Reply, Answer::Declined) => "declined",
            (Self::Reply, Answer::Mixed) => "answered",
            _ => self.as_str(),
        }
    }
}

/// Première ligne du texte chiffré d'un courrier : l'adresse n'est rangée nulle part en clair.
pub(super) fn heading(kind: Kind, recipient: &Address) -> String {
    format!("{} {}\n", kind.as_str(), recipient.as_str())
}

/// Sorte, destinataire et iCalendar d'un courrier rangé.
fn unsealed(text: &[u8]) -> Option<(Kind, Address, &str)> {
    let (first, calendar) = std::str::from_utf8(text).ok()?.split_once('\n')?;
    let (kind, address) = first.split_once(' ')?;
    let kind = Kind::ALL.into_iter().find(|one| one.as_str() == kind)?;
    Some((kind, Address::new(address)?, calendar))
}

/// Pourquoi un courrier n'est pas parti.
pub(super) enum MailFailure {
    /// Il ne partira jamais : `SCHEDULE-STATUS` et raison.
    Refused(&'static str, String),
    /// À reprendre.
    Failed(String),
}

impl From<TranslateError> for MailFailure {
    fn from(error: TranslateError) -> Self {
        match error {
            TranslateError::Store(error) => Self::Failed(CalendarError::from(*error).code()),
            TranslateError::Format(error) => error.into(),
        }
    }
}

/// Un texte mal réglé se corrige : le message attend.
impl From<FormatError> for MailFailure {
    fn from(error: FormatError) -> Self {
        Self::Failed(error.code().to_string())
    }
}

impl From<MailError> for MailFailure {
    fn from(error: MailError) -> Self {
        let code = error.code();
        let status = match code.as_str() {
            "MAIL_INVALID_PARAMETERS" => "3.7",
            "MAIL_SENDER_FORBIDDEN"
            | "MAIL_PERMISSION_DENIED"
            | "MAIL_ACCOUNT_NOT_FOUND"
            | "MAIL_ACCOUNT_DISABLED"
            | "MAIL_ACCOUNT_DELETING" => "3.8",
            "MAIL_MESSAGE_TOO_LARGE" => "5.1",
            _ => return Self::Failed(code),
        };
        Self::Refused(status, code)
    }
}

/// Confie les invitations à `lyxal_mail`.
pub struct InvitationMail {
    system: MailStore,
    ingest: MailIngest,
    translator: Translator,
}

impl InvitationMail {
    /// `system` : session système de l'hôte, qui envoie au nom des personnes ; `translator` : sur
    /// la même session.
    pub fn new(system: MailStore, ingest: MailIngest, translator: Translator) -> Self {
        Self {
            system,
            ingest,
            translator,
        }
    }

    /// Compose et dépose le courrier de `message`, dont `text` est le contenu ouvert. Rejoué, il
    /// retrouve l'envoi déjà en file.
    pub(super) async fn send(
        &self,
        message: &ClaimedMessage,
        text: Vec<u8>,
    ) -> Result<(), MailFailure> {
        let unreadable = || MailFailure::Refused("5.1", "unreadable".to_string());
        let (Some(author), RecordIdKey::String(key)) = (&message.author, &message.message.key)
        else {
            return Err(unreadable());
        };
        let sender = Address::new(&message.sender).filter(writable);
        let sender = sender.ok_or_else(unreadable)?;
        let read = move || {
            let (kind, recipient, calendar) = unsealed(&text)?;
            let notice = notice::read(calendar.as_bytes(), &sender, Timestamp::now())?;
            Some((kind, recipient, calendar.to_string(), sender, notice))
        };
        let read = tokio::task::spawn_blocking(read).await;
        let read = read.map_err(|_| MailFailure::Failed(CalendarError::Interrupted.code()))?;
        let (kind, recipient, calendar, sender, notice) = read.ok_or_else(unreadable)?;
        if !writable(&recipient) {
            return Err(MailFailure::Refused("3.7", "recipient_invalid".to_string()));
        }
        let tenant = message.tenant.to_sql();
        let locale = message.locale.as_deref().unwrap_or("fr");
        let words = Words {
            translator: &self.translator,
            tenant: &tenant,
            locale,
        };
        let text = words.write(kind, &notice).await?;
        let draft = Draft {
            person: &notice.person,
            sender: &sender,
            recipient: &recipient,
            text: &text,
            method: &message.method,
            calendar: &calendar,
            boundary: key,
        };
        let raw = draft.write();
        let reference = message.message.to_sql();
        let ascii = sender.as_str().is_ascii() && recipient.as_str().is_ascii();
        let params = SubmissionBeginParams {
            origin: Some(SubmissionOrigin::Module),
            from: sender.as_str().to_string(),
            header_from: vec![sender.as_str().to_string()],
            recipients: vec![SubmissionRecipient {
                address: recipient.as_str().to_string(),
                notify: None,
                orcpt: None,
            }],
            size: i64::try_from(raw.len()).unwrap_or(i64::MAX),
            smtputf8: Some(!ascii),
            eight_bit: Some(!ascii),
            dsn: None,
            client_reference: Some(key.clone()),
            return_token: None,
            prefix: None,
            forward: None,
            tenant: Some(tenant.clone()),
            identity: Some(author.to_sql()),
            account: None,
            idempotency_key: Some(lyxal_crypto::hash::blake3_hex(reference.as_bytes())),
            require_tls: None,
            tls_required_no: None,
            jmap: None,
        };
        let queued = self.ingest.queue_submission(&self.system, params, raw);
        queued.await?;
        Ok(())
    }
}

/// Adresse qui s'écrit telle quelle dans un en-tête.
fn writable(address: &Address) -> bool {
    let special = |c| matches!(c, '<' | '>' | '(' | ')' | '[' | ']' | '"' | '\\' | ';');
    !address.as_str().contains(special)
}

/// Ce que lit le destinataire.
struct Written {
    subject: String,
    lines: Vec<String>,
    locale: String,
}

impl Written {
    fn plain(&self) -> String {
        let mut text = self.lines.join("\r\n");
        text.push_str("\r\n");
        text
    }

    /// Les mêmes lignes : ni lien, ni image, ni style.
    fn html(&self) -> String {
        let mut text = format!("<html lang=\"{}\">\r\n<body>\r\n<p>", html(&self.locale));
        for (n, line) in self.lines.iter().enumerate() {
            match line.is_empty() {
                true => text.push_str("</p>\r\n<p>"),
                false => {
                    let first = n == 0 || self.lines[n - 1].is_empty();
                    let _ = write!(
                        text,
                        "{}{}",
                        if first { "" } else { "<br>\r\n" },
                        html(line)
                    );
                }
            }
        }
        text.push_str("</p>\r\n</body>\r\n</html>\r\n");
        text
    }
}

/// `text` dans une page HTML.
fn html(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + text.len() / 8);
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            c => out.push(c),
        }
    }
    out
}

/// Textes d'une langue.
struct Words<'a> {
    translator: &'a Translator,
    tenant: &'a str,
    locale: &'a str,
}

impl Words<'_> {
    async fn text(
        &self,
        key: &str,
        args: MessageArgs,
    ) -> Result<(String, Option<String>), TranslateError> {
        let request = TranslateRequest {
            key: format!("calendar.mail.{key}"),
            locale: self.locale.to_string(),
            tenant: Some(self.tenant.to_string()),
            args,
            zone: "UTC".to_string(),
        };
        let found = self.translator.translate(request).await?;
        Ok((found.text, found.locale))
    }

    async fn plain(&self, key: &str) -> Result<String, TranslateError> {
        Ok(self.text(key, MessageArgs::new()).await?.0)
    }

    async fn write(&self, kind: Kind, notice: &Notice) -> Result<Written, MailFailure> {
        let wording = kind.wording(notice.answer);
        let title = match &notice.title {
            Some(title) => title.clone(),
            None => self.plain("untitled").await?,
        };
        let args = MessageArgs::new().text("title", title.clone());
        let (subject, locale) = self.text(&format!("subject_{wording}"), args).await?;
        let args = MessageArgs::new().text("person", notice.person.clone());
        let intro = self.text(&format!("intro_{wording}"), args).await?.0;
        // Les dates dans la langue du texte, qui n'est pas toujours celle demandée
        let locale = locale.unwrap_or_else(|| self.locale.to_string());
        let formatter = self.translator.formatter(&locale)?;
        let dates = notice.dates.iter();
        let dates: Vec<_> = dates
            .map(|(start, end)| range(&formatter, start, end))
            .collect::<Result<_, _>>()?;
        let mut lines = vec![intro, String::new(), title];
        match &dates[..] {
            [] => {}
            [date] if !notice.more => {
                let args = MessageArgs::new().text("date", date.clone());
                lines.push(self.text("date", args).await?.0);
            }
            dates => {
                lines.push(self.plain("dates").await?);
                lines.extend(dates.iter().map(|date| format!("- {date}")));
                if notice.more {
                    lines.push(format!("- {}", self.plain("dates_more").await?));
                }
            }
        }
        if let Some(place) = &notice.place {
            let args = MessageArgs::new().text("place", place.clone());
            lines.push(self.text("place", args).await?.0);
        }
        if let Some(description) = &notice.description {
            lines.push(String::new());
            lines.extend(description.lines().map(str::to_string));
        }
        Ok(Written {
            subject,
            lines,
            locale,
        })
    }
}

/// « 29 mars 2026 10:00 – 11:00 (Europe/Paris) ».
fn range(formatter: &Arc<Formatter>, start: &Moment, end: &Moment) -> Result<String, FormatError> {
    let show = |at: &Moment, style| formatter.format_date(at.shown, "UTC", style);
    let day = |at: &Moment| show(at, DateStyle::Date(Length::Long));
    let hour = |at: &Moment| show(at, DateStyle::Time(Length::Short));
    let zone = |at: &Moment| {
        let zone = at.zone.as_ref();
        zone.map_or_else(String::new, |zone| format!(" ({zone})"))
    };
    let whole = |at: &Moment| -> Result<_, FormatError> {
        Ok(match at.date_only {
            true => day(at)?,
            false => format!("{} {}", day(at)?, hour(at)?),
        })
    };
    if start == end {
        return Ok(format!("{}{}", whole(start)?, zone(start)));
    }
    if start.zone != end.zone {
        let (from, to) = (whole(start)?, whole(end)?);
        return Ok(format!("{from}{} – {to}{}", zone(start), zone(end)));
    }
    let end_text = match !end.date_only && day(start)? == day(end)? {
        true => hour(end)?,
        false => whole(end)?,
    };
    Ok(format!("{} – {end_text}{}", whole(start)?, zone(start)))
}

/// Un courrier, prêt à écrire.
struct Draft<'a> {
    person: &'a str,
    sender: &'a Address,
    recipient: &'a Address,
    text: &'a Written,
    method: &'a str,
    calendar: &'a str,
    /// Propre au message.
    boundary: &'a str,
}

impl Draft<'_> {
    /// `Message-ID` et `Date` sont mis par le worker d'envoi.
    fn write(&self) -> Bytes {
        // « =_ » n'existe ni en quoted-printable ni en Base64 (RFC 2045 §6.7)
        let mixed = format!("=_m_{}", self.boundary);
        let inner = format!("=_a_{}", self.boundary);
        let mut out = String::with_capacity(self.calendar.len() * 3 + 16_384);
        match self.person == self.sender.as_str() {
            true => {
                let _ = write!(out, "From: {}\r\n", self.sender.as_str());
            }
            false => {
                let person = phrase(self.person);
                let _ = write!(out, "From: {person}\r\n <{}>\r\n", self.sender.as_str());
            }
        }
        let _ = write!(
            out,
            "To: {}\r\nSubject: {}\r\nAuto-Submitted: auto-generated\r\nMIME-Version: 1.0\r\n",
            self.recipient.as_str(),
            unstructured(&self.text.subject),
        );
        // Réponse, contre-proposition ou refus : lu par un agenda, jamais ouvert à la main
        let method = Method::parse(self.method);
        let attached = matches!(method, Some(Method::Request | Method::Cancel));
        if attached {
            let _ = write!(
                out,
                "Content-Type: multipart/mixed;\r\n boundary=\"{mixed}\"\r\n\r\n--{mixed}\r\n"
            );
        }
        let _ = write!(
            out,
            "Content-Type: multipart/alternative;\r\n boundary=\"{inner}\"\r\n\r\n"
        );
        let calendar = format!("text/calendar; method={}; charset=UTF-8", self.method);
        for (kind, content) in [
            ("text/plain; charset=UTF-8", &*self.text.plain()),
            ("text/html; charset=UTF-8", &self.text.html()),
            (&calendar, self.calendar),
        ] {
            let _ = write!(
                out,
                "--{inner}\r\nContent-Type: {kind}\r\n\
                 Content-Transfer-Encoding: quoted-printable\r\n\r\n"
            );
            quoted_printable(&mut out, content);
            out.push_str("\r\n");
        }
        let _ = write!(out, "--{inner}--\r\n");
        if attached {
            let _ = write!(
                out,
                "--{mixed}\r\nContent-Type: application/ics; name=\"invite.ics\"\r\n\
                 Content-Disposition: attachment; filename=\"invite.ics\"\r\n\
                 Content-Transfer-Encoding: base64\r\n\r\n"
            );
            let encoded = STANDARD.encode(self.calendar);
            let mut rest = encoded.as_str();
            while !rest.is_empty() {
                let (line, after) = rest.split_at(rest.len().min(LINE));
                out.push_str(line);
                out.push_str("\r\n");
                rest = after;
            }
            let _ = write!(out, "--{mixed}--\r\n");
        }
        out.into()
    }
}

/// Quoted-printable (RFC 2045 §6.7) ; les fins de ligne CRLF restent des fins de ligne.
fn quoted_printable(out: &mut String, text: &str) {
    let bytes = text.as_bytes();
    let mut width = 0;
    let mut at = 0;
    while let Some(&byte) = bytes.get(at) {
        if bytes[at..].starts_with(b"\r\n") {
            out.push_str("\r\n");
            (width, at) = (0, at + 2);
            continue;
        }
        // Une espace en fin de ligne se perd en route
        let last = at + 1 == bytes.len() || bytes[at + 1..].starts_with(b"\r\n");
        let clear = match byte {
            b' ' | b'\t' => !last,
            b'=' => false,
            byte => byte.is_ascii_graphic(),
        };
        let needed = if clear { 1 } else { 3 };
        // Une place est gardée pour le « = » de coupure
        if width + needed > LINE - 1 {
            out.push_str("=\r\n");
            width = 0;
        }
        match clear {
            true => out.push(char::from(byte)),
            false => {
                let _ = write!(out, "={byte:02X}");
            }
        }
        (width, at) = (width + needed, at + 1);
    }
}

/// Texte qui s'écrit sans mot encodé, sur des lignes de longueur ordinaire.
fn clear(text: &str) -> bool {
    let ascii = text.bytes().all(|byte| (b' '..=b'~').contains(&byte));
    let kept = !text.contains("=?") && !text.contains("  ");
    ascii && kept && text.split(' ').all(|word| word.len() <= WORD)
}

/// Nom devant une adresse.
fn phrase(text: &str) -> String {
    match clear(text) && text.len() <= WORD {
        true => format!("\"{}\"", text.replace('\\', "\\\\").replace('"', "\\\"")),
        false => words(text),
    }
}

/// Valeur d'un en-tête de texte libre.
fn unstructured(text: &str) -> String {
    if !clear(text) {
        return words(text);
    }
    let mut out = String::with_capacity(text.len());
    let mut width = "Subject: ".len();
    for word in text.split_inclusive(' ') {
        // Coupée avant une espace, la ligne se recolle telle quelle (RFC 5322 §2.2.3)
        if width + word.len() > LINE && out.ends_with(' ') {
            out.pop();
            out.push_str("\r\n ");
            width = 1;
        }
        out.push_str(word);
        width += word.len();
    }
    out
}

/// Texte d'en-tête en mots encodés (RFC 2047) : aucun caractère de `text` n'y est écrit tel quel.
fn words(text: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while !rest.is_empty() {
        let mut end = rest.len().min(WORD);
        while !rest.is_char_boundary(end) {
            end -= 1;
        }
        let (word, after) = rest.split_at(end);
        if !out.is_empty() {
            out.push_str("\r\n ");
        }
        let _ = write!(out, "=?UTF-8?B?{}?=", STANDARD.encode(word));
        rest = after;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use lyxal_mail::mime::decode_transfer;

    #[test]
    fn a_text_survives_quoted_printable() {
        let long = "é=\t".repeat(100);
        for text in [
            "",
            "court",
            "fin avec espace \r\n\tdébut\t\r\n\r\n",
            "a=3D\nseul\rretour",
            "🏗️ 今日は",
            &long,
            &"x".repeat(200),
        ] {
            let mut out = String::new();
            quoted_printable(&mut out, text);
            assert!(out.is_ascii() && out.split("\r\n").all(|line| line.len() <= LINE));
            assert!(!out.contains(" \r\n") && !out.contains("=_"), "{out}");
            let read = decode_transfer(Some("quoted-printable"), out.as_bytes()).unwrap();
            assert_eq!(String::from_utf8(read).unwrap(), text);
        }
    }

    #[test]
    fn a_header_is_never_more_than_a_header() {
        let long = format!("Point {}", "x".repeat(2_000));
        for text in [
            "a\r\nBcc: x@y",
            "=?UTF-8?B?QQ==?=",
            "été",
            "a\u{0}b",
            "a  b",
            &long,
        ] {
            for out in [unstructured(text), phrase(text)] {
                assert!(out.starts_with("=?UTF-8?B?"), "{out}");
                assert!(out
                    .split("\r\n ")
                    .all(|word| word.len() <= 75 && word.ends_with("?=")));
            }
        }
        assert_eq!(phrase("Anne \"A\" \\"), "\"Anne \\\"A\\\" \\\\\"");
        let folded = unstructured(&"mot ".repeat(60));
        assert!(folded.split("\r\n").all(|line| line.len() <= 78));
        assert!(!folded.contains(" \r\n"));
        assert_eq!(folded.replace("\r\n ", " "), "mot ".repeat(60));
    }
}
