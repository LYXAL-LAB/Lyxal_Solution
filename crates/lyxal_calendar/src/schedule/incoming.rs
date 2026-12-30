// SPDX-License-Identifier: AGPL-3.0-only

//! Invitations, réponses et annulations reçues par courrier (iMIP, RFC 6047) : le handler de
//! `mail.message.received` range la partie `text/calendar` d'un expéditeur vérifié dans la file
//! des messages, que le worker applique. Un courrier qui ne peut pas agir reste dans la boîte.

use super::{worker::described, ScheduleSignal};
use crate::{
    models::{CalendarRecordId, MailReceiveParams, ReceivedMessage},
    object::MAX_ATTENDEES,
    CalendarError, CalendarStore,
};
use async_trait::async_trait;
use lyxal_dav::{
    ical::{parse_calendar, Property},
    itip::Method,
    Address, Limits,
};
use lyxal_event::{Event, Handler, HandlerContext, HandlerRegistry, LyxalEventError};
use lyxal_mail::{
    mime::decode_transfer,
    models::{MailboxRefParams, Message, MessageRefParams},
    MailContent, MailError, MailStore,
};
use lyxal_runtime::{EventConsumerModule, RuntimeError};
use lyxal_secrets::SealedTexts;
use lyxal_storage::ByteRange;
use lyxal_surreal::ToSql;
use serde::{Deserialize, Serialize};
use surrealdb::types::{Object, Value};

/// Nom du handler (abonnement persistant).
pub const MAIL_RECEIVED_HANDLER: &str = "calendar.mail_received";
/// Abonnement persistant : (nom, type d'événement).
pub const MAIL_RECEIVED_SUBSCRIPTION: (&str, &str) =
    ("calendar_mail_received", MailReceived::EVENT_TYPE);

/// Octets lus au plus : un texte de 1 Mio en Base64, fins de ligne comprises.
const MAX_ENCODED: u64 = 1_572_864;

/// Ce que nous lisons de `mail.message.received`.
#[derive(Serialize, Deserialize)]
struct MailReceived {
    tenant: String,
    account: String,
    message: String,
    email_id: String,
    protection: String,
    reception: Option<Checks>,
}

/// Contrôles faits à la réception.
#[derive(Serialize, Deserialize)]
struct Checks {
    dmarc: String,
    spam: SpamCheck,
}

#[derive(Serialize, Deserialize)]
struct SpamCheck {
    verdict: String,
}

impl Event for MailReceived {
    const EVENT_TYPE: &'static str = "mail.message.received";
}

impl MailReceived {
    /// Domaine de l'expéditeur vérifié, ni indésirable ni retenu, et lisible par le serveur.
    fn trusted(&self) -> bool {
        let checked = self.reception.as_ref().is_some_and(|one| {
            one.dmarc == "pass" && matches!(one.spam.verdict.as_str(), "ham" | "not_scanned")
        });
        checked && self.protection == "platform"
    }
}

/// Partie `text/calendar` d'un courrier.
#[derive(Debug, PartialEq, Eq)]
struct CalendarPart {
    method: &'static str,
    encoding: Option<String>,
    start: u64,
    end: u64,
}

/// Pourquoi un courrier ne range rien.
enum Setback {
    /// Il n'agira jamais.
    Ignored(&'static str),
    Failed(CalendarError),
}

impl<E: Into<CalendarError>> From<E> for Setback {
    fn from(error: E) -> Self {
        Self::Failed(error.into())
    }
}

/// Range les messages d'agenda reçus par courrier, et réveille le worker qui les applique.
#[derive(Clone)]
pub struct ReceivedMailConsumer {
    store: CalendarStore,
    texts: SealedTexts,
    system: MailStore,
    content: MailContent,
    signal: ScheduleSignal,
}

impl ReceivedMailConsumer {
    /// `store`, `system` : session système ; `signal` : celui du worker du nœud.
    pub fn new(
        store: CalendarStore,
        texts: SealedTexts,
        system: MailStore,
        content: MailContent,
        signal: ScheduleSignal,
    ) -> Self {
        Self {
            store,
            texts,
            system,
            content,
            signal,
        }
    }

    async fn queue(&self, event: &MailReceived) -> Result<(), Setback> {
        let reference = MessageRefParams {
            message: event.message.clone(),
        };
        let message = self.system.message_get(reference).await;
        let message = message.map_err(|error| gone(error.into()))?;
        // Le plus souvent : aucun agenda, rien à lire de plus
        let part = match message.structure.as_ref().map(calendar_part) {
            None | Some(Ok(None)) => return Ok(()),
            Some(found) => found.map_err(Setback::Ignored)?,
        };
        let Some(part) = part else { return Ok(()) };
        let sender = author(&message).ok_or(Setback::Ignored("sender_invalid"))?;
        let mailbox = MailboxRefParams {
            mailbox: message.mailbox.to_sql(),
        };
        let mailbox = self.system.mailbox_get(mailbox).await;
        let mailbox = mailbox.map_err(|error| gone(error.into()))?;
        let unwanted = matches!(mailbox.role.as_deref(), Some("junk" | "trash"));
        if unwanted || message.keywords.iter().any(|word| word == "$junk") {
            return Err(Setback::Ignored("unwanted"));
        }

        let range = ByteRange::FromTo(part.start, part.end - 1);
        let read = self
            .content
            .read(&self.system, &event.message, Some(range))
            .await;
        let body = read.map_err(gone)?;
        let method = part.method;
        let work = move || checked(part.encoding.as_deref(), &body, method);
        let checked = tokio::task::spawn_blocking(work).await;
        let checked = checked.map_err(|_| CalendarError::Interrupted)?;
        let (text, uid) = checked.map_err(Setback::Ignored)?;

        let id = message_id(&event.account, &event.email_id);
        let sealed = self
            .texts
            .seal(&message.tenant, &id, text.as_bytes())
            .await?;
        let params = MailReceiveParams {
            account: event.account.clone(),
            uid,
            message: ReceivedMessage {
                message: id.to_sql(),
                method: method.to_string(),
                sender: sender.as_str().to_string(),
                size: i64::try_from(text.len()).unwrap_or(i64::MAX),
                content: sealed.content.into(),
                sealed_key: sealed.sealed_key,
            },
        };
        let received = self.store.mail_receive(params).await?;
        match received.outcome.as_str() {
            "queued" => self.signal.ring(),
            "duplicate" => {}
            outcome => {
                tracing::info!(message = %event.message, reason = %outcome, "invitation reçue laissée dans la boîte");
            }
        }
        Ok(())
    }
}

/// Message supprimé, ou déplacé (son identifiant change) avant sa lecture.
fn gone(error: MailError) -> Setback {
    match error.code().as_str() {
        "MAIL_MESSAGE_NOT_FOUND" | "MAIL_MAILBOX_NOT_FOUND" | "MAIL_CONTENT_UNAVAILABLE" => {
            Setback::Ignored("message_gone")
        }
        _ => Setback::Failed(error.into()),
    }
}

/// Le même pour un événement livré deux fois et pour les copies d'un courrier dans un compte.
fn message_id(account: &str, email: &str) -> CalendarRecordId {
    let mark = lyxal_crypto::hash::blake3_hex(format!("{account}\n{email}").as_bytes());
    CalendarRecordId::new("calendar_message", format!("m{}", &mark[..32]))
}

/// Seule adresse de `From`, celle dont DMARC a vérifié le domaine.
fn author(message: &Message) -> Option<Address> {
    let [from] = message.envelope.as_ref()?.from.as_deref()? else {
        return None;
    };
    Address::new(from.address.as_deref()?)
}

/// Texte et `UID` d'un message d'agenda, contrôlés.
fn checked(
    encoding: Option<&str>,
    body: &[u8],
    method: &str,
) -> Result<(String, String), &'static str> {
    let text = decode_transfer(encoding, body).ok_or("unreadable")?;
    let limits = Limits::default();
    let calendar = parse_calendar(&text, &limits).map_err(|_| "unreadable")?;
    let calendar = calendar.value;
    let [root] = calendar.roots() else {
        return Err("unreadable");
    };
    let root = calendar.component(*root).ok_or("unreadable")?;
    let mut announced = root.entries_named(&Property::Method);
    let same = root
        .text(&Property::Method)
        .is_some_and(|name| name.trim().eq_ignore_ascii_case(method));
    if !same || announced.nth(1).is_some() {
        return Err("method_mismatch");
    }
    let crowded = calendar
        .top_level()
        .any(|(_, component)| component.entries_named(&Property::Attendee).count() > MAX_ATTENDEES);
    if crowded {
        return Err("too_large");
    }
    let (uid, _) = described(&calendar).ok_or("unreadable")?;
    Ok((calendar.source().as_str().to_string(), uid))
}

fn text<'a>(object: &'a Object, name: &str) -> Option<&'a str> {
    match object.get(name)? {
        Value::String(text) => Some(text),
        _ => None,
    }
}

fn parameter<'a>(part: &'a Object, wanted: &str) -> Option<&'a str> {
    let Value::Array(list) = part.get("parameters")? else {
        return None;
    };
    list.iter().find_map(|one| match one {
        Value::Object(one) if text(one, "name") == Some(wanted) => text(one, "value"),
        _ => None,
    })
}

/// Partie à lire dans la structure rangée d'un courrier (`mail_message.structure`) ; `None` :
/// aucune. Un message joint n'est pas ouvert. Une partie du corps l'emporte sur les pièces
/// jointes, que certains logiciels ajoutent en copie ; deux du même rang : aucune ne fait foi.
fn calendar_part(structure: &Value) -> Result<Option<CalendarPart>, &'static str> {
    let (mut inline, mut attached) = (Vec::new(), Vec::new());
    let mut left = vec![structure];
    while let Some(value) = left.pop() {
        let Value::Object(part) = value else { continue };
        if let Some(Value::Array(parts)) = part.get("parts") {
            left.extend(parts.iter());
        }
        if text(part, "type") != Some("text") || text(part, "subtype") != Some("calendar") {
            continue;
        }
        let method = parameter(part, "method").and_then(|name| {
            // Les autres laissent le message dans la boîte
            Method::parse(name).map(Method::as_str)
        });
        let Some(method) = method else { continue };
        match text(part, "disposition") {
            Some("attachment") => attached.push((method, part)),
            _ => inline.push((method, part)),
        }
    }
    let found = if inline.is_empty() { attached } else { inline };
    let (method, part) = match found[..] {
        [] => return Ok(None),
        [one] => one,
        _ => return Err("ambiguous"),
    };
    if part.get("malformed").is_some() {
        return Err("unreadable");
    }
    let charset = parameter(part, "charset").unwrap_or("utf-8");
    if !["utf-8", "us-ascii"]
        .iter()
        .any(|known| known.eq_ignore_ascii_case(charset))
    {
        return Err("charset");
    }
    let offset = |name: &str| match part.get("position") {
        Some(Value::Object(position)) => match position.get(name) {
            Some(Value::Number(number)) => u64::try_from(number.to_int()?).ok(),
            _ => None,
        },
        _ => None,
    };
    let (Some(start), Some(end)) = (offset("body"), offset("end")) else {
        return Err("unreadable");
    };
    match end.checked_sub(start) {
        None | Some(0) => Err("unreadable"),
        Some(size) if size > MAX_ENCODED => Err("too_large"),
        Some(_) => Ok(Some(CalendarPart {
            method,
            encoding: text(part, "transfer_encoding").map(str::to_string),
            start,
            end,
        })),
    }
}

#[async_trait]
impl Handler<MailReceived> for ReceivedMailConsumer {
    async fn handle(
        &self,
        event: MailReceived,
        ctx: &HandlerContext,
    ) -> Result<(), LyxalEventError> {
        if !event.trusted() {
            return Ok(());
        }
        match self.queue(&event).await {
            Ok(()) => Ok(()),
            Err(Setback::Ignored(reason)) => {
                tracing::info!(message = %event.message, reason, "invitation reçue laissée dans la boîte");
                Ok(())
            }
            Err(Setback::Failed(error)) => Err(LyxalEventError::HandlerFailed {
                event_id: ctx.event_id.0,
                event_type: MailReceived::EVENT_TYPE.to_string(),
                error: error.code(),
                terminal: false,
            }),
        }
    }
}

impl EventConsumerModule for ReceivedMailConsumer {
    fn register_event_handlers(&self, registry: &mut HandlerRegistry) -> Result<(), RuntimeError> {
        registry
            .register::<MailReceived, _>(self.clone())
            .map_err(|error| RuntimeError::EventEngineError {
                message: error.to_string(),
            })?;
        Ok(())
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use surrealdb::types::SurrealValue;

    fn part(method: &str, extra: serde_json::Value) -> serde_json::Value {
        let mut part = serde_json::json!({
            "type": "text", "subtype": "calendar", "transfer_encoding": "base64",
            "parameters": [{ "name": "charset", "value": "UTF-8" }, { "name": "method", "value": method }],
            "position": { "header": 10, "body": 100, "end": 300 }, "size": 200, "attachment": false,
        });
        let object = part.as_object_mut().unwrap();
        object.extend(extra.as_object().cloned().unwrap());
        part
    }

    fn found(parts: &[serde_json::Value]) -> Result<Option<CalendarPart>, &'static str> {
        let root = serde_json::json!({ "type": "multipart", "subtype": "mixed", "parts": parts });
        calendar_part(&root.into_value())
    }

    #[test]
    fn one_part_speaks_for_the_mail() {
        let none = serde_json::json!({});
        let attached = serde_json::json!({ "disposition": "attachment" });
        let taken = found(&[
            part("REQUEST", attached.clone()),
            part("request", none.clone()),
        ]);
        let taken = taken.unwrap().unwrap();
        assert_eq!(
            (taken.method, taken.start, taken.end),
            ("REQUEST", 100, 300)
        );
        assert!(found(&[part("REPLY", attached.clone())]).unwrap().is_some());
        for method in ["CANCEL", "COUNTER", "DECLINECOUNTER"] {
            let taken = found(&[part(method, none.clone())]).unwrap().unwrap();
            assert_eq!(taken.method, method);
        }
        // Autres méthodes, partie sans méthode, agenda d'un message joint
        for method in ["ADD", "REFRESH", "PUBLISH", ""] {
            assert_eq!(found(&[part(method, none.clone())]), Ok(None), "{method}");
        }
        let joined = serde_json::json!({ "type": "message", "subtype": "rfc822", "message": { "structure": part("REQUEST", none.clone()) } });
        assert_eq!(found(&[joined]), Ok(None));
        assert_eq!(found(&[]), Ok(None));
        assert_eq!(
            found(&[part("REQUEST", none.clone()), part("CANCEL", none)]),
            Err("ambiguous")
        );
    }

    #[test]
    fn a_part_is_bounded_before_it_is_read() {
        for (extra, reason) in [
            (serde_json::json!({ "malformed": true }), "unreadable"),
            (serde_json::json!({ "position": {} }), "unreadable"),
            (
                serde_json::json!({ "position": { "body": 300, "end": 100 } }),
                "unreadable",
            ),
            (
                serde_json::json!({ "position": { "body": 0, "end": MAX_ENCODED + 1 } }),
                "too_large",
            ),
            (
                serde_json::json!({ "parameters": [{ "name": "method", "value": "REQUEST" }, { "name": "charset", "value": "utf-16" }] }),
                "charset",
            ),
        ] {
            assert_eq!(found(&[part("REQUEST", extra)]), Err(reason));
        }
        // Mille parties, vingt niveaux : la structure est parcourue sans récursion
        let many = vec![serde_json::json!({ "type": "text", "subtype": "plain" }); 1_000];
        assert_eq!(found(&many), Ok(None));
    }

    fn invitation(body: &str) -> String {
        format!("BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:x\r\nMETHOD:REQUEST\r\nBEGIN:VEVENT\r\nUID:a\r\nDTSTAMP:20270101T000000Z\r\nDTSTART:20270110T090000Z\r\n{body}END:VEVENT\r\nEND:VCALENDAR\r\n")
    }

    #[test]
    fn a_hostile_text_is_refused_quickly() {
        let started = std::time::Instant::now();
        let read = |text: &str| checked(None, text.as_bytes(), "REQUEST").map(|(_, uid)| uid);
        assert_eq!(read(&invitation("")), Ok("a".to_string()));
        // Les occurrences d'une règle énorme ne sont pas calculées ici
        assert!(read(&invitation(
            "RRULE:FREQ=SECONDLY;COUNT=4000000000;BYSECOND=0,1,2,3\r\n"
        ))
        .is_ok());
        let crowd: String = (0..1_000)
            .map(|n| format!("ATTENDEE:mailto:{n}@x.test\r\n"))
            .collect();
        assert_eq!(read(&invitation(&crowd)), Err("too_large"));
        let other = invitation("").replace("METHOD:REQUEST", "METHOD:CANCEL");
        assert_eq!(read(&other), Err("method_mismatch"));
        let twice = invitation("").replace("METHOD:REQUEST", "METHOD:REQUEST\r\nMETHOD:CANCEL");
        assert_eq!(read(&twice), Err("method_mismatch"));
        let none = invitation("").replace("METHOD:REQUEST\r\n", "");
        assert_eq!(read(&none), Err("method_mismatch"));
        let nested = "BEGIN:VALARM\r\n".repeat(50_000);
        let long = format!("SUMMARY:{}\r\n", "x".repeat(2 << 20));
        let doubled = invitation("").repeat(2);
        for hostile in [
            invitation(&nested),
            invitation(&long),
            doubled,
            String::new(),
            "x".to_string(),
        ] {
            assert_eq!(read(&hostile), Err("unreadable"));
        }
        assert_eq!(checked(Some("inconnu"), b"x", "REQUEST"), Err("unreadable"));
        assert!(started.elapsed() < std::time::Duration::from_secs(5));
    }

    #[test]
    fn only_a_verified_and_wanted_mail_acts() {
        let event = |dmarc: &str, verdict: &str, protection: &str| {
            let text = serde_json::json!({
                "tenant": "t", "account": "a", "message": "m", "email_id": "e", "protection": protection,
                "reception": { "dmarc": dmarc, "spf": "pass", "spam": { "verdict": verdict } }, "size": 3,
            });
            serde_json::from_value::<MailReceived>(text).unwrap()
        };
        assert!(event("pass", "ham", "platform").trusted());
        assert!(event("pass", "not_scanned", "platform").trusted());
        for (dmarc, verdict, protection) in [
            ("none", "ham", "platform"),
            ("fail", "ham", "platform"),
            ("temperror", "ham", "platform"),
            ("pass", "junk", "platform"),
            ("pass", "quarantine", "platform"),
            ("pass", "ham", "end_to_end"),
        ] {
            assert!(!event(dmarc, verdict, protection).trusted());
        }
        // Copie déposée par la personne : aucune réception
        let own = serde_json::json!({ "tenant": "t", "account": "a", "message": "m", "email_id": "e", "protection": "platform", "reception": null });
        assert!(!serde_json::from_value::<MailReceived>(own)
            .unwrap()
            .trusted());
    }
}
