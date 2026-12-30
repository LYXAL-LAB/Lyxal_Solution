// SPDX-License-Identifier: AGPL-3.0-only

//! Contre-proposition d'un invité, ou refus de l'organisateur, déposés dans la boîte de départ. La
//! réunion n'est pas écrite.

use super::{
    addresses,
    outgoing::{Invitations, Recipient},
    parsed,
    worker::described,
};
use crate::{models::*, object::datetime, CalendarError};
use jiff::Timestamp;
use lyxal_dav::{
    itip::{ItipError, Method, Scheduling},
    tz::Zone,
    webdav::{DavCondition, Proposed},
    Limits,
};
use lyxal_surreal::ToSql;
use std::collections::BTreeSet;

impl Invitations {
    /// Compose, au nom de la personne, le message que demande `asked` et le met en file.
    /// `CALENDAR_CHANGED` : à recommencer.
    pub(crate) async fn propose(&self, asked: &str) -> Result<Proposed, CalendarError> {
        let refused = Proposed::Refused(DavCondition::ValidSchedulingMessage);
        let Some((uid, _)) = parsed(asked.as_bytes()).as_ref().and_then(described) else {
            return Ok(refused);
        };
        let params = ProposalOpenParams {
            person: self.person.clone(),
            uid,
        };
        let target = match self.host.proposal_open(params).await {
            Ok(target) => target,
            Err(error) => {
                let error = CalendarError::from(error);
                return match error.refusal() {
                    Some("CALENDAR_OBJECT_NOT_FOUND") => Ok(Proposed::Unknown),
                    _ => Err(error),
                };
            }
        };
        let TargetObject {
            object,
            seq,
            content,
            sealed_key,
        } = target.found;
        let text = self
            .texts
            .open(&self.organization, &object, &content, &sealed_key);
        let (text, asked) = (text.await?, asked.to_string());
        let owner = addresses(&target.addresses);
        let zone = target.timezone.as_deref().and_then(Zone::iana);
        let work = move || {
            let scheduling = Scheduling {
                owner: &owner,
                zone: &zone.unwrap_or(Zone::Utc),
                now: Timestamp::now(),
                limits: &Limits::default(),
            };
            let read = |text| parsed(text).ok_or(ItipError::Unsupported);
            scheduling.proposal(&read(&text)?, &read(asked.as_bytes())?)
        };
        let Ok(composed) = tokio::task::spawn_blocking(work).await else {
            return Err(CalendarError::Interrupted);
        };
        let proposal = match composed {
            Ok(proposal) => proposal,
            Err(ItipError::Unknown) => return Ok(Proposed::Unknown),
            // Au nom d'un autre, ou de qui n'y est pas
            Err(ItipError::OrganizerMismatch | ItipError::NotInvited) => {
                return Ok(Proposed::Refused(DavCondition::ValidOrganizer));
            }
            Err(_) => return Ok(refused),
        };
        let message = &proposal.message;
        let [recipient] = &message.recipients[..] else {
            return Ok(refused);
        };
        let colleagues = self.colleagues(BTreeSet::from([recipient])).await?;
        let (to, status) = match colleagues.get(recipient) {
            Some(colleague) => (Recipient::Colleague(colleague), "1.2;Delivered"),
            None => (Recipient::Guest(recipient), "1.1;Sent"),
        };
        let declined = message.method == Method::DeclineCounter;
        let instance = proposal.instance;
        let instance = instance.and_then(|at| datetime(Timestamp::from_second(at).ok()?));
        let params = ProposalSendParams {
            person: self.person.clone(),
            object: object.to_sql(),
            seq,
            message: self.sealed(&object, message, to).await?,
            declined: declined.then(|| recipient.as_str().to_string()),
            instance,
        };
        self.host.proposal_send(params).await?;
        Ok(Proposed::Sent {
            recipient: recipient.clone(),
            status,
        })
    }
}
