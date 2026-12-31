// SPDX-License-Identifier: AGPL-3.0-only

//! `POST` sur la boîte de départ : temps occupé de plusieurs personnes (RFC 6638 §5) ; et, extension
//! de Lyxal, contre-proposition d'un invité ou son refus (RFC 5546 §3.2.7 et §3.2.8).
//!
//! Le magasin dit quels agendas la personne connectée peut interroger. Une réponse incomplète n'est
//! jamais donnée pour entière : ceux qu'il reste à lire quand une borne est atteinte sont « service
//! indisponible », pas libres.

use super::{
    hold,
    listing::{PAGE_MEMORY, READING},
    store::{BusyPage, BusyPerson, DavFailure, DavResource, Proposed},
    DavBody, DavEngine, DavMemory, DavReply,
};
use crate::{
    tz::Zone,
    webdav::{
        calendar::{BusyAnswer, BusyError, BusyQuestion, BusyTimes, Posted, MAX_AVAILABILITY},
        response::text_element,
        DavCondition, ResourcePath,
    },
    xml::{XmlName, XmlNamespace, XmlWriter},
    Budget,
};
use jiff::Timestamp;
use std::sync::mpsc;

/// Octets d'événements lus au plus pour une question.
const MAX_READ: usize = 32 << 20;
/// Octets de la réponse, avant ceux de la personne suivante.
const MAX_ANSWER: usize = 4 << 20;
/// Octets d'une page de textes.
const TEXTS: usize = DavResource::MAX_WEIGHT;

const SUCCESS: &str = "2.0;Success";
const UNKNOWN: &str = "3.7;Invalid calendar user";
const UNAVAILABLE: &str = "5.1;Service unavailable";

fn caldav(name: &'static str) -> XmlName {
    XmlName::new(XmlNamespace::CalDav, name)
}

fn response_document() -> Result<XmlWriter<String>, DavFailure> {
    let mut xml = XmlWriter::document(String::new(), &[XmlNamespace::Dav, XmlNamespace::CalDav])?;
    xml.start(&caldav("schedule-response"), &[])?;
    Ok(xml)
}

/// Sort d'un destinataire, et son temps occupé.
fn recipient_response(
    xml: &mut XmlWriter<String>,
    href: &str,
    status: &str,
    text: Option<&str>,
) -> Result<(), DavFailure> {
    xml.start(&caldav("response"), &[])?;
    xml.start(&caldav("recipient"), &[])?;
    text_element(xml, "href", href)?;
    xml.end()?;
    let mut element = |name, text: &str| {
        xml.start(&caldav(name), &[])?;
        xml.text(text)?;
        xml.end()
    };
    element("request-status", status)?;
    if let Some(text) = text {
        element("calendar-data", text)?;
    }
    xml.end()?;
    Ok(())
}

fn answered(mut xml: XmlWriter<String>) -> Result<DavReply, DavFailure> {
    xml.end()?;
    let reply = DavReply {
        body: DavBody::Document(xml.finish()?),
        ..DavReply::status(200)
    };
    Ok(reply.with("cache-control", "no-store"))
}

/// Ce qu'il reste à dépenser pour la question entière.
struct Left {
    budget: Budget,
    bytes: usize,
}

impl DavEngine {
    pub(super) async fn post(
        &self,
        path: &ResourcePath,
        content_type: Option<&str>,
        content: Vec<u8>,
        memory: &mut dyn DavMemory,
    ) -> Result<DavReply, DavFailure> {
        let Some(target) = self.read(path, &super::named()).await? else {
            return Ok(DavReply::status(404));
        };
        if !target.is_outbox() {
            return Ok(DavReply::not_allowed(&target));
        }
        let kind = content_type.map(|kind| kind.split(';').next().unwrap_or_default().trim());
        if kind.is_some_and(|kind| !kind.eq_ignore_ascii_case("text/calendar")) {
            return DavReply::forbidden(&DavCondition::SupportedCalendarData);
        }
        hold(memory, PAGE_MEMORY + READING * content.len())?;
        let posted = self.away(move || Posted::read(content)).await?;
        let question = match posted {
            Ok(Posted::Busy(question)) => question,
            Ok(Posted::Proposal(text)) => return self.propose(path, &text, memory).await,
            Err(condition @ DavCondition::ValidSchedulingMessage) => {
                return DavReply::refused(400, &condition)
            }
            Err(condition) => return DavReply::forbidden(&condition),
        };
        self.ask_busy(path, question, memory).await
    }

    /// Contre-proposition, ou son refus : le magasin la recompose et la met en file.
    async fn propose(
        &self,
        path: &ResourcePath,
        text: &str,
        memory: &mut dyn DavMemory,
    ) -> Result<DavReply, DavFailure> {
        // La réunion rangée est lue aussi
        hold(
            memory,
            PAGE_MEMORY + READING * text.len() + (2 + READING) * TEXTS,
        )?;
        match self.store.propose(path, text).await? {
            Proposed::Sent { recipient, status } => {
                let mut xml = response_document()?;
                let href = format!("mailto:{}", recipient.as_str());
                recipient_response(&mut xml, &href, status, None)?;
                answered(xml)
            }
            Proposed::Unknown => Ok(DavReply::status(404)),
            Proposed::Full => Ok(DavReply::status(507)),
            Proposed::Refused(condition @ DavCondition::ValidSchedulingMessage) => {
                DavReply::refused(400, &condition)
            }
            Proposed::Refused(condition) => DavReply::forbidden(&condition),
        }
    }

    async fn ask_busy(
        &self,
        path: &ResourcePath,
        question: BusyQuestion,
        memory: &mut dyn DavMemory,
    ) -> Result<DavReply, DavFailure> {
        let guests = question.guests.iter();
        let asked: Vec<_> = guests.filter_map(|(address, _)| address.clone()).collect();
        let found = self
            .store
            .busy_people(path, &question.organizer.0, &asked)
            .await?;
        let Some(found) = found else {
            return DavReply::forbidden(&DavCondition::ValidOrganizer);
        };
        if found.len() != asked.len() {
            return Err(DavFailure::Store);
        }
        let mut found = found.into_iter();
        let mut left = Some(Left {
            budget: Budget::default(),
            bytes: MAX_READ,
        });
        let mut xml = response_document()?;
        for (address, href) in &question.guests {
            let person = match address {
                Some(_) => found.next().ok_or(DavFailure::Store)?,
                None => None,
            };
            let written = xml.output().len();
            let (status, text) = match person {
                None => (UNKNOWN, None),
                Some(_) if written > MAX_ANSWER => (UNAVAILABLE, None),
                Some(person) => {
                    hold(memory, PAGE_MEMORY + (2 + READING) * TEXTS + 2 * written)?;
                    match self.times(path, person, question.period, &mut left).await? {
                        None => (UNAVAILABLE, None),
                        Some(times) => {
                            let answer = BusyAnswer {
                                uid: &question.uid,
                                organizer: &question.organizer.1,
                                guest: href,
                            };
                            // Trop de périodes : cette personne seule est indisponible
                            match times.finish(Timestamp::now(), Some(answer)) {
                                Ok(text) => (SUCCESS, Some(text)),
                                Err(_) => (UNAVAILABLE, None),
                            }
                        }
                    }
                }
            };
            recipient_response(&mut xml, href, status, text.as_deref())?;
        }
        answered(xml)
    }

    /// Temps occupé d'une personne ; `None` si tout n'a pas pu être lu.
    async fn times(
        &self,
        outbox: &ResourcePath,
        person: BusyPerson,
        period: (Timestamp, Timestamp),
        left: &mut Option<Left>,
    ) -> Result<Option<BusyTimes>, DavFailure> {
        // Pris : une question à bout de ressources le reste
        let Some(Left { budget, mut bytes }) = left.take() else {
            return Ok(None);
        };
        let mut busy = BusyTimes::new(period, Zone::Utc)
            .with_budget(budget)
            .of(person.addresses);
        let mut whole = true;
        if let Some(hours) = person.availability {
            if let Some(text) = self.store.busy_availability(outbox, &hours).await? {
                if text.len() > MAX_AVAILABILITY || text.len() > bytes {
                    return Err(DavFailure::Store);
                }
                bytes -= text.len();
                let done = self.away(move || {
                    let read = busy.hours(&text);
                    (busy, read)
                });
                let (back, read) = done.await?;
                busy = back;
                match read {
                    Ok(()) => {}
                    Err(BusyError::TooMuch) => return Ok(None),
                    Err(BusyError::Unreadable) => whole = false,
                }
            }
        }
        for calendar in person.calendars {
            busy.place(calendar.zone.unwrap_or(Zone::Utc), calendar.attending);
            let mut after: Option<String> = None;
            while whole {
                let last = after.as_deref();
                let page = self
                    .store
                    .busy_texts(outbox, &calendar.key, period, last, TEXTS);
                let BusyPage { texts, next } = page.await?;
                let read: usize = texts.iter().map(String::len).sum();
                if read > bytes {
                    return Ok(None);
                }
                bytes -= read;
                let done = self.away(move || {
                    let read = texts.iter().try_for_each(|text| busy.add(text));
                    (busy, read)
                });
                let (back, read) = done.await?;
                busy = back;
                match read {
                    Ok(()) => {}
                    Err(BusyError::TooMuch) => return Ok(None),
                    Err(BusyError::Unreadable) => whole = false,
                }
                if next.is_none() {
                    break;
                }
                if next <= after {
                    return Err(DavFailure::Store);
                }
                after = next;
            }
        }
        *left = Some(Left {
            budget: busy.budget().clone(),
            bytes,
        });
        Ok(whole.then_some(busy))
    }

    /// Exécute `work` hors de la boucle asynchrone.
    async fn away<T: Send + 'static>(
        &self,
        work: impl FnOnce() -> T + Send + 'static,
    ) -> Result<T, DavFailure> {
        let (sender, receiver) = mpsc::sync_channel(1);
        let work = move || {
            // Personne n'attend plus : la requête est abandonnée
            let _ = sender.send(work());
        };
        self.store.compute(Box::new(work)).await?;
        receiver.try_recv().map_err(|_| DavFailure::Store)
    }
}
