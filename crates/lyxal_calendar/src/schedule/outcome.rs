// SPDX-License-Identifier: AGPL-3.0-only

//! Sort des invitations confiées à `lyxal_mail` : ses événements d'échec, par `lyxal_event`.

use super::ScheduleSignal;
use crate::{models::MessageOutcomeParams, CalendarError, CalendarStore};
use async_trait::async_trait;
use lyxal_event::{Event, Handler, HandlerContext, HandlerRegistry, LyxalEventError};
use lyxal_runtime::{EventConsumerModule, RuntimeError};
use serde::{Deserialize, Serialize};

/// Nom du handler (abonnements persistants).
pub const MAIL_OUTCOME_HANDLER: &str = "calendar.mail_outcome";
/// Abonnements persistants : (nom, type d'événement).
pub const MAIL_SUBSCRIPTIONS: [(&str, &str); 2] = [
    ("calendar_mail_failed", MailFailed::EVENT_TYPE),
    ("calendar_mail_bounced", MailBounced::EVENT_TYPE),
];

/// Ce que nous lisons des événements `mail.submission.*` d'un destinataire.
#[derive(Serialize, Deserialize)]
struct MailOutcome {
    origin: String,
    client_reference: Option<String>,
    outcome: Option<String>,
}

/// `mail.submission.failed` : refusé, ou essais épuisés.
#[derive(Serialize, Deserialize)]
#[serde(transparent)]
struct MailFailed(MailOutcome);

impl Event for MailFailed {
    const EVENT_TYPE: &'static str = "mail.submission.failed";
}

/// `mail.submission.bounced` : accepté, puis rendu par un avis de non-remise.
#[derive(Serialize, Deserialize)]
#[serde(transparent)]
struct MailBounced(MailOutcome);

impl Event for MailBounced {
    const EVENT_TYPE: &'static str = "mail.submission.bounced";
}

trait Failed: Event {
    /// Envoi, `SCHEDULE-STATUS` et raison.
    fn read(&self) -> (&MailOutcome, &'static str, &'static str);
}

impl Failed for MailFailed {
    fn read(&self) -> (&MailOutcome, &'static str, &'static str) {
        match self.0.outcome.as_deref() {
            Some("expired") => (&self.0, "5.1", "mail_expired"),
            _ => (&self.0, "5.2", "mail_failed"),
        }
    }
}

impl Failed for MailBounced {
    fn read(&self) -> (&MailOutcome, &'static str, &'static str) {
        (&self.0, "5.2", "mail_bounced")
    }
}

/// Note l'échec d'une invitation, et réveille le worker qui l'écrit dans la réunion.
#[derive(Clone)]
pub struct MailOutcomeConsumer {
    store: CalendarStore,
    signal: ScheduleSignal,
}

impl MailOutcomeConsumer {
    /// `store` : session système ; `signal` : celui du worker du nœud.
    pub fn new(store: CalendarStore, signal: ScheduleSignal) -> Self {
        Self { store, signal }
    }
}

/// Message d'invitation que désigne la référence d'un envoi ; `None` : envoi d'un autre module.
fn message(outcome: &MailOutcome) -> Option<String> {
    let reference = outcome.client_reference.as_deref()?;
    let digits = reference.strip_prefix('m')?;
    let ours = outcome.origin == "module"
        && digits.len() == 32
        && digits.bytes().all(|b| b.is_ascii_hexdigit());
    ours.then(|| format!("calendar_message:{reference}"))
}

#[async_trait]
impl<E: Failed> Handler<E> for MailOutcomeConsumer {
    async fn handle(&self, event: E, ctx: &HandlerContext) -> Result<(), LyxalEventError> {
        let (outcome, status, reason) = event.read();
        let Some(message) = message(outcome) else {
            return Ok(());
        };
        let params = MessageOutcomeParams {
            message,
            status: status.to_string(),
            reason: reason.to_string(),
        };
        match self.store.message_outcome(params).await {
            Ok(outcome) => {
                if outcome.noted {
                    self.signal.ring();
                }
                Ok(())
            }
            Err(error) => Err(LyxalEventError::HandlerFailed {
                event_id: ctx.event_id.0,
                event_type: E::EVENT_TYPE.to_string(),
                error: CalendarError::from(error).code(),
                terminal: false,
            }),
        }
    }
}

impl EventConsumerModule for MailOutcomeConsumer {
    fn register_event_handlers(&self, registry: &mut HandlerRegistry) -> Result<(), RuntimeError> {
        let error = |error: LyxalEventError| RuntimeError::EventEngineError {
            message: error.to_string(),
        };
        registry
            .register::<MailFailed, _>(self.clone())
            .map_err(error)?;
        registry
            .register::<MailBounced, _>(self.clone())
            .map_err(error)?;
        Ok(())
    }
}
