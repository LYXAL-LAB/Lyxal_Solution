// SPDX-License-Identifier: AGPL-3.0-only

//! Invitations entre collègues : [`outgoing`] compose les messages d'une écriture, rangés avec
//! elle ; [`worker`] les applique à l'agenda de chaque destinataire.

mod outgoing;
mod worker;

use lyxal_dav::{
    ical::{parse_calendar, Calendar},
    Address, Limits,
};
use std::sync::Arc;
use tokio::sync::Notify;

pub(crate) use outgoing::{Invitations, Planned};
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
fn parsed(text: &[u8]) -> Option<Calendar> {
    let read = parse_calendar(text, &Limits::default()).ok()?;
    Some(read.value)
}

pub(crate) fn addresses(texts: &[String]) -> Vec<Address> {
    texts.iter().filter_map(|text| Address::new(text)).collect()
}
