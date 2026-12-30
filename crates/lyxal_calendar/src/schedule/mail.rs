// SPDX-License-Identifier: AGPL-3.0-only

//! Courrier d'une invitation (iMIP, RFC 6047) : un texte lisible, l'iCalendar, et la pièce
//! `invite.ics` que lisent les logiciels qui ne regardent pas l'alternative. Déposé dans la file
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
}

impl Kind {
    const ALL: [Self; 5] = [
        Self::Invitation,
        Self::Moved,
        Self::Updated,
        Self::Cancellation,
        Self::Reply,
    ];

    pub(super) fn of(message: &Message) -> Self {
        match message.method {
            Method::Reply => Self::Reply,
            Method::Cancel => Self::Cancellation,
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
        let (subject, body) = words.write(kind, &notice).await?;
        let draft = Draft {
            person: &notice.person,
            sender: &sender,
            recipient: &recipient,
            subject: &subject,
            body: &body,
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

    /// Objet et texte.
    async fn write(&self, kind: Kind, notice: &Notice) -> Result<(String, String), MailFailure> {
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
        let formatter = self
            .translator
            .formatter(locale.as_deref().unwrap_or(self.locale))?;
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
        lines.push(String::new());
        Ok((subject, lines.join("\r\n")))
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
    subject: &'a str,
    body: &'a str,
    method: &'a str,
    calendar: &'a str,
    /// Propre au message ; les corps sont en Base64, qui n'a pas de « _ ».
    boundary: &'a str,
}

impl Draft<'_> {
    /// `Message-ID` et `Date` sont mis par le worker d'envoi.
    fn write(&self) -> Bytes {
        let boundary = self.boundary;
        let mut out = String::with_capacity(self.calendar.len() * 3 + self.body.len() * 2 + 1_024);
        if self.person != self.sender.as_str() {
            let _ = write!(
                out,
                "From: {}\r\n <{}>\r\n",
                words(self.person),
                self.sender.as_str()
            );
        } else {
            let _ = write!(out, "From: {}\r\n", self.sender.as_str());
        }
        let _ = write!(
            out,
            "To: {}\r\nSubject: {}\r\nAuto-Submitted: auto-generated\r\nMIME-Version: 1.0\r\n\
             Content-Type: multipart/mixed;\r\n boundary=\"m_{boundary}\"\r\n\r\n\
             --m_{boundary}\r\nContent-Type: multipart/alternative;\r\n boundary=\"a_{boundary}\"\r\n\r\n",
            self.recipient.as_str(),
            words(self.subject),
        );
        let part = |out: &mut String, outer: &str, headers: &str, content: &str| {
            let _ = write!(
                out,
                "--{outer}_{boundary}\r\nContent-Type: {headers}\r\n\
                 Content-Transfer-Encoding: base64\r\n\r\n"
            );
            let encoded = STANDARD.encode(content);
            let mut rest = encoded.as_str();
            while !rest.is_empty() {
                let (line, after) = rest.split_at(rest.len().min(LINE));
                out.push_str(line);
                out.push_str("\r\n");
                rest = after;
            }
        };
        part(&mut out, "a", "text/plain; charset=UTF-8", self.body);
        let calendar = format!("text/calendar; method={}; charset=UTF-8", self.method);
        part(&mut out, "a", &calendar, self.calendar);
        let _ = write!(out, "--a_{boundary}--\r\n");
        // Une réponse est lue par l'agenda de l'organisateur, jamais ouverte à la main
        if self.method != Method::Reply.as_str() {
            let attached = "application/ics; name=\"invite.ics\"\r\n\
                            Content-Disposition: attachment; filename=\"invite.ics\"";
            part(&mut out, "m", attached, self.calendar);
        }
        let _ = write!(out, "--m_{boundary}--\r\n");
        out.into()
    }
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
