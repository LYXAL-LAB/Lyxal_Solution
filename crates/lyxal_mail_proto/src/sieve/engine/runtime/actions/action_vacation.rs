/*
 * SPDX-FileCopyrightText: 2020 Stalwart Labs LLC <hello@stalw.art>
 *
 * SPDX-License-Identifier: AGPL-3.0-only
 */
// Modifié pour Lyxal OS (sous-lot 10a du programme courrier) : porté de Stalwart `sieve`
// (`src/runtime/actions/action_vacation.rs`, commit 3adead9, option AGPL de la double licence) ; chemins du module
// `lyxal_mail_proto::sieve`, édition 2021, sans `unsafe` ni arrêt du processus, profil
// d'extensions et bornes du plan du lot 10. Sous-lot 12g : réponse d'en-têtes ASCII (sujet et nom
// d'auteur encodés, RFC 2047), sans caractère de contrôle ni en-tête reçu mal formé ; corps encodé
// en lignes courtes (RFC 2045) ; `References` dans l'ordre de la RFC 5322 §3.6.4.

use super::super::tests::TestResult;
use crate::sieve::engine::runtime::platform;
use crate::sieve::engine::{
    bytecode::ops,
    compiler::grammar::AddressPart,
    runtime::{
        handler::{Action, Handler, MessageSource, SeenKind},
        RuntimeError,
    },
    Context, Envelope, Sieve,
};
use mail_builder::{
    headers::{address::Address, date::Date, text::Text, Header},
    mime::MimePart,
};
use mail_parser::HeaderName;
use std::borrow::Cow;

pub(crate) const MAX_SUBJECT_LEN: usize = 256;
/// Tailles au plus d'un identifiant et d'une valeur d'en-tête recopiés du message reçu.
const MAX_MESSAGE_ID_LEN: usize = 512;
const MAX_COPIED_FIELD_LEN: usize = 8 * 1024;
/// Ligne d'un message au plus (RFC 5322 §2.1.1), sans sa fin.
const MAX_LINE_LEN: usize = 998;

const PERIOD_DAYS: u8 = 0;
const PERIOD_SECONDS: u8 = 1;

impl<'x> Context<'x> {
    pub(crate) fn test_vacation<H: Handler<'x>>(
        &mut self,
        script: &'x Sieve<'x>,
        test: &ops::TestVacation,
        handler: &mut H,
    ) -> Result<TestResult, RuntimeError> {
        let mut from = String::new();
        let mut user_addresses: Vec<Cow<'_, str>> = Vec::new();

        if self.num_out_messages >= self.runtime.max_out_messages {
            return Ok(TestResult::Bool(false));
        }

        for (name, value) in &self.envelope {
            if !value.is_empty() {
                match name {
                    Envelope::From => {
                        from = value.to_string().to_ascii_lowercase();
                    }
                    Envelope::To => {
                        user_addresses.push(value.to_string());
                    }
                }
            }
        }

        for address in self.eval_values(script, test.addresses)? {
            let address = address.into_string();
            if !address.is_empty() {
                user_addresses.push(address);
            }
        }
        if !self.user_address.is_empty() {
            user_addresses.push(Cow::Borrowed(self.user_address.as_ref()));
        }

        if from.is_empty()
            || user_addresses.is_empty()
            || from.starts_with("mailer-daemon")
            || from.starts_with("owner-")
            || from.contains("-request@")
            || user_addresses.iter().any(|a| a.eq_ignore_ascii_case(&from))
        {
            return Ok(TestResult::Bool(false));
        }

        let mut found_rcpt = false;
        let mut received_count = 0;
        for header in self.root_headers() {
            match header.name() {
                HeaderName::To
                | HeaderName::Cc
                | HeaderName::Bcc
                | HeaderName::ResentTo
                | HeaderName::ResentBcc
                | HeaderName::ResentCc
                    if !found_rcpt =>
                {
                    found_rcpt = self.find_addresses(header, &AddressPart::All, |addr| {
                        user_addresses.iter().any(|a| a.eq_ignore_ascii_case(addr))
                    });
                }
                HeaderName::ListArchive
                | HeaderName::ListHelp
                | HeaderName::ListId
                | HeaderName::ListOwner
                | HeaderName::ListPost
                | HeaderName::ListSubscribe
                | HeaderName::ListUnsubscribe => {
                    return Ok(TestResult::Bool(false));
                }
                HeaderName::Received => {
                    received_count += 1;
                }
                HeaderName::AutoSubmitted => {
                    if header
                        .value()
                        .as_text()
                        .is_none_or(|v| !v.eq_ignore_ascii_case("no"))
                    {
                        return Ok(TestResult::Bool(false));
                    }
                }
                name if name
                    .as_str()
                    .eq_ignore_ascii_case("X-Auto-Response-Suppress") =>
                {
                    if header.value().as_text().is_some_and(|v| {
                        v.to_ascii_lowercase()
                            .split(',')
                            .any(|v| ["all", "oof"].contains(&v.trim()))
                    }) {
                        return Ok(TestResult::Bool(false));
                    }
                }
                // Lyxal : `list` et `junk` refusés comme `bulk` (RFC 3834 §2, plan §4.5).
                name if name.as_str().eq_ignore_ascii_case("Precedence")
                    && header.value().as_text().is_some_and(|v| {
                        let v = v.trim();
                        ["bulk", "list", "junk"]
                            .iter()
                            .any(|p| v.eq_ignore_ascii_case(p))
                    }) =>
                {
                    return Ok(TestResult::Bool(false));
                }
                _ => (),
            }
        }

        if found_rcpt && received_count <= self.runtime.max_received_headers {
            let suffix = match self.eval_opt(script, test.handle)? {
                Some(handle) => handle,
                None => self.eval_value(script, test.reason)?,
            };
            let id = format!("_v{}{}", from, suffix.to_string());
            let expiry = match test.period.kind {
                PERIOD_DAYS => test.period.value.saturating_mul(86400),
                PERIOD_SECONDS => test.period.value,
                _ => self.runtime.default_vacation_expiry,
            };
            TestResult::from_reply(
                handler.duplicate_id(self, SeenKind::Vacation, &id, expiry, false),
                true,
            )
        } else {
            Ok(TestResult::Bool(false))
        }
    }

    pub(crate) fn exec_vacation(
        &mut self,
        script: &'x Sieve<'x>,
        vacation: &ops::Vacation,
    ) -> Result<(), RuntimeError> {
        let vacation_to = self
            .envelope
            .iter()
            .find(|(name, value)| !value.is_empty() && name == &Envelope::From)
            .map_or(Cow::Borrowed(""), |(_, value)| value.clone().into_string());

        let mut vacation_subject = self
            .eval_opt(script, vacation.subject)?
            .map_or(Cow::Borrowed(""), |subject| subject.into_string());

        let mut message_id = None;
        let mut vacation_to_full = None;
        let mut references = None;
        for header in self.root_headers() {
            match header.name() {
                HeaderName::Subject if vacation_subject.is_empty() => {
                    if let Some(subject) = header.value().as_text() {
                        let mut vacation_subject_ = String::with_capacity(MAX_SUBJECT_LEN);
                        let mut iter = self
                            .runtime
                            .vacation_subject_prefix
                            .chars()
                            .chain(subject.chars())
                            .enumerate();

                        #[allow(clippy::while_let_on_iterator)]
                        while let Some((pos, char)) = iter.next() {
                            if pos < MAX_SUBJECT_LEN {
                                vacation_subject_.push(char);
                            } else {
                                break;
                            }
                        }
                        if iter.next().is_some() {
                            vacation_subject_.push('…');
                        }
                        vacation_subject = vacation_subject_.into();
                    }
                }
                HeaderName::MessageId => {
                    message_id = header.value().as_text().filter(|id| is_message_id(id));
                }
                HeaderName::References => {
                    references = header.raw_value().filter(|raw| is_plain_field(raw));
                }
                HeaderName::From | HeaderName::Sender
                    if header
                        .value()
                        .as_address()
                        .is_some_and(|address| address.contains(vacation_to.as_ref())) =>
                {
                    vacation_to_full = header.raw_value().filter(|raw| is_plain_field(raw));
                }
                _ => (),
            }
        }

        let vacation_from = if let Some(from) = self.eval_opt(script, vacation.from)? {
            from.into_string()
        } else if !self.user_address.is_empty() {
            self.user_from_field().into()
        } else if let Some(addr) =
            self.envelope
                .iter()
                .find_map(|(n, v)| if n == &Envelope::To { Some(v) } else { None })
        {
            addr.to_string()
        } else {
            "".into()
        };
        if vacation_subject.is_empty() {
            vacation_subject = self.runtime.vacation_default_subject.as_ref().into();
        }
        let vacation_body = self.eval_value(script, vacation.reason)?.into_string();
        let message_len = vacation_body.len()
            + vacation_from.len()
            + vacation_to_full.map_or(vacation_to.len(), |t| t.len())
            + vacation_subject.len()
            + message_id.map_or(0, |m| m.len() * 2)
            + references.map_or(0, |m| m.len())
            + 160;

        let mut message = Vec::with_capacity(message_len);
        write_from(&mut message, vacation_from.as_ref());
        if let Some(vacation_to_full) = vacation_to_full {
            message.extend_from_slice(b"To:");
            message.extend_from_slice(vacation_to_full);
        } else {
            write_header(&mut message, "To: ", vacation_to.as_ref());
        }
        message.extend_from_slice(b"Subject: ");
        Text::new(one_line(&vacation_subject)).write_header(&mut message, "Subject: ".len());
        if let Some(message_id) = message_id {
            write_header(&mut message, "In-Reply-To: ", &format!("<{message_id}>"));
            message.extend_from_slice(b"References:");
            if let Some(references) = references {
                message.extend_from_slice(references);
            } else {
                message.extend_from_slice(b"\r\n");
            }
            message.truncate(message.len() - 2);
            message.extend_from_slice(b"\r\n <");
            message.extend_from_slice(message_id.as_bytes());
            message.extend_from_slice(b">\r\n");
        }
        message.extend_from_slice(b"Date: ");
        message.extend_from_slice(Date::new(self.current_time).to_rfc822().as_bytes());
        message.extend_from_slice(b"\r\n");

        message.extend_from_slice(b"Message-ID: ");
        platform::write_message_id(&mut message, &self.runtime.local_hostname);
        message.extend_from_slice(b"\r\n");

        write_header(&mut message, "Auto-Submitted: ", "auto-replied");
        if vacation.mime {
            if !has_mime_version(&vacation_body) {
                write_header(&mut message, "MIME-Version: ", "1.0");
            }
            message.extend_from_slice(vacation_body.as_bytes());
        } else {
            write_header(&mut message, "MIME-Version: ", "1.0");
            MimePart::new("text/plain", vacation_body).write_part(&mut message);
        }

        let recipient = self.intern_cow(vacation_to);
        self.last_message_id += 1;
        self.num_out_messages += 1;
        self.actions.push(Action::CreatedMessage {
            message_id: self.last_message_id,
            message,
        });
        self.actions.push(Action::SendMessage {
            source: MessageSource::Vacation,
            recipient,
            message_id: self.last_message_id,
        });

        if vacation.fcc.present {
            let fcc = &vacation.fcc;
            let action = Action::FileInto {
                folder: self.eval_str(script, fcc.mailbox)?,
                flags: self.get_local_flags(script, fcc.flags)?,
                mailbox_id: self.eval_opt_str(script, fcc.mailbox_id)?,
                special_use: self.eval_opt_str(script, fcc.special_use)?,
                create: fcc.create,
                message_id: self.last_message_id,
            };
            self.actions.push(action);
        }
        Ok(())
    }
}

/// En-tête d'une valeur : aucun caractère de contrôle, donc aucune fin de ligne ajoutée.
fn write_header(buf: &mut Vec<u8>, name: &str, value: &str) {
    buf.extend_from_slice(name.as_bytes());
    buf.extend_from_slice(one_line(value).as_bytes());
    buf.extend_from_slice(b"\r\n");
}

/// `From` : tel quel en ASCII, sinon nom affiché encodé (RFC 2047) ; l'adresse n'est jamais
/// changée.
fn write_from(buf: &mut Vec<u8>, from: &str) {
    let from = one_line(from);
    match from.rsplit_once('<') {
        Some((name, address)) if !name.is_ascii() => {
            buf.extend_from_slice(b"From: ");
            Address::new_address(
                Some(name.trim().trim_matches('"').trim()),
                address.trim_end().trim_end_matches('>'),
            )
            .write_header(buf, "From: ".len());
        }
        _ => write_header(buf, "From: ", &from),
    }
}

/// Texte sur une ligne : tout caractère de contrôle devient une espace.
fn one_line(text: &str) -> Cow<'_, str> {
    if text.contains(char::is_control) {
        text.replace(char::is_control, " ").into()
    } else {
        text.into()
    }
}

/// Identifiant de message que l'on peut recopier (sans chevrons) : ASCII visible.
fn is_message_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= MAX_MESSAGE_ID_LEN
        && id
            .bytes()
            .all(|b| b.is_ascii_graphic() && b != b'<' && b != b'>')
}

/// Valeur brute d'un en-tête reçu que l'on peut recopier : ASCII sans autre caractère de
/// contrôle que la tabulation, lignes terminées par CRLF et repliées, taille bornée.
fn is_plain_field(raw: &[u8]) -> bool {
    let Some(value) = raw.strip_suffix(b"\r\n") else {
        return false;
    };
    raw.len() <= MAX_COPIED_FIELD_LEN
        && value
            .split(|b| *b == b'\n')
            .enumerate()
            .all(|(rank, line)| {
                line.len() <= MAX_LINE_LEN
                    && (rank == 0 || matches!(line.first(), Some(b' ' | b'\t')))
                    && line
                        .strip_suffix(b"\r")
                        .unwrap_or(line)
                        .iter()
                        .all(|b| matches!(b, b'\t' | b' '..=b'~'))
            })
        && value.iter().filter(|b| **b == b'\n').count()
            == value.windows(2).filter(|pair| pair == b"\r\n").count()
}

/// Vrai si l'entité `:mime` porte déjà `MIME-Version`.
fn has_mime_version(entity: &str) -> bool {
    entity
        .lines()
        .take_while(|line| !line.is_empty())
        .any(|line| {
            line.get(..13)
                .is_some_and(|name| name.eq_ignore_ascii_case("MIME-Version:"))
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_well_formed_received_fields_are_copied() {
        assert!(is_plain_field(b" \"Marie\" <m@b.test>\r\n"));
        assert!(is_plain_field(b" <a@b>\r\n <c@d>\r\n"));
        for bad in [
            &b" a@b.test\n"[..],
            b" a@b.test\r\nBcc: x@y.test\r\n",
            b" a\n b\r\n",
            b" a\r b\r\n",
            b" a\0b\r\n",
            " José <a@b.test>\r\n".as_bytes(),
            b"",
        ] {
            assert!(!is_plain_field(bad), "{bad:?}");
        }
        assert!(!is_plain_field(
            format!(" {}\r\n", "a".repeat(999)).as_bytes()
        ));
        assert!(is_message_id("a.b@c") && !is_message_id("a b@c") && !is_message_id("a>\r\nX: y"));
    }

    #[test]
    fn the_author_name_is_encoded_and_never_adds_a_header() {
        let from = |value: &str| {
            let mut buf = Vec::new();
            write_from(&mut buf, value);
            String::from_utf8_lossy(&buf).into_owned()
        };
        assert_eq!(from("jean@alpha.test"), "From: jean@alpha.test\r\n");
        assert_eq!(
            from("Jean <jean@alpha.test>\r\nBcc: x@y.test"),
            "From: Jean <jean@alpha.test>  Bcc: x@y.test\r\n"
        );
        let encoded = from("\"José\" <jose@alpha.test>");
        assert!(
            encoded.is_ascii() && encoded.contains("<jose@alpha.test>\r\n"),
            "{encoded}"
        );
    }

    #[test]
    fn a_declared_mime_version_is_kept_once() {
        assert!(has_mime_version(
            "Content-Type: a/b\r\nmime-version: 1.0\r\n\r\nx"
        ));
        assert!(!has_mime_version(
            "Content-Type: a/b\r\n\r\nMIME-Version: 1.0"
        ));
    }
}
