// SPDX-License-Identifier: AGPL-3.0-only

//! Invitations : [`outgoing`] compose les messages d'une écriture, rangés avec elle ; [`worker`]
//! les applique à l'agenda de chaque collègue, et confie les autres au courrier ([`mail`]), dont
//! [`outcome`] apprend les échecs. [`incoming`] range dans la même file ceux qui arrivent par
//! courrier.

mod incoming;
mod mail;
mod notice;
mod outcome;
mod outgoing;
mod proposal;
mod worker;

use crate::models::CalendarRecordId;
use lyxal_dav::{
    ical::{parse_calendar, Calendar},
    Address, Limits,
};
use lyxal_surreal::ToSql;
use std::sync::Arc;
use tokio::sync::Notify;

pub use incoming::{ReceivedMailConsumer, MAIL_RECEIVED_HANDLER, MAIL_RECEIVED_SUBSCRIPTION};
pub use mail::InvitationMail;
pub use outcome::{MailOutcomeConsumer, MAIL_OUTCOME_HANDLER, MAIL_SUBSCRIPTIONS};
pub(crate) use outgoing::{Given, Invitations, Planned};
pub(crate) use worker::new_object;
pub use worker::CalendarScheduleWorker;

/// Réveille le worker du nœud dès qu'un message est rangé. Celui d'un autre nœud les trouve à sa
/// prochaine relecture.
#[derive(Clone, Default)]
pub struct ScheduleSignal(Arc<Notify>);

impl ScheduleSignal {
    pub(crate) fn ring(&self) {
        self.0.notify_one();
    }

    pub(crate) async fn heard(&self) {
        self.0.notified().await;
    }
}

/// Texte rangé, relu.
pub(crate) fn parsed(text: &[u8]) -> Option<Calendar> {
    let read = parse_calendar(text, &Limits::default()).ok()?;
    Some(read.value)
}

pub(crate) fn addresses(texts: &[String]) -> Vec<Address> {
    texts.iter().filter_map(|text| Address::new(text)).collect()
}

/// Empreinte d'un invité dans une réunion : elle le retrouve sans ranger son adresse en clair.
fn guest_mark(object: &CalendarRecordId, address: &Address) -> String {
    lyxal_crypto::hash::blake3_hex(format!("{}\n{}", object.to_sql(), address.as_str()).as_bytes())
}
